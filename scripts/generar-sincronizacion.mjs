#!/usr/bin/env node
/**
 * Resuelve el dominio de sincronización y genera:
 *
 * - `src-tauri/sincronizacion/adaptadores-v1.json`: columnas compartidas, tipos y referencias de
 *   cada tabla, según el esquema vigente (el 1 más los `ALTER TABLE` de las migraciones 3 en adelante).
 * - `src-tauri/migrations/V2__sincronizacion.sql`: identidades, revisiones, diario y disparadores,
 *   siempre contra el esquema 1, porque una migración publicada no cambia nunca.
 * - El final de cada migración posterior que lleve la marca: los disparadores de las tablas que
 *   crea o cambia.
 *
 * Si una migración posterior cambia las columnas compartidas de una tabla, debe rehacer su
 * disparador `_au` tal como lo genera este script; `--comprobar` lo verifica.
 *
 * Capital Mobile conserva copias idénticas de ambos archivos; sus pruebas comparan los bytes.
 * Con `--comprobar` falla si los archivos versionados no coinciden con la generación.
 *
 * Uso: node scripts/generar-sincronizacion.mjs [--comprobar]
 */
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

const ROOT = resolve(import.meta.dirname, '..');
const leer = (r) => readFileSync(resolve(ROOT, r), 'utf8');
const dominio = JSON.parse(leer('src-tauri/sincronizacion/dominio-v1.json'));
const esquema = leer('src-tauri/migrations/V1__inicial.sql');

/** Migraciones posteriores a la 2, en orden: las que pueden cambiar columnas. */
const posteriores = readdirSync(resolve(ROOT, 'src-tauri/migrations'))
  .map((f) => ({ f, n: Number(/^V(\d+)__/.exec(f)?.[1]) }))
  .filter((m) => m.n > 2)
  .sort((a, b) => a.n - b.n)
  .map((m) => ({ ruta: `src-tauri/migrations/${m.f}`, sql: leer(`src-tauri/migrations/${m.f}`) }));

/** Lo que hay después de esta marca en una migración lo escribe este script. */
const MARCA = '-- == Sincronización: lo que sigue lo escribe scripts/generar-sincronizacion.mjs ==\n';
const crea = (texto, tabla) => texto.split('\n').find((l) => l.startsWith(`CREATE TABLE "${tabla}" (`));

/** Tipo de sincronización de una definición de columna SQL. */
function tipoDe(tabla, nombre, resto) {
  const sqlTipo = resto.split(' ')[0];
  const booleano = /CHECK \("[a-z0-9_]+" IN \(0, 1\)\)/.test(resto);
  const tipo = booleano
    ? 'booleano'
    : { TEXT: 'texto', REAL: 'real', INTEGER: 'entero', BLOB: 'binario' }[sqlTipo];
  if (!tipo) throw new Error(`tipo no admitido en ${tabla}.${nombre}`);
  return {
    nombre,
    tipo,
    nulo: !resto.includes('NOT NULL'),
    defecto: resto.includes('DEFAULT'),
    clave: resto.includes('PRIMARY KEY')
  };
}

/** Columnas de la tabla en el esquema vigente: las del 1 con los ALTER TABLE posteriores. */
function columnasVigentes(tabla) {
  const v = columnas(tabla);
  for (const { sql } of posteriores) {
    for (const [, t, accion, nombre, resto] of sql.matchAll(
      /^ALTER TABLE "([a-z_]+)" (ADD|DROP) COLUMN "([a-z0-9_]+)"([^;]*);/gm
    )) {
      if (t !== tabla) continue;
      if (accion === 'DROP') {
        const i = v.findIndex((c) => c.nombre === nombre);
        if (i < 0) throw new Error(`DROP de columna inexistente: ${tabla}.${nombre}`);
        v.splice(i, 1);
      } else v.push(tipoDe(tabla, nombre, resto.trim()));
    }
  }
  return v;
}

/** Columnas del CREATE TABLE de una tabla, del esquema 1 o de la migración que la creó. */
function columnas(tabla) {
  const linea = [esquema, ...posteriores.map((m) => m.sql)]
    .map((texto) => crea(texto, tabla))
    .find(Boolean);
  if (!linea) throw new Error(`tabla desconocida: ${tabla}`);
  const cuerpo = linea.slice(linea.indexOf('(') + 1, linea.lastIndexOf(')'));
  const partes = [];
  let nivel = 0;
  let actual = '';
  let cadena = false;
  for (const c of cuerpo) {
    if (c === "'") cadena = !cadena;
    if (!cadena && c === '(') nivel++;
    if (!cadena && c === ')') nivel--;
    if (c === ',' && nivel === 0 && !cadena) {
      partes.push(actual.trim());
      actual = '';
    } else actual += c;
  }
  partes.push(actual.trim());
  return partes
    .filter((p) => p.startsWith('"'))
    .map((p) => {
      const nombre = p.slice(1, p.indexOf('"', 1));
      return tipoDe(tabla, nombre, p.slice(nombre.length + 2).trim());
    });
}

const resolver = (columnasDe, tablas = dominio.tablas) => tablas.map((t) => {
  const todas = columnasDe(t.tabla);
  const locales = new Set(t.locales ?? []);
  for (const l of locales) {
    if (!todas.some((c) => c.nombre === l)) throw new Error(`local inexistente: ${t.tabla}.${l}`);
  }
  const clave = todas.find((c) => c.clave)?.nombre ?? 'date_key';
  const compartidas = todas.filter((c) => !locales.has(c.nombre) && c.nombre !== 'id');
  for (const c of todas.filter((c) => locales.has(c.nombre))) {
    if (!c.nulo && !c.defecto) throw new Error(`local sin valor por defecto: ${t.tabla}.${c.nombre}`);
  }
  if (compartidas.some((c) => c.tipo === 'binario')) throw new Error(`binario compartido en ${t.tabla}`);
  const referencias = t.referencias ?? {};
  for (const [col, destino] of Object.entries(referencias)) {
    if (!compartidas.some((c) => c.nombre === col)) throw new Error(`referencia sin columna: ${col}`);
    const orden = dominio.tablas.findIndex((x) => x.tabla === destino);
    if (orden < 0 || orden >= dominio.tablas.indexOf(t)) throw new Error(`referencia fuera de orden: ${col}`);
  }
  const natural = (t.unico ? [[]] : (t.natural ?? [])).map((a) =>
    Array.isArray(a) ? { columnas: a, excepto: {} } : { excepto: {}, ...a }
  );
  for (const a of natural) {
    for (const c of a.columnas) {
      if (!compartidas.some((x) => x.nombre === c) && c !== clave) throw new Error(`natural: ${t.tabla}.${c}`);
    }
  }
  return {
    tabla: t.tabla,
    entidad: t.entidad,
    clave,
    unico: Boolean(t.unico),
    publicar_si: t.publicar_si ?? null,
    columnas: compartidas.map(({ nombre, tipo, nulo }) => ({ nombre, tipo, nulo })),
    referencias,
    natural
  };
});
// El contrato en vivo sigue el esquema vigente; la migración 2, el esquema 1.
const resueltas = resolver(columnasVigentes);
const inicial = (t) => Boolean(crea(esquema, t.tabla));
const delEsquema1 = resolver(columnas, dominio.tablas.filter(inicial));

const entidades = new Set();
for (const t of resueltas) {
  if (entidades.has(t.entidad)) throw new Error(`entidad repetida: ${t.entidad}`);
  entidades.add(t.entidad);
}

/**
 * Desde qué nivel del contrato existe cada tabla y columna. El 1 es el de la 1.0.0 (hasta la
 * migración 3) y cada migración posterior sube uno. A un teléfono anterior no se le manda lo
 * que no conoce.
 */
const nivelDe = (tabla, columna) => {
  const m = posteriores.findIndex(({ sql }) =>
    columna
      ? sql.includes(`ALTER TABLE "${tabla}" ADD COLUMN "${columna}"`)
      : Boolean(crea(sql, tabla))
  );
  return Math.max(1, m + 1);
};
const conNivel = resueltas.map((t) => {
  const desde = nivelDe(t.tabla);
  return {
    ...t,
    desde,
    columnas: t.columnas.map((c) => ({ ...c, desde: Math.max(desde, nivelDe(t.tabla, c.nombre)) }))
  };
});
const adaptadores = `${JSON.stringify({ version: 1, contrato: posteriores.length, tablas: conNivel }, null, 2)}\n`;

const conTabla = (sql, t, fila) =>
  sql.replaceAll('$T', t.tabla).replaceAll('$E', t.entidad).replaceAll('$K', `CAST(${fila}."${t.clave}" AS TEXT)`);
const publicar = (t, fila) =>
  t.publicar_si ? ` AND ${t.publicar_si.replace(/\b([a-z_]+)\b(?= <>| =)/g, `${fila}.$1`)}` : '';

let sql = `-- Generado por scripts/generar-sincronizacion.mjs. No se edita a mano.
-- Esquema 9 de NB Capital, idéntico en escritorio y Capital Mobile (ADR-014).
-- No modifica tablas del esquema 1: añade identidades estables, revisiones, diario de
-- cambios, recibos y conflictos. Los disparadores capturan cada escritura en su misma
-- transacción; al aplicar un cambio remoto el propietario marca sc_sync_control.

CREATE TABLE sc_sync_contexto (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    epoca TEXT NOT NULL CHECK (length(epoca) = 32 AND epoca NOT GLOB '*[^0-9a-f]*')
);
INSERT INTO sc_sync_contexto (id, epoca) VALUES (1, lower(hex(randomblob(16))));
CREATE TABLE sc_sync_control (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    aplicando INTEGER NOT NULL DEFAULT 0 CHECK (aplicando IN (0, 1)),
    origen TEXT NULL CHECK (origen IS NULL OR (length(origen) = 32 AND origen NOT GLOB '*[^0-9a-f]*')),
    registro TEXT NULL CHECK (registro IS NULL OR (length(registro) = 32 AND registro NOT GLOB '*[^0-9a-f]*'))
);
INSERT INTO sc_sync_control (id, aplicando, origen, registro) VALUES (1, 0, NULL, NULL);
CREATE TABLE sc_sync_revisiones (
    entidad TEXT NOT NULL CHECK (length(entidad) BETWEEN 1 AND 32),
    registro TEXT NOT NULL CHECK (length(registro) = 32 AND registro NOT GLOB '*[^0-9a-f]*'),
    revision INTEGER NOT NULL CHECK (typeof(revision) = 'integer' AND revision BETWEEN 1 AND 9007199254740991),
    PRIMARY KEY (entidad, registro)
);
CREATE TABLE sc_sync_identidades (
    tabla TEXT NOT NULL,
    clave TEXT NOT NULL,
    registro TEXT NOT NULL UNIQUE CHECK (length(registro) = 32 AND registro NOT GLOB '*[^0-9a-f]*'),
    compartida INTEGER NOT NULL DEFAULT 0 CHECK (compartida BETWEEN 0 AND 9007199254740991),
    eliminado INTEGER NOT NULL DEFAULT 0 CHECK (eliminado IN (0, 1)),
    en_conflicto INTEGER NOT NULL DEFAULT 0 CHECK (en_conflicto IN (0, 1)),
    PRIMARY KEY (tabla, clave)
);
CREATE TABLE sc_sync_diario (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    registro TEXT NOT NULL UNIQUE REFERENCES sc_sync_identidades (registro) ON UPDATE CASCADE,
    origen TEXT NULL
);
CREATE TABLE sc_sync_recibos (
    nodo TEXT NOT NULL CHECK (length(nodo) = 32 AND nodo NOT GLOB '*[^0-9a-f]*'),
    operacion TEXT NOT NULL CHECK (length(operacion) = 32 AND operacion NOT GLOB '*[^0-9a-f]*'),
    epoca TEXT NOT NULL CHECK (length(epoca) = 32 AND epoca NOT GLOB '*[^0-9a-f]*'),
    huella BLOB NOT NULL CHECK (typeof(huella) = 'blob' AND length(huella) = 32),
    resultado TEXT NOT NULL CHECK (resultado IN ('aplicado', 'conflicto')),
    revision INTEGER NOT NULL CHECK (typeof(revision) = 'integer' AND revision BETWEEN 0 AND 9007199254740991),
    PRIMARY KEY (nodo, operacion)
);
CREATE TABLE sc_sync_conflictos (
    nodo TEXT NOT NULL,
    operacion TEXT NOT NULL,
    actual TEXT CHECK (actual IS NULL OR (json_valid(actual) AND json_type(actual) = 'object'
        AND length(CAST(actual AS BLOB)) <= 65536)),
    propuesta TEXT NOT NULL CHECK (json_valid(propuesta) AND json_type(propuesta) = 'object'
        AND length(CAST(propuesta AS BLOB)) <= 69632),
    PRIMARY KEY (nodo, operacion),
    FOREIGN KEY (nodo, operacion) REFERENCES sc_sync_recibos(nodo, operacion) ON DELETE RESTRICT
);
CREATE TABLE sc_sync_pares (
    nodo TEXT NOT NULL PRIMARY KEY CHECK (length(nodo) = 32 AND nodo NOT GLOB '*[^0-9a-f]*'),
    epoca TEXT NULL,
    cursor INTEGER NOT NULL DEFAULT 0 CHECK (cursor >= 0),
    ultima TEXT NULL
);
`;

const aplicando = '(SELECT aplicando FROM sc_sync_control WHERE id = 1)';
const identidad = (t, fila) =>
  `SELECT registro FROM sc_sync_identidades WHERE tabla = '${t.tabla}' AND clave = ${conTabla('$K', t, fila)}`;
const marcar = (t, fila) => `    UPDATE sc_sync_identidades SET en_conflicto = 0
        WHERE tabla = '${t.tabla}' AND clave = ${conTabla('$K', t, fila)} AND ${aplicando} = 0;
    INSERT INTO sc_sync_revisiones (entidad, registro, revision)
        SELECT '${t.entidad}', registro, compartida + 1 FROM sc_sync_identidades
        WHERE tabla = '${t.tabla}' AND clave = ${conTabla('$K', t, fila)} AND ${aplicando} = 0${publicar(t, fila)}
        ON CONFLICT (entidad, registro) DO UPDATE SET revision = excluded.revision;
    DELETE FROM sc_sync_diario WHERE registro = (${identidad(t, fila)});
    INSERT INTO sc_sync_diario (registro, origen)
        SELECT registro, (SELECT origen FROM sc_sync_control WHERE id = 1) FROM sc_sync_identidades
        WHERE tabla = '${t.tabla}' AND clave = ${conTabla('$K', t, fila)}${publicar(t, fila)};
`;

let reconstruir = `-- Generado por scripts/generar-sincronizacion.mjs. No se edita a mano.
-- Asigna identidades nuevas a una base del esquema 1 restaurada o migrada al 2.
`;
const disparadorAu = (t) => `CREATE TRIGGER sc_sync_${t.tabla}_au AFTER UPDATE OF ${t.columnas
  .map((c) => `"${c.nombre}"`)
  .join(', ')} ON "${t.tabla}" BEGIN
${marcar(t, 'NEW')}END;
`;
const identidades = (t) => `
-- ${t.tabla} (${t.entidad})
INSERT INTO sc_sync_identidades (tabla, clave, registro)
    SELECT '${t.tabla}', CAST("${t.clave}" AS TEXT), lower(hex(randomblob(16))) FROM "${t.tabla}";
INSERT INTO sc_sync_revisiones (entidad, registro, revision)
    SELECT '${t.entidad}', registro, 1 FROM sc_sync_identidades WHERE tabla = '${t.tabla}';
INSERT INTO sc_sync_diario (registro)
    SELECT i.registro FROM "${t.tabla}" f JOIN sc_sync_identidades i
    ON i.tabla = '${t.tabla}' AND i.clave = CAST(f."${t.clave}" AS TEXT)${t.publicar_si ? ` WHERE f.${t.publicar_si}` : ''};
`;
const disparadores = (t) => `CREATE TRIGGER sc_sync_${t.tabla}_ai AFTER INSERT ON "${t.tabla}" BEGIN
    INSERT INTO sc_sync_identidades (tabla, clave, registro)
        VALUES ('${t.tabla}', ${conTabla('$K', t, 'NEW')},
            coalesce((SELECT registro FROM sc_sync_control WHERE id = 1), lower(hex(randomblob(16)))))
        ON CONFLICT (tabla, clave) DO UPDATE SET eliminado = 0;
${marcar(t, 'NEW')}END;
${disparadorAu(t)}CREATE TRIGGER sc_sync_${t.tabla}_ad AFTER DELETE ON "${t.tabla}" BEGIN
    UPDATE sc_sync_identidades SET eliminado = 1 WHERE tabla = '${t.tabla}' AND clave = ${conTabla('$K', t, 'OLD')};
${marcar(t, 'OLD')}END;
`;
for (const t of delEsquema1) {
  reconstruir += identidades(t);
  sql += identidades(t) + disparadores(t);
}

// Cada migración con la marca lleva los disparadores de las tablas que crea y rehace los
// de cambios de las tablas a las que añade columnas.
for (const m of posteriores.filter((m) => m.sql.includes(MARCA))) {
  const propio = m.sql.slice(0, m.sql.indexOf(MARCA) + MARCA.length);
  const partes = resueltas.flatMap((t) => {
    if (crea(propio, t.tabla)) return [`\n-- ${t.tabla} (${t.entidad})\n${disparadores(t)}`];
    return propio.includes(`\nALTER TABLE "${t.tabla}" `)
      ? [`\nDROP TRIGGER sc_sync_${t.tabla}_au;\n${disparadorAu(t)}`]
      : [];
  });
  m.generada = propio + partes.join('');
  m.sql = m.generada;
}

// Una tabla cuyas columnas compartidas cambiaron después del esquema 1 necesita su
// disparador de cambios rehecho, idéntico al que se generaría hoy.
const nombres = (t) => t.columnas.map((c) => c.nombre).join();
for (const antes of delEsquema1) {
  const t = resueltas.find((x) => x.tabla === antes.tabla);
  if (nombres(t) !== nombres(antes) && !posteriores.some((m) => m.sql.includes(disparadorAu(t)))) {
    console.error(`Falta rehacer en una migración posterior:\nDROP TRIGGER sc_sync_${t.tabla}_au;\n${disparadorAu(t)}`);
    process.exit(1);
  }
}

const salidas = [
  ['src-tauri/sincronizacion/adaptadores-v1.json', adaptadores],
  ['src-tauri/migrations/V2__sincronizacion.sql', sql],
  ['src-tauri/sincronizacion/reconstruir-v1.sql', reconstruir],
  ...posteriores.filter((m) => m.generada).map((m) => [m.ruta, m.generada])
];
// Capital Mobile recibe los mismos bytes como constantes Dart.
const dart = `// Generado por scripts/generar-sincronizacion.mjs de NB Capital. No se edita a mano.
// ignore_for_file: lines_longer_than_80_chars

/// Tablas de datos del esquema 1, las mismas que en el escritorio (ADR-004).
const String esquemaInicial = r'''
${esquema.slice(esquema.indexOf('CREATE TABLE'), esquema.indexOf('-- Propias del escritorio'))}''';

/// Identidades, revisiones y diario: el esquema 2 (ADR-014).
const String esquemaSincronizacion = r'''
${sql}''';

/// Identidades nuevas para una base del esquema 1 restaurada.
const String reconstruirSincronizacionV1 = r'''
${reconstruir}''';

/// Columnas, referencias y claves naturales de cada tabla compartida.
const String adaptadoresSincronizacionV1 = r'''
${adaptadores}''';

/// Migraciones del escritorio posteriores a la 2, en orden (la 3 primero): el
/// teléfono las aplica igual para que una copia se lea en los dos.
const List<String> migracionesPosterioresSincronizacion = [
${posteriores.map((m) => `  r'''\n${m.sql}''',\n`).join('')}];
`;

/** Clases de Dart de las tablas que no son una entidad con nombre propio en singular. */
const CLASES = {
  user_profiles: 'UserProfile',
  import_batches: 'LoteImportado',
  // Las reglas del teléfono ya usan el nombre corto para lo que enseñan.
  future_decisions: 'FilaDecision',
  future_assumptions: 'FilaSupuestos',
  shop_profiles: 'FilaNegocio',
  shop_products: 'FilaArticulo',
  shop_sales: 'FilaVenta',
  shop_sale_items: 'FilaVendido',
  shop_day_closes: 'FilaCaja'
};

/**
 * Las tablas del esquema vigente, escritas para que Drift genere sus clases. Solo sirven para
 * tener tipos en Dart: la base del teléfono se crea con el SQL de las migraciones.
 */
function tablasDrift() {
  const db = new DatabaseSync(':memory:');
  db.exec(esquema);
  db.exec(sql);
  for (const m of posteriores) db.exec(m.sql);
  const nombres = [...resueltas.map((t) => [t.tabla, t.entidad]), ['import_batches', 'lote']];
  const pascal = (e) => e.replace(/(^|_)([a-z])/g, (_, __, l) => l.toUpperCase());
  const cuerpo = nombres.map(([tabla, entidad]) => {
    const { sql: crear } = db.prepare('SELECT sql FROM sqlite_master WHERE name = ?').get(tabla);
    const columnas = crear.replace(
      /INTEGER( NOT NULL| NULL)( DEFAULT \d)? CHECK \("[a-z0-9_]+" IN \(0, 1\)\)/g,
      'BOOLEAN$1$2'
    );
    return `${columnas} AS ${CLASES[tabla] ?? pascal(entidad)};`;
  });
  db.close();
  return `-- Generado por scripts/generar-sincronizacion.mjs de NB Capital. No se edita a mano.\n\n${cuerpo.join('\n')}\n`;
}
const movil = process.argv.indexOf('--movil');
if (movil > 0) {
  const raiz = process.argv[movil + 1];
  salidas.push([resolve(raiz, 'lib/core/sync/esquema_compartido.dart'), dart]);
  salidas.push([resolve(raiz, 'lib/core/database/tablas.drift'), tablasDrift()]);
}

if (process.argv.includes('--comprobar')) {
  const distintos = salidas.filter(([r, c]) => {
    try {
      return leer(r) !== c;
    } catch {
      return true;
    }
  });
  if (distintos.length) {
    console.error(`Sincronización desactualizada: ${distintos.map(([r]) => r).join(', ')}`);
    process.exit(1);
  }
  console.log('Sincronización: adaptadores y esquema al día.');
} else {
  for (const [r, c] of salidas) writeFileSync(resolve(ROOT, r), c);
  console.log(`Generados ${resueltas.length} adaptadores y su esquema.`);
}

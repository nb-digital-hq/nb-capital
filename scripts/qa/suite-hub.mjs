#!/usr/bin/env node
/**
 * Integración con NB Hub 1.1 sobre la aplicación real, con los datos de demostración
 * (después de `vistas.mjs`) y solo en una carpeta temporal de QA: el buzón del tablero
 * apagado de fábrica, la instantánea con y sin montos, la Agenda de Vida, una orden
 * `abrir` que navega, NB Spotlight, un dictado que abre la entrada rápida prellenada sin
 * guardar nada, el retiro al apagar y la tarjeta de Ajustes → NB Hub.
 */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { verificarAislamiento } from './aislamiento.mjs';
import { Inspector, esperar } from './inspector.mjs';

verificarAislamiento();
const puerto = Number(process.env.NB_QA_INSPECTOR_PORT ?? 9333);
const pid = execFileSync('ss', ['-ltnp', `( sport = :${puerto} )`], { encoding: 'utf8' }).match(
  /pid=(\d+)/
)?.[1];
const entorno = Object.fromEntries(
  readFileSync(`/proc/${pid}/environ`, 'utf8')
    .split('\0')
    .filter(Boolean)
    .map((e) => [e.slice(0, e.indexOf('=')), e.slice(e.indexOf('=') + 1)])
);
const buzon = entorno.NB_TABLERO_DIR || join(entorno.XDG_DATA_HOME, 'nb-digital', 'tablero');
assert.ok(buzon.includes('nb-capital-qa-'), 'el buzón debe quedar dentro de la carpeta de QA');
const instantanea = join(buzon, 'nb.capital.json');

const i = await Inspector.conectar();
async function hasta(expresion, ms = 12000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
    if (await i.evaluar(expresion).catch(() => false)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}
async function archivo(ruta, ms = 8000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
    if (existsSync(ruta)) return JSON.parse(readFileSync(ruta, 'utf8'));
    await esperar(100);
  }
  throw new Error(`No apareció ${ruta}`);
}
const invocar = (comando, args = {}) =>
  i.evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)})`
  );
const errores = [];
await i.evaluar(
  `(window.__qaErrores = [], addEventListener('error', (e) => __qaErrores.push(String(e.message))), true)`
);

// 1. Apagado (de fábrica, o tras una pasada anterior): nada en el buzón.
await invocar('suite_fijar', { publicar: false, montos: true });
const e0 = await invocar('suite_estado');
assert.equal(e0.publicar, false);
assert.equal(e0.contrato, '1.1');
assert.ok(e0.ambitos.includes('nb.capital/balances.read'));
await esperar(1500);
assert.ok(!existsSync(instantanea), 'apagado no debe publicar');

// 2. Con montos.
await invocar('suite_fijar', { publicar: true, montos: true });
const con = await archivo(instantanea);
assert.equal(con.app, 'nb.capital');
assert.deepEqual(con.acciones, ['abrir', 'buscar', 'dictado']);
assert.equal(typeof con.datos.saldoTotal, 'number');
assert.ok(con.datos.cuentas.length > 0 && typeof con.datos.cuentas[0].saldo === 'number');
assert.ok(Array.isArray(con.datos.agenda));
for (const ev of con.datos.agenda) assert.equal(ev.app, 'nb.capital');
assert.ok(!JSON.stringify(con).match(/ultimosCuatro|entidad|transactions/));

// 3. Sin montos: ninguna cifra de saldo.
await invocar('suite_fijar', { publicar: true, montos: false });
const sin = JSON.parse(readFileSync(instantanea, 'utf8'));
assert.equal(sin.datos.montosOcultos, true);
assert.equal(sin.datos.saldoTotal, undefined);
assert.ok(sin.datos.cuentas.every((c) => c.saldo === undefined));

// 4. Orden `abrir` con ruta propia.
const orden = (accion, argumento) =>
  writeFileSync(
    join(buzon, 'nb.capital.orden.json'),
    JSON.stringify({ id: String(Date.now()), accion, argumento, creada: 0 })
  );
orden('abrir', { ruta: 'nb-capital://metas/1' });
await hasta(`location.pathname === '/metas'`);
// Una ruta ajena no navega a ningún sitio extraño.
orden('abrir', { ruta: 'https://ejemplo.org' });
await esperar(1500);
assert.equal(await i.evaluar('location.pathname'), '/metas');

// 5. NB Spotlight.
const primera = con.datos.cuentas[0].nombre;
writeFileSync(
  join(buzon, 'nb.capital.consulta.json'),
  JSON.stringify({ texto: primera.slice(0, 4), limite: 10 })
);
const resultados = await archivo(join(buzon, 'nb.capital.resultados.json'));
assert.ok(resultados.length > 0, 'Spotlight debe responder');
assert.ok(resultados.every((r) => r.app === 'nb.capital' && r.accion.startsWith('nb-capital://')));
assert.ok(resultados.some((r) => r.titulo === primera));

// 6. Dictado: abre la entrada rápida prellenada y no guarda nada.
const antes = (await invocar('movimientos_listar', { filtro: {} })).total;
orden('dictado', { texto: 'gasté 25.000 en almuerzo' });
await hasta(`!!document.querySelector('dialog[open]')`);
await hasta(
  `[...document.querySelectorAll('dialog[open] input')].some((x) => x.value === 'almuerzo')`
);
assert.equal((await invocar('movimientos_listar', { filtro: {} })).total, antes);
await i.evaluar(
  `document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`
);

// 7. Apagar retira la instantánea.
await invocar('suite_fijar', { publicar: false, montos: true });
assert.ok(!existsSync(instantanea), 'apagar debe retirar lo publicado');

// 7b. Compras de NB Books: deshabilitado sin NB Books; con su carpeta de puentes, entran una vez.
const puentes = join(entorno.NB_SUITE_DIR || join(entorno.XDG_DATA_HOME, 'nb-digital'), 'puentes');
rmSync(join(puentes, 'nb.books'), { recursive: true, force: true });
const sinBooks = await invocar('puentes_entrada_estado');
assert.equal(sinBooks.booksInstalada, false);
await assert.rejects(invocar('puente_entrada_fijar', { puente: 'libros', activo: true }));
mkdirSync(join(puentes, 'nb.books'), { recursive: true });
const monedaQa = con.datos.moneda;
writeFileSync(
  join(puentes, 'nb.books', 'compras-v1.json'),
  JSON.stringify({
    version: 1,
    app: 'nb.books',
    categoria: 'libros',
    compras: [{ titulo: 'Libro de QA', importe: 3_000_000, moneda: monedaQa, fecha: 1_798_156_800 }]
  })
);
const conBooks = await invocar('puente_entrada_fijar', { puente: 'libros', activo: true });
assert.equal(conBooks.libros, true);
const importados = conBooks.librosImportados;
assert.ok(importados >= 1);
await invocar('puente_entrada_fijar', { puente: 'libros', activo: true });
assert.equal(
  (await invocar('puentes_entrada_estado')).librosImportados,
  importados,
  'sin duplicados'
);
await invocar('puente_entrada_fijar', { puente: 'libros', activo: false });

// 8. La tarjeta de Ajustes → NB Hub se ve.
await i.evaluar(`document.querySelector('a[href="/ajustes"]').click()`);
await hasta(`location.pathname === '/ajustes'`);
await i.evaluar(
  `[...document.querySelectorAll('button, [role="tab"], a')].find((b) => b.textContent.trim() === 'NB Hub')?.click()`
);
await hasta(`!!document.querySelector('[data-testid="tablero-hub"]')`);

errores.push(...(await i.evaluar('window.__qaErrores')));
assert.deepEqual(errores, [], `errores de JavaScript: ${errores.join(' | ')}`);
console.log(
  'Integración con NB Hub 1.1: buzón, montos, agenda, órdenes, Spotlight y dictado correctos.'
);
i.cerrar?.();

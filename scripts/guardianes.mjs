#!/usr/bin/env node
/**
 * Ejecuta todos los guardianes de `pnpm verify`, varios a la vez, y falla si
 * falla cualquiera, diciendo cuáles.
 *
 * Dos de ellos solo tienen algo que vigilar a partir de cierto punto:
 * `check-transacciones` desde que existe la capa de datos y
 * `check-listas` desde el primer comando que devuelve una colección. Hasta
 * entonces **no se dan por buenos en silencio**: se anuncian como pendientes,
 * con el motivo, para que nadie lea un verde que no lo es.
 */

import { spawn } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..');
const hayDatos = existsSync(resolve(ROOT, 'src-tauri/src/db'));

// Una aproximación del patrón de `check-listas`: un archivo con comandos que
// devuelve un `Vec` que no son bytes. Si se equivoca hacia el sí, el propio
// guardián falla ruidosamente al no encontrar nada; nunca calla un comando real.
function hayListas(dir = resolve(ROOT, 'src-tauri/src')) {
  return readdirSync(dir, { withFileTypes: true }).some((e) => {
    const ruta = join(dir, e.name);
    if (e.isDirectory()) return hayListas(ruta);
    if (!e.name.endsWith('.rs')) return false;
    const texto = readFileSync(ruta, 'utf8');
    return /#\[(?:tauri::)?command/.test(texto) && /->\s*ScResult<Vec<(?!u8>)/.test(texto);
  });
}
const hayComandosDeLista = hayListas();

const GUARDIANES = [
  ['check-docs'],
  ['check-sin-python'],
  ['generar-paletas', '--check'],
  ['generar-sincronizacion', '--comprobar'],
  ['exportar-textos-movil', '--comprobar'],
  ['exportar-vectores-futuro', '--comprobar'],
  ['check-ui'],
  ['check-i18n'],
  ['check-error-contract'],
  ['check-bindings'],
  ['check-puente'],
  ['check-comandos'],
  ['check-network'],
  ['check-registro'],
  ['check-rutas'],
  ['check-plataforma'],
  ['generate-notices', '--check'],
  ['check-paquete'],
  ...(hayDatos ? [['check-transacciones']] : []),
  ...(hayComandosDeLista ? [['check-listas']] : [])
];

// Son independientes: van de cuatro en cuatro y su salida se enseña entera y en orden.
const ejecutar = ([nombre, ...args]) =>
  new Promise((listo) => {
    const p = spawn('node', [resolve(ROOT, 'scripts', `${nombre}.mjs`), ...args], { cwd: ROOT });
    let salida = '';
    p.stdout.on('data', (d) => (salida += d));
    p.stderr.on('data', (d) => (salida += d));
    p.on('error', (e) => listo({ nombre, salida: String(e), codigo: 1 }));
    p.on('close', (codigo) => listo({ nombre, salida, codigo: codigo ?? 1 }));
  });

const cola = GUARDIANES.map((g, i) => [i, g]);
const resultados = [];
await Promise.all(
  Array.from({ length: 4 }, async () => {
    for (let siguiente = cola.shift(); siguiente; siguiente = cola.shift())
      resultados[siguiente[0]] = await ejecutar(siguiente[1]);
  })
);
for (const r of resultados) process.stdout.write(r.salida);
const fallidos = resultados.filter((r) => r.codigo !== 0).map((r) => r.nombre);
if (fallidos.length) {
  console.error(`\nGuardianes fallidos: ${fallidos.join(', ')}`);
  process.exit(1);
}

if (!hayDatos) {
  console.log('Sin capa de datos que vigilar: check-transacciones no aplica.');
}
if (!hayComandosDeLista) {
  console.log('Pendiente (ningún comando devuelve todavía una colección): check-listas.');
}

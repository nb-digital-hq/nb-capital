#!/usr/bin/env node
/**
 * Capturas de todas las vistas en la aplicación real, con datos de demostración
 * aislados: cada espacio de la barra lateral y sus pestañas, Perfil y Ajustes, y
 * después el Panel y Ajustes con tema claro, tema de papel y los tres lenguajes de
 * diseño, y todas las vistas en inglés y portugués.
 * Las capturas quedan en `test-results/vistas/` para revisarlas a ojo.
 */
import { verificarAislamiento } from './aislamiento.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { Inspector, esperar } from './inspector.mjs';
import { BIENVENIDA_DEMO, sembrar } from './datos-demo.mjs';

const salida = resolve('test-results/vistas');
mkdirSync(salida, { recursive: true });
const carpeta = verificarAislamiento();
const inspector = await Inspector.conectar();
const evaluar = (e) => inspector.evaluar(e);
async function hasta(expresion, ms = 15000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
    // Tras recargar, el inspector tarda un momento en volver a inyectar su script.
    if (await evaluar(expresion).catch(() => false)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}
async function captura(nombre) {
  const r = await inspector.enviar('Page.snapshotRect', {
    x: 0,
    y: 0,
    width: 1280,
    height: 820,
    coordinateSystem: 'Viewport',
    omitDeviceScaleFactor: true
  });
  writeFileSync(join(salida, `${nombre}.png`), Buffer.from(r.dataURL.split(',')[1], 'base64'));
}
async function ir(ruta) {
  await evaluar(`document.querySelector('a[href="${ruta}"]').click()`);
  await hasta(
    `(location.pathname||'/')===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`
  );
  await esperar(900);
}
const invocar = (comando, args) =>
  evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)}).catch((e)=>{throw new Error(${JSON.stringify(comando)}+': '+JSON.stringify(e))})`
  );
async function recargar() {
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(`!!document.querySelector('nav a[href="/"]')`);
  await esperar(1200);
}

// La bienvenida se completa con las mismas respuestas que daría una persona.
await hasta(`document.querySelector('.bienvenida, main h1')`);
await inspector.instalarCapturaDeErrores();
if (await evaluar(`Boolean(document.querySelector('.bienvenida'))`)) {
  await captura('es-bienvenida');
  await invocar('perfil_bienvenida', { respuestas: BIENVENIDA_DEMO });
  await recargar();
}
await sembrar({ carpeta, invocar, evaluar });
await recargar();
await evaluar(`(document.querySelectorAll('.pila .aviso .cerrar').forEach((b)=>b.click()), true)`);

async function sub(espacio, id) {
  await evaluar(`document.getElementById(${JSON.stringify(`${espacio}-${id}`)}).click()`);
  await hasta(
    `new URLSearchParams(location.search).get('vista')===${JSON.stringify(id)} && !document.querySelector('main .carga')`
  );
  await esperar(900);
}
const RUTAS = [
  '/',
  '/movimientos',
  '/cuentas',
  '/bolsillos',
  '/metas',
  '/deudas',
  '/inversiones',
  '/futuro',
  '/rio',
  '/cierre',
  '/mostrador',
  '/cuaderno',
  '/grupos',
  '/suscripciones',
  '/laboratorio',
  '/perfil',
  '/ajustes'
];
const nombre = (ruta) => (ruta === '/' ? 'panel' : ruta.slice(1));
for (const ruta of RUTAS) {
  await ir(ruta);
  await captura(`es-${nombre(ruta)}`);
}
// Las subvistas de cada espacio, por sus pestañas reales.
for (const [espacio, ids] of [
  ['cuentas', ['tarjetas', 'cdts']],
  ['metas', ['deseos']],
  ['inversiones', ['activos']],
  ['mostrador', ['articulos', 'ventas', 'caja']],
  ['suscripciones', ['mercado']],
  ['laboratorio', ['compuesto', 'abono', 'cdt', 'divisas']],
  ['perfil', ['categorias']]
]) {
  await ir(`/${espacio}`);
  for (const id of ids) {
    await sub(espacio, id);
    await captura(`es-${espacio}-${id}`);
  }
}
// Tu año cuelga del Panel.
await ir('/');
await evaluar(`document.querySelector('a[href="/wrapped"]')?.click()`);
await hasta(`location.pathname==='/wrapped' && !!document.querySelector('main h1')`);
await esperar(900);
await captura('es-wrapped');
// El detalle de un cliente de El Cuaderno y el reparto de nómina.
await ir('/cuaderno');
await evaluar(`document.querySelector('main .cliente, main [data-cliente]')?.click()`);
await esperar(900);
await captura('es-cuaderno-cliente');

for (const [lenguaje, tema] of [
  ['material', 'capital_banca_clara'],
  ['cupertino', 'capital_boveda_esmeralda'],
  ['fluent', 'capital_papel_moneda']
]) {
  await invocar('guardar_preferencia', { clave: 'lenguaje', valor: lenguaje });
  await invocar('guardar_preferencia', { clave: 'tema', valor: tema });
  await recargar();
  await ir('/');
  await captura(`${lenguaje}-${tema}-panel`);
  await ir('/ajustes');
  await captura(`${lenguaje}-${tema}-ajustes`);
}
await invocar('guardar_preferencia', { clave: 'lenguaje', valor: 'material' });
await invocar('guardar_preferencia', { clave: 'tema', valor: 'capital_boveda_esmeralda' });
for (const idioma of ['en', 'pt']) {
  await invocar('guardar_preferencia', { clave: 'idioma', valor: idioma });
  await recargar();
  for (const ruta of RUTAS) {
    await ir(ruta);
    await captura(`${idioma}-${nombre(ruta)}`);
  }
}
await invocar('guardar_preferencia', { clave: 'idioma', valor: 'es' });
await invocar('guardar_preferencia', { clave: 'tema', valor: 'capital_boveda_esmeralda' });
await invocar('guardar_preferencia', { clave: 'lenguaje', valor: 'material' });
await evaluar('setTimeout(() => location.reload(), 50) && true');
await esperar(1500);
await hasta(`document.documentElement.lang === 'es'`);
const errores = await inspector.errores();
writeFileSync(join(salida, 'errores.json'), `${JSON.stringify(errores, null, 2)}\n`);
console.log(`Capturas en ${salida}; errores de JavaScript: ${errores.length}`);
inspector.cerrar();

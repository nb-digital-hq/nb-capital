#!/usr/bin/env node
/**
 * La primera vez, como la vive una persona: recorre la bienvenida con clics y
 * teclado reales y captura cada paso, y después cada vista vacía, sin datos de
 * demostración. Las capturas quedan en `test-results/vacio/` para revisarlas a ojo.
 */
import { verificarAislamiento } from './aislamiento.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { Inspector, esperar } from './inspector.mjs';

const salida = resolve('test-results/vacio');
mkdirSync(salida, { recursive: true });
verificarAislamiento();
const inspector = await Inspector.conectar();
const evaluar = (e) => inspector.evaluar(e);
async function hasta(expresion, ms = 15000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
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

await hasta(`document.querySelector('.bienvenida')`);
await inspector.instalarCapturaDeErrores();
// La portada: tres caminos; se toma el de empezar.
await captura('bienvenida-0');
await evaluar(`(document.querySelector('.bienvenida .camino.principal').click(), true)`);
await hasta(`document.querySelector('.bienvenida input:not([type=checkbox])')`);
// Paso 1: el nombre se escribe como lo haría una persona.
await evaluar(`(() => {
  const i = document.querySelector('.bienvenida input:not([type=checkbox])');
  i.focus();
  i.value = 'Ana';
  i.dispatchEvent(new Event('input', { bubbles: true }));
  return true;
})()`);
for (let paso = 1; paso <= 6; paso++) {
  await esperar(600);
  await captura(`bienvenida-${paso}`);
  const texto = await evaluar(`(() => {
    const bs = [...document.querySelectorAll('.bienvenida button')].filter((b) => !b.disabled);
    const b = bs.at(-1);
    if (!b) return '';
    const t = b.textContent.trim();
    b.click();
    return t;
  })()`);
  console.log(`Paso ${paso}: ${texto}`);
  if (!(await evaluar(`Boolean(document.querySelector('.bienvenida'))`))) break;
}
await hasta(`!!document.querySelector('nav a[href="/"]')`);
await esperar(1200);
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
for (const ruta of RUTAS) {
  await evaluar(`document.querySelector('a[href="${ruta}"]').click()`);
  await hasta(
    `(location.pathname||'/')===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`
  );
  await esperar(1000);
  await captura(`vacio-${ruta === '/' ? 'panel' : ruta.slice(1)}`);
}
const errores = await inspector.errores();
writeFileSync(join(salida, 'errores.json'), JSON.stringify(errores, null, 2));
console.log(`Capturas en ${salida}; errores de JavaScript: ${errores.length}`);
inspector.cerrar();

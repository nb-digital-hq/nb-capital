#!/usr/bin/env node
/**
 * Abre con clics reales cada formulario de alta («Nuevo…») de cada espacio, lo
 * captura, lo envía vacío para ver la validación y lo cierra sin guardar. Se
 * ejecuta tras `vacio.mjs` (perfil creado, sin datos). Las capturas quedan en
 * `test-results/formularios/` para revisarlas a ojo.
 */
import { verificarAislamiento } from './aislamiento.mjs';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { Inspector, esperar } from './inspector.mjs';

const salida = resolve('test-results/formularios');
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
await inspector.instalarCapturaDeErrores();
const RUTAS = [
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
  '/suscripciones'
];
const informe = [];
for (const ruta of RUTAS) {
  await evaluar(`document.querySelector('a[href="${ruta}"]').click()`);
  await hasta(`location.pathname===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`);
  await esperar(900);
  // Los botones de la cabecera de la vista que abren un cajón.
  const botones = await evaluar(
    `[...document.querySelectorAll('main .cabecera-vista button')].map((b) => b.textContent.trim()).filter(Boolean)`
  );
  for (const [n, texto] of botones.entries()) {
    await evaluar(
      `[...document.querySelectorAll('main .cabecera-vista button')].find((b) => b.textContent.trim() === ${JSON.stringify(texto)}).click()`
    );
    await esperar(700);
    const abierto = await evaluar(`Boolean(document.querySelector('dialog[open]'))`);
    const nombre = `${ruta.slice(1)}-${n + 1}`;
    if (!abierto) {
      informe.push(`${nombre} «${texto}»: no abre un cajón`);
      continue;
    }
    await captura(nombre);
    // Envío vacío: debe impedirlo la validación nativa o un mensaje, nunca guardar.
    const r = await evaluar(`(() => {
      const f = document.querySelector('dialog[open] form');
      if (!f) return 'sin formulario';
      const invalidos = [...f.querySelectorAll(':invalid')].filter((e) => e.tagName !== 'FORM' && e.tagName !== 'FIELDSET').length;
      return invalidos ? 'validación nativa: ' + invalidos + ' campos' : 'sin campos obligatorios';
    })()`);
    informe.push(`${nombre} «${texto}»: ${r}`);
    await evaluar(`(() => {
      const d = document.querySelector('dialog[open]');
      d.dispatchEvent(new Event('cancel', { cancelable: true }));
      return true;
    })()`);
    await esperar(500);
    if (await evaluar(`Boolean(document.querySelector('dialog[open]'))`))
      informe.push(`${nombre}: el cajón no se cierra con Escape`);
  }
}
const errores = await inspector.errores();
console.log(informe.join('\n'));
console.log(`Capturas en ${salida}; errores de JavaScript: ${errores.length}`);
inspector.cerrar();

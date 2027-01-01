// Recorre todas las vistas y subvistas en el tamaño actual de la ventana y falla si algo
// no cuadra: lienzo con desplazamiento horizontal, elementos que se salen de su tarjeta o
// textos recortados. Guarda una captura de cada vista (a la densidad real de la pantalla).
//
// Uso: node scripts/qa/responsive.mjs <etiqueta> [--idioma es|en|pt] [--escala 100|125|150]
// El tamaño de la ventana lo fija quien lo llama (por ejemplo con xdotool sobre X11).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { Inspector, esperar } from './inspector.mjs';

const args = process.argv.slice(2);
const etiqueta = args[0] ?? 'actual';
const opcion = (n, d) => {
  const i = args.indexOf(`--${n}`);
  return i >= 0 ? args[i + 1] : d;
};
const idioma = opcion('idioma', 'es');
const escala = opcion('escala', '100');
const salida = join('test-results', 'responsive', `${etiqueta}-${idioma}-${escala}`);
mkdirSync(salida, { recursive: true });

const i = await Inspector.conectar();
const ev = (e) => i.evaluar(e);
async function hasta(expresion, ms = 8000) {
  const fin = Date.now() + ms;
  while (Date.now() < fin) {
    if (await ev(`!!(${expresion})`)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}

await ev(
  `window.__TAURI_INTERNALS__.invoke('guardar_preferencia',{clave:'idioma',valor:${JSON.stringify(idioma)}}).then(()=>1)`
);
await ev('setTimeout(() => location.reload(), 50) && true');
await esperar(2500);
await hasta(`document.querySelector('nav.lateral a[href="/ajustes"]')`);
async function ponerEscala(valor) {
  await ev(`document.querySelector('nav.lateral a[href="/ajustes"]').click()`);
  await hasta(`document.getElementById('ajuste-apariencia')`);
  await ev(`document.getElementById('ajuste-apariencia').click()`);
  await hasta(
    `[...document.querySelectorAll('.escalas button')].some(b=>parseInt(b.textContent)===${valor})`
  );
  await ev(
    `[...document.querySelectorAll('.escalas button')].find(b=>parseInt(b.textContent)===${valor}).click()`
  );
  await esperar(300);
}
await ponerEscala(escala);

async function captura(nombre) {
  const [w, h] = JSON.parse(
    await ev(
      `JSON.stringify([Math.round(innerWidth*devicePixelRatio),Math.round(innerHeight*devicePixelRatio)])`
    )
  );
  const r = await i.enviar('Page.snapshotRect', {
    x: 0,
    y: 0,
    width: w,
    height: h,
    coordinateSystem: 'Viewport'
  });
  writeFileSync(join(salida, `${nombre}.png`), Buffer.from(r.dataURL.split(',')[1], 'base64'));
}

// Las reglas duras. Se ignoran los textos solo para lectores de pantalla y lo que vive
// dentro de un contenedor con desplazamiento propio (tablas anchas, pestañas).
const MEDIR = `(() => {
  const fallos = [];
  const main = document.querySelector('main');
  if (main.scrollWidth > main.clientWidth + 1)
    fallos.push('lienzo con desplazamiento horizontal: ' + main.scrollWidth + ' > ' + main.clientWidth);
  const oculto = (el) => el.closest('.sr-only,.solo-lectores,[hidden],[aria-hidden=true]');
  const desplazable = (el, hastaEl) => {
    for (let p = el.parentElement; p && p !== hastaEl; p = p.parentElement) {
      const o = getComputedStyle(p).overflowX;
      if (o === 'auto' || o === 'scroll') return true;
    }
    return false;
  };
  const nombre = (el) => el.tagName.toLowerCase() + (el.classList[0] ? '.' + el.classList[0] : '') +
    ' «' + (el.textContent || '').trim().replace(/\\s+/g, ' ').slice(0, 40) + '»';
  for (const tarjeta of main.querySelectorAll('.panel, article, .meta, dialog[open] .panel-cajon')) {
    const c = tarjeta.getBoundingClientRect();
    if (!c.width) continue;
    for (const el of tarjeta.querySelectorAll('*')) {
      if (oculto(el) || desplazable(el, tarjeta)) continue;
      const r = el.getBoundingClientRect();
      if (!r.width || !r.height) continue;
      if (r.right > c.right + 1 || r.left < c.left - 1) {
        fallos.push('se sale de su tarjeta (' + Math.round(Math.max(r.right - c.right, c.left - r.left)) + ' px): ' + nombre(el));
        continue;
      }
      // Un texto que invade el relleno de la tarjeta se ve pegado al borde. Solo cuenta
      // el texto (hojas con contenido): fondos e imágenes a sangre son intencionados.
      if (el.children.length === 0 && (el.textContent || '').trim()) {
        const cs = getComputedStyle(tarjeta);
        const der = c.right - parseFloat(cs.paddingRight) - parseFloat(cs.borderRightWidth);
        const izq = c.left + parseFloat(cs.paddingLeft) + parseFloat(cs.borderLeftWidth);
        const rango = document.createRange();
        rango.selectNodeContents(el);
        const t = rango.getBoundingClientRect();
        if (t.width && (t.right > der + 2 || t.left < izq - 2))
          fallos.push('texto pegado al borde de su tarjeta: ' + nombre(el));
      }
    }
  }
  for (const el of main.querySelectorAll('*')) {
    if (oculto(el) || el.children.length) continue;
    const cs = getComputedStyle(el);
    const recorta = cs.textOverflow === 'ellipsis' || cs.webkitLineClamp !== 'none';
    if (recorta && (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1) && (el.textContent || '').trim())
      fallos.push('texto recortado: ' + nombre(el));
  }
  // Campos que comparten fila en un formulario: sus controles empiezan a la misma altura
  // y miden lo mismo (rótulo y control alineados entre campos de texto y selectores).
  const controles = [...main.querySelectorAll('label, .selector')]
    .map((c) => c.querySelector('input:not([type=checkbox]):not([type=radio]), select, button.gatillo'))
    .filter((c) => c && !oculto(c));
  const filas = new Map();
  for (const c of controles) {
    const padre = c.closest('label, .selector').parentElement;
    const lista = filas.get(padre) || [];
    lista.push(c);
    filas.set(padre, lista);
  }
  for (const lista of filas.values()) {
    const rs = lista.map((c) => c.getBoundingClientRect());
    for (let i = 1; i < rs.length; i++) {
      const a = rs[i - 1], b = rs[i];
      const mismaFila = Math.abs(a.bottom - b.bottom) < a.height && b.left > a.left;
      if (mismaFila && (Math.abs(a.top - b.top) > 2 || Math.abs(a.height - b.height) > 2))
        fallos.push('campos desalineados en una fila: ' + nombre(lista[i - 1]) + ' / ' + nombre(lista[i]));
    }
  }
  return JSON.stringify([...new Set(fallos)]);
})()`;

const rutas = JSON.parse(
  await ev(
    `JSON.stringify([...document.querySelectorAll('nav.lateral a[href^="/"]')].map(a=>a.getAttribute('href')))`
  )
);
const info = JSON.parse(
  await ev(
    `JSON.stringify({ancho:innerWidth,alto:innerHeight,clase:document.querySelector('[data-ancho]')?.dataset.ancho})`
  )
);
console.log(`${etiqueta} · ${idioma} · ${escala} %: ${info.ancho}×${info.alto} (${info.clase})`);
let total = 0;
for (const ruta of rutas) {
  await ev(`document.querySelector('nav.lateral a[href="${ruta}"]').click()`);
  await hasta(
    `(location.pathname||'/')===${JSON.stringify(ruta)}&&!document.querySelector('main .carga')`
  );
  await esperar(700);
  const pestanas = JSON.parse(
    await ev(`JSON.stringify([...document.querySelectorAll('main [role=tab]')].map(t=>t.id))`)
  );
  for (const id of pestanas.length ? pestanas : [null]) {
    if (id) {
      await ev(`document.getElementById(${JSON.stringify(id)}).click()`);
      await esperar(700);
    }
    await ev(`document.querySelector('main').scrollTo(0,0)||1`);
    await esperar(150);
    const n = (ruta === '/' ? 'panel' : ruta.slice(1)) + (id ? `-${id}` : '');
    await captura(n);
    const fallos = JSON.parse(await ev(MEDIR));
    total += fallos.length;
    for (const f of fallos.slice(0, 8)) console.log(`  ${n}: ${f}`);
  }
}
const errores = await i.errores();
await ponerEscala('100');
await ev(
  `window.__TAURI_INTERNALS__.invoke('guardar_preferencia',{clave:'idioma',valor:'es'}).then(()=>1)`
);
// Sin recargar, la interfaz seguiría en el idioma de la prueba y los demás recorridos fallarían.
await ev('setTimeout(() => location.reload(), 50) && true');
await esperar(2500);
await hasta(
  `document.documentElement.lang==='es' && document.querySelector('nav.lateral a[href="/ajustes"]')`
);
i.cerrar();
console.log(`Capturas en ${salida}; problemas: ${total}; errores de JavaScript: ${errores.length}`);
for (const e of errores) console.log(`  error: ${String(e).slice(0, 300)}`);
if (total || errores.length) process.exit(1);

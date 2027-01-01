#!/usr/bin/env node
/**
 * Capturas y vídeo de la documentación desde el webview real, exclusivamente con
 * el perfil sintético de QA. Inglés en la raíz, español en `es/` y portugués
 * en `pt/`, en WebP.
 *
 * La ventana se abre a pantalla completa en 2560×1440 con `GDK_SCALE=2` (1280×720
 * lógicos), sin bordes ni barras del sistema. El vídeo es una grabación continua
 * de la ventana (`x11grab`, 30 fps) mientras el recorrido usa la aplicación;
 * `NB_QA_VENTANA` lleva el identificador X11 de la ventana. `NB_QA_SOLO=capturas` o
 * `NB_QA_SOLO=video` hace solo una de las dos partes; el vídeo usa entonces la copia ya sembrada
 * por las capturas.
 */
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { verificarAislamiento } from './aislamiento.mjs';
import { Inspector, esperar } from './inspector.mjs';
import { BIENVENIDA_DEMO, sembrar } from './datos-demo.mjs';
import { traducirDemo } from './textos-demo.mjs';

const carpeta = verificarAislamiento();
const i = await Inspector.conectar();
const evaluar = (e) => i.evaluar(e);
/**
 * Nombre del archivo, espacio, subvista y, si hace falta, un gesto previo a la captura;
 * los nombres de archivo son los que publica NB Web.
 */
const pulsar = (textos) =>
  `[...document.querySelectorAll('main button')].find((b)=>${JSON.stringify(textos)}.includes(b.textContent.trim()))?.click()`;
/** Tu futuro a tres años, con sus decisiones sobre la línea. */
const TRES_ANOS = pulsar(['3 años', '3 years', '3 anos']);
/** El río entero, sin la cabecera. */
const BAJAR = `document.querySelector('main').scrollTo(0, 215)`;
/** El Mostrador con una venta a medias. */
const VENTA = `(() => { for (const n of [0, 1, 1, 2]) document.querySelectorAll('main .articulo')[n]?.click(); setTimeout(() => ${BAJAR}, 300); })()`;
const VACIAR = pulsar(['Vaciar', 'Clear', 'Esvaziar']);
const RUTAS = [
  ['dashboard', '/', null],
  ['wrapped', '/wrapped', null],
  ['transactions', '/movimientos', null],
  ['accounts', '/cuentas', 'cuentas'],
  ['credit-cards', '/cuentas', 'tarjetas'],
  ['term-deposits', '/cuentas', 'cdts'],
  ['envelopes', '/bolsillos', null],
  ['goals', '/metas', 'tablero'],
  ['wishes', '/metas', 'deseos'],
  ['debts', '/deudas', null],
  ['investments', '/inversiones', 'portafolio'],
  ['assets', '/inversiones', 'activos'],
  ['your-future', '/futuro', null, TRES_ANOS],
  ['money-river', '/rio', null, BAJAR],
  ['month-close', '/cierre', null],
  ['counter', '/mostrador', 'vender', VENTA],
  ['counter-sales', '/mostrador', 'ventas'],
  ['notebook', '/cuaderno', null],
  ['shared-expenses', '/grupos', null],
  ['subscriptions', '/suscripciones', 'radar'],
  ['groceries', '/suscripciones', 'mercado'],
  ['lab', '/laboratorio', 'amortizacion'],
  ['profile', '/perfil', 'dinero'],
  ['settings', '/ajustes', null]
];
// El vídeo recorre el panel, los espacios principales y Perfil; las capturas, todas las subvistas.
const VIDEO = [
  ['/', null],
  ['/movimientos', null],
  ['/bolsillos', null],
  ['/metas', 'tablero'],
  ['/deudas', null],
  ['/inversiones', 'portafolio'],
  ['/futuro', null, TRES_ANOS],
  ['/rio', null],
  ['/cierre', null],
  ['/mostrador', 'vender', VENTA],
  ['/cuaderno', null],
  ['/perfil', 'dinero']
];
const IDIOMAS = ['en', 'es', 'pt'];
const SOLO = process.env.NB_QA_SOLO;

async function hasta(expresion, ms = 15000) {
  const limite = Date.now() + ms;
  while (Date.now() < limite) {
    // Tras recargar, el inspector tarda un momento en volver a inyectar su script.
    if (await evaluar(expresion).catch(() => false)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}
const invocar = (comando, args) =>
  evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)}).then((r)=>r ?? null,(e)=>{throw new Error(${JSON.stringify(comando)}+': '+JSON.stringify(e))})`
  );
const ANCHO = 2560;
const ALTO = 1440;
const VENTANA = process.env.NB_QA_VENTANA;
if (!VENTANA) throw new Error('Falta NB_QA_VENTANA con el identificador X11 de la ventana');
function webp(destino, png) {
  execFileSync(
    'ffmpeg',
    [
      '-hide_banner',
      '-loglevel',
      'error',
      '-y',
      '-f',
      'png_pipe',
      '-i',
      '-',
      '-vf',
      `scale=${ANCHO}:${ALTO}:flags=lanczos`,
      '-quality',
      '86',
      destino
    ],
    {
      input: png
    }
  );
}
async function fotograma() {
  const r = await i.enviar('Page.snapshotRect', {
    x: 0,
    y: 0,
    width: ANCHO / 2,
    height: ALTO / 2,
    coordinateSystem: 'Viewport',
    omitDeviceScaleFactor: false
  });
  return Buffer.from(r.dataURL.split(',')[1], 'base64');
}
/** Desplaza el área principal con suavidad, como lo haría una persona. */
async function recorrer(px) {
  await evaluar(
    `(document.querySelector('main').scrollBy({ top: ${px}, behavior: 'smooth' }), true)`
  );
  await esperar(1400);
}
const sinAvisos = () =>
  evaluar(
    `(document.querySelectorAll('.pila .aviso .cerrar').forEach((b)=>b.click()), true)`
  );
async function navegar(ruta, vista = null) {
  if (await evaluar(`(location.pathname||'/')!==${JSON.stringify(ruta)}`)) {
    // Wrapped no está en la barra lateral: se abre desde su enlace del panel.
    await evaluar(
      `(document.querySelector('nav a[href="${ruta}"]') ?? document.querySelector('a[href="${ruta}"]')).click()`
    );
    await hasta(
      `(location.pathname||'/')===${JSON.stringify(ruta)} && !!document.querySelector('main h1')`
    );
    await esperar(400);
  }
  if (vista) {
    const id = `${ruta.slice(1)}-${vista}`;
    await hasta(`!!document.getElementById(${JSON.stringify(id)})`);
    await evaluar(`document.getElementById(${JSON.stringify(id)}).click()`);
    await hasta(
      `new URLSearchParams(location.search).get('vista')===${JSON.stringify(vista)} && !document.querySelector('main .carga')`
    );
  }
  // Los avisos de lo que hizo la siembra no pertenecen a la captura.
  await sinAvisos();
  await evaluar(`(document.querySelector('main').scrollTop=0, true)`);
  if (ruta === '/perfil') {
    await hasta(
      `Array.from(document.querySelectorAll('main .identidad .foto img')).some((img) => img.complete && img.naturalWidth > 0)`
    );
  }
  await esperar(1100);
}
async function idioma(codigo) {
  traducirDemo(carpeta, codigo);
  await invocar('guardar_preferencia', { clave: 'idioma', valor: codigo });
  await evaluar('setTimeout(() => location.reload(), 50) && true');
  await esperar(1500);
  await hasta(
    `document.documentElement.lang.startsWith(${JSON.stringify(codigo)}) && document.documentElement.dataset.style === 'material' && !!document.querySelector('nav a[href="/"]')`
  );
  await esperar(1200);
}

try {
  await hasta(`!!document.querySelector('.bienvenida, main h1')`);
  await invocar('plugin:window|set_fullscreen', { label: 'main', value: true });
  await hasta(`innerWidth === ${ANCHO / 2} && innerHeight === ${ALTO / 2}`);
  // Un perfil nuevo se crea con un nombre de demostración; nunca se captura otro.
  if (await evaluar(`Boolean(document.querySelector('.bienvenida'))`)) {
    await invocar('perfil_bienvenida', { respuestas: BIENVENIDA_DEMO });
    await evaluar('setTimeout(() => location.reload(), 50) && true');
    await esperar(1500);
    await hasta(
      `!document.querySelector('.bienvenida') && !!document.querySelector('nav a[href="/"]')`
    );
  }
  // Datos sintéticos y libres de derechos para que las vistas no estén vacías.
  // La foto es un dibujo propio, no una persona.
  mkdirSync(join(carpeta, 'datos', 'perfil'), { recursive: true });
  execFileSync('rsvg-convert', [
    ...['-w', '512', '-h', '512', 'scripts/qa/avatar-demo.svg'],
    ...['-o', join(carpeta, 'datos', 'perfil', 'foto')]
  ]);
  if (SOLO !== 'video') await sembrar({ carpeta, invocar, evaluar });
  await invocar('guardar_preferencia', { clave: 'tema', valor: 'capital_boveda_esmeralda' });
  await invocar('guardar_preferencia', { clave: 'lenguaje', valor: 'material' });

  for (const codigo of SOLO === 'video' ? [] : IDIOMAS) {
    await idioma(codigo);
    const carpeta =
      codigo === 'en' ? 'docs/assets/screenshots' : `docs/assets/screenshots/${codigo}`;
    mkdirSync(carpeta, { recursive: true });
    for (const [nombre, ruta, vista, gesto] of RUTAS) {
      await navegar(ruta, vista);
      if (gesto) {
        await evaluar(`(${gesto}, true)`);
        await esperar(900);
      }
      await sinAvisos();
      await esperar(350);
      const png = await fotograma();
      webp(`${carpeta}/${nombre}.webp`, png);
      if (nombre === 'dashboard') webp(`${carpeta}/demo-poster.webp`, png);
      if (gesto === VENTA) await evaluar(`(${VACIAR}, true)`);
    }
    console.log(`Capturas: ${codigo}, ${RUTAS.length} vistas`);
  }

  mkdirSync('docs/assets/video', { recursive: true });
  for (const codigo of SOLO === 'capturas' ? [] : IDIOMAS) {
    const archivo = codigo === 'en' ? 'nb-capital-demo.mp4' : `nb-capital-demo-${codigo}.mp4`;
    await idioma(codigo);
    await navegar('/', null);
    const ffmpeg = spawn(
      'ffmpeg',
      [
        '-hide_banner',
        '-loglevel',
        'error',
        '-f',
        'x11grab',
        '-draw_mouse',
        '0',
        '-framerate',
        '30',
        '-window_id',
        VENTANA,
        '-i',
        process.env.DISPLAY ?? ':0',
        '-vf',
        'scale=1920:1080:flags=lanczos',
        '-c:v',
        'libx264',
        '-preset',
        'medium',
        '-crf',
        '26',
        '-pix_fmt',
        'yuv420p',
        '-movflags',
        '+faststart',
        '-an',
        '-y',
        `docs/assets/video/${archivo}`
      ],
      { stdio: ['pipe', 'inherit', 'inherit'] }
    );
    const terminado = new Promise((resolve, reject) => {
      ffmpeg.once('error', reject);
      ffmpeg.once('exit', (c) =>
        c === 0 ? resolve() : reject(new Error(`ffmpeg terminó con ${c}`))
      );
    });
    await esperar(1500);
    for (const [ruta, vista, gesto] of VIDEO) {
      await navegar(ruta, vista);
      if (gesto) await evaluar(`(${gesto}, true)`);
      await esperar(1200);
      await recorrer(420);
      await recorrer(-420);
    }
    ffmpeg.stdin.write('q');
    ffmpeg.stdin.end();
    await terminado;
  }
  await idioma('es');
  if (SOLO !== 'capturas') console.log('Vídeo generado desde la aplicación real.');
} finally {
  i.cerrar();
}

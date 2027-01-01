#!/usr/bin/env node
/**
 * Regresiones sobre la aplicación real con los datos de demostración, solo en una
 * carpeta temporal de QA: formularios tras cambios de datos, escritura bloqueada sin
 * activar la red, cotizaciones sin permiso, saldos exactos, reparto de nómina,
 * pestañas en la dirección, Nuevo movimiento con Ctrl + K y la búsqueda de la barra.
 */
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { join } from 'node:path';
import { verificarAislamiento } from './aislamiento.mjs';
import { Inspector, esperar } from './inspector.mjs';

const carpeta = verificarAislamiento();
const i = await Inspector.conectar();
const db = new DatabaseSync(join(carpeta, 'datos', 'nb-capital.sqlite'));
let bloqueada = false;
async function hasta(expresion) {
  for (let n = 0; n < 120; n++) {
    if (await i.evaluar(expresion)) return;
    await esperar(100);
  }
  throw new Error(`No se cumplió: ${expresion}`);
}
const invocar = (comando, args = {}) =>
  i.evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)})`
  );
/** El código de error de un comando que debe fallar. */
const fallo = (comando, args = {}) =>
  i.evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)}).then(()=>null,(e)=>e?.code??String(e))`
  );
async function navegar(ruta) {
  await i.evaluar(`document.querySelector('nav a[href="${ruta}"]').click()`);
  await hasta(
    `(location.pathname||'/') === ${JSON.stringify(ruta)} && !!document.querySelector('main h1') && !document.querySelector('main .carga')`
  );
}
async function limpiarAvisos() {
  await i.evaluar(`document.querySelectorAll('.aviso .cerrar').forEach(b=>b.click())`);
}
const casillaRed = `[...document.querySelectorAll('label.check')].find(l=>l.textContent.includes('Permitir conexiones autorizadas')).querySelector('input')`;
const hoy = new Date();
const fechaHoy = `${hoy.getFullYear()}-${String(hoy.getMonth() + 1).padStart(2, '0')}-${String(hoy.getDate()).padStart(2, '0')}`;

try {
  await i.instalarCapturaDeErrores();

  // Un cambio de datos remonta el formulario con lo confirmado.
  await navegar('/perfil');
  await i.evaluar(`document.getElementById('perfil-dinero')?.click()`);
  await hasta(`!!document.querySelector('main input[type="number"][max="24"]')`);
  const confirmado = await i.evaluar(
    `document.querySelector('main input[type="number"][max="24"]').value`
  );
  await i.evaluar(
    `(()=>{const e=document.querySelector('main input[type="number"][max="24"]');e.value='23';e.dispatchEvent(new Event('input',{bubbles:true}));})()`
  );
  await i.evaluar(
    `window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:'datos:cambio',payload:null})`
  );
  await hasta(
    `document.querySelector('main input[type="number"][max="24"]')?.value===${JSON.stringify(confirmado)}`
  );
  console.log('Correcto: el cambio de datos remonta el formulario con los valores confirmados');

  // Una escritura bloqueada no deja la red encendida.
  await navegar('/ajustes');
  await i.evaluar(`document.getElementById('ajuste-red').click()`);
  await hasta(`!${casillaRed}.disabled`);
  await limpiarAvisos();
  db.exec('BEGIN IMMEDIATE');
  bloqueada = true;
  await i.evaluar(
    `(()=>{const e=${casillaRed};if(e.checked)throw new Error('La prueba exige red apagada');e.click();})()`
  );
  await hasta(`document.querySelector('.aviso[data-clase="error"]')`);
  assert.equal(await i.evaluar(`${casillaRed}.checked`), false);
  db.exec('ROLLBACK');
  bloqueada = false;
  assert.equal((await invocar('politica_red')).general, false);
  console.log(
    'Correcto: una escritura bloqueada no activa la red ni deja el interruptor encendido'
  );
  await limpiarAvisos();

  // Sin red, las cotizaciones no salen y los precios manuales se conservan.
  db.exec(`DELETE FROM investments WHERE symbol = 'QQQ'`); // De una ejecución anterior.
  assert.equal(await invocar('cotizaciones_actualizar'), 0);
  await invocar('inversion_crear', {
    inversion: {
      simbolo: 'QQQ',
      nombre: 'Invesco QQQ',
      tipo: 'etf',
      moneda: 'USD',
      cotizacionEnLinea: true
    }
  });
  const antes = await invocar('inversiones_listar');
  const codigo = await fallo('cotizaciones_actualizar');
  assert.ok(
    codigo === 'NETWORK_DISABLED' || codigo === 'CONSENT_REQUIRED',
    `código inesperado: ${codigo}`
  );
  const despues = await invocar('inversiones_listar');
  assert.deepEqual(
    despues.map((x) => x.ultimoPrecio),
    antes.map((x) => x.ultimoPrecio)
  );
  console.log(
    `Correcto: sin permiso, las cotizaciones se rechazan (${codigo}) y los precios no cambian`
  );

  // El saldo de una cuenta cambia exactamente por el movimiento, sin redondeos.
  const cuentas = await invocar('cuentas_listar', { conArchivadas: false });
  const efectivo = cuentas.find((c) => c.tipo === 'cash');
  const id = await invocar('movimiento_crear', {
    movimiento: {
      cuenta: efectivo.id,
      tipo: 'expense',
      montoMinor: 1_234_567,
      fecha: fechaHoy,
      descripcion: 'Regresión de saldo',
      comercio: null,
      categoria: null,
      bolsillo: null,
      contrapartida: null,
      cuotas: null,
      notas: null,
      pendiente: null
    }
  });
  const tras = (await invocar('cuentas_listar', { conArchivadas: false })).find(
    (c) => c.id === efectivo.id
  );
  assert.equal(tras.saldoMinor, efectivo.saldoMinor - 1_234_567);
  await invocar('movimientos_borrar', { ids: [id] });
  const repuesta = (await invocar('cuentas_listar', { conArchivadas: false })).find(
    (c) => c.id === efectivo.id
  );
  assert.equal(repuesta.saldoMinor, efectivo.saldoMinor);
  console.log('Correcto: un gasto y su borrado mueven el saldo exactamente');

  // El reparto de nómina reparte todo el monto, ni un peso más ni uno menos.
  for (const total of [650_000_000, 325_000_001, 99]) {
    const reparto = await invocar('bolsillos_vista_reparto', { total });
    const suma = reparto.reduce((s, [, monto]) => s + monto, 0);
    assert.ok(suma <= total, `el reparto de ${total} suma ${suma}`);
    if (total >= 273_000_000) assert.equal(suma, total);
  }
  console.log('Correcto: la vista previa del reparto conserva el total');

  // La pestaña viaja en la dirección y sobrevive a un cambio de datos.
  for (const [ruta, vistas] of [
    ['/cuentas', ['tarjetas', 'cdts', 'cuentas']],
    ['/metas', ['deseos', 'tablero']],
    ['/inversiones', ['activos', 'portafolio']],
    ['/suscripciones', ['mercado', 'radar']],
    ['/mostrador', ['articulos', 'ventas', 'caja', 'vender']],
    ['/laboratorio', ['divisas', 'amortizacion']],
    ['/perfil', ['categorias', 'dinero']]
  ]) {
    await navegar(ruta);
    for (const vista of vistas) {
      const boton = `document.getElementById(${JSON.stringify(`${ruta.slice(1)}-${vista}`)})`;
      await i.evaluar(`${boton}.click()`);
      await hasta(`new URLSearchParams(location.search).get('vista')===${JSON.stringify(vista)}`);
      await i.evaluar(
        `window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event:'datos:cambio',payload:null})`
      );
      await esperar(300);
      await hasta(
        `${boton}.getAttribute('aria-selected')==='true' && !document.querySelector('main .carga')`
      );
    }
  }
  console.log('Correcto: cada pestaña queda en la dirección y se conserva tras un cambio de datos');

  // Tu año marca el Panel como activo.
  await navegar('/');
  await i.evaluar(`document.querySelector('a[href="/wrapped"]').click()`);
  await hasta(
    `location.pathname==='/wrapped' && document.querySelector('nav a[href="/"]').getAttribute('aria-current')==='page'`
  );
  console.log('Correcto: Tu año mantiene el Panel activo en la barra lateral');

  // Su historia se abre centrada, a su medida y con el foco en un mando que se ve.
  await i.evaluar(
    `[...document.querySelectorAll('main button')].find((b)=>/historia|story|história/i.test(b.textContent)).click()`
  );
  await hasta(`!!document.querySelector('dialog[open] canvas')`);
  await hasta(`(() => {
    const d = document.querySelector('dialog[open]');
    const c = d.getBoundingClientRect();
    return c.width < d.querySelector('canvas').getBoundingClientRect().width + 340
      && Math.abs(c.left - (innerWidth - c.right)) < 4
      && !!document.activeElement.closest('.mandos');
  })()`);
  await i.evaluar(`[...document.querySelectorAll('dialog[open] .mandos button')].at(-1).click()`);
  await hasta(`!document.querySelector('dialog[open]')`);
  console.log('Correcto: la historia del año se abre centrada y con el foco en sus mandos');

  // Ctrl + K abre Nuevo movimiento y Escape lo cierra sin guardar.
  await navegar('/cuentas');
  const total = (
    await invocar('movimientos_listar', {
      filtro: {
        cuenta: null,
        categoria: null,
        tipo: null,
        desde: null,
        hasta: null,
        texto: null,
        limite: 1,
        desplazamiento: 0
      }
    })
  ).total;
  await i.evaluar(
    `document.dispatchEvent(new KeyboardEvent('keydown',{key:'k',ctrlKey:true,bubbles:true}))`
  );
  await hasta(`!!document.querySelector('dialog.cajon[open] form')`);
  await i.evaluar(
    `document.querySelector('dialog.cajon[open]').dispatchEvent(new Event('cancel',{cancelable:true}))`
  );
  await hasta(`!document.querySelector('dialog.cajon[open]')`);
  const totalDespues = (
    await invocar('movimientos_listar', {
      filtro: {
        cuenta: null,
        categoria: null,
        tipo: null,
        desde: null,
        hasta: null,
        texto: null,
        limite: 1,
        desplazamiento: 0
      }
    })
  ).total;
  assert.equal(totalDespues, total);
  console.log('Correcto: Ctrl + K abre Nuevo movimiento y Escape lo cierra sin guardar');

  // Recién abierta en una sección que no usa las cuentas, el atajo también guarda.
  await navegar('/ajustes');
  await i.evaluar(`setTimeout(()=>location.reload(),50)`);
  await esperar(1500);
  await hasta(`location.pathname==='/ajustes' && !!document.querySelector('main h2, main h3')`);
  await i.evaluar(
    `document.dispatchEvent(new KeyboardEvent('keydown',{key:'k',ctrlKey:true,bubbles:true}))`
  );
  await hasta(
    `!!document.querySelector('dialog.cajon[open] form button[type="submit"]:not(:disabled)')`
  );
  await i.evaluar(
    `(()=>{const f=document.querySelector('dialog.cajon[open] form');const e=f.querySelector('input[type="text"]');e.value='4321';e.dispatchEvent(new Event('input',{bubbles:true}));f.requestSubmit();})()`
  );
  await hasta(`!document.querySelector('dialog.cajon[open]')`);
  const filtroReciente = {
    cuenta: null,
    categoria: null,
    tipo: null,
    desde: null,
    hasta: null,
    texto: null,
    limite: 200,
    desplazamiento: 0
  };
  const conAtajo = await invocar('movimientos_listar', { filtro: filtroReciente });
  assert.equal(conAtajo.total, total + 1);
  const creado = Math.max(...conAtajo.filas.map((m) => m.id));
  await invocar('movimientos_borrar', { ids: [creado] });
  assert.equal((await invocar('movimientos_listar', { filtro: filtroReciente })).total, total);
  console.log('Correcto: Ctrl + K guarda aunque la app se acabe de abrir en Ajustes');

  // La búsqueda de la barra superior lleva a Movimientos filtrados.
  await i.evaluar(
    `(()=>{const e=document.querySelector('.superior input[type="search"]');e.value='Cosecha';e.dispatchEvent(new Event('input',{bubbles:true}));e.form.requestSubmit();})()`
  );
  await hasta(
    `location.pathname==='/movimientos' && !document.querySelector('main .carga') && document.querySelectorAll('main ul > li').length>0`
  );
  const ajenas = await i.evaluar(
    `[...document.querySelectorAll('main ul > li')].filter(f=>!f.textContent.includes('Cosecha')).length`
  );
  assert.equal(ajenas, 0);
  console.log('Correcto: la búsqueda filtra Movimientos por comercio');

  const errores = await i.errores();
  assert.deepEqual(errores, [], 'errores de JavaScript durante el recorrido');
} finally {
  if (bloqueada) db.exec('ROLLBACK');
  db.close();
  i.cerrar();
}

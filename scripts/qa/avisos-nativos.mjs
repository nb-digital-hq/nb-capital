/**
 * Comprueba el despacho real al servidor local de notificaciones con avisos
 * discretos: un vencimiento sintético llega como aviso del sistema sin revelar su
 * nombre ni su monto. El planificador revisa cada minuto.
 */
import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { basename } from 'node:path';
import { readlinkSync } from 'node:fs';
import { verificarAislamiento } from './aislamiento.mjs';
import { Inspector, esperar } from './inspector.mjs';
verificarAislamiento();
const pid = execFileSync('ss', ['-ltnp', '( sport = :9333 )'], { encoding: 'utf8' }).match(
  /pid=(\d+)/
)?.[1];
assert.ok(pid);
const nombre = basename(readlinkSync(`/proc/${pid}/exe`));
assert.match(nombre, /^nb-capital-qa-/);
execFileSync(
  'gdbus',
  [
    'call',
    '--session',
    '--dest',
    'org.freedesktop.Notifications',
    '--object-path',
    '/org/freedesktop/Notifications',
    '--method',
    'org.freedesktop.Notifications.GetServerInformation'
  ],
  { stdio: 'pipe' }
);
const monitor = spawn(
  'dbus-monitor',
  [
    '--session',
    `type='method_call',interface='org.freedesktop.Notifications',member='Notify',arg0='${nombre}'`
  ],
  { stdio: ['ignore', 'pipe', 'pipe'] }
);
let recibido = '';
monitor.stdout.on('data', (d) => (recibido += d));
monitor.stderr.resume();
const i = await Inspector.conectar();
const invocar = (comando, args = {}) =>
  i.evaluar(
    `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(comando)}, ${JSON.stringify(args)})`
  );
const SECRETO = 'Contenido privado sintético QA';
let id;
let ajustes;
try {
  await esperar(300);
  ajustes = await invocar('avisos_ajustes');
  await invocar('guardar_avisos', {
    ajustes: { ...ajustes, horaResumen: 0, diasAntes: 7, suscripciones: true }
  });
  await invocar('perfil_cambiar', {
    cambio: {
      nombre: null,
      moneda: null,
      pais: null,
      diasDePago: null,
      mesesColchon: null,
      avisosDiscretos: true
    }
  });
  const manana = new Date(Date.now() + 86_400_000);
  const fecha = `${manana.getFullYear()}-${String(manana.getMonth() + 1).padStart(2, '0')}-${String(manana.getDate()).padStart(2, '0')}`;
  id = await invocar('suscripcion_crear', {
    suscripcion: {
      nombre: SECRETO,
      montoMinor: 9_876_500,
      moneda: 'COP',
      ciclo: 'monthly',
      proximoCobro: fecha,
      finPrueba: null,
      cuenta: null,
      categoria: null,
      avisarDiasAntes: 3
    }
  });
  console.log('Esperando el ciclo real del planificador de avisos (hasta 2 minutos).');
  for (let n = 0; n < 260 && !recibido.includes('Cobro de suscripción'); n++) await esperar(500);
  assert.ok(
    recibido.includes('Cobro de suscripción'),
    'No se observó el despacho al servidor de notificaciones'
  );
  assert.ok(!recibido.includes(SECRETO), 'El aviso discreto no debe contener el nombre');
  assert.ok(!recibido.includes('98.765'), 'El aviso discreto no debe contener el monto');
  console.log('Correcto: aviso real enviado al servidor local sin revelar nombre ni monto');
} finally {
  if (id !== undefined) await invocar('suscripcion_borrar', { id });
  if (ajustes) await invocar('guardar_avisos', { ajustes });
  i.cerrar();
  monitor.kill();
}

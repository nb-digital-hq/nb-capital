/**
 * El paso entre lo que guarda la base (`DecisionFutura`, con su mes en el calendario) y
 * lo que entiende el motor de `futuro.ts` (meses contados desde hoy). Puro.
 */

import type { NombreDeIcono } from '#lib/ui/iconos.ts';
import type { Decision, Partida } from './futuro.ts';
import type { DecisionFutura, PartidaFuturo } from './ipc/index.ts';

export type Plantilla =
  | 'car'
  | 'home'
  | 'job'
  | 'pause'
  | 'child'
  | 'study'
  | 'trip'
  | 'cut'
  | 'prepay'
  | 'buy'
  | 'other';

export const PLANTILLAS: readonly { id: Plantilla; tipo: string; icono: NombreDeIcono }[] = [
  { id: 'car', tipo: 'purchase', icono: 'carro' },
  { id: 'home', tipo: 'purchase', icono: 'casa' },
  { id: 'job', tipo: 'job', icono: 'maletin' },
  { id: 'pause', tipo: 'pause', icono: 'pausa' },
  { id: 'child', tipo: 'expense', icono: 'bebe' },
  { id: 'study', tipo: 'expense', icono: 'birrete' },
  { id: 'trip', tipo: 'expense', icono: 'avion' },
  { id: 'cut', tipo: 'cut', icono: 'tijeras' },
  { id: 'prepay', tipo: 'prepay', icono: 'deuda' },
  { id: 'buy', tipo: 'purchase', icono: 'carrito' },
  { id: 'other', tipo: 'expense', icono: 'recibo' }
];

/** La plantilla de una decisión; una que no se conoce (de una versión nueva) es «otra». */
export function plantillaDe(d: Pick<DecisionFutura, 'plantilla' | 'tipo'>) {
  const suya = PLANTILLAS.find((p) => p.id === d.plantilla && p.tipo === d.tipo);
  const pordefecto = PLANTILLAS.findLast((p) => p.tipo === d.tipo);
  return suya ?? pordefecto ?? (PLANTILLAS.at(-1) as (typeof PLANTILLAS)[number]);
}

/** `2027-03` + 5 → `2027-08`. Vale con una fecha completa. */
export function sumarMeses(clave: string, n: number): string {
  const total = Number(clave.slice(0, 4)) * 12 + Number(clave.slice(5, 7)) - 1 + n;
  return `${String(Math.floor(total / 12)).padStart(4, '0')}-${String((total % 12) + 1).padStart(2, '0')}`;
}

/** Los meses de `desde` a `hasta`. */
export function mesesEntre(desde: string, hasta: string): number {
  const n = (c: string) => Number(c.slice(0, 4)) * 12 + Number(c.slice(5, 7));
  return n(hasta) - n(desde);
}

/** Lo que entiende el motor, o `null` si está apagada. Lo que ya tocaba cuenta desde el mes que viene. */
export function aDecision(d: DecisionFutura, hoy: string): Decision | null {
  if (!d.activa) return null;
  const id = `n${d.id ?? 0}`;
  const mes = Math.max(1, mesesEntre(hoy, d.empieza));
  switch (d.tipo) {
    case 'purchase':
      return {
        id,
        mes,
        tipo: 'compra',
        precio: d.precioMinor,
        inicial: d.inicialMinor,
        tasaBp: d.tasaEaBp,
        plazo: d.meses,
        mensual: d.mensualMinor
      };
    case 'job':
      return { id, mes, tipo: 'trabajo', ingreso: d.ingresoMinor };
    case 'pause':
      return { id, mes, tipo: 'pausa', meses: d.meses, parteBp: d.parteBp };
    case 'expense':
      return {
        id,
        mes,
        tipo: 'gasto',
        unico: d.unicoMinor,
        mensual: d.mensualMinor,
        meses: d.meses
      };
    case 'cut':
      return { id, mes, tipo: 'recorte', mensual: d.mensualMinor };
    case 'prepay':
      return d.deuda === null
        ? null
        : {
            id,
            mes,
            tipo: 'abono',
            deuda: d.deuda,
            unico: d.unicoMinor,
            mensual: d.mensualMinor
          };
    default:
      return null;
  }
}

/** Lo que dice la historia, con lo que la persona haya cambiado encima. */
export function aPartida(p: PartidaFuturo): Partida {
  return {
    aMano: p.aManoMinor,
    ingreso: p.supuestos.ingresoMinor ?? p.ingresoMinor,
    gasto: p.supuestos.gastoMinor ?? p.gastoMinor,
    variacion: p.supuestos.variacionMinor ?? p.variacionMinor,
    rendimientoBp: p.supuestos.rendimientoBp,
    deudas: p.deudas.map((d) => ({
      id: d.id,
      nombre: d.nombre,
      saldo: d.saldoMinor,
      tasaBp: d.tasaEaBp,
      cuota: d.cuotaMinor
    }))
  };
}

/** Redondea a dos cifras: una cantidad de ejemplo no debe parecer un dato. */
export function redonda(minor: number): number {
  if (minor < 100) return 100;
  const escala = 10 ** Math.max(2, Math.floor(Math.log10(minor)) - 1);
  return Math.round(minor / escala) * escala;
}

/** Una decisión recién soltada, con cifras de ejemplo a la medida de lo que se gana. */
export function nueva(
  plantilla: Plantilla,
  plan: number,
  empieza: string,
  ingreso: number,
  deuda: { id: number; cuotaMinor: number } | null
): DecisionFutura {
  const base = ingreso > 0 ? ingreso : 100_000_00;
  const vacia: DecisionFutura = {
    id: null,
    plan,
    tipo: PLANTILLAS.find((p) => p.id === plantilla)?.tipo ?? 'expense',
    plantilla,
    titulo: null,
    empieza,
    meses: 0,
    precioMinor: 0,
    inicialMinor: 0,
    tasaEaBp: 0,
    mensualMinor: 0,
    unicoMinor: 0,
    ingresoMinor: 0,
    parteBp: 0,
    deuda: null,
    activa: true
  };
  const x = (veces: number) => redonda(base * veces);
  const compra = (precio: number, plazo: number, tasaEaBp: number, mantener: number) => ({
    precioMinor: x(precio),
    inicialMinor: x(precio * 0.3),
    meses: plazo,
    tasaEaBp,
    mensualMinor: mantener ? x(mantener) : 0
  });
  const suyo: Record<Plantilla, Partial<DecisionFutura>> = {
    car: compra(8, 48, 1500, 0.08),
    home: compra(40, 180, 1000, 0.04),
    buy: compra(1, 12, 0, 0),
    job: { ingresoMinor: x(1.2) },
    pause: { meses: 3 },
    child: { mensualMinor: x(0.2), unicoMinor: x(0.5) },
    study: { mensualMinor: x(0.15), meses: 24 },
    trip: { unicoMinor: x(1) },
    cut: { mensualMinor: x(0.05) },
    prepay: { deuda: deuda?.id ?? null, mensualMinor: redonda((deuda?.cuotaMinor ?? 0) / 2) },
    other: { mensualMinor: x(0.05) }
  };
  return { ...vacia, ...suyo[plantilla] };
}

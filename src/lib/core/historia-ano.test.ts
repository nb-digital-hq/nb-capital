import { describe, expect, it } from 'vitest';
import { laminas } from './historia-ano.ts';
import type { Wrapped } from './ipc/index.ts';

const t = {
  inicio: 'inicio',
  anotaste: (n: number) => `${n} anotados`,
  masPeso: 'peso',
  deLoQueSalio: (p: string) => `${p} de lo que salió`,
  lugar: 'lugar',
  veces: (n: number) => `${n} veces`,
  guardaste: 'guardado',
  sinGuardar: 'sin guardar',
  sinGuardarDetalle: '',
  mesTranquilo: 'mes',
  dia: (d: string) => d,
  logros: 'logros',
  metas: (n: number) => `${n} metas`,
  deudas: (n: number) => `${n} deudas`,
  fin: 'fin',
  guardado: 'guardado',
  entro: 'entró',
  salio: 'salió'
};
const f = {
  monto: (m: number) => `$${m}`,
  pct: (bp: number) => `${bp / 100}%`,
  mes: (c: string) => c,
  dia: (n: number) => `d${n}`
};
const datos = {
  ano: 2026,
  moneda: 'COP',
  movimientos: 12,
  ingresosMinor: 1000,
  gastosMinor: 800,
  ahorroBp: 2000,
  topCategorias: [
    { nombre: 'Mercado', montoMinor: 400 },
    { nombre: 'Bus', montoMinor: 100 }
  ],
  topComercios: [['La Esquina', 7]],
  mesMasAhorrador: '2026-03',
  diaFavoritoParaGastar: 5,
  metasLogradas: 1,
  deudasLiquidadas: 0
} as unknown as Wrapped;

describe('la historia del año', () => {
  it('no enseña ningún monto si no se pide', () => {
    expect(JSON.stringify(laminas(datos, t, f, false))).not.toContain('$');
    expect(JSON.stringify(laminas(datos, t, f, true))).toContain('$400');
  });
  it('las barras van respecto a la mayor y los porcentajes, a lo que salió', () => {
    const [, peso] = laminas(datos, t, f, false);
    expect(peso?.detalle).toBe('50% de lo que salió');
    expect(peso?.barras?.map((b) => b.parte)).toEqual([1, 0.25]);
  });
  it('un año sin datos se queda en lo que sí hay', () => {
    const vacio = {
      ...datos,
      topCategorias: [],
      topComercios: [],
      mesMasAhorrador: null,
      ahorroBp: -500,
      metasLogradas: 0
    };
    expect(laminas(vacio, t, f, false).map((l) => l.rotulo)).toEqual([
      'inicio',
      'sin guardar',
      'fin'
    ]);
  });
});

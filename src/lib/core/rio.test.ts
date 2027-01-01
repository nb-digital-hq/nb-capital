import { describe, expect, it } from 'vitest';
import type { MesDeRio } from './ipc/index.ts';
import { bandas, cauces, HUECO, repartir } from './rio.ts';

const c = (clave: string, montoMinor: number) => ({
  clave,
  nombre: `N${clave}`,
  icono: 'otros',
  montoMinor
});
const mes = (m: string, entra: number, ramas: ReturnType<typeof c>[]): MesDeRio => ({
  mes: m,
  entradas: entra ? [c('1', entra)] : [],
  ramas
});

describe('El río del dinero', () => {
  const meses = [
    mes('2026-01', 1000, [c('5', 300), c('6', 200)]),
    mes('2026-02', 100, [c('6', 350), c('7', 10), c('8', 5)])
  ];
  const ramas = cauces(
    meses.map((m) => m.ramas),
    2
  );
  const fuentes = cauces(
    meses.map((m) => m.entradas),
    4
  );

  it('las ramas van de la más ancha a la más fina y las pequeñas se juntan', () => {
    expect(ramas.map((r) => r.clave)).toEqual(['6', '5', 'resto']);
    expect(
      cauces(
        meses.map((m) => m.ramas),
        3
      ).map((r) => r.clave)
    ).toEqual(['6', '5', '7', '8']);
  });

  it('los dos lados suman siempre lo mismo', () => {
    const enero = repartir(fuentes, ramas, meses.slice(0, 1));
    expect(enero.ramas).toEqual([200, 300, 0, 500]);
    expect(enero.fuentes).toEqual([1000, 0]);
    const febrero = repartir(fuentes, ramas, meses.slice(1));
    expect(febrero.fuentes).toEqual([100, 265]);
    expect(febrero.ramas).toEqual([350, 0, 15, 0]);
  });

  it('cada corriente tiene sitio para su rótulo y caben todas', () => {
    const alto = 500;
    const montos = [900, 20, 0, 80];
    const b = bandas(montos, (alto - 4 * HUECO) / 1000, alto);
    const visibles = b.filter((_, i) => montos[i]);
    for (let i = 1; i < visibles.length; i++)
      expect((visibles[i]?.centro ?? 0) - (visibles[i - 1]?.centro ?? 0)).toBeGreaterThanOrEqual(
        HUECO - 0.01
      );
    expect(Math.min(...visibles.map((x) => x.centro - x.grueso / 2))).toBeGreaterThanOrEqual(0);
    expect(Math.max(...visibles.map((x) => x.centro + x.grueso / 2))).toBeLessThanOrEqual(alto);
  });
});

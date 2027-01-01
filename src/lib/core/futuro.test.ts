import { describe, expect, it } from 'vitest';
import { cerca, cuotaFija, type Decision, type Partida, proyectar } from './futuro.ts';

/** El elemento `i`, que tiene que estar. */
function en<T>(lista: readonly T[], i: number): T {
  const x = lista.at(i);
  if (x === undefined) throw new Error(`No hay elemento ${i}`);
  return x;
}

const normal: Partida = {
  aMano: 1_000_000,
  ingreso: 500_000,
  gasto: 300_000,
  variacion: 0,
  deudas: [],
  rendimientoBp: 0
};
const carro = { id: 1, nombre: 'Carro', saldo: 600_000, tasaBp: 0, cuota: 100_000 };
const final = (p: Partida, d: Decision[], n: number) => en(proyectar(p, d, n).puntos, -1);

describe('Tu futuro, mes a mes', () => {
  it('sin decisiones ni deudas suma lo que sobra cada mes', () => {
    const f = proyectar(normal, [], 12);
    expect(f.puntos).toHaveLength(13);
    expect(en(f.puntos, 0).aMano).toBe(1_000_000);
    expect(en(f.puntos, 12).aMano).toBe(1_000_000 + 12 * 200_000);
    expect(f.hitos).toEqual([]);
  });

  it('al acabar una deuda la cuota queda libre', () => {
    const f = proyectar({ ...normal, deudas: [carro] }, [], 8);
    expect(f.hitos).toEqual([
      { tipo: 'deudaPagada', mes: 6, nombre: 'Carro' },
      { tipo: 'sinDeudas', mes: 6 }
    ]);
    expect(en(f.puntos, 6).aMano - en(f.puntos, 5).aMano).toBe(100_000);
    expect(en(f.puntos, 7).aMano - en(f.puntos, 6).aMano).toBe(200_000);
  });

  it('una deuda cuya cuota no cubre el interés se avisa y crece', () => {
    const mala = { id: 2, nombre: 'Tarjeta', saldo: 1_000_000, tasaBp: 6000, cuota: 10_000 };
    const f = proyectar({ ...normal, deudas: [mala] }, [], 3);
    expect(f.noBajan).toEqual(['Tarjeta']);
    expect(en(f.puntos, 3).deuda).toBeGreaterThan(1_000_000);
  });

  it('abonar ahorra intereses y acaba antes', () => {
    const p = { ...normal, deudas: [{ ...carro, tasaBp: 2500, saldo: 1_200_000 }] };
    const sin = proyectar(p, [], 36);
    const con = proyectar(
      p,
      [{ id: 'a', tipo: 'abono', mes: 1, deuda: 1, unico: 0, mensual: 100_000 }],
      36
    );
    const libre = (f: typeof sin) =>
      en(
        f.hitos.filter((h) => h.tipo === 'sinDeudas'),
        0
      ).mes;
    expect(libre(con)).toBeLessThan(libre(sin));
    expect(con.intereses).toBeLessThan(sin.intereses);
    expect(en(con.puntos, -1).aMano).toBeGreaterThan(en(sin.puntos, -1).aMano);
  });

  it('una compra financiada cuesta la entrada, la cuota y su mantenimiento', () => {
    const compra: Decision = {
      id: 'c',
      tipo: 'compra',
      mes: 2,
      precio: 1_000_000,
      inicial: 400_000,
      tasaBp: 0,
      plazo: 6,
      mensual: 10_000
    };
    const f = proyectar(normal, [compra], 9);
    expect(en(f.puntos, 1).aMano).toBe(1_200_000);
    expect(en(f.puntos, 2).aMano).toBe(1_200_000 + 200_000 - 400_000 - 100_000 - 10_000);
    expect(en(f.puntos, 8).aMano - en(f.puntos, 7).aMano).toBe(190_000);
    // La compra no tiene nombre aquí: lo pone quien la enseña.
    expect(f.hitos).toEqual([{ tipo: 'sinDeudas', mes: 7 }]);
  });

  it('quedarse sin ingreso avisa del mes en que falta y del que se recupera', () => {
    const p = { ...normal, aMano: 500_000 };
    const f = proyectar(p, [{ id: 'p', tipo: 'pausa', mes: 1, meses: 3, parteBp: 0 }], 8);
    expect(f.hitos).toEqual([
      { tipo: 'faltaDinero', mes: 2 },
      { tipo: 'seRecupera', mes: 5 }
    ]);
    expect(f.minimo).toMatchObject({ mes: 3, aMano: -400_000 });
  });

  it('el trabajo nuevo, el gasto con fin y el recorte cambian solo sus meses', () => {
    expect(final(normal, [{ id: 't', tipo: 'trabajo', mes: 3, ingreso: 600_000 }], 4).aMano).toBe(
      1_000_000 + 2 * 200_000 + 2 * 300_000
    );
    expect(
      final(
        normal,
        [{ id: 'g', tipo: 'gasto', mes: 1, unico: 50_000, mensual: 20_000, meses: 2 }],
        4
      ).aMano
    ).toBe(1_800_000 - 50_000 - 40_000);
    // No se puede recortar más de lo que se gasta.
    expect(final(normal, [{ id: 'r', tipo: 'recorte', mes: 1, mensual: 900_000 }], 1).aMano).toBe(
      1_500_000
    );
  });

  it('el orden en que se sueltan las decisiones no cambia el resultado', () => {
    const d: Decision[] = [
      { id: 'b', tipo: 'trabajo', mes: 6, ingreso: 700_000 },
      { id: 'a', tipo: 'trabajo', mes: 2, ingreso: 400_000 },
      { id: 'c', tipo: 'pausa', mes: 5, meses: 2, parteBp: 5000 }
    ];
    expect(proyectar(normal, d, 12)).toEqual(proyectar(normal, d.toReversed(), 12));
  });

  it('la franja se abre con el tiempo y siempre abraza la línea', () => {
    const f = proyectar({ ...normal, variacion: 80_000 }, [], 24);
    const ancho = f.puntos.map((q) => q.alto - q.bajo);
    expect(ancho[0]).toBe(0);
    for (let i = 1; i < ancho.length; i++) expect(en(ancho, i)).toBeGreaterThan(en(ancho, i - 1));
  });

  it('la cuota fija paga justo, con interés y sin él', () => {
    expect(cuotaFija(1200, 0, 12)).toBe(100);
    expect(cuotaFija(0, 2000, 12)).toBe(0);
    const c = cuotaFija(1_000_000, 2000, 24);
    const p = {
      ...normal,
      deudas: [{ id: 1, nombre: 'x', saldo: 1_000_000, tasaBp: 2000, cuota: c }]
    };
    expect(proyectar(p, [], 30).hitos[0]).toMatchObject({ tipo: 'deudaPagada', mes: 24 });
  });
});

describe('Los próximos sesenta días', () => {
  const fechas = ['2027-01-01', '2027-01-02', '2027-01-03', '2027-01-04'];

  it('dice qué día falta y por qué', () => {
    const c = cerca(100, 10, fechas, [
      { fecha: '2027-01-02', nombre: 'Arriendo', tipo: 'deuda', monto: -70 },
      { fecha: '2027-01-03', nombre: 'Música', tipo: 'suscripcion', monto: -20 },
      { fecha: '2027-01-04', nombre: 'Nómina', tipo: 'ingreso', monto: 200 }
    ]);
    expect(c.dias.map((d) => d.saldo)).toEqual([100, 20, -10, 180]);
    expect(c.corto?.dia.fecha).toBe('2027-01-03');
    expect(c.corto?.causas.map((e) => e.nombre)).toEqual(['Arriendo', 'Música']);
    expect(c.minimo.saldo).toBe(-10);
  });

  it('lo atrasado cuenta hoy, y si alcanza no inventa un aviso', () => {
    const c = cerca(100, 0, fechas, [
      { fecha: '2026-12-20', nombre: 'Cuota', tipo: 'deuda', monto: -30 }
    ]);
    expect(en(c.dias, 0).saldo).toBe(70);
    expect(c.corto).toBeNull();
  });
});

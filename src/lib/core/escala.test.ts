import { describe, expect, it } from 'vitest';
import { marcasRedondas, pasoDeMeses, trazo } from './escala.ts';

describe('Escalas', () => {
  it('las marcas son redondas y no se salen', () => {
    expect(marcasRedondas(0, 100, 4)).toEqual([0, 50, 100]);
    expect(marcasRedondas(-30, 95, 4)).toEqual([0, 50]);
    expect(marcasRedondas(0, 7_300_000, 4)).toEqual([0, 2_000_000, 4_000_000, 6_000_000]);
    expect(marcasRedondas(5, 5)).toEqual([5]);
  });
  it('el eje de meses se abre cuando no caben los rótulos', () => {
    expect(pasoDeMeses(12, 900)).toBe(1);
    expect(pasoDeMeses(60, 900)).toBe(6);
    expect(pasoDeMeses(120, 300)).toBe(24);
  });
  it('el trazo empieza moviéndose y sigue en línea', () => {
    expect(
      trazo([
        [0, 1],
        [2.04, 3]
      ])
    ).toBe('M0.0 1.0L2.0 3.0');
  });
});

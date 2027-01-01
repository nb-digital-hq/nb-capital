import { describe, expect, it } from 'vitest';
import {
  aBp,
  aDecimal,
  aMinor,
  aproximado,
  decimales,
  dinero,
  estimado,
  porcentaje,
  precioUnitario,
  unidades
} from './dinero';

describe('dinero', () => {
  it('una estimación no presume céntimos', () => {
    expect(estimado(12_048_381_634)).toBe(12_048_381_600);
    expect(estimado(-251)).toBe(-300);
    expect(estimado(0)).toBe(0);
  });
  it('lo lejano se redondea a cuatro cifras', () => {
    expect(aproximado(15_455_891_400)).toBe(15_460_000_000);
    expect(aproximado(-3_393_509_700)).toBe(-3_394_000_000);
    expect(aproximado(12_345)).toBe(12_300);
    expect(aproximado(0)).toBe(0);
  });

  it('lee lo que la persona escribe en cualquier convención', () => {
    expect(aMinor('1.250.000')).toBe(125_000_000);
    expect(aMinor('1,250,000.50')).toBe(125_000_050);
    expect(aMinor('45,5')).toBe(4_550);
    expect(aMinor('-12.000')).toBe(-1_200_000);
    expect(aMinor('abc')).toBeNull();
    expect(aMinor(12.345)).toBe(1_235);
  });

  it('formatea sin decimales las monedas que no los usan', () => {
    expect(decimales('COP')).toBe(0);
    expect(decimales('USD')).toBe(2);
    expect(dinero(125_000_000, 'COP', { locale: 'es-CO' })).toMatch(/1\.250\.000/);
    expect(dinero(1_050, 'USD', { locale: 'en-US' })).toBe('$10.50');
    expect(dinero(null, 'USD')).toBe('—');
  });

  it('convierte tasas entre porcentaje y puntos básicos', () => {
    expect(aBp(18.5)).toBe(1_850);
    expect(porcentaje(1_850, 2, 'en-US')).toBe('18.5%');
    expect(porcentaje(1_850, 2, 'pt-BR')).toBe('18,5%');
    expect(porcentaje(1_850, 2, 'es-CO')).toBe('18,5\u00a0%');
  });

  it('no confunde dólares y pesos: solo la moneda principal usa el símbolo corto', () => {
    const peso = dinero(150_000_00, 'COP', { locale: 'es-CO' });
    const dolar = dinero(150_00, 'USD', { locale: 'es-CO' });
    expect(peso).toContain('$');
    expect(peso).not.toContain('COP');
    expect(dolar).toContain('US$');
  });
});

it('agrupa también las cifras de cuatro dígitos en español', () => {
  expect(dinero(140_000, 'COP', { locale: 'es-CO' })).toContain('1.400');
});

it('la forma corta separa el símbolo igual que la larga', () => {
  const corto = (locale: string) => dinero(57_200_000, 'COP', { compacto: true, locale });
  expect(corto('es-CO')).toMatch(/^\$\s572/);
  expect(corto('es-MX')).toMatch(/^\$572/);
  expect(dinero(-57_200_000, 'COP', { compacto: true, locale: 'es-CO' })).toMatch(/^-\$\s572/);
});

it('muestra los precios por unidad sin perder las fracciones de centavo', () => {
  // Solo cifras: el separador depende del idioma activo.
  const cifras = (t: string) => t.replace(/[^\d]/g, '');
  expect(cifras(precioUnitario('0.0000098', 'USD'))).toBe('00000098');
  expect(cifras(precioUnitario('521.4', 'USD'))).toBe('52140');
  // Un promedio calculado se redondea como dinero desde una unidad, no por debajo.
  expect(cifras(precioUnitario('471.74285714', 'USD', true))).toBe('47174');
  expect(cifras(precioUnitario('0.00000712', 'USD', true))).toBe('000000712');
  expect(precioUnitario(null, 'USD')).toBe('—');
  expect(cifras(unidades('12500000.5'))).toBe('125000005');
});

it('pasa lo escrito en un campo numérico a texto decimal sin redondear', () => {
  expect(aDecimal(0.0000071)).toBe('0.0000071');
  // Bajo 10⁻⁶ JavaScript escribe en notación científica; el runtime la acepta.
  expect(aDecimal(0.00000071)).toBe('7.1e-7');
  expect(aDecimal(492.8)).toBe('492.8');
  expect(aDecimal(null)).toBe('');
  expect(aDecimal(Number.NaN)).toBe('');
});

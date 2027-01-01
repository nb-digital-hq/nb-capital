import { describe, expect, it } from 'vitest';
import { resolverSubvista, SUBVISTAS } from './subvista';

describe('subvistas por dirección', () => {
  it('la dirección manda sobre la subvista recordada', () => {
    expect(resolverSubvista('tarjetas', 'cdts', SUBVISTAS.cuentas, 'cuentas')).toBe('tarjetas');
  });
  it('sin parámetro se recupera la última subvista del espacio', () => {
    expect(resolverSubvista(null, 'deseos', SUBVISTAS.metas, 'tablero')).toBe('deseos');
  });
  it('un valor manipulado nunca llega a la interfaz', () => {
    expect(resolverSubvista('<script>', '../../etc', SUBVISTAS.inversiones, 'portafolio')).toBe(
      'portafolio'
    );
    expect(resolverSubvista('__proto__', null, SUBVISTAS.laboratorio, 'amortizacion', {})).toBe(
      'amortizacion'
    );
  });
  it('las pestañas fundidas siguen abriendo su nuevo hogar', () => {
    expect(
      resolverSubvista('supermercado', null, SUBVISTAS.suscripciones, 'radar', {
        supermercado: 'mercado'
      })
    ).toBe('mercado');
  });
});

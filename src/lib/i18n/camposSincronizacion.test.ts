import { describe, expect, it } from 'vitest';
import { valorCampo } from './camposSincronizacion.ts';

describe('valores de «Cambios por revisar»', () => {
  it('escribe los montos con sus separadores, también los de cuatro cifras', () => {
    expect(valorCampo('amount_minor', '888800')).toBe('8.888');
    expect(valorCampo('amount_minor', '7777100')).toBe('77.771');
    expect(valorCampo('rate_bp', '1850')).toBe('18,5\u00a0%');
  });
  it('deja como están un teléfono y los últimos dígitos de una tarjeta', () => {
    expect(valorCampo('phone', '3015550202')).toBe('3015550202');
    expect(valorCampo('last_four', '9034')).toBe('9034');
  });
});

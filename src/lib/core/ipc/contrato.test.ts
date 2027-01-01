import { beforeEach, describe, expect, it, vi } from 'vitest';

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));

import { bolsillosMover, deudasSimular, labAmortizar, movimientoCrear } from './capital';
import { aScError, perfilBienvenida } from './index';

beforeEach(() => {
  mocks.invoke.mockReset();
});

describe('contrato real del puente de Capital', () => {
  it('envía los nombres camelCase que Tauri espera para argumentos Rust', async () => {
    mocks.invoke.mockResolvedValue(undefined);
    await labAmortizar(1_000_000, 1_800, 24, 0);
    expect(mocks.invoke).toHaveBeenCalledWith('lab_amortizar', {
      capital: 1_000_000,
      eaBp: 1_800,
      plazo: 24,
      extraMensual: 0
    });
    await bolsillosMover(null, 3, 5_000, null);
    expect(mocks.invoke).toHaveBeenLastCalledWith('bolsillos_mover', {
      desde: null,
      hacia: 3,
      monto: 5_000,
      nota: null
    });
    await deudasSimular(100_000, 'avalancha');
    expect(mocks.invoke).toHaveBeenLastCalledWith('deudas_simular', {
      presupuesto: 100_000,
      estrategia: 'avalancha'
    });
  });

  it('los montos y el perfil se pueden serializar como JSON', async () => {
    mocks.invoke.mockImplementation((_comando, args) => {
      JSON.stringify(args);
      return Promise.resolve(1);
    });
    await perfilBienvenida({
      nombre: 'Demo',
      moneda: 'COP',
      pais: 'CO',
      diasDePago: [15, 30],
      cuentas: []
    });
    await movimientoCrear({
      cuenta: 1,
      tipo: 'expense',
      montoMinor: 1_250_000,
      fecha: '2026-12-01',
      descripcion: 'Mercado',
      comercio: null,
      categoria: null,
      bolsillo: null,
      contrapartida: null,
      cuotas: null,
      notas: null,
      pendiente: null
    });
    expect(mocks.invoke).toHaveBeenCalledTimes(2);
  });

  it('solo propaga códigos canónicos y nunca contenido privado', () => {
    expect(aScError({ code: 'STORAGE_FAILURE' }).code).toBe('STORAGE_FAILURE');
    expect(aScError({ code: '/datos/finanzas/privados' }).code).toBe('INTERNAL');
    expect(aScError(new Error('contenido privado')).message).toBe('INTERNAL');
  });

  it('convierte los rechazos del runtime al error público', async () => {
    mocks.invoke.mockRejectedValue({ code: 'INVALID_INPUT', detail: 'contenido privado' });
    await expect(labAmortizar(0, 0, 0, 0)).rejects.toMatchObject({
      name: 'ScError',
      code: 'INVALID_INPUT'
    });
  });
});

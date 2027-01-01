import { describe, expect, it } from 'vitest';
import {
  DESTINOS,
  estaActivo,
  PERFIL,
  rutaDeArranque,
  rutaGuardadaValida,
  SECCIONES
} from './navegacion';

describe('navegación de Capital', () => {
  it('agrupa los espacios en cinco secciones, sin repetir, con Perfil y Ajustes al pie', () => {
    expect(SECCIONES.map((s) => s.id)).toEqual([
      'dinero',
      'planea',
      'experiencias',
      'negocio',
      'herramientas'
    ]);
    expect(SECCIONES.flatMap((s) => s.destinos).map((d) => d.id)).toEqual([
      'panel',
      'movimientos',
      'cuentas',
      'bolsillos',
      'metas',
      'deudas',
      'inversiones',
      'futuro',
      'rio',
      'cierre',
      'mostrador',
      'cuaderno',
      'grupos',
      'suscripciones',
      'laboratorio'
    ]);
    expect(DESTINOS.at(-1)?.id).toBe('ajustes');
    expect(DESTINOS.at(-2)?.id).toBe('perfil');
    expect(new Set(DESTINOS.map((d) => d.ruta)).size).toBe(DESTINOS.length);
  });
  it('la raíz instalada vacía pertenece al Panel y las subrutas marcan su espacio padre', () => {
    const panel = DESTINOS[0];
    const movimientos = DESTINOS[1];
    if (!panel || !movimientos) throw new Error('faltan destinos');
    expect(estaActivo(panel, '')).toBe(true);
    expect(estaActivo(panel, '/movimientos')).toBe(false);
    expect(estaActivo(movimientos, '/movimientos/detalle')).toBe(true);
    expect(estaActivo(movimientos, '/movimientosx')).toBe(false);
  });
  it('el resumen del año marca el Panel', () => {
    const espacio = (ruta: string) =>
      [...SECCIONES.flatMap((s) => s.destinos), PERFIL]
        .filter((d) => estaActivo(d, ruta))
        .map((d) => d.id);
    expect(espacio('/wrapped')).toEqual(['panel']);
  });
  it('solo restaura rutas propias conocidas', () => {
    expect(rutaGuardadaValida('/cuaderno')).toBe(true);
    for (const ruta of [
      null,
      '',
      '//ejemplo.com',
      'https://ejemplo.com',
      '/biblioteca',
      '/movimientos?buscar=privado'
    ])
      expect(rutaGuardadaValida(ruta)).toBe(false);
  });
});

describe('restauración desde la URL inicial del escritorio', () => {
  it('reconoce el pathname vacío de tauri sin perder la última vista', () => {
    expect(rutaDeArranque('', '/deudas')).toBe('/deudas');
    expect(rutaDeArranque('', '/comida')).toBeNull();
    expect(rutaDeArranque('/', '/bolsillos')).toBe('/bolsillos');
  });
  it('no reemplaza una navegación explícita ni abre una dirección desconocida', () => {
    expect(rutaDeArranque('/movimientos', '/deudas')).toBeNull();
    expect(rutaDeArranque('', 'https://ejemplo.com')).toBeNull();
    expect(rutaDeArranque('', null)).toBeNull();
  });
});

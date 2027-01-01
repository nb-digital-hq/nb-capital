import { describe, expect, it } from 'vitest';
import { migrarTema, TEMA_CLARO_DE_FABRICA } from './migracionTemas';
import { GRUPOS_TEMAS } from './ordenTemas';
import { TEMA_DE_FABRICA, variablesDeTema } from './tema';
import { TEMAS } from './temas';

describe('catálogo de la suite en NB Capital', () => {
  it('trae los cien temas únicos con los predeterminados de NB Capital', () => {
    expect(TEMAS).toHaveLength(100);
    expect(new Set(TEMAS.map((t) => t.id)).size).toBe(100);
    expect(TEMA_DE_FABRICA).toBe('capital_boveda_esmeralda');
    expect(TEMAS.find((t) => t.id === TEMA_DE_FABRICA)?.modo).toBe('oscuro');
    expect(TEMAS.find((t) => t.id === TEMA_CLARO_DE_FABRICA)?.modo).toBe('claro');
  });
  it('ordena primero NB Capital, luego la suite y al final los personales', () => {
    expect(GRUPOS_TEMAS[0]).toBe('nb_capital');
    expect(GRUPOS_TEMAS.at(-1)).toBe('personal');
    expect(TEMAS.slice(0, 10).every((t) => t.grupo === 'nb_capital')).toBe(true);
    expect(TEMAS.slice(-30).every((t) => t.grupo === 'personal')).toBe(true);
    const orden = TEMAS.map((t) => GRUPOS_TEMAS.indexOf(t.grupo as never));
    expect(orden).toEqual([...orden].sort((a, b) => a - b));
  });
  it('un tema desconocido cae en el de fábrica y uno de la suite se conserva', () => {
    expect(migrarTema('vault_tinta_zafiro')).toBe('vault_tinta_zafiro');
    expect(migrarTema('selfcare_pulso_nocturno')).toBe('selfcare_pulso_nocturno');
    expect(migrarTema('inventado')).toBe(TEMA_DE_FABRICA);
  });
  it('cada tema genera todos los tokens y conserva sus superficies', async () => {
    for (const tema of TEMAS) {
      const v = await variablesDeTema(tema);
      expect(v['--m3c-surface']).toBe(tema.colores.fondo);
      expect(v['--m3c-on-surface']).toBe(tema.colores.texto);
      expect(v['--m3c-tertiary']).toMatch(/^#/);
    }
  });
});

describe('legibilidad de botones en todos los temas', () => {
  function luminancia(hex: string) {
    const canales = [1, 3, 5].map((i) => {
      const c = Number.parseInt(hex.slice(i, i + 2), 16) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return (canales[0] ?? 0) * 0.2126 + (canales[1] ?? 0) * 0.7152 + (canales[2] ?? 0) * 0.0722;
  }
  function contraste(a: string, b: string) {
    const x = luminancia(a),
      y = luminancia(b);
    return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
  }
  it('los textos sobre acento, contenedor y error alcanzan contraste AA', async () => {
    for (const tema of TEMAS) {
      const v = await variablesDeTema(tema);
      for (const rol of ['primary', 'primary-container', 'error']) {
        const fondo = v[`--m3c-${rol}`];
        const texto = v[`--m3c-on-${rol}`];
        if (!fondo || !texto) throw new Error('token ausente');
        expect(contraste(fondo, texto), `${tema.id}: ${rol}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
});

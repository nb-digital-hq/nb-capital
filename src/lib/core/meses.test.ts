import { describe, expect, it } from 'vitest';

import { mesesSeguidos } from './meses';

const vacio = (mes: string) => ({ mes, n: 0 });

describe('los meses de una gráfica', () => {
  it('rellena los huecos, también al cambiar de año', () => {
    const con = [
      { mes: '2025-11', n: 3 },
      { mes: '2026-02', n: 5 }
    ];
    expect(mesesSeguidos(con, vacio)).toEqual([
      { mes: '2025-11', n: 3 },
      { mes: '2025-12', n: 0 },
      { mes: '2026-01', n: 0 },
      { mes: '2026-02', n: 5 }
    ]);
  });

  it('sin meses no inventa ninguno', () => {
    expect(mesesSeguidos([], vacio)).toEqual([]);
  });
});

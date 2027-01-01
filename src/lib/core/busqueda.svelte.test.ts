import { describe, expect, it } from 'vitest';
import { buscar, busquedaGlobal, escribirBusqueda } from './busqueda.svelte';

describe('búsqueda compartida en memoria', () => {
  it('ignora consultas vacías y vuelve a emitir la misma consulta explícita', () => {
    const revision = busquedaGlobal.revision;
    expect(buscar('   ')).toBe(false);
    expect(busquedaGlobal.revision).toBe(revision);
    expect(buscar(' mercado ')).toBe(true);
    expect(busquedaGlobal.consulta).toBe('mercado');
    buscar('mercado');
    expect(busquedaGlobal.revision).toBe(revision + 2);
  });
  it('acota el texto antes de enviarlo', () => {
    buscar('a'.repeat(1000));
    expect(busquedaGlobal.consulta).toHaveLength(120);
  });
  it('la escritura en vivo no cuenta como búsqueda enviada', () => {
    const revision = busquedaGlobal.revision;
    escribirBusqueda('arriendo');
    expect(busquedaGlobal.consulta).toBe('arriendo');
    expect(busquedaGlobal.revision).toBe(revision);
  });
});

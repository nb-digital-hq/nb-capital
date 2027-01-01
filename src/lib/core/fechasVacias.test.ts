import { expect, it, vi } from 'vitest';
import { vigilarFechasVacias } from './fechasVacias';

class Campo {
  value: string;
  atributos = new Set<string>();
  constructor(valor: string) {
    this.value = valor;
  }
  hasAttribute(n: string) {
    return this.atributos.has(n);
  }
  toggleAttribute(n: string, si: boolean) {
    if (si) this.atributos.add(n);
    else this.atributos.delete(n);
    return si;
  }
}

it('marca los campos de fecha vacíos y desmarca los que reciben valor', () => {
  vi.useFakeTimers();
  const vacio = new Campo('');
  const lleno = new Campo('2026-12-01');
  const oyentes: Array<() => void> = [];
  const raiz = {
    querySelectorAll: () => [vacio, lleno],
    addEventListener: (_: string, f: () => void) => oyentes.push(f),
    removeEventListener: () => {}
  } as unknown as Parameters<typeof vigilarFechasVacias>[0];
  const parar = vigilarFechasVacias(raiz);
  expect(vacio.hasAttribute('data-vacia')).toBe(true);
  expect(lleno.hasAttribute('data-vacia')).toBe(false);
  // Un valor puesto por código, sin evento, se recoge en el barrido.
  vacio.value = '2026-12-19';
  vi.advanceTimersByTime(500);
  expect(vacio.hasAttribute('data-vacia')).toBe(false);
  parar();
  vi.useRealTimers();
});

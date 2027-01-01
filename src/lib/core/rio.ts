/**
 * El dibujo de «El río del dinero»: qué corrientes hay y por dónde pasa cada una. Puro.
 *
 * Las corrientes son las mismas todo el año y en el mismo orden, aunque un mes no lleven
 * nada: así, al reproducirlo, crecen y menguan en su sitio en vez de saltar.
 */
import type { Corriente, MesDeRio } from './ipc/index.ts';

/** Ramas con nombre propio; las demás van juntas en «lo demás». */
export const RAMAS_PROPIAS = 8;
export const FUENTES_PROPIAS = 4;
export const RESTO = 'resto';
export const QUEDA = 'queda';
export const AHORROS = 'ahorros';

export interface Cauce {
  readonly clave: string;
  readonly nombre: string;
  readonly icono: string;
}

/** Las corrientes de todo un año, de la más ancha a la más fina. */
export function cauces(listas: readonly (readonly Corriente[])[], propias: number): Cauce[] {
  const total = new Map<string, Corriente>();
  for (const c of listas.flat()) {
    const antes = total.get(c.clave)?.montoMinor ?? 0;
    total.set(c.clave, { ...c, montoMinor: antes + c.montoMinor });
  }
  const orden = [...total.values()].sort(
    (a, b) => b.montoMinor - a.montoMinor || (a.clave < b.clave ? -1 : 1)
  );
  // Una sola de sobra se enseña con su nombre: «lo demás» no diría nada más.
  const caben = orden.length === propias + 1 ? orden.length : propias;
  const v: Cauce[] = orden
    .slice(0, caben)
    .map(({ clave, nombre, icono }) => ({ clave, nombre, icono }));
  if (orden.length > caben) v.push({ clave: RESTO, nombre: '', icono: 'otros' });
  return v;
}

/** Cuánto lleva cada cauce en unos meses; lo que no tiene cauce propio va al resto. */
export function caudales(
  orden: readonly Cauce[],
  listas: readonly (readonly Corriente[])[]
): number[] {
  const sitio = new Map(orden.map((c, i) => [c.clave, i]));
  const v = orden.map(() => 0);
  for (const c of listas.flat()) {
    const i = sitio.get(c.clave) ?? sitio.get(RESTO);
    if (i !== undefined) v[i] = (v[i] ?? 0) + c.montoMinor;
  }
  return v;
}

export interface Reparto {
  /** Lo que lleva cada fuente; la última es lo que se tomó de los ahorros. */
  readonly fuentes: readonly number[];
  /** Lo que lleva cada rama; la última es lo que quedó. */
  readonly ramas: readonly number[];
  readonly entra: number;
  readonly sale: number;
}

const suma = (v: readonly number[]): number => v.reduce((s, x) => s + x, 0);

/** Cuadra los dos lados: lo que sobra queda, y lo que falta sale de lo que se tenía. */
export function repartir(
  fuentes: readonly Cauce[],
  ramas: readonly Cauce[],
  meses: readonly MesDeRio[]
): Reparto {
  const f = caudales(
    fuentes,
    meses.map((m) => m.entradas)
  );
  const r = caudales(
    ramas,
    meses.map((m) => m.ramas)
  );
  const [entra, sale] = [suma(f), suma(r)];
  return {
    fuentes: [...f, Math.max(0, sale - entra)],
    ramas: [...r, Math.max(0, entra - sale)],
    entra,
    sale
  };
}

export interface Banda {
  /** Alto de la corriente en la orilla. */
  readonly grueso: number;
  /** Centro en la orilla, donde va el rótulo. */
  readonly centro: number;
  /** Donde se junta con el cauce principal. */
  readonly tronco: number;
}

/** Hueco mínimo de cada corriente en la orilla, para que quepa su rótulo. */
export const HUECO = 44;

/** Coloca unas corrientes de arriba abajo y las junta en el centro. */
export function bandas(montos: readonly number[], escala: number, alto: number): Banda[] {
  const huecos = montos.map((m) => (m > 0 ? Math.max(m * escala, HUECO - 8) + 8 : 0));
  let orilla = (alto - suma(huecos)) / 2;
  let tronco = (alto - suma(montos) * escala) / 2;
  return montos.map((m, i) => {
    const grueso = m * escala;
    const banda = {
      grueso,
      centro: orilla + (huecos[i] ?? 0) / 2,
      tronco: tronco + grueso / 2
    };
    orilla += huecos[i] ?? 0;
    tronco += grueso;
    return banda;
  });
}

/** El contorno de una corriente entre dos orillas, con las curvas de un río. */
export function cinta(x1: number, y1: number, x2: number, y2: number, grueso: number): string {
  const g = Math.max(1, grueso) / 2;
  const m = (x1 + x2) / 2;
  const n = (v: number) => v.toFixed(1);
  return (
    `M${n(x1)} ${n(y1 - g)}C${n(m)} ${n(y1 - g)} ${n(m)} ${n(y2 - g)} ${n(x2)} ${n(y2 - g)}` +
    `L${n(x2)} ${n(y2 + g)}C${n(m)} ${n(y2 + g)} ${n(m)} ${n(y1 + g)} ${n(x1)} ${n(y1 + g)}Z`
  );
}

/** El hilo del agua por el centro de una corriente. */
export function hilo(x1: number, y1: number, x2: number, y2: number): string {
  const m = ((x1 + x2) / 2).toFixed(1);
  return `M${x1.toFixed(1)} ${y1.toFixed(1)}C${m} ${y1.toFixed(1)} ${m} ${y2.toFixed(1)} ${x2.toFixed(1)} ${y2.toFixed(1)}`;
}

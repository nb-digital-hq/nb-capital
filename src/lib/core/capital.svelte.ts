/**
 * Lecturas que comparten varias vistas de Capital: perfil, cuentas, categorías y
 * bolsillos. Se piden una vez por cambio confirmado, no una por vista.
 */
import { untrack } from 'svelte';
import { cambios } from './cambios.svelte';
import { bolsillosListar, categoriasListar, cuentasListar } from './ipc/capital';
import type { Bolsillo, Categoria, Cuenta } from './ipc/index';
import { Recurso } from './recurso.svelte';
import { resumen } from './resumen.svelte';

export const cuentas = new Recurso<Cuenta[]>();
export const categorias = new Recurso<Categoria[]>();
export const bolsillos = new Recurso<Bolsillo[]>();

let version = -1;

/** Llamar desde un `$effect` de la vista: recarga lo compartido tras cada escritura. */
export function seguirCompartidos(): void {
  const v = cambios.version;
  if (v === version) return;
  version = v;
  untrack(() => {
    void cuentas.cargar(() => cuentasListar(false));
    void categorias.cargar(categoriasListar);
    void bolsillos.cargar(bolsillosListar);
  });
}

/** La moneda principal del perfil. */
export function monedaBase(): string {
  return resumen.datos?.perfil?.moneda ?? 'COP';
}

export const MONEDAS = [
  'COP',
  'USD',
  'EUR',
  'MXN',
  'BRL',
  'ARS',
  'CLP',
  'PEN',
  'UYU',
  'GTQ',
  'CRC',
  'DOP'
] as const;

export function nombreCuenta(id: number | null | undefined): string {
  return cuentas.datos?.find((c) => c.id === id)?.nombre ?? '';
}

export function categoria(id: number | null | undefined): Categoria | undefined {
  return categorias.datos?.find((c) => c.id === id);
}

/** Hoy en `AAAA-MM-DD`, en la zona del equipo. */
export function hoyClave(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

/** `2026-12-05` → fecha corta en el idioma de la interfaz. */
export function fechaCorta(clave: string | null | undefined, locale?: string): string {
  if (!clave) return '—';
  const d = new Date(`${clave.slice(0, 10)}T12:00:00`);
  if (Number.isNaN(d.getTime())) return clave;
  return new Intl.DateTimeFormat(locale, {
    day: 'numeric',
    month: 'short',
    year: 'numeric'
  }).format(d);
}

/** `2026-12` → «dic 2026». */
export function mesCorto(clave: string, locale?: string): string {
  const d = new Date(`${clave}-15T12:00:00`);
  return Number.isNaN(d.getTime())
    ? clave
    : new Intl.DateTimeFormat(locale, { month: 'short', year: 'numeric' }).format(d);
}

/** Días entre hoy y una fecha (`AAAA-MM-DD`); negativo si ya pasó. */
export function diasHasta(clave: string): number {
  const hoy = new Date(`${hoyClave()}T12:00:00`).getTime();
  const otra = new Date(`${clave.slice(0, 10)}T12:00:00`).getTime();
  return Math.round((otra - hoy) / 86_400_000);
}

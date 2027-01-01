/**
 * Los textos de los módulos de NB Capital. Se cargan con las vistas que los usan,
 * nunca en el arranque.
 */
import { registrar } from '../idioma.svelte';
import { esCapital } from './es';

export type { TextosCapital } from './es';

export const tc = registrar(esCapital, {
  en: () => import('./en').then((m) => m.enCapital),
  pt: () => import('./pt').then((m) => m.ptCapital)
});

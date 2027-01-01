/**
 * Los comandos de NB Hub, la frecuencia de la copia y la foto de perfil.
 *
 * Viven aparte de `index.ts` para que el arranque no los pague: solo los cargan
 * las vistas que los usan, que ya llegan por importación diferida.
 */
import type {
  CambioFrecuenciaCopia,
  EstadoEnlaceHub,
  FrecuenciaCopia,
  Inspeccion,
  RevisionCopia
} from '#lib/bindings/index.ts';
import { call, escuchar } from './index.ts';

export type * from '#lib/bindings/index.ts';

// --- NB Hub y la frecuencia de la copia --------------------------------------------
export function hubEstado() {
  return call<EstadoEnlaceHub>('hub_estado');
}
export function hubResponder(id: string, permitir: boolean) {
  return call<void>('hub_responder', { id, permitir });
}
export function hubRevocar() {
  return call<void>('hub_revocar');
}
export function hubPermitirSolicitudes() {
  return call<void>('hub_permitir_solicitudes');
}
export function alCambiarHub(cada: () => void) {
  return escuchar<void>('hub:cambio', cada);
}
export function copiaFrecuenciaEstado() {
  return call<FrecuenciaCopia>('copia_frecuencia_estado');
}
export function copiaFrecuencia(dias: number, revision: RevisionCopia) {
  return call<CambioFrecuenciaCopia>('copia_frecuencia', { dias, revision });
}
export function alCambiarFrecuencia(cada: (f: FrecuenciaCopia | null) => void) {
  return escuchar<FrecuenciaCopia | null>('copia:frecuencia', cada);
}

/** La foto de perfil como `data:` URL, o `null` si no hay. */
export function perfilFoto() {
  return call<string | null>('perfil_foto');
}
/** Elige la foto de perfil con el selector nativo; `false` si se canceló. */
export function perfilFotoPoner(titulo: string) {
  return call<boolean>('perfil_foto_poner', { titulo });
}

// --- NB Hub 1.1: tablero, Spotlight, agenda y copias cifradas -------------------------
import type { EstadoSuite } from '#lib/bindings/index.ts';

export function suiteEstado() {
  return call<EstadoSuite>('suite_estado');
}
export function suiteFijar(publicar: boolean, montos: boolean) {
  return call<void>('suite_fijar', { publicar, montos });
}
export function suiteLlavePoner(frase: string) {
  return call<void>('suite_llave_poner', { frase });
}
export function suiteLlaveQuitar() {
  return call<void>('suite_llave_quitar');
}
export function suiteLlaveActivar(activo: boolean) {
  return call<void>('suite_llave_activar', { activo });
}
/** Respaldo manual: abre con la frase el `.nbbackup` elegido que la clave no abrió. */
export function copiaDescifrarFrase(frase: string) {
  return call<Inspeccion>('copia_descifrar_frase', { frase });
}
export function puenteMetasFijar(activo: boolean) {
  return call<void>('puente_metas_fijar', { activo });
}

import type { EstadoEntrada } from '#lib/bindings/index.ts';
export function puentesEntradaEstado() {
  return call<EstadoEntrada>('puentes_entrada_estado');
}
export function puenteEntradaFijar(puente: 'libros' | 'compra', activo: boolean) {
  return call<EstadoEntrada>('puente_entrada_fijar', { puente, activo });
}

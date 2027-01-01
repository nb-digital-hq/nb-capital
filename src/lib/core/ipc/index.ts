/** Acceso único y tipado a los comandos del runtime de NB Capital. */

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { ERROR_CODES } from '#lib/bindings/errorCodes.ts';
import type {
  Actualizacion,
  AjustesAvisos,
  Apariencia,
  Bienvenida,
  CambioPerfil,
  Conflicto,
  Eleccion,
  EstadoEnlace,
  FacturaQr,
  InformeDeSalud,
  Inspeccion,
  InvitacionEnlace,
  Perfil,
  PermisosRed,
  PoliticaDeRed,
  VistaPrevia
} from '#lib/bindings/index.ts';
import { COMANDOS_QUE_CAMBIAN, cambios } from '../cambios.svelte.ts';

export type * from '#lib/bindings/index.ts';

/** Un fallo sin código nunca revela su contenido, que puede incluir datos privados. */
export class ScError extends Error {
  readonly code: string;
  constructor(code: string) {
    super(code);
    this.name = 'ScError';
    this.code = code;
  }
}

export function aScError(causa: unknown): ScError {
  if (
    typeof causa === 'object' &&
    causa !== null &&
    'code' in causa &&
    typeof causa.code === 'string' &&
    (ERROR_CODES as readonly string[]).includes(causa.code)
  ) {
    return new ScError(causa.code);
  }
  return new ScError('INTERNAL');
}

export async function call<T>(comando: string, args?: Record<string, unknown>): Promise<T> {
  try {
    const resultado = await invoke<T>(comando, args);
    if (COMANDOS_QUE_CAMBIAN.has(comando)) cambios.avisar(comando === 'copia_restaurar');
    return resultado;
  } catch (causa) {
    throw aScError(causa);
  }
}

export async function mostrarVentanaPrincipal(): Promise<void> {
  try {
    await getCurrentWindow().show();
  } catch (causa) {
    throw aScError(causa);
  }
}

/** La pantalla completa de la ventana (F11); el gestor de ventanas también la cambia. */
export function fijarPantallaCompleta(activa: boolean): Promise<void> {
  return getCurrentWindow().setFullscreen(activa);
}

export function estaEnPantallaCompleta(): Promise<boolean> {
  return getCurrentWindow().isFullscreen();
}

export function escuchar<T>(evento: string, cada: (carga: T) => void): Promise<UnlistenFn> {
  return listen<T>(evento, (e) => cada(e.payload));
}

export function salud(): Promise<InformeDeSalud> {
  return call<InformeDeSalud>('salud');
}

export function arranqueEnSegundoPlano(): Promise<boolean> {
  return call<boolean>('arranque_en_segundo_plano');
}

export function registrarVentanaNoVisible(): Promise<void> {
  return call<void>('registrar_ventana_no_visible');
}

export function apariencia(): Promise<Apariencia> {
  return call<Apariencia>('apariencia');
}

export function guardarPreferencia(clave: string, valor: unknown): Promise<void> {
  return call<void>('guardar_preferencia', { clave, valor });
}

export function avisosAjustes(): Promise<AjustesAvisos> {
  return call<AjustesAvisos>('avisos_ajustes');
}

export function guardarAvisos(ajustes: AjustesAvisos): Promise<void> {
  return call<void>('guardar_avisos', { ajustes });
}

export function avisosPosponer(minutos: number): Promise<void> {
  return call<void>('avisos_posponer', { minutos });
}

export function politicaRed(): Promise<PoliticaDeRed> {
  return call<PoliticaDeRed>('politica_red');
}

export function cambiarPoliticaRed(politica: PoliticaDeRed): Promise<void> {
  return call<void>('cambiar_politica_red', { politica });
}

export function inicioConSistema(activar: boolean | null): Promise<boolean> {
  return call<boolean>('inicio_con_sistema', { activar });
}

export function actualizacionBuscar(): Promise<Actualizacion | null> {
  return call<Actualizacion | null>('actualizacion_buscar');
}

export function actualizacionInstalar(): Promise<void> {
  return call<void>('actualizacion_instalar');
}

export function perfil(): Promise<Perfil | null> {
  return call<Perfil | null>('perfil');
}

export function perfilBienvenida(respuestas: Bienvenida): Promise<void> {
  return call<void>('perfil_bienvenida', { respuestas });
}

/** Cambia solo lo indicado; lo que falta queda como está. */
export function perfilCambiar(cambio: Partial<CambioPerfil>): Promise<void> {
  const completo: CambioPerfil = {
    nombre: null,
    moneda: null,
    pais: null,
    diasDePago: null,
    mesesColchon: null,
    avisosDiscretos: null,
    ...cambio
  };
  return call<void>('perfil_cambiar', { cambio: completo });
}

export function copiaExportar(): Promise<boolean> {
  return call<boolean>('copia_exportar');
}

export function copiaElegir(): Promise<Inspeccion | null> {
  return call<Inspeccion | null>('copia_elegir');
}

export function copiaRestaurar(): Promise<Inspeccion> {
  return call<Inspeccion>('copia_restaurar');
}

/** Si el cortafuegos deja pasar al teléfono vinculado, sin pedir nada. */
export function redPermisos(): Promise<PermisosRed> {
  return call<PermisosRed>('red_permisos');
}

/** Pide al sistema que deje pasar al teléfono y devuelve cómo queda. */
export function redPermitir(): Promise<PermisosRed> {
  return call<PermisosRed>('red_permitir');
}

export function enlaceEstado(): Promise<EstadoEnlace> {
  return call<EstadoEnlace>('enlace_estado');
}

export function enlaceActivar(activar: boolean): Promise<EstadoEnlace> {
  return call<EstadoEnlace>('enlace_activar', { activar });
}

export function enlaceInvitar(): Promise<InvitacionEnlace> {
  return call<InvitacionEnlace>('enlace_invitar');
}

export function enlaceRevocar(nodo: string): Promise<void> {
  return call<void>('enlace_revocar', { nodo });
}

export function sincronizacionConflictos(): Promise<Conflicto[]> {
  return call<Conflicto[]>('sincronizacion_conflictos');
}

export function sincronizacionResolver(
  nodo: string,
  operacion: string,
  usarTelefono: boolean
): Promise<void> {
  return call<void>('sincronizacion_resolver', { nodo, operacion, usarTelefono });
}

// --- Capital: diálogos y red ------------------------------------------------

/** Elige un extracto y devuelve su vista previa; `null` si se canceló. */
export function importarElegir(titulo: string, cuenta: number): Promise<VistaPrevia | null> {
  return call<VistaPrevia | null>('importar_elegir', { titulo, cuenta });
}

/** Abre con su clave el PDF que la pidió (`PASSWORD_REQUIRED`). */
export function importarConClave(clave: string): Promise<VistaPrevia> {
  return call<VistaPrevia>('importar_con_clave', { clave });
}

export function importarConfirmar(elegidas: Array<Eleccion>): Promise<number> {
  return call<number>('importar_confirmar', { elegidas });
}

export function importarDescartar(): Promise<void> {
  return call<void>('importar_descartar');
}

export function facturaQrElegir(titulo: string): Promise<FacturaQr | null> {
  return call<FacturaQr | null>('factura_qr_elegir', { titulo });
}

export function ticketElegir(titulo: string): Promise<FacturaQr | null> {
  return call<FacturaQr | null>('ticket_elegir', { titulo });
}

export function facturaQrTexto(texto: string): Promise<FacturaQr | null> {
  return call<FacturaQr | null>('factura_qr_texto', { texto });
}

export function metaImagenPoner(titulo: string, id: number): Promise<boolean> {
  return call<boolean>('meta_imagen_poner', { titulo, id });
}

export function metaImagen(id: number): Promise<string | null> {
  return call<string | null>('meta_imagen', { id });
}

export function cuadernoReciboPdf(id: number, titulo: string, nombre: string): Promise<boolean> {
  return call<boolean>('cuaderno_recibo_pdf', { id, titulo, nombre });
}

export function cotizacionesActualizar(): Promise<number> {
  return call<number>('cotizaciones_actualizar');
}

export function tasasActualizar(): Promise<number> {
  return call<number>('tasas_actualizar');
}

import { COMANDOS_DE_DOMINIO_QUE_CAMBIAN } from './ipc/capitalCambios';

/** Invalida las lecturas después de una escritura confirmada por Rust. */
class Cambios {
  version = $state(0);
  restauraciones = $state(0);
  avisar(restauracion = false): void {
    if (restauracion) this.restauraciones += 1;
    this.version += 1;
  }
}
export const cambios = new Cambios();
export const COMANDOS_QUE_CAMBIAN: ReadonlySet<string> = new Set([
  'guardar_preferencia',
  'guardar_avisos',
  'perfil_bienvenida',
  'perfil_cambiar',
  'importar_confirmar',
  'meta_imagen_quitar',
  'cotizaciones_actualizar',
  'tasas_actualizar',
  'copia_frecuencia',
  'copia_restaurar',
  ...COMANDOS_DE_DOMINIO_QUE_CAMBIAN
]);

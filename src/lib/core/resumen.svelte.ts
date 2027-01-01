import { diaLocal } from './dia';
import { type Perfil, perfil } from './ipc/index';
import { Recurso } from './recurso.svelte';

/** Lo mínimo que el armazón necesita: si hay perfil y en qué día y hora se leyó. */
export interface Resumen {
  perfil: Perfil | null;
  dia: string;
  hora: number;
}

export const resumen = new Recurso<Resumen>();

export function actualizarResumen(): Promise<void> {
  return resumen.cargar(async () => {
    const ahora = new Date();
    return { perfil: await perfil(), dia: diaLocal(ahora), hora: ahora.getHours() };
  });
}

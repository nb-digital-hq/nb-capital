/**
 * La búsqueda de la barra superior: en NB Capital busca movimientos. Vive en
 * memoria: no introduce contenido personal en la dirección ni en el almacenamiento web.
 */
export const busquedaGlobal = $state({ consulta: '', revision: 0 });

/** Escritura en vivo: la vista de Movimientos abierta la sigue sin enviar. */
export function escribirBusqueda(valor: string): void {
  busquedaGlobal.consulta = valor.slice(0, 120);
}

/** Enviar la búsqueda: lleva a Movimientos con la consulta. */
export function buscar(consulta: string): boolean {
  const limpia = consulta.trim().slice(0, 120);
  if (!limpia) return false;
  busquedaGlobal.consulta = limpia;
  busquedaGlobal.revision += 1;
  return true;
}

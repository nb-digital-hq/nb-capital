/**
 * El catálogo de iconos de NB Capital.
 *
 * El mismo lenguaje visual que NB Books, para que las dos aplicaciones se lean
 * como una familia (ADR-008): rejilla de 24 con área segura de 2 a 22, trazo de
 * 1,5 con extremos y uniones redondeados, sin relleno y sin color propio. Los que
 * ya existen en NB Books se copian tal cual; los propios de Capital siguen sus
 * mismas medidas (círculos de r = 8,5 centrados, contenedores de 3,5 a 20,5).
 *
 * **Nunca hay emojis ni letras haciendo de icono.** La lista es cerrada: un icono
 * que falta obliga a decidir qué significa antes de dibujarlo.
 */

/** Nombre de un icono del catálogo. */
export type NombreDeIcono = keyof typeof ICONOS;

/** El contenido de cada `<svg>`, sin la etiqueta: la pone `Icon.svelte`. */
export const ICONOS = {
  abajo: '<path d="m5.5 8.75 6.5 6.5 6.5-6.5"/>',
  arriba: '<path d="m5.5 15.25 6.5-6.5 6.5 6.5"/>',
  advertencia: '<path d="M12 3.5 20.75 20.5H3.25z"/><path d="M12 10v4.25M12 17.5h.01"/>',
  ajustes:
    '<circle cx="12" cy="12" r="3.25"/><path d="M12 2.5v2.25M12 19.25v2.25M21.5 12h-2.25M4.75 12H2.5M18.72 5.28l-1.6 1.6M6.88 17.12l-1.6 1.6M18.72 18.72l-1.6-1.6M6.88 6.88l-1.6-1.6"/>',
  apariencia: '<circle cx="12" cy="12" r="8.5"/><path d="M12 3.5v17"/>',
  borrar:
    '<path d="M3.5 6.5h17M9.5 6.5V4.5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2"/><path d="m6 6.5 1.1 13.1a1.5 1.5 0 0 0 1.5 1.4h6.8a1.5 1.5 0 0 0 1.5-1.4L18 6.5"/><path d="M10.25 10.5v6.25M13.75 10.5v6.25"/>',
  buscar: '<circle cx="10.75" cy="10.75" r="6.75"/><path d="m15.55 15.55 4.95 4.95"/>',
  carpeta:
    '<path d="M3.5 6.5A1.5 1.5 0 0 1 5 5h4.25l2 2.5H19A1.5 1.5 0 0 1 20.5 9v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 18z"/>',
  cerrar: '<path d="m6.5 6.5 11 11M17.5 6.5l-11 11"/>',
  comprobado: '<path d="m3.5 12.5 5.5 5.5L20.5 6.5"/>',
  contraerBarra:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M9 3.5v17m7-12-3.5 3.5 3.5 3.5"/>',
  cuenta:
    '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="9.75" r="3"/><path d="M6.4 19.25a6.5 6.5 0 0 1 11.2 0"/>',
  derecha: '<path d="m8.75 5.5 6.5 6.5-6.5 6.5"/>',
  descargar:
    '<path d="M12 3.5v12"/><path d="m6.75 10.25 5.25 5.25 5.25-5.25"/><path d="M4.5 20.5h15"/>',
  editar:
    '<path d="M4.5 19.5h3.25l9.75-9.75-3.25-3.25L4.5 16.25z"/><path d="m14.25 6.5 3.25 3.25"/><path d="m16.75 4 3.25 3.25-2.5 2.5"/>',
  error: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.25M12 16h.01"/>',
  expandirBarra:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M9 3.5v17m4-12 3.5 3.5-3.5 3.5"/>',
  exportar:
    '<path d="M12 14V3.5M8 7.25l4-3.75 4 3.75"/><path d="M3.5 16.5v2.5a1.5 1.5 0 0 0 1.5 1.5h14a1.5 1.5 0 0 0 1.5-1.5v-2.5"/>',
  favorito:
    '<path d="M12 19.5S3.5 14.6 3.5 8.9A4.4 4.4 0 0 1 12 7.1a4.4 4.4 0 0 1 8.5 1.8c0 5.7-8.5 10.6-8.5 10.6Z"/>',
  idioma:
    '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17"/><path d="M12 3.5c2.4 2.6 3.7 5.4 3.7 8.5s-1.3 5.9-3.7 8.5c-2.4-2.6-3.7-5.4-3.7-8.5s1.3-5.9 3.7-8.5Z"/>',
  importar:
    '<path d="M12 3.5v10.5M8 10.25l4 4 4-4"/><path d="M3.5 16.5v2.5a1.5 1.5 0 0 0 1.5 1.5h14a1.5 1.5 0 0 0 1.5-1.5v-2.5"/>',
  informacion: '<circle cx="12" cy="12" r="8.5"/><path d="M12 11.25v5.25M12 8h.01"/>',
  inicio:
    '<path d="M3.5 11.2 12 4l8.5 7.2"/><path d="M5.75 9.9V19a1.5 1.5 0 0 0 1.5 1.5h9.5a1.5 1.5 0 0 0 1.5-1.5V9.9"/><path d="M9.75 20.5v-5.75h4.5v5.75"/>',
  izquierda: '<path d="m15.25 5.5-6.5 6.5 6.5 6.5"/>',
  lista:
    '<path d="M8.5 6.5h12M8.5 12h12M8.5 17.5h12"/><path d="M3.5 6.5h1.25M3.5 12h1.25M3.5 17.5h1.25"/>',
  marcador: '<path d="M6.5 3.5h11v17l-5.5-4.5-5.5 4.5z"/>',
  mas: '<path d="M12 3.5v17M3.5 12h17"/>',
  repetidos:
    '<rect x="8.5" y="8.5" width="12" height="12" rx="2"/><path d="M15.5 8.5v-3a2 2 0 0 0-2-2h-8a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h3"/>',
  ojo: '<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.75"/>',
  ojoCerrado:
    '<path d="M9.6 5.8A9 9 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a16 16 0 0 1-2.7 3.4M6.3 7.4A15.6 15.6 0 0 0 2.5 12S6 18.5 12 18.5a9.3 9.3 0 0 0 4.2-1M3.5 3.5l17 17"/>',
  menos: '<path d="M3.5 12h17"/>',
  masHorizontal:
    '<circle cx="12" cy="12" r="1.5"/><circle cx="5" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>',
  menu: '<path d="M3.5 7h17M3.5 12h17M3.5 17h17"/>',
  metas:
    '<circle cx="12" cy="12" r="8.5"/><circle cx="12" cy="12" r="4.5"/><path d="M12 11.75h.01"/>',
  nota: '<path d="M4.5 4.5h15v9.75l-5.25 5.25H4.5z"/><path d="M19.5 14.25h-5.25v5.25"/><path d="M8.5 9.5h7"/>',
  pantallaCompleta: '<path d="M3.5 8.5v-5h5M20.5 8.5v-5h-5M3.5 15.5v5h5M20.5 15.5v5h-5"/>',
  pausa: '<path d="M9 4.5v15M15 4.5v15"/>',
  privacidad:
    '<path d="M12 3.5 5 6.25v6.15c0 4.2 2.9 7.35 7 8.6 4.1-1.25 7-4.4 7-8.6V6.25z"/><path d="m9.25 12.25 2 2 3.5-3.75"/>',
  qr: '<path d="M3.5 3.5h6v6h-6zm11 0h6v6h-6zm-11 11h6v6h-6zm10-1h3v3h-3zm6 0h1v3m-7 3v1h3m3-1h1v1h-1z"/><path d="M6.5 6.5h.01m11 0h.01m-11 11h.01"/>',
  red: '<path d="M12 18.75h.01"/><path d="M8.5 15.5a5 5 0 0 1 7 0"/><path d="M5.25 11.75a10 10 0 0 1 13.5 0"/>',
  reintentar: '<path d="M20.5 12a8.5 8.5 0 1 1-2.9-6.4"/><path d="M20.5 3.5v5.25h-5.25"/>',
  reloj: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
  salirPantallaCompleta: '<path d="M8.5 3.5v5h-5M15.5 3.5v5h5M8.5 20.5v-5h-5M15.5 20.5v-5h5"/>',
  tablero:
    '<rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M7.75 7.5v8M12 7.5v4.5M16.25 7.5v10"/>',
  teclado:
    '<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M7 9h.01M12 9h.01M17 9h.01M7 12h.01M12 12h.01M17 12h.01M8 15h8"/>',
  telefono: '<rect x="6.5" y="2.5" width="11" height="19" rx="2"/><path d="M11 18.5h2"/>',
  tipografia:
    '<path d="M3.5 19 8.75 5.5 14 19M5.6 14.75h6.3"/><path d="M16.5 10.5h4M18.5 10.5V19"/>',
  cuerpo: '<path d="M7 4h10l3 16H4z"/><path d="M9 8a3 3 0 0 1 6 0M12 8l1-2"/>',
  cuidado:
    '<path d="M12 20S3 15 3 8a5 5 0 0 1 9-3 5 5 0 0 1 9 3c0 7-9 12-9 12Z"/><path d="M7 11h3l1-3 2 6 1-3h3"/>',
  bombilla:
    '<path d="M9 17.5h6M10 20.5h4"/><path d="M12 3.5a5.5 5.5 0 0 0-3.25 9.9c.5.38.75.97.75 1.6v.5h5v-.5c0-.63.25-1.22.75-1.6A5.5 5.5 0 0 0 12 3.5Z"/>',
  foto: '<rect x="3.5" y="5" width="17" height="14" rx="2"/><circle cx="9" cy="10" r="1.75"/><path d="m3.5 17 5-4.5 3.5 3 3-2.5 5.5 4.5"/>',
  pdf: '<path d="M6.5 3.5h7.5l4.5 4.5v12.5h-12z"/><path d="M14 3.5V8h4.5M9 13h6M9 16.5h6"/>',
  nomina:
    '<rect x="3.5" y="6.5" width="17" height="11" rx="2"/><circle cx="12" cy="12" r="2.5"/><path d="M6.5 9.5h.01M17.5 14.5h.01"/>',
  maletin:
    '<rect x="3.5" y="7.5" width="17" height="12" rx="2"/><path d="M9 7.5v-2a1.5 1.5 0 0 1 1.5-1.5h3A1.5 1.5 0 0 1 15 5.5v2M3.5 12.5h17"/>',
  etiqueta:
    '<path d="M3.5 12.4V4.5a1 1 0 0 1 1-1h7.9l8.1 8.1-8.9 8.9z"/><circle cx="8" cy="8" r="1.25"/>',
  porcentaje:
    '<path d="m5.5 18.5 13-13"/><circle cx="7.25" cy="7.25" r="2.25"/><circle cx="16.75" cy="16.75" r="2.25"/>',
  regalo:
    '<rect x="3.5" y="8.5" width="17" height="4" rx="1"/><path d="M5 12.5v8h14v-8M12 8.5v12M12 8.5c-1-3-5-4.5-5-1.5 0 1.5 2.5 1.5 5 1.5ZM12 8.5c1-3 5-4.5 5-1.5 0 1.5-2.5 1.5-5 1.5Z"/>',
  carrito:
    '<path d="M3.5 4.5h2.25l2.25 11h10.5l2-8H6.9"/><circle cx="9.5" cy="19" r="1.25"/><circle cx="17" cy="19" r="1.25"/>',
  cubiertos:
    '<path d="M7 3.5v17M4.5 3.5v5a2.5 2.5 0 0 0 5 0v-5M17 20.5v-17c-2.25 1-3.5 3.5-3.5 7.5h3.5"/>',
  senal: '<path d="M5.5 20.5v-4M10 20.5v-8M14.5 20.5v-12M19 20.5v-17"/>',
  bus: '<rect x="4.5" y="3.5" width="15" height="14" rx="2"/><path d="M4.5 11h15M7.5 17.5v3M16.5 17.5v3M8 14.5h.01M16 14.5h.01"/>',
  carro:
    '<path d="M3.5 16.5v-4l2-5a1.5 1.5 0 0 1 1.4-1h10.2a1.5 1.5 0 0 1 1.4 1l2 5v4z"/><path d="M3.5 12.5h17M6.5 16.5v2M17.5 16.5v2"/><circle cx="7.5" cy="14.5" r=".5"/><circle cx="16.5" cy="14.5" r=".5"/>',
  corazon:
    '<path d="M12 19.5s-7.5-4.5-7.5-9.75A4 4 0 0 1 12 7.5a4 4 0 0 1 7.5 2.25C19.5 15 12 19.5 12 19.5Z"/>',
  birrete:
    '<path d="m2.5 9 9.5-4.5L21.5 9 12 13.5z"/><path d="M6.5 11v4.5c0 1.5 2.5 3 5.5 3s5.5-1.5 5.5-3V11M21.5 9v5"/>',
  camisa: '<path d="m8.5 3.5-5 3 2 4 2-1v11h9v-11l2 1 2-4-5-3a3.5 3.5 0 0 1-7 0Z"/>',
  boleto:
    '<path d="M3.5 7.5a1 1 0 0 1 1-1h15a1 1 0 0 1 1 1v2.5a2 2 0 0 0 0 4v2.5a1 1 0 0 1-1 1h-15a1 1 0 0 1-1-1V14a2 2 0 0 0 0-4z"/><path d="M14 6.5v11" stroke-dasharray="1.5 2"/>',
  huella:
    '<circle cx="7" cy="9.5" r="1.75"/><circle cx="10.5" cy="5.75" r="1.75"/><circle cx="14.5" cy="5.75" r="1.75"/><circle cx="18" cy="9.5" r="1.75"/><path d="M8.5 17.5c0-2.5 1.75-5 4-5s4 2.5 4 5a2.5 2.5 0 0 1-4 1.5 2.5 2.5 0 0 1-4-1.5Z"/>',
  documento: '<path d="M6.5 3.5h7.5l4.5 4.5v12.5h-12z"/><path d="M14 3.5V8h4.5M9 12.5h6M9 16h6"/>',
  otros:
    '<circle cx="6" cy="12" r="1.25"/><circle cx="12" cy="12" r="1.25"/><circle cx="18" cy="12" r="1.25"/>',
  billetera:
    '<path d="M4.5 7.5h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a1.5 1.5 0 0 1-1.5-1.5V6a1.5 1.5 0 0 1 1.5-1.5h11v3"/><path d="M16.5 13.5h.01"/>',
  banco: '<path d="M3.5 9.5 12 4.5l8.5 5zM5.5 9.5v8M10 9.5v8M14 9.5v8M18.5 9.5v8M3.5 20h17"/>',
  tarjeta:
    '<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M3.5 9.75h17M7 14.75h4"/>',
  sobre: '<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="m3.5 7.5 8.5 6 8.5-6"/>',
  deuda: '<circle cx="12" cy="12" r="8.5"/><path d="M8.5 12h7"/>',
  tendencia: '<path d="m3.5 16.5 5.5-5.5 4 4 7.5-7.5"/><path d="M15.5 7.5h5v5"/>',
  cuaderno:
    '<path d="M6.5 3.5h11a1.5 1.5 0 0 1 1.5 1.5v14a1.5 1.5 0 0 1-1.5 1.5h-11z"/><path d="M6.5 3.5v17M4.5 7.5h4M4.5 12h4M4.5 16.5h4M11 8h5M11 11.5h5"/>',
  grupo:
    '<circle cx="9" cy="8.5" r="3"/><path d="M3.5 19.5a5.5 5.5 0 0 1 11 0"/><circle cx="16.5" cy="9.5" r="2.5"/><path d="M15.5 14.25a4.5 4.5 0 0 1 5 4.75"/>',
  repetir:
    '<path d="M4.5 11.5V10a3.5 3.5 0 0 1 3.5-3.5h11.5"/><path d="m16.5 3.5 3 3-3 3M19.5 12.5V14a3.5 3.5 0 0 1-3.5 3.5H4.5"/><path d="m7.5 20.5-3-3 3-3"/>',
  calculadora:
    '<rect x="5.5" y="3.5" width="13" height="17" rx="2"/><path d="M8.5 7h7v2.5h-7zM8.5 13h.01M12 13h.01M15.5 13h.01M8.5 16.5h.01M12 16.5h.01M15.5 16.5h.01"/>',
  destello: '<path d="M12 3.5 13.9 10.1 20.5 12l-6.6 1.9L12 20.5l-1.9-6.6L3.5 12l6.6-1.9z"/>',
  casa: '<path d="M3.5 11 12 4l8.5 7"/><path d="M5.5 9.5v10h13v-10M10 19.5v-5h4v5"/>',
  semaforo:
    '<rect x="7.5" y="2.5" width="9" height="19" rx="3"/><circle cx="12" cy="7" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="12" cy="17" r="1.5"/>',
  transferir: '<path d="M4.5 8.5h15M15.5 4.5l4 4-4 4M19.5 15.5h-15M8.5 11.5l-4 4 4 4"/>',
  moneda:
    '<circle cx="12" cy="12" r="8.5"/><path d="M14.75 8.75c-.5-.75-1.5-1.25-2.75-1.25-1.5 0-2.75.75-2.75 2s1.25 1.75 2.75 2 2.75.75 2.75 2-1.25 2-2.75 2c-1.25 0-2.25-.5-2.75-1.25M12 5.5v2M12 16.5v2"/>',
  recibo:
    '<path d="M5.5 3.5h13v17l-2.25-1.5-2.25 1.5-2-1.5-2 1.5-2.25-1.5-2.25 1.5z"/><path d="M8.5 8h7M8.5 11.5h7M8.5 15h4"/>',
  // Los de las experiencias.
  futuro:
    '<path d="M3.5 17.5 8 13l3.25 2.5"/><path d="m13.5 13.25 1.25-1.25M16.5 10.25 17.75 9"/><circle cx="19.75" cy="6.5" r="1.25"/>',
  pausar: '<path d="M8 5v14M16 5v14"/>',
  reproducir: '<path d="M7 4.5v15l12-7.5z"/>',
  rio: '<path d="M3.5 8.5c6 0 6-4 17-4M3.5 12h17M3.5 15.5c6 0 6 4 17 4"/>',
  cierre:
    '<rect x="3.5" y="5" width="17" height="15.5" rx="2"/><path d="M3.5 9.5h17M8 3v3.5M16 3v3.5"/><path d="m9 15 2.25 2.25L15.5 13"/>',
  tienda:
    '<path d="M4.5 11v8A1.5 1.5 0 0 0 6 20.5h12a1.5 1.5 0 0 0 1.5-1.5v-8"/><path d="M5 3.5h14l1.5 4.75a2.85 2.85 0 0 1-5.67.35 2.85 2.85 0 0 1-5.66 0 2.85 2.85 0 0 1-5.67-.35z"/><path d="M9.75 20.5v-5.25h4.5v5.25"/>',
  bebe: '<circle cx="12" cy="12.5" r="8"/><path d="M12 4.5c-.25 2.25 2.5 2.5 2.75.5"/><path d="M9 12h.01M15 12h.01"/><path d="M9.5 15.5a3.6 3.6 0 0 0 5 0"/>',
  avion:
    '<path d="M12 3c1 0 1.5 1.25 1.5 2.75V9.5l7 4v2l-7-2v4l2 1.5V21L12 20l-3.5 1v-2l2-1.5v-4l-7 2v-2l7-4V5.75C10.5 4.25 11 3 12 3z"/>',
  tijeras:
    '<circle cx="6.5" cy="6.5" r="3"/><circle cx="6.5" cy="17.5" r="3"/><path d="M9 8.25 20 17.5M9 15.75 20 6.5"/>'
} as const;

/** El icono guardado en una categoría o un bolsillo; si esta versión no lo conoce, otro. */
export function iconoDe(
  nombre: string | null | undefined,
  alterno: NombreDeIcono = 'otros'
): NombreDeIcono {
  return nombre && Object.hasOwn(ICONOS, nombre) ? (nombre as NombreDeIcono) : alterno;
}

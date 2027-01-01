import { textos } from '#lib/i18n/index.ts';
import type { NombreDeIcono } from '#lib/ui/iconos.ts';

export interface Destino {
  readonly id: string;
  readonly ruta: string;
  readonly etiqueta: string;
  readonly icono: NombreDeIcono;
  readonly rutasHijas?: readonly string[];
}

export interface Seccion {
  readonly id: string;
  readonly etiqueta: string;
  readonly destinos: readonly Destino[];
}

function destino(
  id: string,
  ruta: string,
  clave: keyof typeof textos.nav,
  icono: NombreDeIcono,
  rutasHijas?: readonly string[]
): Destino {
  return {
    id,
    ruta,
    get etiqueta() {
      return String(textos.nav[clave]);
    },
    icono,
    rutasHijas
  };
}

/** Los espacios de trabajo agrupados en bloques, con Perfil y Ajustes anclados al pie. */
export const SECCIONES: readonly Seccion[] = [
  {
    id: 'dinero',
    get etiqueta() {
      return textos.nav.tuDinero;
    },
    destinos: [
      destino('panel', '/', 'panel', 'inicio', ['/wrapped']),
      destino('movimientos', '/movimientos', 'movimientos', 'lista'),
      destino('cuentas', '/cuentas', 'cuentas', 'banco'),
      destino('bolsillos', '/bolsillos', 'bolsillos', 'sobre')
    ]
  },
  {
    id: 'planea',
    get etiqueta() {
      return textos.nav.planea;
    },
    destinos: [
      destino('metas', '/metas', 'metas', 'metas'),
      destino('deudas', '/deudas', 'deudas', 'deuda'),
      destino('inversiones', '/inversiones', 'inversiones', 'tendencia')
    ]
  },
  {
    id: 'experiencias',
    get etiqueta() {
      return textos.nav.experiencias;
    },
    destinos: [
      destino('futuro', '/futuro', 'futuro', 'futuro'),
      destino('rio', '/rio', 'rio', 'rio'),
      destino('cierre', '/cierre', 'cierre', 'cierre')
    ]
  },
  {
    id: 'negocio',
    get etiqueta() {
      return textos.nav.negocio;
    },
    destinos: [
      destino('mostrador', '/mostrador', 'mostrador', 'tienda'),
      destino('cuaderno', '/cuaderno', 'cuaderno', 'cuaderno'),
      destino('grupos', '/grupos', 'grupos', 'grupo')
    ]
  },
  {
    id: 'herramientas',
    get etiqueta() {
      return textos.nav.herramientas;
    },
    destinos: [
      destino('suscripciones', '/suscripciones', 'suscripciones', 'repetir'),
      destino('laboratorio', '/laboratorio', 'laboratorio', 'calculadora')
    ]
  }
];

export const PERFIL: Destino = destino('perfil', '/perfil', 'perfil', 'cuenta');
export const AJUSTES: Destino = destino('ajustes', '/ajustes', 'ajustes', 'ajustes');

/** Rutas válidas fuera de la barra lateral principal. */
export const SECUNDARIOS: readonly Destino[] = [
  destino('wrapped', '/wrapped', 'wrapped', 'destello')
];

/** Todos los destinos, en el orden de la barra. */
export const DESTINOS: readonly Destino[] = [
  ...SECCIONES.flatMap((s) => s.destinos),
  ...SECUNDARIOS,
  PERFIL,
  AJUSTES
];

export function estaActivo(destino: Destino, ruta: string): boolean {
  if (destino.ruta === '/') {
    if (ruta === '/' || ruta === '') return true;
  } else if (ruta === destino.ruta || ruta.startsWith(`${destino.ruta}/`)) return true;
  return (destino.rutasHijas ?? []).some((hija) => ruta === hija || ruta.startsWith(`${hija}/`));
}

/** Solo se restaura una ruta propia conocida; nunca URLs ni rutas arbitrarias. */
export function rutaGuardadaValida(ruta: string | null): ruta is string {
  return DESTINOS.some((d) => d.ruta === ruta);
}

/** Tauri puede abrir con pathname vacío; solo se restaura desde esa raíz inicial. */
export function rutaDeArranque(actual: string, guardada: string | null): string | null {
  return (actual === '' || actual === '/') && rutaGuardadaValida(guardada) && guardada !== '/'
    ? guardada
    : null;
}

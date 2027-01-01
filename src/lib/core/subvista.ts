/**
 * Resolución de la subvista de un espacio (`?vista=` en la dirección).
 *
 * La dirección manda: un enlace como `/cuentas?vista=tarjetas` abre esa subvista al
 * instante. Sin parámetro, se recupera la última elegida en ese espacio; un valor
 * desconocido o manipulado nunca llega a la interfaz y cae en la subvista de fábrica.
 * Los alias conservan los enlaces de pestañas que se fundieron en otras.
 */
export function resolverSubvista<T extends string>(
  pedida: string | null | undefined,
  guardada: string | null | undefined,
  validas: readonly T[],
  defecto: T,
  alias: Readonly<Record<string, T>> = {}
): T {
  for (const candidata of [pedida, guardada]) {
    if (!candidata) continue;
    if ((validas as readonly string[]).includes(candidata)) return candidata as T;
    const destino = Object.hasOwn(alias, candidata) ? alias[candidata] : undefined;
    if (destino !== undefined) return destino;
  }
  return defecto;
}

/** Subvistas de cada espacio: la fuente común de las vistas y de la barra superior. */
export const SUBVISTAS = {
  cuentas: ['cuentas', 'tarjetas', 'cdts'],
  metas: ['tablero', 'deseos'],
  inversiones: ['portafolio', 'activos'],
  suscripciones: ['radar', 'mercado'],
  mostrador: ['vender', 'articulos', 'ventas', 'caja'],
  laboratorio: ['amortizacion', 'compuesto', 'abono', 'cdt', 'divisas'],
  perfil: ['dinero', 'categorias']
} as const;

/** Pestañas antiguas que ahora viven dentro de otra subvista. */
export const ALIAS_SUBVISTAS: Readonly<Record<keyof typeof SUBVISTAS, Record<string, string>>> = {
  cuentas: { productos: 'tarjetas' },
  metas: { semaforo: 'deseos' },
  inversiones: { arriendos: 'activos' },
  suscripciones: { supermercado: 'mercado' },
  mostrador: {},
  laboratorio: { monedas: 'divisas' },
  perfil: {}
};

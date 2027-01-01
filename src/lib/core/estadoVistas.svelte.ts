/**
 * Estado de navegación que sobrevive entre sesiones (`sc:estado-vistas`), igual que
 * `ns:estado-vistas` de NB Sound: la última vista, la sección de Ajustes y la pestaña
 * elegida en cada vista (la barra lateral compacta ya la guarda `apariencia`). Las búsquedas escritas no se
 * guardan: se abren limpias.
 *
 * Vive en el almacenamiento del webview, que es de este equipo. Si falta o está
 * dañado, se sigue con lo de fábrica.
 */

export const CLAVE_ESTADO_VISTAS = 'sc:estado-vistas';

export interface Guardado {
  seccionAjustes?: string;
  pestanas?: Record<string, string>;
  /** Desplazamiento vertical por vista (y por sección de Ajustes), en píxeles. */
  desplazamientos?: Record<string, number>;
}

const corto = (v: unknown, max = 60): v is string => typeof v === 'string' && v.length <= max;

const objeto = (v: unknown): v is Record<string, unknown> =>
  !!v && typeof v === 'object' && !Array.isArray(v);

function pestanas(v: unknown): Record<string, string> | undefined {
  if (!objeto(v)) return undefined;
  const p: Record<string, string> = {};
  for (const [k, val] of Object.entries(v).slice(0, 40)) if (corto(k, 40) && corto(val)) p[k] = val;
  return p;
}

const posicion = (val: unknown): val is number =>
  typeof val === 'number' && Number.isFinite(val) && val >= 0;

function desplazamientos(v: unknown): Record<string, number> | undefined {
  if (!objeto(v)) return undefined;
  const d: Record<string, number> = {};
  for (const [k, val] of Object.entries(v).slice(0, 60))
    if (corto(k, 60) && posicion(val)) d[k] = Math.min(Math.round(val), 1_000_000);
  return d;
}

export function analizar(crudo: string | null): Guardado {
  let v: unknown;
  try {
    v = JSON.parse(crudo ?? 'null');
  } catch {
    return {};
  }
  if (!objeto(v)) return {};
  const r: Guardado = {};
  if (corto(v.seccionAjustes, 40)) r.seccionAjustes = v.seccionAjustes;
  const p = pestanas(v.pestanas);
  if (p) r.pestanas = p;
  const d = desplazamientos(v.desplazamientos);
  if (d) r.desplazamientos = d;
  return r;
}

function almacen(): Storage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

class EstadoVistas {
  seccionAjustes = $state<string | undefined>(undefined);
  pestanas = $state<Record<string, string>>({});
  desplazamientos = $state<Record<string, number>>({});

  constructor() {
    const g = analizar(almacen()?.getItem(CLAVE_ESTADO_VISTAS) ?? null);
    this.seccionAjustes = g.seccionAjustes;
    this.pestanas = g.pestanas ?? {};
    this.desplazamientos = g.desplazamientos ?? {};
  }

  recordarDesplazamiento(clave: string, valor: number) {
    const v = Math.max(0, Math.round(valor));
    if (this.desplazamientos[clave] === v) return;
    this.desplazamientos = { ...this.desplazamientos, [clave]: v };
  }

  recordarPestana(vista: string, valor: string) {
    if (this.pestanas[vista] === valor) return;
    this.pestanas = { ...this.pestanas, [vista]: valor };
  }

  instantanea(): Guardado {
    return {
      seccionAjustes: this.seccionAjustes,
      pestanas: this.pestanas,
      desplazamientos: this.desplazamientos
    };
  }
}

export const estadoVistas = new EstadoVistas();

// Se escribe en cuanto cambia algo; sin almacenamiento se sigue sin recordar.
if (typeof window !== 'undefined') {
  $effect.root(() => {
    $effect(() => {
      const json = JSON.stringify(estadoVistas.instantanea());
      try {
        almacen()?.setItem(CLAVE_ESTADO_VISTAS, json);
      } catch {
        /* cuota o modo privado */
      }
    });
  });
}

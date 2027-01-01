/**
 * El estado de «Tu futuro»: la partida, las decisiones y qué se está mirando. Lo que se
 * arrastra cambia al instante en pantalla y se guarda en cuanto se deja quieto.
 */
import { untrack } from 'svelte';
import { mensajeError } from '#lib/i18n/errores.ts';
import {
  futuroBorrarDecision,
  futuroDecisiones,
  futuroGuardarDecision,
  futuroPartida
} from './ipc/capital';
import { aScError, type DecisionFutura, type PartidaFuturo } from './ipc/index';
import { notificar } from './notificaciones.svelte';
import { Recurso } from './recurso.svelte';

/** Lo que se espera sin cambios antes de guardar. */
const REPOSO_MS = 400;
export const DECISIONES_POR_PLAN = 12;

/** Si a la decisión no le falta nada de lo que su tipo necesita: las mismas reglas que en Rust. */
export function completa(d: DecisionFutura): boolean {
  switch (d.tipo) {
    case 'purchase':
      return (
        d.precioMinor > 0 &&
        d.inicialMinor <= d.precioMinor &&
        (d.meses > 0 || d.inicialMinor === d.precioMinor)
      );
    case 'pause':
      return d.meses > 0;
    case 'expense':
      return d.mensualMinor + d.unicoMinor > 0;
    case 'cut':
      return d.mensualMinor > 0;
    case 'prepay':
      return d.deuda !== null && d.mensualMinor + d.unicoMinor > 0;
    default:
      return true;
  }
}

export class Futuros {
  readonly partida = new Recurso<PartidaFuturo>();
  lista = $state.raw<DecisionFutura[]>([]);
  /** La última que se quitó, para poder devolverla. */
  quitada = $state.raw<DecisionFutura | null>(null);
  #esperando = new Map<number, ReturnType<typeof setTimeout>>();

  /** Vuelve a leer tras cada cambio, salvo lo que aún se está moviendo. */
  async leer(): Promise<void> {
    void this.partida.cargar(futuroPartida, 'partida');
    try {
      const lista = await futuroDecisiones();
      if (this.#esperando.size === 0) this.lista = lista;
    } catch (causa) {
      notificar.error(mensajeError(aScError(causa).code));
    }
  }

  del(plan: number): DecisionFutura[] {
    return this.lista.filter((d) => d.plan === plan);
  }

  async crear(d: DecisionFutura): Promise<number | null> {
    try {
      const id = await futuroGuardarDecision(d);
      this.lista = [...this.lista.filter((x) => x.id !== id), { ...d, id }];
      return id;
    } catch (causa) {
      notificar.error(mensajeError(aScError(causa).code));
      return null;
    }
  }

  cambiar(id: number, cambio: Partial<DecisionFutura>): void {
    this.lista = this.lista.map((d) => (d.id === id ? { ...d, ...cambio } : d));
    clearTimeout(this.#esperando.get(id));
    this.#esperando.set(
      id,
      setTimeout(() => void this.#guardar(id), REPOSO_MS)
    );
  }

  async #guardar(id: number): Promise<void> {
    clearTimeout(this.#esperando.get(id));
    const d = untrack(() => this.lista.find((x) => x.id === id));
    // Un campo a medio escribir espera: se guarda cuando vuelva a tener sentido.
    if (d && !completa(d)) return;
    this.#esperando.delete(id);
    if (!d) return;
    try {
      await futuroGuardarDecision(d);
    } catch (causa) {
      notificar.error(mensajeError(aScError(causa).code));
      void this.leer();
    }
  }

  async quitar(id: number): Promise<void> {
    const d = this.lista.find((x) => x.id === id);
    clearTimeout(this.#esperando.get(id));
    this.#esperando.delete(id);
    this.lista = this.lista.filter((x) => x.id !== id);
    try {
      await futuroBorrarDecision(id);
      this.quitada = d ?? null;
    } catch (causa) {
      notificar.error(mensajeError(aScError(causa).code));
      void this.leer();
    }
  }

  async deshacer(): Promise<void> {
    const d = this.quitada;
    this.quitada = null;
    if (d) await this.crear({ ...d, id: null });
  }

  /** Al salir de la vista: guarda lo que estaba esperando. */
  cerrar(): void {
    for (const id of this.#esperando.keys()) void this.#guardar(id);
    for (const reloj of this.#esperando.values()) clearTimeout(reloj);
    this.#esperando.clear();
  }
}

<!--
  @component
  De dónde sale la línea: lo que se gana, lo que se gasta, cuánto varía y cuánto rinde. Cada
  dato dice lo que marca la historia y se puede cambiar o devolver a ella.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { aBp, dinero, estimado } from '#lib/core/dinero.ts';
  import { futuroGuardarSupuestos } from '#lib/core/ipc/capital.ts';
  import { aScError, type PartidaFuturo, type SupuestosFuturo } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { mensajeError } from '#lib/i18n/errores.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '../Boton.svelte';
  import CampoDinero from '../capital/CampoDinero.svelte';

  let {
    partida,
    supuestos = $bindable()
  }: {
    partida: PartidaFuturo;
    /** Lo que se está escribiendo: la línea lo sigue antes de guardarse. */
    supuestos: SupuestosFuturo;
  } = $props();

  type Monto = 'ingresoMinor' | 'gastoMinor' | 'variacionMinor';
  const campos = $derived([
    { clave: 'ingresoMinor' as Monto, etiqueta: x.futuro.ingreso, historia: partida.ingresoMinor },
    { clave: 'gastoMinor' as Monto, etiqueta: x.futuro.gasto, historia: partida.gastoMinor },
    {
      clave: 'variacionMinor' as Monto,
      etiqueta: x.futuro.variacion,
      historia: estimado(partida.variacionMinor)
    }
  ]);
  const cuotas = $derived(partida.deudas.reduce((s, d) => s + d.cuotaMinor, 0));

  let reloj: ReturnType<typeof setTimeout> | undefined;
  async function guardar() {
    clearTimeout(reloj);
    reloj = undefined;
    try {
      await futuroGuardarSupuestos(untrack(() => $state.snapshot(supuestos)));
    } catch (causa) {
      notificar.error(mensajeError(aScError(causa).code));
    }
  }
  function cambiar(cambio: Partial<SupuestosFuturo>) {
    supuestos = { ...supuestos, ...cambio };
    clearTimeout(reloj);
    reloj = setTimeout(() => void guardar(), 500);
  }
  $effect(() => () => {
    if (reloj !== undefined) void guardar();
  });
</script>

<div class="supuestos">
  <p class="ayuda">
    {#if partida.mesesVistos > 0}{x.futuro.supuestosDe(partida.mesesVistos)}{/if}
    {x.futuro.supuestosSub}
  </p>
  {#each campos as c (c.clave)}
    <div class="campo">
      <CampoDinero
        etiqueta={c.etiqueta}
        moneda={partida.moneda}
        bind:valor={
          () => supuestos[c.clave] ?? c.historia,
          (v) => cambiar({ [c.clave]: v === null || v === c.historia ? null : v })
        }
      />
      {#if supuestos[c.clave] !== null && partida.mesesVistos > 0}
        <p class="ayuda fila-historia">
          <span>{x.futuro.tuHistoria(dinero(c.historia, partida.moneda))}</span>
          <Boton variante="texto" icono="reintentar" onclick={() => cambiar({ [c.clave]: null })}>
            <span>{x.futuro.volverHistoria}</span>
          </Boton>
        </p>
      {/if}
    </div>
  {/each}
  <label>
    {x.futuro.rendimiento}
    <input
      type="number"
      inputmode="decimal"
      min="0"
      max="100"
      step="0.1"
      value={supuestos.rendimientoBp / 100}
      oninput={(e) =>
        cambiar({
          rendimientoBp: Math.min(10_000, Math.max(0, aBp(e.currentTarget.valueAsNumber || 0)))
        })}
    />
  </label>
  {#if cuotas > 0}<p class="ayuda">{x.futuro.cuotasAparte(dinero(cuotas, partida.moneda))}</p>{/if}
  <p class="ayuda">{x.futuro.enDineroDeHoy}</p>
</div>

<style>
  .supuestos {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  p {
    margin: 0;
  }
  input {
    inline-size: 100%;
  }
  .fila-historia {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    margin-block-start: var(--sc-espacio-1);
  }
</style>

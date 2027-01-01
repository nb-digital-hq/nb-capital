<!--
  @component
  Los datos de una decisión. Cada campo mueve la línea mientras se escribe; no hay botón de
  guardar porque no hace falta.
-->
<script lang="ts">
  import { aBp, dinero, estimado } from '#lib/core/dinero.ts';
  import { cuotaFija } from '#lib/core/futuro.ts';
  import {
    mesesEntre,
    plantillaDe,
    type Plantilla,
    sumarMeses
  } from '#lib/core/futuro-decisiones.ts';
  import type { DecisionFutura, DeudaDePartida } from '#lib/core/ipc/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '../Boton.svelte';
  import CampoDinero from '../capital/CampoDinero.svelte';
  import Selector from '../capital/Selector.svelte';
  import Icon from '../Icon.svelte';

  let {
    decision: d,
    moneda,
    hoy,
    mesesMaximos,
    deudas,
    deEjemplo,
    oncambio,
    onquitar,
    onvolver
  }: {
    decision: DecisionFutura;
    moneda: string;
    hoy: string;
    mesesMaximos: number;
    deudas: readonly DeudaDePartida[];
    /** Recién soltada: sus cifras aún no son de la persona. */
    deEjemplo: boolean;
    oncambio: (cambio: Partial<DecisionFutura>) => void;
    onquitar: () => void;
    onvolver: () => void;
  } = $props();

  const plantilla = $derived(plantillaDe(d));
  const nombre = $derived(x.futuro.plantillas[plantilla.id as Plantilla]);
  const mes = $derived(Math.max(1, mesesEntre(hoy, d.empieza)));
  const fecha = $derived(
    new Intl.DateTimeFormat(localeActual(), { month: 'long', year: 'numeric' }).format(
      new Date(`${d.empieza}-15T12:00:00`)
    )
  );
  const mover = (a: number) =>
    oncambio({ empieza: sumarMeses(hoy, Math.min(mesesMaximos, Math.max(1, a))) });
  const financiado = $derived(d.precioMinor - d.inicialMinor);
  const cuota = $derived(estimado(cuotaFija(financiado, d.tasaEaBp, d.meses)));
  const entero = (e: Event, max: number) =>
    Math.min(
      max,
      Math.max(0, Math.trunc((e.currentTarget as HTMLInputElement).valueAsNumber || 0))
    );
</script>

{#snippet campoDinero(etiqueta: string, valor: number, clave: keyof DecisionFutura)}
  <CampoDinero {etiqueta} {moneda} bind:valor={() => valor, (v) => oncambio({ [clave]: v ?? 0 })} />
{/snippet}
{#snippet campoNumero(
  etiqueta: string,
  valor: number,
  max: number,
  guardar: (n: number) => void,
  paso = 1
)}
  <label>
    {etiqueta}
    <input
      type="number"
      inputmode="decimal"
      min="0"
      {max}
      step={paso}
      value={valor}
      oninput={(e) =>
        guardar(
          paso === 1
            ? entero(e, max)
            : Math.min(max, Math.max(0, e.currentTarget.valueAsNumber || 0))
        )}
    />
  </label>
{/snippet}

<div class="editor">
  <Boton variante="texto" icono="izquierda" class="volver" onclick={onvolver}>
    <span>{x.futuro.volver}</span>
  </Boton>
  <header>
    <span class="icono"><Icon nombre={plantilla.icono} tamano={24} /></span>
    <div>
      <h2>{d.titulo || nombre}</h2>
      <p class="ayuda">{x.futuro.dentroDe(mes)}</p>
    </div>
  </header>
  {#if deEjemplo}
    <p class="ejemplo"><Icon nombre="informacion" tamano={18} /><span>{x.futuro.ejemplo}</span></p>
  {/if}

  <div class="cuando" role="group" aria-label={x.futuro.empieza}>
    <Boton
      icono="izquierda"
      aria-label={x.futuro.antes}
      title={x.futuro.antes}
      deshabilitado={mes <= 1}
      onclick={() => mover(mes - 1)}
    />
    <span class="mes" aria-live="polite"><small>{x.futuro.empieza}</small>{fecha}</span>
    <Boton
      icono="derecha"
      aria-label={x.futuro.despues}
      title={x.futuro.despues}
      deshabilitado={mes >= mesesMaximos}
      onclick={() => mover(mes + 1)}
    />
  </div>

  {#if d.tipo === 'purchase'}
    {@render campoDinero(x.futuro.precio, d.precioMinor, 'precioMinor')}
    {@render campoDinero(x.futuro.inicial, d.inicialMinor, 'inicialMinor')}
    {#if financiado > 0}
      <div class="pareja">
        {@render campoNumero(x.futuro.plazo, d.meses, 360, (n) => oncambio({ meses: n }))}
        {@render campoNumero(
          x.futuro.tasa,
          d.tasaEaBp / 100,
          100,
          (n) => oncambio({ tasaEaBp: aBp(n) }),
          0.01
        )}
      </div>
      {#if d.meses > 0}
        <p class="resultado">{x.futuro.cuota(dinero(cuota, moneda), d.meses)}</p>
      {/if}
    {:else}
      <p class="resultado">{x.futuro.deContado}</p>
    {/if}
    {@render campoDinero(x.futuro.mantener, d.mensualMinor, 'mensualMinor')}
  {:else if d.tipo === 'job'}
    {@render campoDinero(x.futuro.ingresoNuevo, d.ingresoMinor, 'ingresoMinor')}
  {:else if d.tipo === 'pause'}
    {@render campoNumero(x.futuro.duracion, d.meses, 60, (n) => oncambio({ meses: n }))}
    {@render campoNumero(
      x.futuro.parte,
      d.parteBp / 100,
      100,
      (n) => oncambio({ parteBp: aBp(n) }),
      1
    )}
  {:else if d.tipo === 'expense'}
    {@render campoDinero(x.futuro.unico, d.unicoMinor, 'unicoMinor')}
    {@render campoDinero(x.futuro.alMes, d.mensualMinor, 'mensualMinor')}
    {#if d.mensualMinor > 0}
      {@render campoNumero(x.futuro.paraSiempre, d.meses, 360, (n) => oncambio({ meses: n }))}
    {/if}
  {:else if d.tipo === 'cut'}
    {@render campoDinero(x.futuro.recorte, d.mensualMinor, 'mensualMinor')}
  {:else if d.tipo === 'prepay'}
    <Selector
      etiqueta={x.futuro.deuda}
      opciones={deudas.map((o) => ({ valor: o.id, etiqueta: o.nombre }))}
      bind:valor={() => d.deuda ?? 0, (v) => oncambio({ deuda: v })}
    />
    {@render campoDinero(x.futuro.abonoUnico, d.unicoMinor, 'unicoMinor')}
    {@render campoDinero(x.futuro.abonoMensual, d.mensualMinor, 'mensualMinor')}
  {/if}

  <label>
    {x.futuro.nombre}
    <input
      type="text"
      maxlength="60"
      placeholder={nombre}
      value={d.titulo ?? ''}
      oninput={(e) => oncambio({ titulo: e.currentTarget.value || null })}
    />
  </label>
  <div class="pie">
    <label class="check">
      <input
        type="checkbox"
        checked={d.activa}
        onchange={(e) => oncambio({ activa: e.currentTarget.checked })}
      />
      <span>{x.futuro.activa}</span>
    </label>
    <Boton variante="peligro" icono="borrar" onclick={onquitar}>
      <span>{x.futuro.quitar}</span>
    </Boton>
  </div>
</div>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .editor > :global(.volver) {
    align-self: flex-start;
    margin: calc(var(--sc-espacio-2) * -1);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  h2,
  header p,
  .ejemplo,
  .resultado {
    margin: 0;
  }
  h2 {
    overflow-wrap: anywhere;
  }
  .icono {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: 3rem;
    block-size: 3rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .ejemplo {
    display: flex;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--sc-texto-sm);
  }
  .cuando {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-2);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-surface-container-high);
  }
  .mes {
    display: flex;
    flex-direction: column;
    text-align: center;
    font-weight: 700;
  }
  .mes small {
    font-size: var(--sc-texto-xs);
    font-weight: 500;
    color: var(--m3c-on-surface-variant);
  }
  .pareja {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr));
    gap: var(--sc-espacio-3);
    align-items: end;
  }
  .resultado {
    font-weight: 650;
  }
  .editor input[type='text'],
  .editor input[type='number'] {
    inline-size: 100%;
  }
  .pie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
</style>

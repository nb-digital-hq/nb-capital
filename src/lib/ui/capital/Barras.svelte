<!--
  @component
  Barras verticales simples para una serie de montos, con su tabla accesible.
-->
<script lang="ts">
  import { dinero } from '#lib/core/dinero.ts';

  let {
    valores,
    etiquetas,
    moneda,
    etiqueta
  }: {
    valores: readonly number[];
    etiquetas: readonly string[];
    moneda: string;
    etiqueta: string;
  } = $props();
  const ALTO = 140;
  const max = $derived(Math.max(1, ...valores));
  // El dibujo mide lo que su hueco: estirarlo deformaba los rótulos.
  let ancho = $state(320);
  const paso = $derived(ancho / Math.max(1, valores.length));
  const barra = $derived(Math.min(44, paso * 0.66));
  const cadaCuanto = $derived(Math.ceil(34 / paso));
</script>

<figure class="barras" bind:clientWidth={ancho}>
  <svg width={ancho} height={ALTO + 22} aria-hidden="true">
    {#each valores as v, i (i)}
      {@const h = (Math.max(0, v) / max) * ALTO}
      {@const centro = (i + 0.5) * paso}
      <rect x={centro - barra / 2} y={ALTO - h} width={barra} height={h} rx="3"
        ><title>{etiquetas[i]}: {dinero(v, moneda)}</title></rect
      >
      {#if i % cadaCuanto === 0}
        <text x={centro} y={ALTO + 17} text-anchor="middle">{etiquetas[i]}</text>
      {/if}
    {/each}
  </svg>
  <figcaption class="sr-only">{etiqueta}</figcaption>
</figure>
<table class="sr-only">
  <caption>{etiqueta}</caption>
  <tbody>
    {#each valores as v, i (i)}<tr
        ><th scope="row">{etiquetas[i]}</th><td>{dinero(v, moneda)}</td></tr
      >{/each}
  </tbody>
</table>

<style>
  .barras {
    margin: 0;
  }
  svg {
    display: block;
    max-inline-size: 100%;
  }
  rect {
    fill: var(--m3c-primary);
  }
  text {
    font-size: var(--sc-texto-xs);
    fill: var(--m3c-on-surface-variant);
  }
</style>

<!--
  @component
  Ingresos y gastos por mes en barras pareadas. Los valores también se leen en la
  tabla oculta, para lectores de pantalla.
-->
<script lang="ts">
  import type { Mes } from '#lib/core/ipc/index.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { mesesSeguidos } from '#lib/core/meses.ts';
  import { mesCorto } from '#lib/core/capital.svelte.ts';
  import { localeActual } from '#lib/i18n/index.ts';

  let {
    meses: conDatos,
    moneda,
    etiqueta,
    ingresos,
    gastos
  }: {
    meses: readonly Mes[];
    moneda: string;
    etiqueta: string;
    ingresos: string;
    gastos: string;
  } = $props();

  const meses = $derived(
    mesesSeguidos(conDatos, (mes) => ({ mes, ingresosMinor: 0, gastosMinor: 0 }))
  );
  const ALTO = 120;
  const max = $derived(Math.max(1, ...meses.flatMap((m) => [m.ingresosMinor, m.gastosMinor])));
  // El dibujo mide lo que su hueco: estirarlo deformaba los rótulos.
  let ancho = $state(320);
  const paso = $derived(ancho / Math.max(1, meses.length));
  const barra = $derived(Math.min(28, paso * 0.32));
  const cadaCuanto = $derived(Math.ceil(34 / paso));
  const rotulo = (mes: string) =>
    new Date(`${mes}-15T12:00:00`)
      .toLocaleDateString(localeActual(), { month: 'short' })
      .replace('.', '');
</script>

<figure class="grafico" bind:clientWidth={ancho}>
  <svg width={ancho} height={ALTO + 22} role="img" aria-label={etiqueta}>
    {#each meses as m, i (m.mes)}
      {@const hi = (m.ingresosMinor / max) * ALTO}
      {@const hg = (m.gastosMinor / max) * ALTO}
      {@const centro = (i + 0.5) * paso}
      <rect class="ingreso" x={centro - barra - 1} y={ALTO - hi} width={barra} height={hi} rx="3" />
      <rect class="gasto" x={centro + 1} y={ALTO - hg} width={barra} height={hg} rx="3" />
      {#if (meses.length - 1 - i) % cadaCuanto === 0}
        <text x={centro} y={ALTO + 17} text-anchor="middle">{rotulo(m.mes)}</text>
      {/if}
    {/each}
  </svg>
  <figcaption class="leyenda">
    <span><i class="muestra ingreso"></i>{ingresos}</span>
    <span><i class="muestra gasto"></i>{gastos}</span>
  </figcaption>
</figure>
<table class="sr-only">
  <caption>{etiqueta}</caption>
  <tbody>
    {#each meses as m (m.mes)}
      <tr>
        <th scope="row">{mesCorto(m.mes, localeActual())}</th>
        <td>{ingresos}: {dinero(m.ingresosMinor, moneda)}</td>
        <td>{gastos}: {dinero(m.gastosMinor, moneda)}</td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  .grafico {
    margin: 0;
  }
  svg {
    display: block;
    max-inline-size: 100%;
  }
  .ingreso {
    fill: var(--sc-ok);
  }
  .gasto {
    fill: var(--sc-serie-2);
  }
  text {
    font-size: var(--sc-texto-xs);
    fill: var(--m3c-on-surface-variant);
  }
  .leyenda {
    display: flex;
    gap: var(--sc-espacio-4);
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .leyenda span {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
  }
  .muestra {
    display: inline-block;
    inline-size: 0.6rem;
    block-size: 0.6rem;
    border-radius: 2px;
  }
  .muestra.ingreso {
    background: var(--sc-ok);
  }
  .muestra.gasto {
    background: var(--sc-serie-2);
  }
</style>

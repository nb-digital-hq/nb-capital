<!--
  @component
  Anillo de avance de 0 a 1 con una cifra en el centro (tasa de ahorro, avance de
  una meta). Misma pieza visual que los anillos del resto de la suite.
-->
<script lang="ts">
  let {
    valor,
    texto,
    unidad = '',
    etiqueta,
    tono = 'primario',
    serie
  }: {
    /** Proporción de 0 a 1. */
    valor: number;
    /** Lo que se lee en el centro. */
    texto: string;
    unidad?: string;
    etiqueta: string;
    tono?: 'primario' | 'ok' | 'aviso' | 'alerta';
    serie?: number;
  } = $props();
  const proporcion = $derived(Math.min(1, Math.max(0, Number.isFinite(valor) ? valor : 0)));
</script>

<div
  class="anillo"
  data-tono={tono}
  style:--anillo-color={serie ? `var(--sc-serie-${((serie - 1) % 6) + 1})` : undefined}
  role="progressbar"
  aria-label={etiqueta}
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={Math.round(proporcion * 100)}
  aria-valuetext={`${texto}${unidad ? ` ${unidad}` : ''}`}
>
  <svg viewBox="0 0 120 120" aria-hidden="true"
    ><circle class="pista" cx="60" cy="60" r="51" /><circle
      class="avance"
      cx="60"
      cy="60"
      r="51"
      pathLength="100"
      stroke-dasharray="100"
      stroke-dashoffset={100 - proporcion * 100}
    /></svg
  >
  <div class:largo={texto.length >= 5}>
    <strong>{texto}</strong>{#if unidad}<span>{unidad}</span>{/if}
  </div>
</div>

<style>
  .anillo {
    position: relative;
    inline-size: var(--anillo-tamano, 8rem);
    aspect-ratio: 1;
    flex-shrink: 0;
    color: var(--anillo-color, var(--m3c-primary));
  }
  .anillo[data-tono='ok'] {
    color: var(--sc-ok);
  }
  .anillo[data-tono='aviso'] {
    color: var(--sc-aviso);
  }
  .anillo[data-tono='alerta'] {
    color: var(--sc-alerta);
  }
  svg {
    display: block;
    inline-size: 100%;
    block-size: 100%;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 10;
  }
  .pista {
    stroke: color-mix(in srgb, var(--m3c-on-surface) 12%, transparent);
  }
  .avance {
    stroke: currentColor;
    stroke-linecap: round;
    transition: stroke-dashoffset var(--sc-duracion-media) var(--sc-curva);
  }
  .anillo > div {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: var(--m3c-on-surface);
  }
  strong {
    font-size: var(--anillo-texto, var(--sc-texto-2xl));
    font-weight: 650;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
  }
  .largo strong {
    font-size: calc(var(--anillo-texto, var(--sc-texto-2xl)) * 0.75);
  }
  span {
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
</style>

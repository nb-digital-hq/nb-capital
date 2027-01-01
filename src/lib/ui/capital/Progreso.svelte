<!--
  @component
  Una barra de avance de 0 a 1, con su rótulo para lectores de pantalla.
-->
<script lang="ts">
  let {
    valor,
    etiqueta,
    tono = 'primario',
    serie
  }: {
    valor: number;
    etiqueta: string;
    tono?: 'primario' | 'ok' | 'aviso' | 'alerta';
    /** Color de serie 1–6 para distinguir elementos de una lista; anula el tono. */
    serie?: number;
  } = $props();
  const pct = $derived(Math.max(0, Math.min(1, Number.isFinite(valor) ? valor : 0)));
</script>

<div
  class="progreso"
  data-tono={tono}
  style:--progreso-color={serie ? `var(--sc-serie-${((serie - 1) % 6) + 1})` : undefined}
  role="progressbar"
  aria-label={etiqueta}
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={Math.round(pct * 100)}
>
  <span style:inline-size="{pct * 100}%"></span>
</div>

<style>
  .progreso {
    block-size: 0.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }
  .progreso span {
    display: block;
    block-size: 100%;
    border-radius: inherit;
    background: var(--progreso-color, var(--m3c-primary));
    transition: inline-size var(--sc-duracion-media) var(--sc-curva);
  }
  .progreso[data-tono='ok'] span {
    background: var(--sc-ok);
  }
  .progreso[data-tono='aviso'] span {
    background: var(--sc-aviso);
  }
  .progreso[data-tono='alerta'] span {
    background: var(--sc-alerta);
  }
</style>

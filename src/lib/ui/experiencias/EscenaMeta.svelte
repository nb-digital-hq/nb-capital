<!--
  @component
  La ilustración de una meta: primero en gris, y se pinta de abajo arriba con lo ahorrado.
  Dibujo propio, con los colores del tema.
-->
<script lang="ts">
  let { escena, avance }: { escena: string; avance: number } = $props();
  const id = $props.id();
  const lleno = $derived(Math.max(0, Math.min(1, avance)));
</script>

{#snippet dibujo()}
  <rect class="cielo" width="208" height="120" />
  {#if escena === 'travel'}
    <circle class="c" cx="158" cy="34" r="16" />
    <path class="b" d="M0 92 44 46l26 27 20-19 46 50v16H0z" />
    <path class="a" d="M0 100c30-10 52-10 82 0s60 10 126-4v24H0z" />
    <path
      class="claro"
      d="m62 40 44-13c6-2 10 0 10 3s-3 5-8 7L74 48l-14 12-6 1 6-13-10 2-7-6 4-2 8 1z"
    />
  {:else if escena === 'home'}
    <circle class="c" cx="36" cy="32" r="13" />
    <path class="b" d="M0 98c40-14 78-14 110-6s66 4 98-6v34H0z" />
    <path class="claro" d="M72 56h66v46H72z" />
    <path class="a" d="M60 60 105 24l45 36-6 7-39-31-39 31z" />
    <path class="a" d="M97 76h17v26H97z" />
    <path class="c" d="M79 68h12v12H79zM120 68h12v12h-12z" />
    <circle class="a" cx="170" cy="72" r="16" /><path class="tronco" d="M167 78h6v24h-6z" />
  {:else if escena === 'car'}
    <circle class="c" cx="170" cy="32" r="14" />
    <path class="b" d="M0 84c44-26 74-22 108-8s66 10 100-6v50H0z" />
    <path class="tronco" d="M0 100h208v20H0z" />
    <path
      class="a"
      d="M44 78c2-5 6-7 12-8l12-16c3-4 6-6 11-6h34c6 0 9 2 13 6l15 15 19 4c7 2 9 5 9 11v9c0 3-2 5-5 5H48c-4 0-6-2-6-6z"
    />
    <path class="claro" d="m79 68 8-11c1-2 3-3 6-3h7v14zM107 54h7c4 0 6 1 8 3l11 11h-26z" />
    <g class="rueda"><circle cx="70" cy="99" r="11" /><circle cx="143" cy="99" r="11" /></g>
    <g class="c"><circle cx="70" cy="99" r="4.5" /><circle cx="143" cy="99" r="4.5" /></g>
  {:else if escena === 'study'}
    <path class="b" d="M0 96h208v24H0z" />
    <path
      class="claro"
      d="M104 44c-14-9-32-11-50-9v54c18-2 36 0 50 9 14-9 32-11 50-9V35c-18-2-36 0-50 9z"
    />
    <path class="tronco" d="M102 44h4v53h-4z" />
    <path
      class="a"
      d="M64 47c10-1 20 0 28 4v5c-8-4-18-5-28-4zM64 60c10-1 20 0 28 4v5c-8-4-18-5-28-4zM144 47c-10-1-20 0-28 4v5c8-4 18-5 28-4zM144 60c-10-1-20 0-28 4v5c8-4 18-5 28-4z"
    />
    <path class="a" d="m104 8 38 14-38 14-38-14z" /><path class="c" d="M137 23h4v17h-4z" /><circle
      class="c"
      cx="139"
      cy="42"
      r="4"
    />
  {:else if escena === 'tech'}
    <circle class="b" cx="104" cy="58" r="52" />
    <path class="a" d="M52 28c0-4 2-6 6-6h92c4 0 6 2 6 6v54H52z" />
    <path class="claro" d="M59 29h90v46H59z" />
    <path class="tronco" d="M38 82h132l-6 12c-1 2-3 3-6 3H50c-3 0-5-1-6-3z" />
    <path class="c" d="M68 62h12v7H68zM86 52h12v17H86zM104 44h12v25h-12zM122 36h12v33h-12z" />
  {:else if escena === 'family'}
    <circle class="c" cx="170" cy="30" r="13" />
    <path class="b" d="M0 94c50-18 120-18 208 0v26H0z" />
    <circle class="tronco" cx="80" cy="44" r="11" /><path
      class="a"
      d="M62 100V72c0-9 7-14 18-14s18 5 18 14v28z"
    />
    <circle class="tronco" cx="128" cy="46" r="11" /><path
      class="claro"
      d="M110 100V74c0-9 7-14 18-14s18 5 18 14v26z"
    />
    <circle class="tronco" cx="104" cy="69" r="8" /><path
      class="c"
      d="M92 104V88c0-6 5-9 12-9s12 3 12 9v16z"
    />
  {:else if escena === 'rainy'}
    <path class="b" d="M0 100h208v20H0z" />
    <path
      class="gota"
      d="M28 20v12M56 38v12M178 26v12M160 52v12M36 62v12M188 66v12M140 8v12M78 8v12"
    />
    <path
      class="a"
      d="M104 24c30 0 52 20 54 46-8-7-18-7-27 0-8-7-19-7-27 0-8-7-19-7-27 0-9-7-19-7-27 0 2-26 24-46 54-46z"
    />
    <path
      class="claro"
      d="M104 24c-14 8-24 26-27 46 8-7 19-7 27 0 8-7 19-7 27 0-3-20-13-38-27-46z"
    />
    <path class="mango" d="M104 18v74c0 6-3 9-8 9s-8-3-8-8" />
  {:else}
    <path class="b" d="M0 100h208v20H0z" />
    <path class="claro" d="M54 50h100v52H54z" />
    <path class="a" d="M50 26h108l8 26H42z" />
    <path class="claro" d="M76 26h14l-3 26H70zM118 26h14l6 26h-17z" />
    <path
      class="a"
      d="M42 52h20.7a10.35 9 0 0 1-20.7 0zM83.4 52h20.7a10.35 9 0 0 1-20.7 0zM124.8 52h20.7a10.35 9 0 0 1-20.7 0z"
    />
    <path
      class="c"
      d="M62.7 52h20.7a10.35 9 0 0 1-20.7 0zM104.1 52h20.7a10.35 9 0 0 1-20.7 0zM145.5 52H166a10.25 9 0 0 1-20.5 0z"
    />
    <path class="tronco" d="M118 70h24v32h-24z" /><path class="b" d="M64 70h42v20H64z" />
  {/if}
{/snippet}

<svg viewBox="0 0 208 120" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
  <defs>
    <clipPath id="{id}-pintado"
      ><rect
        class="nivel"
        width="208"
        height="120"
        style:transform="translateY({(1 - lleno) * 120}px)"
      /></clipPath
    >
  </defs>
  <g class="apagado">{@render dibujo()}</g>
  <g clip-path="url(#{id}-pintado)">{@render dibujo()}</g>
</svg>

<style>
  svg {
    display: block;
    inline-size: 100%;
    block-size: 100%;
  }
  .cielo {
    fill: color-mix(in srgb, var(--serie) 16%, var(--m3c-surface-container-high));
  }
  .a {
    fill: var(--serie);
  }
  .b {
    fill: color-mix(in srgb, var(--serie) 42%, var(--m3c-surface-container-high));
  }
  .c {
    fill: var(--m3c-tertiary);
  }
  .claro {
    fill: color-mix(in srgb, var(--serie) 8%, var(--m3c-surface-container-lowest));
  }
  /* De noche lo claro sigue siendo claro: una casa blanca, no un hueco. */
  :global(:root[data-esquema='oscuro']) .claro {
    fill: color-mix(in srgb, var(--serie) 22%, var(--m3c-on-surface));
  }
  :global(:root[data-esquema='oscuro']) .tronco,
  :global(:root[data-esquema='oscuro']) .rueda {
    fill: color-mix(in srgb, var(--serie) 30%, var(--m3c-surface-container-lowest));
  }
  .tronco,
  .rueda {
    fill: color-mix(in srgb, var(--serie) 45%, var(--m3c-on-surface));
  }
  .gota,
  .mango {
    fill: none;
    stroke: color-mix(in srgb, var(--serie) 55%, var(--m3c-on-surface));
    stroke-width: 4;
    stroke-linecap: round;
  }
  .gota {
    stroke: color-mix(in srgb, var(--serie) 55%, var(--m3c-surface-container-high));
  }
  .apagado {
    opacity: 0.4;
  }
  .nivel {
    transition: transform 700ms cubic-bezier(0.2, 0, 0, 1);
  }
  @media (prefers-reduced-motion: reduce) {
    .nivel {
      transition: none;
    }
  }
</style>

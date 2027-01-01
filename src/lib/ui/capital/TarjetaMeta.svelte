<!--
  @component
  Una meta en el tablero: imagen, avance, aporte sugerido e hitos. Se arrastra con
  el puntero o se mueve con las flechas del teclado.
-->
<script lang="ts">
  import { metaImagen } from '#lib/core/ipc/index.ts';
  import type { Meta } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { dinero, enPorciento, estimado } from '#lib/core/dinero.ts';
  import { fechaCorta } from '#lib/core/capital.svelte.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import EscenaMeta from '#lib/ui/experiencias/EscenaMeta.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Progreso from './Progreso.svelte';
  import Anillo from './Anillo.svelte';

  let {
    meta,
    onmover,
    onabrir
  }: { meta: Meta; onmover: (x: number, y: number, final: boolean) => void; onabrir: () => void } =
    $props();

  let imagen = $state<string | null>(null);
  $effect(() => {
    void cambios.version;
    if (meta.foto) {
      imagen = meta.foto;
      return;
    }
    if (!meta.tieneImagen) {
      imagen = null;
      return;
    }
    void metaImagen(meta.id)
      .then((d) => (imagen = d))
      .catch(() => (imagen = null));
  });

  let arrastre: {
    px: number;
    py: number;
    x: number;
    y: number;
    ancho: number;
    alto: number;
    movio: boolean;
  } | null = null;
  function bajar(e: PointerEvent) {
    const tablero = (e.currentTarget as HTMLElement).parentElement?.getBoundingClientRect();
    if (!tablero) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    arrastre = {
      px: e.clientX,
      py: e.clientY,
      x: meta.x,
      y: meta.y,
      ancho: tablero.width,
      alto: tablero.height,
      movio: false
    };
  }
  function mover(e: PointerEvent) {
    if (!arrastre) return;
    const dx = (e.clientX - arrastre.px) / arrastre.ancho;
    const dy = (e.clientY - arrastre.py) / arrastre.alto;
    if (Math.abs(e.clientX - arrastre.px) + Math.abs(e.clientY - arrastre.py) > 4)
      arrastre.movio = true;
    if (arrastre.movio) onmover(limitar(arrastre.x + dx), limitar(arrastre.y + dy), false);
  }
  function soltar() {
    if (!arrastre) return;
    const movio = arrastre.movio;
    arrastre = null;
    if (movio) onmover(meta.x, meta.y, true);
    else onabrir();
  }
  function teclado(e: KeyboardEvent) {
    const paso = e.shiftKey ? 0.1 : 0.02;
    const d: Record<string, [number, number]> = {
      ArrowLeft: [-paso, 0],
      ArrowRight: [paso, 0],
      ArrowUp: [0, -paso],
      ArrowDown: [0, paso]
    };
    const v = d[e.key];
    if (v) {
      e.preventDefault();
      onmover(limitar(meta.x + v[0]), limitar(meta.y + v[1]), true);
    } else if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onabrir();
    }
  }
  const limitar = (v: number) => Math.max(0, Math.min(1, v));
  const serie = $derived((meta.id % 6) + 1);
  const avance = $derived(meta.objetivoMinor > 0 ? meta.ahorradoMinor / meta.objetivoMinor : 0);
</script>

<div
  class="meta"
  class:lograda={meta.lograda}
  style:--serie={`var(--sc-serie-${serie})`}
  style:left="clamp(var(--ancho) / 2, {meta.x * 100}%, 100% - var(--ancho) / 2)"
  style:top="clamp(4.5rem, {meta.y * 100}%, calc(100% - 4.5rem))"
  role="button"
  tabindex="0"
  aria-label="{meta.titulo}. {tc.metas.moverConTeclado}"
  onpointerdown={bajar}
  onpointermove={mover}
  onpointerup={soltar}
  onpointercancel={() => (arrastre = null)}
  onkeydown={teclado}
>
  {#if imagen}<img src={imagen} alt="" draggable="false" />{:else if meta.escena}<div
      class="ilustrada"
    >
      <EscenaMeta escena={meta.escena} avance={meta.lograda ? 1 : avance} />
    </div>{:else}<div class="sin-imagen">
      {#if meta.lograda}<Icon nombre="comprobado" tamano={40} />{:else}<Anillo
          valor={avance}
          texto={enPorciento(Math.floor(Math.min(1, avance) * 100))}
          etiqueta={meta.titulo}
          {serie}
        />{/if}
    </div>{/if}
  <div class="cuerpo">
    <strong>{meta.titulo}</strong>
    {#if meta.lograda}
      <span class="insignia"><Icon nombre="comprobado" tamano={14} />{tc.metas.lograda}</span>
    {:else}
      {#if imagen || meta.escena}<Progreso valor={avance} etiqueta={meta.titulo} {serie} />{/if}
      <small class="cifra"
        >{dinero(meta.ahorradoMinor, meta.moneda, { compacto: true })} / {dinero(
          meta.objetivoMinor,
          meta.moneda,
          { compacto: true }
        )}</small
      >
      {#if meta.sinTasa}<small>{tc.comun.faltaTasa}</small>{/if}
      {#if meta.aporteSugeridoMinor}
        <small
          >{tc.metas.aporte(
            dinero(estimado(meta.aporteSugeridoMinor), meta.moneda),
            tc.metas.ritmoTexto[meta.ritmo as 'weekly' | 'monthly'] ?? ''
          )}</small
        >
      {/if}
      {#if meta.fechaLimite}<small>{fechaCorta(meta.fechaLimite, localeActual())}</small>{/if}
    {/if}
  </div>
</div>

<style>
  .meta {
    /* En un tablero estrecho encoge: tres metas en fila nunca se tocan. */
    --ancho: min(13rem, 30cqi);

    position: absolute;
    inline-size: var(--ancho);
    transform: translate(-50%, -50%);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    border: var(--nb-borde-tarjeta);
    box-shadow: var(--nb-sombra-tarjeta);
    overflow: hidden;
    cursor: grab;
    touch-action: none;
    user-select: none;
  }
  .meta:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 3px;
  }
  .meta:active {
    cursor: grabbing;
  }
  .lograda {
    opacity: 0.75;
  }
  img,
  .sin-imagen {
    display: block;
    inline-size: 100%;
    block-size: 7.5rem;
    object-fit: cover;
  }
  .ilustrada {
    block-size: 7.5rem;
    overflow: hidden;
  }
  .sin-imagen {
    display: grid;
    place-items: center;
    --anillo-tamano: 5.5rem;
    --anillo-texto: var(--sc-texto-lg);
    background:
      radial-gradient(
        circle at 30% 20%,
        color-mix(in srgb, var(--serie) 34%, transparent),
        transparent 70%
      ),
      color-mix(in srgb, var(--serie) 12%, var(--m3c-surface-container-high));
    color: var(--serie);
  }
  .meta {
    border-block-start: 3px solid var(--serie);
  }
  .cuerpo strong {
    font-size: var(--sc-texto-md, 1rem);
    line-height: 1.3;
  }
  .cuerpo {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-3);
  }
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .insignia {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    color: var(--sc-ok);
    font-size: var(--sc-texto-xs);
    font-weight: 650;
  }
</style>

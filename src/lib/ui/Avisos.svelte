<!--
  @component
  Los avisos se apilan dentro del borde inferior de la ventana.

  Viene de NB Books (`Notificaciones.svelte`), con su contrato: dos regiones,
  porque una confirmación espera a que el lector de pantalla termine y un fallo
  interrumpe; no roba el foco ni exige respuesta, y mientras el puntero está
  encima o el foco dentro la cuenta atrás se detiene.

  Con un diálogo modal abierto, lo de fuera queda debajo y no se puede tocar ni
  leer. Por eso los avisos se mudan al diálogo de encima, y vuelven al cerrarse.
-->
<script lang="ts">
  import type { ClaseDeNotificacion } from '#lib/core/notificaciones.ts';
  import { notificaciones } from '#lib/core/notificaciones.svelte.ts';
  import { textos } from '#lib/i18n/index.ts';

  import Icon from './Icon.svelte';
  import type { NombreDeIcono } from './iconos';

  const t = textos.avisos;

  const ICONO: Readonly<Record<ClaseDeNotificacion, NombreDeIcono>> = {
    exito: 'comprobado',
    error: 'error',
    informacion: 'informacion'
  };

  const lista = $derived(notificaciones.lista);
  const educadas = $derived(lista.filter((n) => n.clase !== 'error'));
  const urgentes = $derived(lista.filter((n) => n.clase === 'error'));

  let caja: HTMLElement;
  let casa: ParentNode | null = null;

  function colocar() {
    casa ??= caja.parentNode;
    const encima = (lista.length && [...document.querySelectorAll('dialog:modal')].at(-1)) || casa;
    if (encima && caja.parentNode !== encima) encima.append(caja);
    // La capa superior va por orden de llegada: se vuelve a abrir para quedar encima.
    if (caja.matches(':popover-open')) caja.hidePopover();
    caja.showPopover();
  }

  $effect(() => {
    // También sin avisos: la región tiene que existir antes que el primero, o no se lee.
    colocar();
    if (lista.length === 0) return;
    let modal = document.querySelectorAll('dialog:modal').length;
    // Un diálogo puede cerrarse, o salir de la página, con el aviso todavía dentro.
    const vigia = new MutationObserver(() => {
      const ahora = document.querySelectorAll('dialog:modal').length;
      if (caja.isConnected && ahora === modal) return;
      modal = ahora;
      colocar();
    });
    vigia.observe(document.body, { subtree: true, childList: true, attributeFilter: ['open'] });
    return () => vigia.disconnect();
  });
</script>

{#snippet pila(avisos: typeof lista, rol: 'status' | 'log', etiqueta: string)}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="pila"
    role={rol}
    aria-live={rol === 'log' ? 'assertive' : 'polite'}
    aria-label={etiqueta}
    onmouseenter={() => notificaciones.pausar(true)}
    onmouseleave={() => notificaciones.pausar(false)}
    onfocusin={() => notificaciones.pausar(true)}
    onfocusout={() => notificaciones.pausar(false)}
  >
    {#each avisos as aviso (aviso.id)}
      <div class="aviso" data-clase={aviso.clase}>
        <span class="icono" aria-hidden="true"
          ><Icon nombre={ICONO[aviso.clase]} tamano={18} /></span
        >
        <span class="texto">
          <span class="mensaje">
            {aviso.mensaje}
            {#if aviso.veces > 1}
              <span class="veces">{t.veces.replace('{n}', String(aviso.veces))}</span>
            {/if}
          </span>
          {#if aviso.detalle}
            <span class="detalle">{aviso.detalle}</span>
          {/if}
        </span>
        <button
          class="cerrar"
          type="button"
          aria-label={t.cerrar}
          onclick={() => notificaciones.cerrar(aviso.id)}
        >
          <Icon nombre="cerrar" tamano={14} />
        </button>
      </div>
    {/each}
  </div>
{/snippet}

<div class="avisos" popover="manual" bind:this={caja}>
  {@render pila(educadas, 'status', t.region)}
  {@render pila(urgentes, 'log', t.regionFallos)}
</div>

<style>
  /* Fijo respecto a la ventana; el espacio vacío no intercepta clics. */
  .avisos {
    position: fixed;
    inset: auto auto var(--sc-espacio-3) 50%;
    margin: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    overflow: visible;
    flex-direction: column;
    align-items: center;
    translate: -50% 0;
    gap: var(--sc-espacio-2);
    max-width: min(26rem, calc(100vw - 2 * var(--sc-espacio-5)));
    pointer-events: none;
  }

  .avisos:popover-open {
    display: flex;
  }

  .pila {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    width: 100%;
  }

  /*
   * El color va en el borde y en el icono, nunca en el fondo: así el contraste
   * del texto es el del resto de la aplicación en todos los temas.
   */
  .aviso {
    display: flex;
    align-items: flex-start;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-left: 3px solid var(--m3c-outline);
    border-radius: var(--sc-radio-sm);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    box-shadow: 0 4px 16px color-mix(in srgb, var(--m3c-shadow) 22%, transparent);
    pointer-events: auto;
    animation: entra var(--sc-duracion-media) var(--sc-curva);
  }

  .aviso[data-clase='exito'] {
    border-left-color: var(--m3c-primary);
  }

  .aviso[data-clase='error'] {
    border-left-color: var(--m3c-error);
  }

  .icono {
    display: flex;
    flex: 0 0 auto;
    color: var(--m3c-on-surface-variant);
  }

  .aviso[data-clase='exito'] .icono {
    color: var(--m3c-primary);
  }

  .aviso[data-clase='error'] .icono {
    color: var(--m3c-error);
  }

  .texto {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    min-width: 0;
    flex: 1 1 auto;
  }

  .mensaje {
    font-size: var(--sc-texto-sm);
    line-height: 1.4;
    overflow-wrap: anywhere;
  }

  .veces {
    margin-left: var(--sc-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  .detalle {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    overflow-wrap: anywhere;
    user-select: text;
  }

  .cerrar {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: none;
    border-radius: var(--sc-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .cerrar:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  @keyframes entra {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .aviso {
      animation: none;
    }
  }
</style>

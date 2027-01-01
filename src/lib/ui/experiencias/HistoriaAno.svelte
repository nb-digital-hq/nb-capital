<!--
  @component
  «Tu año en dinero» como historia: láminas que avanzan solas y se copian como imagen.
  Los montos están apagados hasta que se enciendan.
-->
<script lang="ts">
  import { mesCorto } from '#lib/core/capital.svelte.ts';
  import { dinero, porcentaje } from '#lib/core/dinero.ts';
  import { ALTO, ANCHO, dibujar, laminas, type Paleta } from '#lib/core/historia-ano.ts';
  import type { Wrapped } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';

  let { datos, oncerrar }: { datos: Wrapped; oncerrar: () => void } = $props();
  const DURA = 5500;
  const ENTRA = 900;
  const quieto = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let dialogo = $state<HTMLDialogElement>();
  let lienzo = $state<HTMLCanvasElement>();
  let indice = $state(0);
  let montos = $state(false);
  let pausada = $state(quieto);
  let lleva = $state(0);

  const lista = $derived(
    laminas(
      datos,
      x.ano,
      {
        monto: (m) => dinero(m, datos.moneda, { siempre: true }),
        pct: (bp) => porcentaje(bp, 0),
        mes: (c) => {
          const m = mesCorto(c, localeActual());
          return m.charAt(0).toLocaleUpperCase(localeActual()) + m.slice(1);
        },
        dia: (n) => tc.wrapped.diasSemana[n] ?? ''
      },
      montos
    )
  );
  const lamina = $derived(lista[indice]);

  function paleta(n: number): Paleta {
    const e = getComputedStyle(document.documentElement);
    const papel = ['primary', 'tertiary', 'secondary'][n % 3];
    const color = (v: string) => e.getPropertyValue(`--m3c-${v}`).trim();
    return {
      fondo: color(`${papel}-container`),
      tinta: color(`on-${papel}-container`),
      acento: color(papel ?? 'primary'),
      suave: `color-mix(in srgb, ${color(papel ?? 'primary')} 14%, ${color(`${papel}-container`)})`,
      fuente: getComputedStyle(document.body).fontFamily
    };
  }
  function pintar(avance: number) {
    const c = lienzo?.getContext('2d');
    if (c && lamina) dibujar(c, lamina, paleta(indice), indice, avance, 'NB Capital');
  }
  $effect(() => {
    dialogo?.showModal();
    // Si no, el foco cae en la zona de «siguiente», que solo se ve al pasar por ella.
    dialogo?.querySelector<HTMLElement>('.mandos button')?.focus();
    return () => dialogo?.close();
  });
  $effect(() => {
    // Con la historia en pausa se dibuja una vez y no queda nada corriendo.
    if (!lamina || !lienzo) return;
    if (pausada) return pintar(1);
    let marco = 0;
    let antes: number | null = null;
    const paso = (ahora: number) => {
      lleva += antes === null ? 0 : ahora - antes;
      antes = ahora;
      pintar(lleva / ENTRA);
      if (lleva < DURA) marco = requestAnimationFrame(paso);
      else if (indice < lista.length - 1) ir(1);
      else pausada = true;
    };
    marco = requestAnimationFrame(paso);
    return () => cancelAnimationFrame(marco);
  });
  function ir(d: number) {
    const a = Math.max(0, Math.min(lista.length - 1, indice + d));
    lleva = 0;
    indice = a;
  }
  function teclas(e: KeyboardEvent) {
    if (e.key === 'ArrowRight') ir(1);
    else if (e.key === 'ArrowLeft') ir(-1);
  }
  async function copiar() {
    pausada = true;
    pintar(1);
    try {
      const png = await new Promise<Blob>((ok, mal) =>
        lienzo?.toBlob((b) => (b ? ok(b) : mal(new Error('png'))), 'image/png')
      );
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': png })]);
      notificar.exito(x.ano.copiada);
    } catch {
      notificar.error(x.ano.copiarFallo);
    }
  }
</script>

<dialog bind:this={dialogo} aria-label={x.ano.inicio} onclose={oncerrar} onkeydown={teclas}>
  <div class="marco">
    <div class="tiempo" aria-hidden="true">
      {#each lista as l, i (i)}
        <span
          ><i
            style:transform="scaleX({i < indice
              ? 1
              : i > indice
                ? 0
                : pausada
                  ? 1
                  : Math.min(1, lleva / DURA)})"
          ></i></span
        >
      {/each}
    </div>
    <canvas bind:this={lienzo} width={ANCHO} height={ALTO} aria-hidden="true"></canvas>
    <button
      type="button"
      class="lado izquierda"
      aria-label={x.ano.anterior}
      disabled={indice === 0}
      onclick={() => ir(-1)}><Icon nombre="izquierda" tamano={26} /></button
    >
    <button
      type="button"
      class="lado derecha"
      aria-label={x.ano.siguiente}
      disabled={indice === lista.length - 1}
      onclick={() => ir(1)}><Icon nombre="derecha" tamano={26} /></button
    >
    {#if lamina}
      <div class="sr-only" aria-live="polite">
        {x.ano.lamina(indice + 1, lista.length)}. {lamina.rotulo}: {lamina.grande}. {lamina.detalle ??
          ''}
        {#each lamina.barras ?? [] as b (b.nombre)}{b.nombre}: {b.valor}.
        {/each}
      </div>
    {/if}
  </div>
  <div class="mandos">
    <label class="check"><input type="checkbox" bind:checked={montos} />{x.ano.conMontos}</label>
    <Boton
      icono={pausada ? 'reproducir' : 'pausar'}
      onclick={() => {
        if (pausada && lleva >= DURA) ir(-indice);
        pausada = !pausada;
      }}><span>{pausada ? x.ano.seguir : x.ano.pausar}</span></Boton
    >
    <Boton variante="primario" icono="foto" onclick={() => void copiar()}
      ><span>{x.ano.copiar}</span></Boton
    >
    <Boton icono="cerrar" onclick={() => dialogo?.close()}><span>{x.ano.cerrar}</span></Boton>
  </div>
</dialog>

<style>
  dialog {
    --alto: min(88vh, 60rem);
    inline-size: fit-content;
    margin: auto;
    max-inline-size: none;
    max-block-size: none;
    padding: var(--sc-espacio-4);
    border: none;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
  }
  dialog[open] {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-5);
  }
  dialog::backdrop {
    background: color-mix(in srgb, var(--m3c-scrim) 62%, transparent);
  }
  .marco {
    position: relative;
    flex: none;
    /* El ancho va escrito: si no, el diálogo se estira hasta los 1080 px del lienzo. */
    inline-size: calc(var(--alto) * 9 / 16);
    block-size: var(--alto);
    overflow: hidden;
    border-radius: var(--sc-radio-lg);
  }
  canvas {
    display: block;
    inline-size: 100%;
    block-size: 100%;
  }
  .tiempo {
    position: absolute;
    inset-inline: var(--sc-espacio-4);
    inset-block-start: var(--sc-espacio-4);
    display: flex;
    gap: var(--sc-espacio-1);
  }
  .tiempo span {
    flex: 1;
    block-size: 4px;
    overflow: hidden;
    border-radius: var(--sc-radio-pleno);
    background: color-mix(in srgb, var(--m3c-on-primary-container) 26%, transparent);
  }
  .tiempo i {
    display: block;
    block-size: 100%;
    background: var(--m3c-on-primary-container);
    transform-origin: left;
  }
  .lado {
    position: absolute;
    inset-block: 15%;
    display: grid;
    align-items: center;
    inline-size: 30%;
    padding: var(--sc-espacio-3);
    border: none;
    background: transparent;
    color: var(--m3c-on-primary-container);
    opacity: 0;
    border-radius: var(--sc-radio-lg);
    outline-offset: -4px;
  }
  .lado:is(:hover, :focus-visible):not(:disabled) {
    opacity: 1;
  }
  .izquierda {
    inset-inline-start: 0;
    justify-items: start;
  }
  .derecha {
    inset-inline-end: 0;
    justify-items: end;
  }
  .mandos {
    display: grid;
    gap: var(--sc-espacio-3);
    min-inline-size: 13rem;
  }
  :global(.carcasa[data-ancho='compacto']) dialog[open] {
    --alto: 66vh;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  :global(.carcasa[data-ancho='compacto']) .mandos {
    grid-template-columns: 1fr 1fr;
  }
</style>

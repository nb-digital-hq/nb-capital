<!--
  @component
  Ajustes → NB Hub: integración con NB Hub 1.1. Publicar saldos, gasto del mes y
  vencimientos en el tablero (con o sin montos), los permisos que pide el QR único,
  el puente de metas con NB SelfCare y las copias cifradas con la Llave Soberana.
  Contrato en docs/architecture/hub.md.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import * as ipc from '#lib/core/ipc/escritorio.ts';
  import type { EstadoEntrada, EstadoSuite } from '#lib/bindings/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEscritorio as te } from '#lib/i18n/escritorio/index.ts';
  import Boton from '#lib/ui/Boton.svelte';

  const t = $derived(te.suite);
  let estado = $state<EstadoSuite | null>(null);
  let ocupado = $state(false);
  let frase = $state('');
  let entrada = $state<EstadoEntrada | null>(null);

  async function recargar() {
    estado = await ipc.suiteEstado().catch(() => null);
    entrada = await ipc.puentesEntradaEstado().catch(() => null);
  }
  onMount(() => {
    void recargar();
  });

  async function hacer(trabajo: () => Promise<void>, fallo: string) {
    if (ocupado) return;
    ocupado = true;
    try {
      await trabajo();
    } catch {
      notificar.error(fallo);
    } finally {
      ocupado = false;
      await recargar();
    }
  }
  const hora = (s: number) =>
    new Date(s * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
</script>

<section aria-labelledby="titulo-tablero" data-testid="tablero-hub">
  <label class="ajuste">
    <span class="rotulo">
      <span id="titulo-tablero">{t.titulo}</span>
      <small>
        {t.explicacion}
        {#if estado && !estado.buzon}<span>{t.sinBuzon}</span>{/if}
        {#if estado?.publicar && estado.publicado}<span role="status"
            >{t.publicado(hora(estado.publicado))}</span
          >{/if}
      </small>
    </span>
    <input
      type="checkbox"
      role="switch"
      aria-label={t.publicar}
      checked={estado?.publicar ?? false}
      disabled={ocupado || !estado?.buzon}
      onchange={(ev) => {
        const v = ev.currentTarget.checked;
        void hacer(() => ipc.suiteFijar(v, estado?.montos ?? true), t.fallo);
      }}
    />
  </label>
  {#if estado?.publicar}
    <label class="ajuste">
      <span class="rotulo">
        <span>{t.montos}</span>
        <small>{estado.discreto ? t.discreto : t.montosAyuda}</small>
      </span>
      <input
        type="checkbox"
        role="switch"
        checked={estado.montos && !estado.discreto}
        disabled={ocupado || estado.discreto}
        onchange={(ev) => {
          const v = ev.currentTarget.checked;
          void hacer(() => ipc.suiteFijar(true, v), t.fallo);
        }}
      />
    </label>
  {/if}
</section>

<section aria-labelledby="titulo-metas">
  <label class="ajuste">
    <span class="rotulo">
      <span id="titulo-metas">{t.metasTitulo}</span>
      <small>{t.metasExplicacion}</small>
    </span>
    <input
      type="checkbox"
      role="switch"
      checked={estado?.metas ?? false}
      disabled={ocupado || estado === null}
      onchange={(ev) => {
        const v = ev.currentTarget.checked;
        void hacer(() => ipc.puenteMetasFijar(v), t.fallo);
      }}
    />
  </label>
</section>

<section aria-labelledby="titulo-libros" data-testid="puente-libros">
  <label class="ajuste">
    <span class="rotulo">
      <span id="titulo-libros">{t.librosTitulo}</span>
      <small>
        {t.librosExplicacion}
        <span role="status"
          >{entrada?.booksInstalada
            ? t.librosImportados(entrada.librosImportados)
            : t.sinBooks}</span
        >
      </small>
    </span>
    <input
      type="checkbox"
      role="switch"
      checked={entrada?.libros ?? false}
      disabled={ocupado || !entrada?.booksInstalada}
      onchange={(ev) => {
        const v = ev.currentTarget.checked;
        void hacer(async () => {
          entrada = await ipc.puenteEntradaFijar('libros', v);
        }, t.fallo);
      }}
    />
  </label>
</section>

<section aria-labelledby="titulo-compra">
  <label class="ajuste">
    <span class="rotulo">
      <span id="titulo-compra">{t.compraTitulo}</span>
      <small>
        {t.compraExplicacion}
        <span role="status"
          >{!entrada?.selfcareInstalada
            ? t.sinSelfcare
            : entrada.compraSemana
              ? t.compraValor(
                  new Intl.NumberFormat(undefined, {
                    style: 'currency',
                    currency: entrada.compraSemana.moneda,
                    maximumFractionDigits: 0
                  }).format(entrada.compraSemana.total),
                  entrada.compraSemana.sinPrecio
                )
              : ''}</span
        >
        {#if entrada?.compraSemana?.mercadoMes != null}<span
            >{t.compraMercado(
              new Intl.NumberFormat(undefined, {
                style: 'currency',
                currency: entrada.compraSemana.moneda,
                maximumFractionDigits: 0
              }).format(entrada.compraSemana.mercadoMes)
            )}</span
          >{/if}
      </small>
    </span>
    <input
      type="checkbox"
      role="switch"
      checked={entrada?.compra ?? false}
      disabled={ocupado || !entrada?.selfcareInstalada}
      onchange={(ev) => {
        const v = ev.currentTarget.checked;
        void hacer(async () => {
          entrada = await ipc.puenteEntradaFijar('compra', v);
        }, t.fallo);
      }}
    />
  </label>
</section>

<section aria-labelledby="titulo-vincular">
  <span class="rotulo">
    <span id="titulo-vincular">{t.vincular}</span>
    <small>{t.vincularAyuda}</small>
  </span>
  <ul>
    {#each estado?.ambitos ?? [] as a (a)}<li>{t.ambitos[a] ?? a}</li>{/each}
  </ul>
  <small class="nota">{t.modelos}</small>
</section>

<section aria-labelledby="titulo-llave">
  <span class="rotulo">
    <span id="titulo-llave">{t.llaveTitulo}</span>
    <small>
      {t.llaveExplicacion}
      <span role="status"
        >{!estado?.llave.disponible
          ? t.llaveNoDisponible
          : estado.llave.activa
            ? t.llaveActiva
            : t.llaveInactiva}</span
      >
    </small>
  </span>
  {#if estado?.llave.disponible}
    {#if estado.llave.clave}
      <div class="botones">
        <Boton
          variante="secundario"
          disabled={ocupado}
          onclick={() =>
            void hacer(() => ipc.suiteLlaveActivar(!estado?.llave.activa), t.llaveFallo)}
          >{estado.llave.activa ? t.llaveQuitar : t.llaveReanudar}</Boton
        >
        <Boton
          variante="secundario"
          disabled={ocupado}
          onclick={() => void hacer(() => ipc.suiteLlaveQuitar(), t.llaveFallo)}
          >{t.llaveOlvidar}</Boton
        >
      </div>
    {:else}
      <small>{t.llaveSinClave}</small>
      <label class="campo">
        <span>{t.llaveCampo}</span>
        <textarea rows="2" autocomplete="off" spellcheck="false" bind:value={frase}></textarea>
      </label>
      <Boton
        disabled={ocupado || frase.trim().split(/\s+/).length < 12}
        onclick={() =>
          void hacer(async () => {
            const f = frase;
            frase = '';
            await ipc.suiteLlavePoner(f);
          }, t.llaveFallo)}>{t.llavePoner}</Boton
      >
    {/if}
  {/if}
</section>

<style>
  .botones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--ns-espacio-2);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }
  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }
  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-md);
    font-weight: 600;
  }
  .rotulo small,
  .nota {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 400;
    line-height: 1.5;
  }
  .rotulo small span {
    display: block;
  }
  ul {
    margin: 0;
    padding-inline-start: var(--ns-espacio-5);
    font-size: var(--ns-texto-sm);
  }
  .campo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-sm);
  }
  textarea {
    font: inherit;
    padding: var(--ns-espacio-2);
    border-radius: var(--nb-radio-campo, 8px);
    border: 1px solid var(--m3c-outline);
    background: var(--m3c-surface);
    color: var(--m3c-on-surface);
    resize: vertical;
  }
  .ajuste input[type='checkbox'] {
    flex-shrink: 0;
  }
</style>

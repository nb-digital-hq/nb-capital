<!--
  @component
  Elegir una imagen que viaja dentro de su fila: la foto de un artículo o el logo del negocio.
-->
<script lang="ts">
  import { imagenPequena } from '#lib/core/imagen-pequena.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  let {
    etiqueta,
    valor = $bindable(),
    icono = 'foto',
    lado = 320
  }: { etiqueta: string; valor: string | null; icono?: NombreDeIcono; lado?: number } = $props();
  let campo = $state<HTMLInputElement>();

  async function elegida() {
    const archivo = campo?.files?.[0];
    if (!archivo) return;
    try {
      valor = await imagenPequena(archivo, lado);
    } catch {
      notificar.error(x.mostrador.imagenFallo);
    } finally {
      if (campo) campo.value = '';
    }
  }
</script>

<div class="imagen" role="group" aria-label={etiqueta}>
  <span class="muestra">
    {#if valor}<img src={valor} alt="" />{:else}<Icon nombre={icono} tamano={28} />{/if}
  </span>
  <div>
    <span class="rotulo">{etiqueta}</span>
    <div class="botones">
      <Boton icono="foto" onclick={() => campo?.click()}
        ><span>{x.mostrador.elegirImagen}</span></Boton
      >
      {#if valor}
        <Boton variante="texto" icono="cerrar" onclick={() => (valor = null)}
          ><span>{x.mostrador.quitarImagen}</span></Boton
        >
      {/if}
    </div>
    <input
      bind:this={campo}
      type="file"
      accept="image/png,image/jpeg,image/webp"
      hidden
      onchange={() => void elegida()}
    />
  </div>
</div>

<style>
  .imagen {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-4);
  }
  .muestra {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: 5rem;
    block-size: 5rem;
    overflow: hidden;
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  img {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }
  .rotulo {
    font-weight: 600;
  }
  .botones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
    margin-block-start: var(--sc-espacio-2);
  }
</style>

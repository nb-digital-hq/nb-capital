<!--
  @component
  Elegir el icono de una categoría o de un bolsillo.
-->
<script lang="ts">
  import { tc } from '#lib/i18n/capital/index.ts';
  import Icon from '../Icon.svelte';
  import type { NombreDeIcono } from '../iconos.ts';

  let { valor = $bindable() }: { valor: string } = $props();
  const id = $props.id();

  const ICONOS: NombreDeIcono[] = [
    'nomina',
    'maletin',
    'etiqueta',
    'porcentaje',
    'regalo',
    'carrito',
    'cubiertos',
    'senal',
    'bus',
    'carro',
    'casa',
    'corazon',
    'birrete',
    'camisa',
    'boleto',
    'huella',
    'documento',
    'repetir',
    'moneda',
    'sobre',
    'billetera',
    'metas',
    'cuidado',
    'banco',
    'tarjeta',
    'grupo',
    'otros'
  ];
</script>

<fieldset class="iconos">
  <legend>{tc.perfil.icono}</legend>
  {#each ICONOS as i (i)}
    <label class="icono-opcion" class:activo={valor === i}>
      <input type="radio" class="sr-only" name={id} value={i} bind:group={valor} />
      <Icon nombre={i} tamano={20} />
    </label>
  {/each}
</fieldset>

<style>
  .iconos {
    border: none;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  legend {
    font-weight: 600;
    margin-bottom: var(--sc-espacio-2);
  }
  .icono-opcion {
    display: grid;
    place-items: center;
    inline-size: 2.75rem;
    block-size: 2.75rem;
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-high);
    cursor: pointer;
  }
  .icono-opcion.activo {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .icono-opcion:focus-within {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
</style>

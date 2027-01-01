<!--
  @component
  Elegir la ilustración de una meta.
-->
<script lang="ts">
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import EscenaMeta from './EscenaMeta.svelte';

  let { valor = $bindable() }: { valor: string | null } = $props();
  const id = $props.id();
  const escenas = $derived(Object.entries(x.metas.escenas));
</script>

<fieldset>
  <legend>{x.metas.ilustracion}</legend>
  <p class="ayuda">{x.metas.ilustracionAyuda}</p>
  <div class="escenas">
    <label class:activa={valor === null}>
      <input
        type="radio"
        class="sr-only"
        name={id}
        checked={valor === null}
        onchange={() => (valor = null)}
      />
      <span class="vacia"></span><span>{x.metas.ninguna}</span>
    </label>
    {#each escenas as [clave, nombre], i (clave)}
      <label class:activa={valor === clave} style:--serie={`var(--sc-serie-${(i % 6) + 1})`}>
        <input
          type="radio"
          class="sr-only"
          name={id}
          checked={valor === clave}
          onchange={() => (valor = clave)}
        />
        <span class="dibujo"><EscenaMeta escena={clave} avance={1} /></span><span>{nombre}</span>
      </label>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: none;
  }
  .escenas {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--sc-espacio-2);
  }
  label {
    display: grid;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-1);
    border: 2px solid transparent;
    border-radius: var(--sc-radio-lg);
    font-size: var(--sc-texto-xs);
    text-align: center;
    cursor: pointer;
  }
  label:hover {
    background: var(--m3c-surface-container-high);
  }
  label.activa {
    border-color: var(--m3c-primary);
  }
  label:has(:focus-visible) {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
  .dibujo,
  .vacia {
    display: block;
    aspect-ratio: 208 / 120;
    overflow: hidden;
    border-radius: var(--sc-radio-md);
  }
  .vacia {
    border: 2px dashed var(--m3c-outline-variant);
  }
</style>

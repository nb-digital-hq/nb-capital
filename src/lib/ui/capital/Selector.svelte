<!--
  @component
  Un campo de formulario con su rótulo visible y el selector de la suite. Admite
  `null` como valor («ninguno»), que el selector base no acepta.
-->
<script lang="ts" generics="T extends string | number | null">
  import MenuSelector from '#lib/ui/MenuSelector.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';

  let {
    etiqueta,
    opciones,
    valor = $bindable(),
    onchange,
    deshabilitado = false,
    sinRotulo = false
  }: {
    etiqueta: string;
    opciones: readonly { valor: T; etiqueta: string; icono?: NombreDeIcono }[];
    valor: T;
    onchange?: (v: T) => void;
    deshabilitado?: boolean;
    /** En una lista donde el rótulo se repetiría en cada fila; sigue teniendo nombre accesible. */
    sinRotulo?: boolean;
  } = $props();

  const clave = (v: T): string => (v === null ? '∅' : `${typeof v}:${v}`);
  const internas = $derived(
    opciones.map((o) => ({ valor: clave(o.valor), etiqueta: o.etiqueta, icono: o.icono }))
  );
</script>

<div class="selector">
  {#if !sinRotulo}<span class="rotulo" aria-hidden="true">{etiqueta}</span>{/if}
  <MenuSelector
    opciones={internas}
    valor={clave(valor)}
    controlado
    onchange={(k) => {
      const elegida = opciones.find((o) => clave(o.valor) === k);
      if (!elegida) return;
      valor = elegida.valor;
      onchange?.(elegida.valor);
    }}
    ariaLabel={etiqueta}
    {deshabilitado}
    ancho
  />
</div>

<style>
  .selector {
    display: flex;
    flex-direction: column;
    /* Igual que `label` en app.css, para que los rótulos de selectores y de
       campos de texto queden del mismo tamaño y a la misma altura. */
    gap: var(--sc-espacio-2);
    min-width: 0;
  }
  .rotulo {
    font-size: var(--sc-texto-sm);
    line-height: 1.4;
  }
</style>

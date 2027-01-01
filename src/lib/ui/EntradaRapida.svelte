<!--
  @component
  Registrar un movimiento desde cualquier parte: el atajo de teclado o la bandeja
  del sistema abren este cajón sin salir de la vista actual.
-->
<script lang="ts">
  import { seguirCompartidos } from '#lib/core/capital.svelte.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import Cajon from './Cajon.svelte';
  import FormMovimiento from './capital/FormMovimiento.svelte';

  import type { NuevoMovimiento } from '#lib/core/ipc/index.ts';

  let { oncerrar, inicial = {} }: { oncerrar: () => void; inicial?: Partial<NuevoMovimiento> } =
    $props();
  $effect(() => seguirCompartidos());
</script>

<Cajon titulo={tc.movimientos.nuevo} icono="billetera" {oncerrar}>
  <FormMovimiento {inicial} onlisto={oncerrar} />
</Cajon>

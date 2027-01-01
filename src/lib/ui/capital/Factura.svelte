<!--
  @component
  Leer el QR de una factura electrónica (foto o texto) y registrarla como gasto.
-->
<script lang="ts">
  import { facturaQrElegir, facturaQrTexto, ticketElegir } from '#lib/core/ipc/index.ts';
  import type { FacturaQr, NuevoMovimiento } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { fechaCorta, monedaBase } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';

  let { onusar }: { onusar: (inicial: Partial<NuevoMovimiento>) => void } = $props();
  const acciones = new Acciones();
  let texto = $state('');
  let factura = $state<FacturaQr | null>(null);

  function recibir(f: FacturaQr | null) {
    if (f) factura = f;
    else notificar.error(tc.factura.noLeida);
  }
</script>

<p class="ayuda">{tc.factura.sub}</p>
<div class="acciones">
  <Boton
    icono="foto"
    ocupado={acciones.ocupado}
    onclick={() =>
      void acciones.hacer(async () => {
        const f = await facturaQrElegir(tc.factura.dialogo);
        if (f) factura = f;
      }, false)}>{tc.factura.foto}</Boton
  >
  <Boton
    icono="documento"
    ocupado={acciones.ocupado}
    onclick={() =>
      void acciones.hacer(async () => {
        const f = await ticketElegir(tc.factura.dialogoTicket);
        if (f) factura = f;
      }, false)}>{tc.factura.ticket}</Boton
  >
</div>
<label class="bloque"
  >{tc.factura.texto}<textarea rows="4" maxlength="8000" bind:value={texto}></textarea></label
>
<Boton
  deshabilitado={!texto.trim()}
  onclick={() => void acciones.hacer(async () => recibir(await facturaQrTexto(texto)), false)}
  >{tc.factura.leer}</Boton
>

{#if factura}
  <dl class="resultado">
    {#if factura.comercio}<div>
        <dt>{tc.factura.comercio}</dt>
        <dd>{factura.comercio}</dd>
      </div>{/if}
    {#if factura.numero}<div>
        <dt>{tc.factura.numero}</dt>
        <dd>{factura.numero}</dd>
      </div>{/if}
    {#if factura.fecha}<div>
        <dt>{tc.comun.fecha}</dt>
        <dd>{fechaCorta(factura.fecha, localeActual())}</dd>
      </div>{/if}
    {#if factura.nitEmisor}<div>
        <dt>{tc.factura.emisor}</dt>
        <dd>{factura.nitEmisor}</dd>
      </div>{/if}
    {#if factura.totalMinor !== null}<div>
        <dt>{tc.comun.total}</dt>
        <dd class="cifra">{dinero(factura.totalMinor, monedaBase())}</dd>
      </div>{/if}
    {#if factura.ivaMinor !== null}<div>
        <dt>{tc.factura.iva}</dt>
        <dd class="cifra">{dinero(factura.ivaMinor, monedaBase())}</dd>
      </div>{/if}
  </dl>
  <Boton
    variante="primario"
    deshabilitado={factura.totalMinor === null}
    onclick={() =>
      onusar({
        tipo: 'expense',
        montoMinor: factura?.totalMinor ?? 0,
        ...(factura?.fecha ? { fecha: factura.fecha } : {}),
        descripcion: factura?.comercio
          ? factura.comercio
          : `${tc.factura.titulo} ${factura?.numero ?? ''}`.trim(),
        notas: factura?.cufe ? `CUFE ${factura.cufe}` : null
      })}>{tc.factura.usar}</Boton
  >
{/if}

<style>
  .bloque {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    margin: var(--sc-espacio-3) 0;
  }
  dl div {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  dt {
    color: var(--m3c-on-surface-variant);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>

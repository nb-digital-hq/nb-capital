<!--
  @component
  Lo que se hace con el recibo de una venta: copiarlo como imagen o como texto.
-->
<script lang="ts">
  import { fechaCorta } from '#lib/core/capital.svelte.ts';
  import type { Negocio, Venta } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import { reciboEnImagen, reciboEnTexto, type TextosDeRecibo } from './reciboVenta.ts';

  let { venta, negocio }: { venta: Venta; negocio: Negocio | null } = $props();
  const t = $derived<TextosDeRecibo>({
    titulo: x.mostrador.recibo,
    fecha: `${fechaCorta(venta.cuando, localeActual())}, ${venta.cuando.slice(11, 16)}`,
    metodo: x.mostrador.metodos[venta.metodo as keyof typeof x.mostrador.metodos] ?? '',
    para: venta.cliente ? x.mostrador.reciboPara(venta.cliente) : null,
    descuento: x.mostrador.descuento,
    total: x.mostrador.total,
    gracias: x.mostrador.gracias,
    pie: x.mostrador.reciboPie
  });

  async function copiar(como: 'imagen' | 'texto') {
    try {
      if (como === 'texto') await navigator.clipboard.writeText(reciboEnTexto(venta, negocio, t));
      else {
        const png = await reciboEnImagen(venta, negocio, t);
        await navigator.clipboard.write([new ClipboardItem({ 'image/png': png })]);
      }
      notificar.exito(x.mostrador.copiado);
    } catch {
      notificar.error(x.mostrador.copiarFallo);
    }
  }
</script>

<Boton icono="foto" onclick={() => void copiar('imagen')}
  ><span>{x.mostrador.copiarImagen}</span></Boton
>
<Boton icono="documento" onclick={() => void copiar('texto')}
  ><span>{x.mostrador.copiarTexto}</span></Boton
>

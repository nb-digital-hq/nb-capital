<!--
  @component
  Vender: el catálogo a un lado y la venta al otro. Un toque añade, otro cobra.
-->
<script lang="ts">
  import { fade } from 'svelte/transition';
  import { cuentas, hoyClave } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import {
    cuadernoClienteCrear,
    cuadernoClientes,
    mostradorRegistrarVenta,
    mostradorVentas
  } from '#lib/core/ipc/capital.ts';
  import type { Articulo, Cliente, LineaDeVenta, Negocio, Venta } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import ReciboVenta from './ReciboVenta.svelte';

  let {
    articulos,
    negocio,
    moneda,
    onnuevo
  }: { articulos: Articulo[]; negocio: Negocio | null; moneda: string; onnuevo: () => void } =
    $props();

  type Metodo = keyof typeof x.mostrador.metodos;
  const acciones = new Acciones();
  const clientes = new Recurso<Cliente[]>();
  let busqueda = $state('');
  let lineas = $state<LineaDeVenta[]>([]);
  let descuento = $state<number | null>(null);
  let metodo = $state<Metodo>('cash');
  let cuentaElegida = $state<number | null | undefined>(undefined);
  let recibido = $state<number | null>(null);
  let cliente = $state<number | null>(null);
  let nombreNuevo = $state('');
  let cuotas = $state(1);
  let cadaDias = $state(30);
  let hecha = $state<{ venta: Venta; vueltas: number } | null>(null);
  let suelto = $state(false);
  let sueltoNombre = $state('');
  let sueltoPrecio = $state<number | null>(null);

  $effect(() => void clientes.cargar(cuadernoClientes));
  const enVenta = $derived(articulos.filter((a) => !a.archivado));
  const llano = (t: string) =>
    t
      .normalize('NFD')
      .replace(/\p{Diacritic}/gu, '')
      .toLocaleLowerCase();
  const visibles = $derived(
    enVenta.filter((a) => llano(a.nombre).includes(llano(busqueda.trim())))
  );
  const suma = $derived(lineas.reduce((s, l) => s + l.cantidad * l.precioMinor, 0));
  const total = $derived(suma - (descuento ?? 0));
  const cuenta = $derived(cuentaElegida === undefined ? (negocio?.cuenta ?? null) : cuentaElegida);
  const vueltas = $derived(metodo === 'cash' && recibido ? recibido - total : null);
  const conQuien = $derived(cliente !== null || nombreNuevo.trim() !== '');
  const lista = $derived(lineas.length > 0 && total > 0 && (metodo !== 'credit' || conQuien));
  const enTicket = (id: number) =>
    lineas.filter((l) => l.articulo === id).reduce((s, l) => s + l.cantidad, 0);

  function sumar(a: Articulo) {
    hecha = null;
    const ya = lineas.find((l) => l.articulo === a.id);
    if (ya) ya.cantidad += 1;
    else lineas.push({ articulo: a.id, nombre: a.nombre, cantidad: 1, precioMinor: a.precioMinor });
  }
  function restar(i: number) {
    const l = lineas[i];
    if (!l) return;
    if (l.cantidad > 1) l.cantidad -= 1;
    else lineas.splice(i, 1);
  }
  function agregarSuelto() {
    const nombre = sueltoNombre.trim();
    if (!nombre || !sueltoPrecio) return;
    hecha = null;
    lineas.push({ articulo: null, nombre, cantidad: 1, precioMinor: sueltoPrecio });
    [sueltoNombre, sueltoPrecio, suelto] = ['', null, false];
  }
  function vaciar() {
    lineas = [];
    [descuento, recibido, cliente, nombreNuevo, cuotas] = [null, null, null, '', 1];
    metodo = 'cash';
  }
  const cobrar = () =>
    void acciones.hacer(async () => {
      let quien = metodo === 'credit' ? cliente : null;
      if (metodo === 'credit' && quien === null) {
        quien = await cuadernoClienteCrear({
          nombre: nombreNuevo.trim(),
          telefono: null,
          notas: null
        });
        // Si la venta fallara, el segundo intento no crea a la misma persona otra vez.
        [cliente, nombreNuevo] = [quien, ''];
        void clientes.cargar(cuadernoClientes);
      }
      const devolver = Math.max(0, vueltas ?? 0);
      const id = await mostradorRegistrarVenta({
        lineas: $state.snapshot(lineas),
        descuentoMinor: descuento ?? 0,
        metodo,
        cuenta: metodo === 'credit' ? null : cuenta,
        cliente: quien,
        cuotas,
        cadaDias,
        nota: null
      });
      vaciar();
      const hoy = hoyClave();
      const venta = (await mostradorVentas(hoy, hoy)).find((v) => v.id === id);
      if (venta) hecha = { venta, vueltas: devolver };
    }, false);
</script>

<div class="vender">
  <section class="catalogo" aria-label={x.mostrador.pestanas.articulos}>
    <div class="barra">
      <label class="buscar">
        <span class="sr-only">{x.mostrador.buscar}</span>
        <Icon nombre="buscar" tamano={20} />
        <input type="search" placeholder={x.mostrador.buscar} bind:value={busqueda} />
      </label>
      <Boton icono="mas" onclick={() => (suelto = !suelto)}><span>{x.mostrador.suelto}</span></Boton
      >
    </div>
    {#if suelto}
      <form
        class="panel suelto"
        onsubmit={(e) => {
          e.preventDefault();
          agregarSuelto();
        }}
      >
        <label
          >{x.mostrador.sueltoNombre}<input
            bind:value={sueltoNombre}
            maxlength="60"
            required
          /></label
        >
        <CampoDinero etiqueta={x.mostrador.precio} bind:valor={sueltoPrecio} {moneda} requerido />
        <Boton type="submit" variante="secundario" icono="mas"
          ><span>{x.mostrador.agregar}</span></Boton
        >
      </form>
    {/if}
    {#if enVenta.length === 0}
      <div class="panel">
        <EstadoVacio titulo={x.mostrador.vacio} texto={x.mostrador.vacioDetalle} icono="tienda" />
        <div class="centro">
          <Boton variante="primario" icono="mas" onclick={onnuevo}
            ><span>{x.mostrador.nuevo}</span></Boton
          >
        </div>
      </div>
    {:else if visibles.length === 0}
      <p class="ayuda">{x.mostrador.nadaEncontrado}</p>
    {:else}
      <ul class="cuadros">
        {#each visibles as a (a.id)}
          {@const van = enTicket(a.id)}
          {@const libres = a.existencias - van}
          <li>
            <button type="button" class="articulo" class:elegido={van > 0} onclick={() => sumar(a)}>
              <span class="muestra">
                {#if a.foto}<img src={a.foto} alt="" />{:else}<Icon
                    nombre={iconoDe(a.icono)}
                    tamano={36}
                  />{/if}
                {#if van > 0}<span class="van">{van}</span>{/if}
              </span>
              <strong>{a.nombre}</strong>
              <span class="cifra">{dinero(a.precioMinor, a.moneda, { siempre: true })}</span>
              {#if a.conExistencias}
                <small class:alerta={libres <= a.avisarEn}
                  >{libres <= 0 ? x.mostrador.agotado : x.mostrador.quedan(libres)}</small
                >
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <aside class="panel ticket" aria-label={x.mostrador.ticket}>
    {#if hecha}
      <div class="hecha" role="status" in:fade={{ duration: 160 }}>
        <span class="sello"><Icon nombre="comprobado" tamano={34} /></span>
        <h2>{hecha.venta.metodo === 'credit' ? x.mostrador.fiado : x.mostrador.vendido}</h2>
        <p class="cifra total">
          {dinero(hecha.venta.totalMinor, hecha.venta.moneda, { siempre: true })}
        </p>
        {#if hecha.vueltas > 0}<p class="vueltas">
            {x.mostrador.vueltas(dinero(hecha.vueltas, moneda, { siempre: true }))}
          </p>{/if}
        <ReciboVenta venta={hecha.venta} {negocio} />
        <Boton variante="primario" icono="tienda" onclick={() => (hecha = null)}
          ><span>{x.mostrador.otraVenta}</span></Boton
        >
      </div>
    {:else}
      <header>
        <h2>{x.mostrador.ticket}</h2>
        {#if lineas.length}<Boton variante="texto" icono="borrar" onclick={vaciar}
            ><span>{x.mostrador.vaciar}</span></Boton
          >{/if}
      </header>
      {#if lineas.length === 0}
        <EstadoVacio titulo={x.mostrador.ticketVacio} icono="recibo" />
      {:else}
        <ul class="lineas">
          {#each lineas as l, i (l)}
            <li>
              <div class="que">
                <strong>{l.nombre}</strong>
                <span class="cifra"
                  >{dinero(l.cantidad * l.precioMinor, moneda, { siempre: true })}</span
                >
              </div>
              <div class="cuantos">
                <button
                  type="button"
                  aria-label={x.mostrador.menos(l.nombre)}
                  onclick={() => restar(i)}><Icon nombre="menos" tamano={16} /></button
                >
                <span class="cifra" aria-live="polite">{l.cantidad}</span>
                <button
                  type="button"
                  aria-label={x.mostrador.uno(l.nombre)}
                  onclick={() => (l.cantidad += 1)}><Icon nombre="mas" tamano={16} /></button
                >
              </div>
            </li>
          {/each}
        </ul>
        <CampoDinero etiqueta={x.mostrador.descuento} bind:valor={descuento} {moneda} />
        <div class="suma">
          <span>{x.mostrador.total}</span><strong class="cifra total"
            >{dinero(total, moneda, { siempre: true })}</strong
          >
        </div>
        <Segmentado
          etiqueta={x.mostrador.comoPaga}
          opciones={(['cash', 'transfer', 'card', 'credit'] as const).map((m) => ({
            valor: m,
            etiqueta: x.mostrador.metodos[m]
          }))}
          valor={metodo}
          onchange={(m) => (metodo = m)}
        />
        {#if metodo === 'credit'}
          <Selector
            etiqueta={x.mostrador.quien}
            opciones={[
              { valor: null as number | null, etiqueta: x.mostrador.otraPersona },
              ...(clientes.datos ?? [])
                .filter((c) => !c.archivado)
                .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
            ]}
            bind:valor={cliente}
          />
          {#if cliente === null}
            <label>{tc.comun.nombre}<input bind:value={nombreNuevo} maxlength="60" /></label>
          {/if}
          <div class="dos">
            <label
              >{x.mostrador.cuotas}<input
                type="number"
                min="1"
                max="120"
                bind:value={cuotas}
              /></label
            >
            {#if cuotas > 1}<label
                >{x.mostrador.cadaDias}<input
                  type="number"
                  min="1"
                  max="366"
                  bind:value={cadaDias}
                /></label
              >{/if}
          </div>
          <p class="ayuda">{x.mostrador.fiadoAyuda}</p>
        {:else}
          {#if metodo === 'cash'}
            <CampoDinero etiqueta={x.mostrador.recibido} bind:valor={recibido} {moneda} />
            {#if vueltas !== null}
              <p class="vueltas" class:alerta={vueltas < 0} role="status">
                {vueltas < 0
                  ? x.mostrador.falta(dinero(-vueltas, moneda, { siempre: true }))
                  : x.mostrador.vueltas(dinero(vueltas, moneda, { siempre: true }))}
              </p>
            {/if}
          {/if}
          <Selector
            etiqueta={x.mostrador.cuentaVentas}
            opciones={[
              { valor: null as number | null, etiqueta: x.mostrador.sinCuenta },
              ...(cuentas.datos ?? [])
                .filter((c) => !c.archivada)
                .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
            ]}
            bind:valor={() => cuenta, (c) => (cuentaElegida = c)}
          />
        {/if}
        <div class="cobrar">
          <Boton
            variante="primario"
            icono="comprobado"
            ocupado={acciones.ocupado}
            deshabilitado={!lista}
            onclick={cobrar}
          >
            <span
              >{metodo === 'credit'
                ? x.mostrador.fiar(dinero(total, moneda, { siempre: true }))
                : x.mostrador.cobrar(dinero(total, moneda, { siempre: true }))}</span
            >
          </Boton>
        </div>
      {/if}
    {/if}
  </aside>
</div>

<style>
  .vender {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 24rem;
    align-items: start;
    gap: var(--sc-espacio-4);
  }
  h2,
  p {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .catalogo {
    display: grid;
    gap: var(--sc-espacio-4);
    min-width: 0;
  }
  .barra {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
  }
  .buscar {
    display: flex;
    flex-direction: row;
    flex: 1 1 14rem;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding-inline: var(--sc-espacio-4);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface-variant);
  }
  .buscar:focus-within {
    outline: 2px solid var(--m3c-primary);
  }
  .buscar input {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
  }
  /* La caja entera ya marca el foco. */
  .buscar input:focus-visible {
    outline-color: transparent;
  }
  .suelto {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
    align-items: end;
    gap: var(--sc-espacio-3);
    margin: 0;
  }
  .cuadros {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9.5rem, 1fr));
    gap: var(--sc-espacio-3);
  }
  .cuadros li {
    display: grid;
  }
  .articulo {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    justify-content: flex-start;
    gap: var(--sc-espacio-1);
    block-size: 100%;
    padding: var(--sc-espacio-2) var(--sc-espacio-2) var(--sc-espacio-3);
    border: 2px solid transparent;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    text-align: start;
    white-space: normal;
    transition: transform 140ms ease;
  }
  .articulo:hover {
    background: var(--m3c-surface-container-high);
  }
  .articulo:active {
    transform: scale(0.97);
  }
  .articulo.elegido {
    border-color: var(--m3c-primary);
  }
  .articulo > :not(.muestra) {
    padding-inline: var(--sc-espacio-2);
    overflow-wrap: anywhere;
  }
  small {
    color: var(--m3c-on-surface-variant);
  }
  .alerta {
    color: var(--sc-alerta);
    font-weight: 650;
  }
  .muestra {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 4 / 3;
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    margin-block-end: var(--sc-espacio-1);
  }
  .muestra img {
    position: absolute;
    inset: 0;
    inline-size: 100%;
    block-size: 100%;
    border-radius: inherit;
    object-fit: cover;
  }
  .van {
    position: absolute;
    inset-block-start: var(--sc-espacio-2);
    inset-inline-end: var(--sc-espacio-2);
    display: grid;
    place-items: center;
    min-inline-size: 1.75rem;
    block-size: 1.75rem;
    padding-inline: var(--sc-espacio-2);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font-weight: 700;
  }
  .ticket {
    position: sticky;
    inset-block-start: 0;
    display: grid;
    gap: var(--sc-espacio-4);
    margin: 0;
  }
  .ticket header,
  .suma,
  .lineas li,
  .que {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .lineas {
    display: grid;
    gap: var(--sc-espacio-3);
  }
  .que {
    flex: 1;
    min-width: 0;
    flex-wrap: wrap;
    gap: 0 var(--sc-espacio-3);
  }
  .que strong {
    overflow-wrap: anywhere;
  }
  .cuantos {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-1);
  }
  .cuantos span {
    min-inline-size: 1.75rem;
    text-align: center;
    font-weight: 700;
  }
  .cuantos button {
    display: grid;
    place-items: center;
    inline-size: 2.5rem;
    min-block-size: 2.5rem;
    padding: 0;
    border: none;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .suma {
    padding-block-start: var(--sc-espacio-3);
    border-block-start: 1px solid var(--m3c-outline-variant);
    font-weight: 600;
  }
  .total {
    font-size: var(--sc-texto-2xl);
    font-weight: 780;
  }
  .vueltas {
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
    font-size: var(--sc-texto-lg);
    font-weight: 700;
    text-align: center;
  }
  .vueltas.alerta {
    background: var(--m3c-error-container);
    color: var(--m3c-on-error-container);
  }
  .dos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9rem, 1fr));
    gap: var(--sc-espacio-3);
  }
  .cobrar,
  .hecha {
    display: grid;
    gap: var(--sc-espacio-3);
  }
  /* Con la venta larga, cobrar sigue a mano sin tener que bajar. */
  .cobrar {
    position: sticky;
    /* Hasta el borde de la ventana: por debajo no asoma medio campo. */
    inset-block-end: calc(var(--ns-espacio-6) * -1);
    margin-block-end: calc(var(--sc-espacio-3) * -1);
    padding-block: var(--sc-espacio-3) var(--sc-espacio-4);
    background: var(--m3c-surface-container-high);
  }
  /* Cuatro formas de pago en dos por dos: ninguna queda sola en otra fila. */
  .ticket :global(.segmentado) {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .ticket > :global(.campo-dinero) {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 10rem;
    align-items: center;
  }
  .ticket > :global(.campo-dinero input) {
    inline-size: 100%;
    text-align: end;
  }
  .hecha {
    text-align: center;
  }
  .sello {
    display: grid;
    place-items: center;
    justify-self: center;
    inline-size: 4.5rem;
    block-size: 4.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .centro {
    display: flex;
    justify-content: center;
  }
  :global(.carcasa:not([data-ancho='amplio'])) .vender {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .ticket {
    position: static;
  }
  @media (prefers-reduced-motion: reduce) {
    .articulo {
      transition: none;
    }
  }
</style>

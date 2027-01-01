<!--
  @component
  El Mostrador: para quien vende. Vender, los artículos, las ventas y la caja del día.
-->
<script lang="ts">
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { cuentas, monedaBase, seguirCompartidos } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import {
    mostradorArchivarArticulo,
    mostradorArticulos,
    mostradorCrearArticulo,
    mostradorEditarArticulo,
    mostradorGuardarNegocio,
    mostradorNegocio,
    mostradorRegistrarEntrada
  } from '#lib/core/ipc/capital.ts';
  import type { Articulo, Negocio, NuevoArticulo } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import SelectorIcono from '#lib/ui/capital/SelectorIcono.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import CajaDia from '#lib/ui/experiencias/CajaDia.svelte';
  import CampoImagen from '#lib/ui/experiencias/CampoImagen.svelte';
  import Vender from '#lib/ui/experiencias/Vender.svelte';
  import Ventas from '#lib/ui/experiencias/Ventas.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';
  import MenuAcciones from '#lib/ui/MenuAcciones.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';

  const vista = subvista('mostrador', 'vender');
  const acciones = new Acciones();
  const articulos = new Recurso<Articulo[]>();
  const negocio = new Recurso<Negocio | null>();
  let cajon = $state<'articulo' | 'entrada' | 'negocio' | null>(null);
  let editando = $state<Articulo | null>(null);
  let archivados = $state(false);

  $effect(() => vista.recordar());
  $effect(() => {
    void cambios.version;
    seguirCompartidos();
    void articulos.cargar(mostradorArticulos);
    void negocio.cargar(mostradorNegocio);
  });
  const moneda = $derived(articulos.datos?.[0]?.moneda ?? monedaBase());
  const visibles = $derived((articulos.datos ?? []).filter((a) => archivados || !a.archivado));
  const hayArchivados = $derived((articulos.datos ?? []).some((a) => a.archivado));

  const VACIO: NuevoArticulo = {
    nombre: '',
    precioMinor: 0,
    costoMinor: null,
    conExistencias: false,
    avisarEn: 3,
    foto: null,
    icono: 'etiqueta',
    iniciales: 0
  };
  let na = $state<NuevoArticulo>({ ...VACIO });
  let precio = $state<number | null>(null);
  function abrirArticulo(a: Articulo | null) {
    editando = a;
    na = a
      ? {
          nombre: a.nombre,
          precioMinor: a.precioMinor,
          costoMinor: a.costoMinor,
          conExistencias: a.conExistencias,
          avisarEn: a.avisarEn,
          foto: a.foto,
          icono: a.icono,
          iniciales: 0
        }
      : { ...VACIO };
    precio = a?.precioMinor ?? null;
    cajon = 'articulo';
  }
  const guardarArticulo = () =>
    void acciones.hacer(async () => {
      const datos = {
        ...$state.snapshot(na),
        nombre: na.nombre.trim(),
        precioMinor: precio ?? 0,
        avisarEn: na.avisarEn || 0,
        iniciales: na.iniciales || 0
      };
      if (editando) await mostradorEditarArticulo(editando.id, datos);
      else await mostradorCrearArticulo(datos);
      cajon = null;
    });

  let cantidad = $state<number | null>(null);
  let costo = $state<number | null>(null);
  let nota = $state('');
  function abrirEntrada(a: Articulo) {
    editando = a;
    [cantidad, costo, nota] = [null, a.costoMinor, ''];
    cajon = 'entrada';
  }

  let nn = $state<Negocio>({ nombre: '', contacto: null, logo: null, cuenta: null });
  function abrirNegocio() {
    nn = negocio.datos
      ? { ...negocio.datos }
      : { nombre: '', contacto: null, logo: null, cuenta: null };
    cajon = 'negocio';
  }
</script>

<div class="cabecera-vista">
  <div>
    <h1>{negocio.datos?.nombre ?? x.mostrador.titulo}</h1>
    <p class="subtitulo">{x.mostrador.sub}</p>
  </div>
  <div class="acciones">
    <Boton icono="tienda" onclick={abrirNegocio}><span>{x.mostrador.negocio}</span></Boton>
    <Boton variante="primario" icono="mas" onclick={() => abrirArticulo(null)}
      ><span>{x.mostrador.nuevo}</span></Boton
    >
  </div>
</div>

<Secciones
  clave="mostrador"
  etiqueta={x.mostrador.titulo}
  opciones={(['vender', 'articulos', 'ventas', 'caja'] as const).map((id) => ({
    id,
    titulo: x.mostrador.pestanas[id]
  }))}
  bind:actual={vista.actual}
/>

<EstadoCarga
  cargando={articulos.cargando && !articulos.datos}
  fallo={articulos.fallo}
  reintentar={() => void articulos.cargar(mostradorArticulos)}
/>

{#if articulos.datos}
  {#if vista.actual === 'vender'}
    <Vender
      articulos={articulos.datos}
      negocio={negocio.datos ?? null}
      {moneda}
      onnuevo={() => abrirArticulo(null)}
    />
  {:else if vista.actual === 'ventas'}
    <Ventas negocio={negocio.datos ?? null} {moneda} />
  {:else if vista.actual === 'caja'}
    <CajaDia {moneda} />
  {:else}
    {#if hayArchivados}<label class="check"
        ><input type="checkbox" bind:checked={archivados} />{x.mostrador.archivados}</label
      >{/if}
    {#if visibles.length === 0}
      <div class="panel">
        <EstadoVacio titulo={x.mostrador.vacio} texto={x.mostrador.vacioDetalle} icono="tienda" />
      </div>
    {:else}
      <ul class="articulos">
        {#each visibles as a (a.id)}
          <li class="panel" class:quitado={a.archivado}>
            <span class="muestra">
              {#if a.foto}<img src={a.foto} alt="" />{:else}<Icon
                  nombre={iconoDe(a.icono)}
                  tamano={26}
                />{/if}
            </span>
            <div class="que">
              <strong>{a.nombre}</strong>
              <span class="cifra">{dinero(a.precioMinor, a.moneda)}</span>
              {#if a.costoMinor !== null}<small
                  >{x.mostrador.deja(dinero(a.precioMinor - a.costoMinor, a.moneda))}</small
                >{/if}
              {#if a.conExistencias}
                <small class:alerta={a.existencias <= a.avisarEn}>
                  {a.existencias <= 0
                    ? x.mostrador.agotado
                    : x.mostrador.quedan(
                        a.existencias
                      )}{#if a.existencias > 0 && a.existencias <= a.avisarEn}{` · ${x.mostrador.porAcabarse}`}{/if}
                </small>
              {/if}
            </div>
            <MenuAcciones
              etiqueta={a.nombre}
              tamano="fila"
              acciones={[
                { texto: tc.comun.editar, icono: 'editar', accion: () => abrirArticulo(a) },
                ...(a.conExistencias
                  ? [
                      {
                        texto: x.mostrador.entrada,
                        icono: 'mas' as const,
                        accion: () => abrirEntrada(a)
                      }
                    ]
                  : []),
                {
                  texto: a.archivado ? x.mostrador.desarchivar : x.mostrador.archivar,
                  icono: a.archivado ? 'reintentar' : 'cerrar',
                  separada: true,
                  accion: () =>
                    void acciones.hacer(() => mostradorArchivarArticulo(a.id, !a.archivado), false)
                }
              ]}
            />
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
  <p class="ayuda aviso">{x.mostrador.aviso}</p>
{/if}

{#if cajon === 'articulo'}
  <Cajon
    titulo={editando ? x.mostrador.editar : x.mostrador.nuevo}
    icono="tienda"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (precio) guardarArticulo();
      }}
    >
      <label>{x.mostrador.nombre}<input bind:value={na.nombre} maxlength="60" required /></label>
      <CampoDinero etiqueta={x.mostrador.precio} bind:valor={precio} {moneda} requerido />
      <CampoDinero etiqueta={x.mostrador.costo} bind:valor={na.costoMinor} {moneda} />
      <p class="ayuda">{x.mostrador.costoAyuda}</p>
      <label class="check"
        ><input type="checkbox" bind:checked={na.conExistencias} />{x.mostrador.contar}</label
      >
      {#if na.conExistencias}
        <div class="campos">
          {#if !editando}<label
              >{x.mostrador.hay}<input
                type="number"
                min="0"
                max="100000"
                bind:value={na.iniciales}
              /></label
            >{/if}
          <label
            >{x.mostrador.avisar}<input
              type="number"
              min="0"
              max="100000"
              bind:value={na.avisarEn}
            /></label
          >
        </div>
      {/if}
      <CampoImagen etiqueta={x.mostrador.foto} bind:valor={na.foto} icono={iconoDe(na.icono)} />
      {#if !na.foto}<SelectorIcono bind:valor={na.icono} />{/if}
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'entrada' && editando}
  {@const a = editando}
  <Cajon
    titulo={x.mostrador.entrada}
    subtitulo={a.nombre}
    icono="tienda"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const n = cantidad;
        if (!n) return;
        void acciones.hacer(async () => {
          await mostradorRegistrarEntrada(a.id, n, n > 0 ? costo : null, nota.trim() || null);
          cajon = null;
        });
      }}
    >
      <label
        >{x.mostrador.entradaCantidad}<input
          type="number"
          min="-100000"
          max="100000"
          bind:value={cantidad}
          required
        /></label
      >
      <p class="ayuda">{x.mostrador.entradaAyuda}</p>
      {#if (cantidad ?? 1) > 0}<CampoDinero
          etiqueta={x.mostrador.entradaCosto}
          bind:valor={costo}
          {moneda}
        />{/if}
      <label>{x.mostrador.nota}<input bind:value={nota} maxlength="120" /></label>
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'negocio'}
  <Cajon titulo={x.mostrador.negocio} icono="tienda" oncerrar={() => (cajon = null)}>
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          await mostradorGuardarNegocio({
            ...$state.snapshot(nn),
            nombre: nn.nombre.trim(),
            contacto: nn.contacto?.trim() || null
          });
          cajon = null;
        });
      }}
    >
      <label
        >{x.mostrador.negocioNombre}<input bind:value={nn.nombre} maxlength="60" required /></label
      >
      <label
        >{x.mostrador.negocioContacto}<input
          value={nn.contacto ?? ''}
          oninput={(e) => (nn.contacto = e.currentTarget.value)}
          maxlength="160"
        /></label
      >
      <CampoImagen etiqueta={x.mostrador.logo} bind:valor={nn.logo} icono="tienda" />
      <Selector
        etiqueta={x.mostrador.cuentaVentas}
        opciones={[
          { valor: null as number | null, etiqueta: x.mostrador.sinCuenta },
          ...(cuentas.datos ?? [])
            .filter((c) => !c.archivada)
            .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
        ]}
        bind:valor={nn.cuenta}
      />
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{/if}

<style>
  .articulos {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 19rem), 1fr));
    gap: var(--sc-espacio-3);
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .articulos li {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    margin: 0;
  }
  .quitado {
    opacity: 0.7;
  }
  .muestra {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: 4rem;
    block-size: 4rem;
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
  .que {
    display: grid;
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    color: var(--m3c-on-surface-variant);
  }
  .alerta {
    color: var(--sc-alerta);
    font-weight: 650;
  }
  .aviso {
    margin-block-start: var(--sc-espacio-5);
  }
</style>

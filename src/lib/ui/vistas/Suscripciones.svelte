<!--
  @component
  Radar de suscripciones (pruebas gratis, cobros detectados) y comparador de
  precios del mercado por unidad, con historial.
-->
<script lang="ts">
  import {
    mercadoBorrarPrecio,
    mercadoBorrarProducto,
    mercadoBuscar,
    mercadoRegistrar,
    suscripcionBorrar,
    suscripcionCancelar,
    suscripcionCobrar,
    suscripcionCrear,
    suscripcionEditar,
    suscripcionesDetectar,
    suscripcionesListar
  } from '#lib/core/ipc/capital.ts';
  import type {
    Candidata,
    NuevaSuscripcion,
    NuevoPrecio,
    Producto,
    Suscripcion
  } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import {
    MONEDAS,
    categorias,
    cuentas,
    diasHasta,
    fechaCorta,
    hoyClave,
    monedaBase,
    nombreCuenta,
    seguirCompartidos
  } from '#lib/core/capital.svelte.ts';
  import { dinero, porcentaje } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';

  const vista = subvista('suscripciones', 'radar');
  const acciones = new Acciones();
  const lista = new Recurso<Suscripcion[]>();
  const detectadas = new Recurso<Candidata[]>();
  const productos = new Recurso<Producto[]>();
  let consulta = $state('');
  let cajon = $state<'suscripcion' | 'precio' | null>(null);
  let editando = $state<Suscripcion | null>(null);

  $effect(() => seguirCompartidos());
  $effect(() => {
    void cambios.version;
    if (vista.actual === 'radar') {
      void lista.cargar(suscripcionesListar);
      void detectadas.cargar(suscripcionesDetectar);
    }
  });
  $effect(() => {
    void cambios.version;
    const q = consulta.trim();
    if (vista.actual !== 'mercado') return;
    const t = setTimeout(() => void productos.cargar(() => mercadoBuscar(q || null), q), 200);
    return () => clearTimeout(t);
  });
  const activas = $derived((lista.datos ?? []).filter((s) => !s.cancelada));
  const canceladas = $derived((lista.datos ?? []).filter((s) => s.cancelada));
  const totalAnual = $derived(activas.reduce((a, s) => a + (s.anualBaseMinor ?? 0), 0));
  /** Monedas que no entran en el total porque falta su tasa de cambio. */
  const sinTasa = $derived([
    ...new Set(activas.filter((s) => s.anualBaseMinor === null).map((s) => s.moneda))
  ]);
  const cuando = (dias: number) => (dias < 0 ? tc.comun.haceDias(-dias) : tc.comun.enDias(dias));

  // Suscripción
  let s = $state<NuevaSuscripcion>(nueva());
  let montoS = $state<number | null>(null);
  function nueva(): NuevaSuscripcion {
    return {
      nombre: '',
      montoMinor: 0,
      moneda: monedaBase(),
      ciclo: 'monthly',
      proximoCobro: hoyClave(),
      finPrueba: null,
      cuenta: null,
      categoria: null,
      avisarDiasAntes: 2
    };
  }
  function abrir(x: Suscripcion | null, base?: Partial<NuevaSuscripcion>) {
    editando = x;
    s = x
      ? {
          nombre: x.nombre,
          montoMinor: x.montoMinor,
          moneda: x.moneda,
          ciclo: x.ciclo,
          proximoCobro: x.proximoCobro,
          finPrueba: x.finPrueba,
          cuenta: x.cuenta,
          categoria: x.categoria,
          avisarDiasAntes: x.avisarDiasAntes
        }
      : { ...nueva(), ...base };
    montoS = s.montoMinor || null;
    cajon = 'suscripcion';
  }
  function desdeCandidata(c: Candidata) {
    abrir(null, {
      nombre: c.comercio.slice(0, 60),
      montoMinor: c.montoMinor,
      moneda: c.moneda,
      cuenta: c.cuenta,
      proximoCobro: c.proximo
    });
  }

  // Precio
  let p = $state<NuevoPrecio>(nuevoPrecio(null));
  let precio = $state<number | null>(null);
  function nuevoPrecio(prod: Producto | null): NuevoPrecio {
    return {
      producto: prod?.id ?? null,
      nombre: prod ? null : consulta.trim() || '',
      marca: null,
      unidad: prod ? null : 'unit',
      codigo: null,
      tienda: '',
      precioMinor: 0,
      moneda: monedaBase(),
      cantidad: 1,
      fecha: hoyClave()
    };
  }
  let productoPrecio = $state<Producto | null>(null);
  const corta = (u: string) => tc.mercado.unidadCorta[u as 'g' | 'ml' | 'unit'] ?? u;
  /** Para gramos y mililitros se compara cada 100; para unidades, cada una. */
  function porUnidad(valor: number | null, unidad: string, moneda: string): string {
    if (valor === null) return '';
    return unidad === 'unit'
      ? tc.mercado.porUnidad(dinero(Math.round(valor), moneda), corta(unidad))
      : tc.mercado.porCien(dinero(Math.round(valor * 100), moneda), corta(unidad));
  }
  const CICLOS = ['weekly', 'monthly', 'quarterly', 'semiannual', 'yearly'] as const;
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.suscripciones.titulo}</h1>
    <p class="subtitulo">{tc.suscripciones.sub}</p>
  </div>
  {#if vista.actual === 'radar'}
    <Boton variante="primario" icono="mas" onclick={() => abrir(null)}
      >{tc.suscripciones.nueva}</Boton
    >
  {:else}
    <Boton
      variante="primario"
      icono="mas"
      onclick={() => {
        productoPrecio = null;
        p = nuevoPrecio(null);
        precio = null;
        cajon = 'precio';
      }}>{tc.mercado.nuevoPrecio}</Boton
    >
  {/if}
</div>

<Secciones
  clave="suscripciones"
  etiqueta={tc.suscripciones.titulo}
  opciones={[
    { id: 'radar', titulo: tc.suscripciones.pestanas.radar },
    { id: 'mercado', titulo: tc.suscripciones.pestanas.mercado }
  ]}
  bind:actual={vista.actual}
/>

{#if vista.actual === 'radar'}
  <section class="panel total">
    <p class="rotulo-dato"><Icon nombre="repetir" tamano={18} />{tc.suscripciones.totalAnual}</p>
    <p class="cifra grande">{dinero(totalAnual, monedaBase())}</p>
    {#if sinTasa.length}<p class="ayuda">{tc.comun.sinTasa(sinTasa.join(', '))}</p>{/if}
  </section>
  <EstadoCarga
    cargando={lista.cargando && !lista.datos}
    fallo={lista.fallo}
    reintentar={() => void lista.cargar(suscripcionesListar)}
  />
  {#if lista.datos?.length === 0}<EstadoVacio
      titulo={tc.suscripciones.vacio}
      icono="repetir"
    />{/if}
  <ul class="radar">
    {#each [...activas, ...canceladas] as x (x.id)}
      {@const dias = diasHasta(x.finPrueba ?? x.proximoCobro)}
      <li class="panel" class:cancelada={x.cancelada}>
        <span class="icono-cat"><Icon nombre="repetir" tamano={20} /></span>
        <div class="texto">
          <strong>{x.nombre}</strong>
          <small>
            {tc.suscripciones.ciclos[x.ciclo as keyof typeof tc.suscripciones.ciclos] ?? x.ciclo}
            {#if x.cuenta}
              · {nombreCuenta(x.cuenta)}{/if}
            {#if x.cancelada}
              · {tc.suscripciones.cancelada}{:else if x.finPrueba}
              · <span class:urgente={dias <= x.avisarDiasAntes}
                >{tc.suscripciones.prueba}: {fechaCorta(x.finPrueba, localeActual())} ({cuando(
                  dias
                )})</span
              >
            {:else}
              · <span class:urgente={dias <= x.avisarDiasAntes}
                >{tc.suscripciones.proximoCobro}: {fechaCorta(x.proximoCobro, localeActual())} ({cuando(
                  dias
                )})</span
              >
            {/if}
          </small>
        </div>
        <div class="montos">
          <span class="cifra">{dinero(x.montoMinor, x.moneda)}</span>
          <small>{tc.suscripciones.alAno}: {dinero(x.anualMinor, x.moneda)}</small>
        </div>
        <div class="acciones">
          {#if !x.cancelada}<Boton
              variante="texto"
              icono="comprobado"
              onclick={() => void acciones.hacer(() => suscripcionCobrar(x.id))}
              >{tc.suscripciones.cobrar}</Boton
            >{/if}
          <Boton
            variante="texto"
            onclick={() => void acciones.hacer(() => suscripcionCancelar(x.id, !x.cancelada))}
            >{x.cancelada ? tc.suscripciones.reactivar : tc.suscripciones.cancelar}</Boton
          >
          <Boton
            variante="texto"
            icono="editar"
            aria-label={tc.comun.editar}
            onclick={() => abrir(x)}
          />
        </div>
      </li>
    {/each}
  </ul>
  {#if detectadas.datos?.length}
    <section class="panel">
      <h2>{tc.suscripciones.detectadas}</h2>
      <p class="ayuda">{tc.suscripciones.detectadasSub}</p>
      <ul class="detectadas">
        {#each detectadas.datos as c (c.comercio + c.cuenta)}
          <li>
            <div class="texto">
              <strong>{c.comercio}</strong><small
                >{tc.suscripciones.veces(c.veces)} · {fechaCorta(c.ultimo, localeActual())}</small
              >
            </div>
            <span class="cifra">{dinero(c.montoMinor, c.moneda)}</span>
            <Boton icono="mas" onclick={() => desdeCandidata(c)}>{tc.suscripciones.agregar}</Boton>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
{:else}
  <div class="buscador">
    <label class="sr-only" for="buscar-producto">{tc.mercado.buscar}</label>
    <Icon nombre="buscar" tamano={18} />
    <input
      id="buscar-producto"
      type="search"
      bind:value={consulta}
      placeholder={tc.mercado.buscar}
      maxlength="80"
    />
  </div>
  <EstadoCarga
    cargando={productos.cargando && !productos.datos}
    fallo={productos.fallo}
    reintentar={() => void productos.cargar(() => mercadoBuscar(consulta.trim() || null))}
  />
  {#if productos.datos?.length === 0}<EstadoVacio titulo={tc.mercado.vacio} icono="carrito" />{/if}
  <div class="rejilla">
    {#each productos.datos ?? [] as x (x.id)}
      {@const moneda = x.historial[0]?.moneda ?? monedaBase()}
      <article class="panel">
        <header>
          <span class="icono-cat"><Icon nombre="carrito" tamano={20} /></span>
          <div class="texto">
            <strong>{x.nombre}</strong>
            <small
              >{x.marca ?? ''}{x.marca ? ' · ' : ''}{tc.mercado.unidades[
                x.unidad as 'g' | 'ml' | 'unit'
              ] ?? x.unidad}</small
            >
          </div>
        </header>
        {#if x.mejorTienda}
          <div class="mejor">
            <small><Icon nombre="destello" tamano={14} />{tc.mercado.mejor}</small>
            <div>
              <strong>{x.mejorTienda}</strong>
              <span class="cifra">{porUnidad(x.mejorPorUnidad, x.unidad, moneda)}</span>
            </div>
          </div>
        {/if}
        {#if x.variacionBp !== null}
          <p class="ayuda" class:sube={x.variacionBp > 0}>
            {tc.mercado.variacion(porcentaje(x.variacionBp, 1))}
          </p>
        {/if}
        <details>
          <summary
            ><Icon nombre="abajo" tamano={18} />{tc.mercado.historial} ({x.historial
              .length})</summary
          >
          <ul class="historial">
            {#each x.historial as o (o.id)}
              <li>
                <span>{o.tienda} · {fechaCorta(o.fecha, localeActual())}</span>
                <span class="cifra">{dinero(o.precioMinor, o.moneda)}</span>
                <small>{porUnidad(o.porUnidad, x.unidad, o.moneda)}</small>
                <Boton
                  variante="texto"
                  icono="borrar"
                  aria-label={tc.comun.eliminar}
                  onclick={() => void acciones.hacer(() => mercadoBorrarPrecio(o.id), false)}
                />
              </li>
            {/each}
          </ul>
        </details>
        <div class="acciones">
          <Boton
            icono="mas"
            onclick={() => {
              productoPrecio = x;
              p = nuevoPrecio(x);
              precio = null;
              cajon = 'precio';
            }}>{tc.mercado.nuevoPrecio}</Boton
          >
          <BotonEliminar tamano="fila" eliminar={() => mercadoBorrarProducto(x.id)} />
        </div>
      </article>
    {/each}
  </div>
{/if}

{#if cajon === 'suscripcion'}
  <Cajon
    titulo={editando ? tc.suscripciones.editar : tc.suscripciones.nueva}
    icono="repetir"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!montoS) return;
        const datos = { ...$state.snapshot(s), nombre: s.nombre.trim(), montoMinor: montoS };
        void acciones.hacer(async () => {
          if (editando) await suscripcionEditar(editando.id, datos);
          else await suscripcionCrear(datos);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label>{tc.comun.nombre}<input bind:value={s.nombre} maxlength="60" required /></label>
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={montoS} moneda={s.moneda} requerido />
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={s.moneda}
        />
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={CICLOS.map((c) => ({
            valor: c as string,
            etiqueta: tc.suscripciones.ciclos[c]
          }))}
          bind:valor={s.ciclo}
        />
        <label
          >{tc.suscripciones.proximoCobro}<input
            type="date"
            bind:value={s.proximoCobro}
            required
          /></label
        >
        <label
          >{tc.suscripciones.finPrueba}<input
            type="date"
            value={s.finPrueba ?? ''}
            oninput={(e) => (s.finPrueba = e.currentTarget.value || null)}
          /></label
        >
        <label
          >{tc.suscripciones.avisar}<input
            type="number"
            min="0"
            max="30"
            bind:value={s.avisarDiasAntes}
          /></label
        >
        <Selector
          etiqueta={tc.comun.cuenta}
          opciones={[
            { valor: null as number | null, etiqueta: tc.comun.ninguna },
            ...(cuentas.datos ?? [])
              .filter((c) => !c.archivada)
              .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
          ]}
          bind:valor={s.cuenta}
        />
        <Selector
          etiqueta={tc.comun.categoria}
          opciones={[
            { valor: null as number | null, etiqueta: tc.comun.sinCategoria },
            ...(categorias.datos ?? [])
              .filter((c) => c.tipo === 'expense')
              .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
          ]}
          bind:valor={s.categoria}
        />
      </div>
      <div class="acciones fin">
        {#if editando}
          {@const id = editando.id}
          <BotonEliminar
            tamano="fila"
            eliminar={async () => {
              await suscripcionBorrar(id);
              cajon = null;
            }}
          />
        {/if}
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'precio'}
  <Cajon
    titulo={tc.mercado.nuevoPrecio}
    subtitulo={productoPrecio?.nombre}
    icono="carrito"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!precio || !p.cantidad) return;
        void acciones.hacer(async () => {
          await mercadoRegistrar({
            ...$state.snapshot(p),
            nombre: p.nombre?.trim() || null,
            marca: p.marca?.trim() || null,
            codigo: p.codigo?.trim() || null,
            tienda: p.tienda.trim(),
            precioMinor: precio ?? 0
          });
          cajon = null;
        });
      }}
    >
      <div class="campos">
        {#if !productoPrecio}
          <label
            >{tc.mercado.producto}<input
              value={p.nombre ?? ''}
              oninput={(e) => (p.nombre = e.currentTarget.value)}
              maxlength="80"
              required
            /></label
          >
          <label
            >{tc.mercado.marca}<input
              value={p.marca ?? ''}
              oninput={(e) => (p.marca = e.currentTarget.value)}
              maxlength="60"
            /></label
          >
          <Selector
            etiqueta={tc.mercado.unidad}
            opciones={(['unit', 'g', 'ml'] as const).map((u) => ({
              valor: u as string | null,
              etiqueta: tc.mercado.unidades[u]
            }))}
            bind:valor={p.unidad}
          />
          <label
            >{tc.mercado.codigo}<input
              value={p.codigo ?? ''}
              oninput={(e) => (p.codigo = e.currentTarget.value)}
              maxlength="20"
              inputmode="numeric"
            /></label
          >
        {/if}
        <label>{tc.mercado.tienda}<input bind:value={p.tienda} maxlength="60" required /></label>
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={precio} moneda={p.moneda} requerido />
        <label
          >{tc.mercado.cantidad} ({corta(productoPrecio?.unidad ?? p.unidad ?? 'unit')})<input
            type="number"
            min="0.001"
            step="any"
            bind:value={p.cantidad}
            required
          /></label
        >
        <label>{tc.comun.fecha}<input type="date" bind:value={p.fecha} required /></label>
      </div>
      {#if precio && p.cantidad}
        <p class="resultado">
          {porUnidad(precio / p.cantidad, productoPrecio?.unidad ?? p.unidad ?? 'unit', p.moneda)}
        </p>
      {/if}
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{/if}

<style>
  .total {
    margin-bottom: var(--sc-espacio-4);
  }
  .grande {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
    margin: var(--sc-espacio-1) 0 0;
  }
  .radar,
  .detectadas,
  .historial {
    list-style: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .radar li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2) var(--sc-espacio-4);
  }
  .radar li .acciones {
    grid-column: 2 / -1;
  }
  .cancelada {
    opacity: 0.6;
  }
  .detectadas li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .historial {
    gap: var(--sc-espacio-1);
    margin: var(--sc-espacio-2) 0;
  }
  .historial li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: var(--sc-espacio-2);
    font-size: var(--sc-texto-sm);
  }
  .texto {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .montos {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }
  .urgente,
  .sube {
    color: var(--sc-alerta);
    font-weight: 600;
  }
  .icono-cat {
    display: grid;
    place-items: center;
    inline-size: 2.5rem;
    block-size: 2.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-tinte);
    color: var(--m3c-primary);
  }
  .buscador {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-4) 0;
    padding: var(--sc-espacio-2) var(--sc-espacio-3);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-high);
  }
  .buscador input {
    flex: 1;
    border: none;
    background: transparent;
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
    gap: var(--sc-espacio-4);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .mejor {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    margin: var(--sc-espacio-3) 0;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--sc-ok-fondo);
  }
  .mejor small {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    color: var(--sc-ok);
    font-size: var(--sc-texto-xs);
    font-weight: 600;
  }
  .mejor div {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--sc-espacio-1) var(--sc-espacio-3);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .formulario label {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

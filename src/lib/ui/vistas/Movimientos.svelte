<!--
  @component
  Todos los movimientos, con filtros, selección múltiple, importación de extractos
  y lectura de facturas electrónicas.
-->
<script lang="ts">
  import { page } from '$app/state';
  import {
    movimientosBorrar,
    movimientosListar,
    movimientosRecategorizar,
    panelPorCategoria
  } from '#lib/core/ipc/capital.ts';
  import type {
    Filtro,
    Movimiento,
    NuevoMovimiento,
    Pagina,
    PorCategoria
  } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { busquedaGlobal } from '#lib/core/busqueda.svelte.ts';
  import {
    categoria,
    categorias,
    cuentas,
    fechaCorta,
    monedaBase,
    nombreCuenta,
    seguirCompartidos
  } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual, textos } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import FormMovimiento from '#lib/ui/capital/FormMovimiento.svelte';
  import Importar from '#lib/ui/capital/Importar.svelte';
  import Factura from '#lib/ui/capital/Factura.svelte';

  const PAGINA = 50;
  const lista = new Recurso<Pagina>();
  const acciones = new Acciones();
  let filas = $state<Movimiento[]>([]);
  let total = $state(0);
  let cuenta = $state<number | null>(null);
  let tipo = $state<string | null>(null);
  // El panel llega aquí con la categoría de un hallazgo o las fechas del mes ya elegidas.
  let cat = $state<number | null>(Number(page.url.searchParams.get('categoria')) || null);
  let desde = $state(page.url.searchParams.get('desde') ?? '');
  let hasta = $state(page.url.searchParams.get('hasta') ?? '');
  const porCategoria = new Recurso<PorCategoria[]>();
  $effect(() => {
    void cambios.version;
    const d = desde;
    const h = hasta;
    if (d && h && d <= h) void porCategoria.cargar(() => panelPorCategoria(d, h), `${d}:${h}`);
  });
  let seleccion = $state<Set<number>>(new Set());
  let cajon = $state<'nuevo' | 'editar' | 'importar' | 'factura' | null>(
    page.url.searchParams.get('importar')
      ? 'importar'
      : page.url.searchParams.get('nuevo')
        ? 'nuevo'
        : null
  );
  let editando = $state<Movimiento | null>(null);
  let inicial = $state<Partial<NuevoMovimiento>>({});
  let borrando = $state(false);
  let borrandoUno = $state(false);
  let nuevaCategoria = $state<number | null>(null);
  let intento = $state(0);

  $effect(() => seguirCompartidos());

  const filtro = $derived<Filtro>({
    cuenta,
    categoria: cat,
    tipo,
    desde: desde || null,
    hasta: hasta || null,
    texto: busquedaGlobal.consulta.trim() || null,
    limite: PAGINA,
    desplazamiento: 0
  });

  $effect(() => {
    void cambios.version;
    void intento;
    const f = filtro;
    seleccion = new Set();
    void lista.cargar(async () => {
      const p = await movimientosListar(f);
      filas = p.filas;
      total = p.total;
      return p;
    }, JSON.stringify(f));
    return () => lista.cancelar();
  });

  async function masFilas() {
    const p = await movimientosListar({ ...filtro, desplazamiento: filas.length });
    filas = [...filas, ...p.filas];
    total = p.total;
  }
  function alternar(id: number) {
    const s = new Set(seleccion);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    seleccion = s;
  }
  function signo(m: Movimiento): number {
    if (m.tipo === 'income') return m.montoMinor;
    if (m.tipo === 'adjustment') return m.montoMinor;
    return -m.montoMinor;
  }
  const opcionesCuenta = $derived([
    { valor: null as number | null, etiqueta: tc.movimientos.todas },
    ...(cuentas.datos ?? []).map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
  ]);
  const opcionesTipo = $derived([
    { valor: null as string | null, etiqueta: tc.movimientos.todos },
    ...(['income', 'expense', 'transfer', 'adjustment'] as const).map((t) => ({
      valor: t as string | null,
      etiqueta: tc.movimientos.tipos[t]
    }))
  ]);
  const opcionesCategoria = $derived([
    { valor: null as number | null, etiqueta: tc.movimientos.todasCategorias },
    ...(categorias.datos ?? [])
      .filter((c) => !c.archivada)
      .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
  ]);
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.movimientos.titulo}</h1>
    <p class="subtitulo">{tc.movimientos.sub}</p>
  </div>
  <div class="acciones">
    <Boton icono="qr" onclick={() => (cajon = 'factura')}>{tc.movimientos.factura}</Boton>
    <Boton icono="importar" onclick={() => (cajon = 'importar')}>{tc.movimientos.importar}</Boton>
    <Boton
      variante="primario"
      icono="mas"
      onclick={() => {
        inicial = {};
        cajon = 'nuevo';
      }}>{tc.movimientos.nuevo}</Boton
    >
  </div>
</div>

<section class="panel filtros">
  <div class="campos">
    <Selector etiqueta={tc.comun.cuenta} opciones={opcionesCuenta} bind:valor={cuenta} />
    <Selector etiqueta={tc.movimientos.tipo} opciones={opcionesTipo} bind:valor={tipo} />
    <Selector etiqueta={tc.comun.categoria} opciones={opcionesCategoria} bind:valor={cat} />
    <!-- Desde y hasta son un rango: siempre juntos, en su propia fila. -->
    <div class="rango">
      <label>{tc.movimientos.desde}<input type="date" bind:value={desde} /></label>
      <label>{tc.movimientos.hasta}<input type="date" bind:value={hasta} /></label>
    </div>
  </div>
</section>

{#if seleccion.size}
  <section class="panel seleccion">
    <strong>{tc.movimientos.seleccionados(seleccion.size)}</strong>
    <Selector
      etiqueta={tc.movimientos.recategorizar}
      opciones={[
        { valor: null as number | null, etiqueta: tc.comun.sinCategoria },
        ...(categorias.datos ?? [])
          .filter((c) => !c.archivada)
          .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
      ]}
      bind:valor={nuevaCategoria}
    />
    <Boton
      ocupado={acciones.ocupado}
      onclick={() =>
        void acciones.hacer(() => movimientosRecategorizar([...seleccion], nuevaCategoria))}
      >{tc.movimientos.recategorizar}</Boton
    >
    <Boton variante="peligro" icono="borrar" onclick={() => (borrando = true)}
      >{tc.movimientos.borrarSeleccion}</Boton
    >
  </section>
{/if}

<EstadoCarga
  cargando={lista.cargando && !lista.datos}
  fallo={lista.fallo}
  reintentar={() => (intento += 1)}
/>

{#if desde && hasta && desde <= hasta && porCategoria.datos?.length}
  <details class="panel por-categoria">
    <summary><Icon nombre="abajo" tamano={18} />{tc.movimientos.porCategoria}</summary>
    <ul>
      {#each porCategoria.datos as c (c.categoria ?? c.nombre)}
        <li>
          <Icon nombre={iconoDe(c.icono)} tamano={16} />
          <span>{c.nombre}</span>
          <span class="cifra">{dinero(c.montoMinor, monedaBase())}</span>
        </li>
      {/each}
    </ul>
  </details>
{/if}
{#if lista.datos && filas.length === 0}
  {#if cuenta === null && cat === null && tipo === null && !desde && !hasta && !filtro.texto}
    <EstadoVacio
      titulo={tc.movimientos.vacioTodo}
      texto={tc.movimientos.vacioTodoTexto}
      icono="lista"
    />
  {:else}
    <EstadoVacio titulo={tc.movimientos.vacio} icono="lista" />
  {/if}
{:else if filas.length}
  <ul class="panel movimientos">
    {#each filas as m (m.id)}
      {@const c = categoria(m.categoria)}
      {@const s = signo(m)}
      <li class:pendiente={m.pendiente}>
        <input
          type="checkbox"
          aria-label={m.descripcion}
          checked={seleccion.has(m.id)}
          onchange={() => alternar(m.id)}
        />
        <span class="icono-cat"
          ><Icon
            nombre={m.tipo === 'transfer' ? 'transferir' : iconoDe(c?.icono)}
            tamano={18}
          /></span
        >
        <button
          type="button"
          class="detalle"
          onclick={() => {
            editando = m;
            cajon = 'editar';
          }}
        >
          <strong>{m.descripcion}</strong>
          <small>
            {fechaCorta(m.fecha, localeActual())}{m.comercio && m.comercio !== m.descripcion
              ? ` · ${m.comercio}`
              : ''} · {nombreCuenta(m.cuenta)}{m.tipo === 'transfer'
              ? ` · ${tc.movimientos.hacia}: ${nombreCuenta(m.contrapartida)}`
              : ''}{c ? ` · ${c.nombre}` : ''}{m.origen !== 'manual'
              ? ` · ${tc.movimientos.origen[m.origen as keyof typeof tc.movimientos.origen] ?? ''}`
              : ''}{m.cuotas > 1 ? ` · ${m.cuotas} ${tc.movimientos.cuotas.toLowerCase()}` : ''}
          </small>
        </button>
        <span class="cifra monto" class:ingreso={s > 0 && m.tipo !== 'transfer'}
          >{dinero(m.tipo === 'transfer' ? m.montoMinor : s, m.moneda, {
            signo: m.tipo !== 'transfer'
          })}</span
        >
      </li>
    {/each}
  </ul>
  <div class="pie">
    <span class="ayuda">{tc.movimientos.deTotal(filas.length, total)}</span>
    {#if filas.length < total}<Boton
        onclick={() => void acciones.hacer(masFilas, false)}
        ocupado={acciones.ocupado}>{tc.movimientos.mas}</Boton
      >{/if}
  </div>
{/if}

{#if cajon === 'nuevo' || cajon === 'editar'}
  <Cajon
    titulo={cajon === 'editar' ? tc.movimientos.editar : tc.movimientos.nuevo}
    icono="lista"
    oncerrar={() => {
      cajon = null;
      editando = null;
    }}
  >
    <FormMovimiento
      movimiento={cajon === 'editar' ? editando : null}
      {inicial}
      onlisto={() => {
        cajon = null;
        editando = null;
      }}
    />
    {#if cajon === 'editar' && editando}
      {@const id = editando.id}
      <div class="borrar-uno">
        <Boton variante="peligro" icono="borrar" onclick={() => (borrandoUno = true)}
          >{tc.comun.eliminar}</Boton
        >
      </div>
      <DialogoConfirmar
        abierto={borrandoUno}
        titulo={tc.comun.eliminar}
        mensaje={tc.movimientos.borrarMensaje(1)}
        textoConfirmar={textos.comun.borrar}
        destructivo
        ocupado={acciones.ocupado}
        onconfirmar={() =>
          void acciones.hacer(async () => {
            await movimientosBorrar([id]);
            borrandoUno = false;
            cajon = null;
            editando = null;
          })}
        oncerrar={() => (borrandoUno = false)}
      />
    {/if}
  </Cajon>
{:else if cajon === 'importar'}
  <Cajon titulo={tc.importar.titulo} icono="importar" oncerrar={() => (cajon = null)}>
    <Importar onlisto={() => (cajon = null)} />
  </Cajon>
{:else if cajon === 'factura'}
  <Cajon titulo={tc.factura.titulo} icono="qr" oncerrar={() => (cajon = null)}>
    <Factura
      onusar={(i) => {
        inicial = i;
        cajon = 'nuevo';
      }}
    />
  </Cajon>
{/if}

<DialogoConfirmar
  abierto={borrando}
  titulo={tc.movimientos.borrarSeleccion}
  mensaje={tc.movimientos.borrarMensaje(seleccion.size)}
  textoConfirmar={textos.comun.borrar}
  destructivo
  ocupado={acciones.ocupado}
  onconfirmar={() =>
    void acciones.hacer(async () => {
      await movimientosBorrar([...seleccion]);
      borrando = false;
    })}
  oncerrar={() => (borrando = false)}
/>

<style>
  .por-categoria {
    margin-bottom: var(--sc-espacio-3);
  }
  .por-categoria ul {
    list-style: none;
    padding: 0;
    margin: var(--sc-espacio-2) 0 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  .por-categoria li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .filtros {
    margin-bottom: var(--sc-espacio-4);
    container: filtros / inline-size;
  }
  .filtros .campos {
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    margin: 0;
  }
  /* El rango ocupa dos columnas junto a los demás filtros; si la tarjeta es estrecha,
     toda la fila (con span 2 en una sola columna nacería una columna implícita). */
  .rango {
    grid-column: span 2;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr));
    gap: inherit;
  }
  @container filtros (max-width: 44rem) {
    .rango {
      grid-column: 1 / -1;
    }
  }
  .filtros label {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .seleccion {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .movimientos {
    list-style: none;
    margin: 0;
    padding: var(--sc-espacio-2) var(--sc-espacio-4);
  }
  .movimientos li {
    display: grid;
    grid-template-columns: auto auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-3) 0;
    border-bottom: 1px solid var(--m3c-outline-variant);
  }
  .movimientos li:last-child {
    border-bottom: none;
  }
  .pendiente {
    opacity: 0.7;
  }
  .detalle {
    all: unset;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .detalle:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
    border-radius: var(--sc-radio-sm);
  }
  /* El nombre se lee entero: parte en líneas en lugar de recortarse. */
  .detalle strong {
    overflow-wrap: anywhere;
  }
  .detalle small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .icono-cat {
    display: grid;
    place-items: center;
    inline-size: 2.25rem;
    block-size: 2.25rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-tinte);
    color: var(--m3c-primary);
  }
  .monto {
    font-weight: 650;
  }
  .ingreso {
    color: var(--sc-ok);
  }
  .pie {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: var(--sc-espacio-3);
  }
  .borrar-uno {
    margin-top: var(--sc-espacio-5);
    display: flex;
    justify-content: flex-start;
  }
</style>

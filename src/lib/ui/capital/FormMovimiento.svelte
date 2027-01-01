<!--
  @component
  Crear o editar un movimiento: ingreso, gasto, transferencia o ajuste. A la vista queda
  lo que hace falta para anotar en segundos (monto, categoría a un toque, cuenta y fecha);
  el resto espera en «Más detalles».
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { movimientoCrear, movimientoEditar } from '#lib/core/ipc/capital.ts';
  import type { Movimiento, NuevoMovimiento } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { bolsillos, categorias, cuentas, hoyClave } from '#lib/core/capital.svelte.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { textos } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import CampoDinero from './CampoDinero.svelte';
  import Selector from './Selector.svelte';

  let {
    movimiento = null,
    inicial = {},
    onlisto
  }: {
    movimiento?: Movimiento | null;
    inicial?: Partial<NuevoMovimiento>;
    onlisto: () => void;
  } = $props();

  const acciones = new Acciones();

  /** La cuenta con la que se anotó la última vez: casi siempre es la misma. */
  const CLAVE_CUENTA = 'sc:ultima-cuenta';
  function ultimaCuenta(): number {
    try {
      return Number(localStorage.getItem(CLAVE_CUENTA));
    } catch {
      return 0;
    }
  }
  function cuentaPropuesta(): number {
    const activas = (cuentas.datos ?? []).filter((c) => !c.archivada);
    return (activas.find((c) => c.id === ultimaCuenta()) ?? activas[0])?.id ?? 0;
  }
  function crear(): NuevoMovimiento {
    return movimiento
      ? {
          cuenta: movimiento.cuenta,
          tipo: movimiento.tipo,
          montoMinor: movimiento.montoMinor,
          fecha: movimiento.fecha,
          descripcion: movimiento.descripcion,
          comercio: movimiento.comercio,
          categoria: movimiento.categoria,
          bolsillo: movimiento.bolsillo,
          contrapartida: movimiento.contrapartida,
          cuotas: movimiento.cuotas,
          notas: movimiento.notas,
          pendiente: movimiento.pendiente
        }
      : {
          cuenta: cuentaPropuesta(),
          tipo: 'expense',
          montoMinor: 0,
          fecha: hoyClave(),
          descripcion: '',
          comercio: null,
          categoria: null,
          bolsillo: null,
          contrapartida: null,
          cuotas: null,
          notas: null,
          pendiente: false,
          ...inicial
        };
  }
  let m = $state<NuevoMovimiento>(crear());
  let monto = $state<number | null>(untrack(() => m.montoMinor) || null);
  // Abierto con el atajo desde una sección que no usa las cuentas, estas llegan después.
  $effect(() => {
    if (!m.cuenta) m.cuenta = cuentaPropuesta();
  });
  const cuenta = $derived(cuentas.datos?.find((c) => c.id === m.cuenta));
  const moneda = $derived(cuenta?.moneda ?? 'COP');
  const esTarjeta = $derived(cuenta?.tipo === 'credit_card');
  const categoriasDelTipo = $derived(
    (categorias.datos ?? []).filter(
      (c) => !c.archivada && (m.tipo === 'income' ? c.tipo === 'income' : c.tipo === 'expense')
    )
  );
  // Las más usadas primero y, sin uso todavía, en el orden de fábrica: Mercado antes que
  // Impuestos. La elegida nunca queda escondida.
  const A_LA_VISTA = 8;
  let todas = $state(false);
  const porUso = $derived([...categoriasDelTipo].sort((a, b) => b.usos - a.usos || a.id - b.id));
  const visibles = $derived(
    todas ? porUso : porUso.filter((c, i) => i < A_LA_VISTA || c.id === m.categoria)
  );
  let detalles = $state(
    untrack(() => !!(movimiento || m.descripcion || m.comercio || m.notas || m.bolsillo))
  );
  /** Sin descripción, el movimiento se llama como el comercio, la categoría o su tipo. */
  const nombrePropio = $derived(
    m.comercio?.trim() ||
      categoriasDelTipo.find((c) => c.id === m.categoria)?.nombre ||
      tc.movimientos.tipos[m.tipo as (typeof TIPOS)[number]]
  );
  const TIPOS = ['expense', 'income', 'transfer', 'adjustment'] as const;
  const cuentasActivas = $derived((cuentas.datos ?? []).filter((c) => !c.archivada));
  // Una transferencia lleva un solo monto, así que solo vale entre cuentas de la misma moneda.
  const otras = $derived(cuentasActivas.filter((c) => c.id !== m.cuenta));
  const destinos = $derived(otras.filter((c) => c.moneda === moneda));
  const destino = $derived(destinos.find((c) => c.id === m.contrapartida)?.id ?? null);
  const faltaDestino = $derived(m.tipo === 'transfer' && destino === null);

  function guardar(e: SubmitEvent) {
    e.preventDefault();
    if (monto === null || monto === 0 || !m.cuenta || faltaDestino) return;
    const datos: NuevoMovimiento = {
      ...$state.snapshot(m),
      montoMinor: monto,
      descripcion: m.descripcion.trim() || nombrePropio,
      comercio: m.comercio?.trim() || null,
      notas: m.notas?.trim() || null,
      categoria: m.tipo === 'transfer' ? null : m.categoria,
      contrapartida: m.tipo === 'transfer' ? destino : null,
      bolsillo: m.tipo === 'expense' ? m.bolsillo : null,
      cuotas: esTarjeta && m.tipo === 'expense' ? m.cuotas : null
    };
    void acciones.hacer(async () => {
      if (movimiento) await movimientoEditar(movimiento.id, datos);
      else await movimientoCrear(datos);
      try {
        localStorage.setItem(CLAVE_CUENTA, String(datos.cuenta));
      } catch {
        // Sin almacenamiento, la próxima vez se propone la primera cuenta.
      }
      onlisto();
    });
  }
</script>

<form class="formulario" onsubmit={guardar}>
  <Segmentado
    etiqueta={tc.movimientos.tipo}
    opciones={TIPOS.map((t) => ({ valor: t, etiqueta: tc.movimientos.tipos[t] }))}
    valor={m.tipo}
    onchange={(v) => {
      m.tipo = v;
      m.categoria = null;
    }}
  />
  <CampoDinero
    etiqueta={`${tc.comun.monto} (${moneda})`}
    bind:valor={monto}
    {moneda}
    requerido
    grande
    permitirNegativo={m.tipo === 'adjustment'}
  />

  {#if m.tipo !== 'transfer'}
    <div class="grupo" role="group" aria-label={tc.comun.categoria}>
      <span class="rotulo" aria-hidden="true">{tc.comun.categoria}</span>
      <div class="fichas">
        {#each visibles as c (c.id)}
          <button
            type="button"
            class="ficha"
            aria-pressed={m.categoria === c.id}
            onclick={() => (m.categoria = m.categoria === c.id ? null : c.id)}
          >
            <Icon nombre={iconoDe(c.icono)} tamano={18} />{c.nombre}
          </button>
        {/each}
        {#if categoriasDelTipo.length > A_LA_VISTA}
          <button
            type="button"
            class="ficha discreta"
            aria-expanded={todas}
            onclick={() => (todas = !todas)}
          >
            {todas ? tc.movimientos.menosCategorias : tc.movimientos.masCategorias}
          </button>
        {/if}
      </div>
    </div>
  {/if}

  <div class="campos">
    <Selector
      etiqueta={m.tipo === 'transfer' ? tc.bolsillos.desde : tc.comun.cuenta}
      opciones={cuentasActivas.map((c) => ({ valor: c.id, etiqueta: c.nombre }))}
      bind:valor={m.cuenta}
    />
    {#if m.tipo === 'transfer'}
      <Selector
        etiqueta={tc.movimientos.hacia}
        opciones={destinos.map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))}
        bind:valor={() => destino, (v) => (m.contrapartida = v)}
        deshabilitado={destinos.length === 0}
      />
    {/if}
    <label>{tc.comun.fecha}<input type="date" bind:value={m.fecha} required /></label>
  </div>
  {#if m.tipo === 'transfer'}
    {#if destinos.length === 0}<p class="ayuda">{tc.movimientos.sinDestino(moneda)}</p>
    {:else if faltaDestino}<p class="ayuda">{tc.movimientos.elegirDestino}</p>{/if}
    {#if destinos.length < otras.length}<p class="ayuda">
        {tc.movimientos.otraMoneda(moneda)}
      </p>{/if}
  {/if}

  <details class="detalles" bind:open={detalles}>
    <summary><Icon nombre="abajo" tamano={18} />{tc.movimientos.masDetalles}</summary>
    <div class="campos">
      <label>{tc.comun.descripcion}<input bind:value={m.descripcion} maxlength="200" /></label>
      {#if m.tipo === 'expense' || m.tipo === 'income'}
        <label
          >{tc.movimientos.comercio}<input
            value={m.comercio ?? ''}
            oninput={(e) => (m.comercio = e.currentTarget.value)}
            maxlength="120"
          /></label
        >
      {/if}
      {#if m.tipo === 'expense'}
        <Selector
          etiqueta={tc.comun.bolsillo}
          opciones={[
            { valor: null, etiqueta: tc.comun.ninguno },
            ...(bolsillos.datos ?? [])
              .filter((b) => !b.archivado)
              .map((b) => ({ valor: b.id as number | null, etiqueta: b.nombre }))
          ]}
          bind:valor={m.bolsillo}
        />
        {#if esTarjeta}
          <label
            >{tc.movimientos.cuotas}<input
              type="number"
              min="1"
              max="72"
              value={m.cuotas ?? 1}
              oninput={(e) => (m.cuotas = Number(e.currentTarget.value) || 1)}
            /></label
          >
        {/if}
      {/if}
    </div>
    <label
      >{tc.comun.notas}<textarea
        rows="2"
        maxlength="1000"
        value={m.notas ?? ''}
        oninput={(e) => (m.notas = e.currentTarget.value)}></textarea></label
    >
    <label class="check"
      ><input
        type="checkbox"
        bind:checked={() => m.pendiente ?? false, (v) => (m.pendiente = v)}
      />{tc.movimientos.pendienteCheck}</label
    >
  </details>
  <div class="acciones fin">
    <Boton
      type="submit"
      variante="primario"
      ocupado={acciones.ocupado}
      deshabilitado={faltaDestino || !m.cuenta}>{tc.comun.guardar}</Boton
    >
  </div>
</form>

<style>
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .formulario label:not(.check) {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .grupo {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .fichas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .ficha {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-block-size: 2.5rem;
    padding: 0 var(--sc-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-nav);
    background: transparent;
    color: var(--m3c-on-surface);
    font-size: var(--sc-texto-sm);
    font-weight: 500;
  }
  .ficha[aria-pressed='true'] {
    border-color: transparent;
    background: var(--sc-tinte);
    box-shadow: inset 0 0 0 1.5px var(--m3c-primary);
    color: var(--m3c-on-surface);
    font-weight: 650;
  }
  .ficha.discreta {
    border-color: transparent;
    color: var(--m3c-primary);
  }
  .detalles[open] summary {
    margin-block-end: var(--sc-espacio-3);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

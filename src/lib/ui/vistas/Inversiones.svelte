<!--
  @component
  El portafolio (costo promedio, ganancias realizadas y no realizadas, precios
  manuales o en línea con permiso) y los activos con su renta.
-->
<script lang="ts">
  import {
    activoBorrar,
    activoBorrarRegistro,
    activoCrear,
    activoEditar,
    activoRegistrar,
    activosListar,
    inversionArchivar,
    inversionBorrar,
    inversionBorrarOperacion,
    inversionCrear,
    inversionEditar,
    inversionFijarPrecio,
    inversionOperar,
    inversionesListar
  } from '#lib/core/ipc/capital.ts';
  import { cotizacionesActualizar } from '#lib/core/ipc/index.ts';
  import type {
    Activo,
    Inversion,
    NuevaInversion,
    NuevaOperacion,
    NuevoActivo
  } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { MONEDAS, fechaCorta, hoyClave, monedaBase } from '#lib/core/capital.svelte.ts';
  import { aDecimal, dinero, porcentaje, precioUnitario, unidades } from '#lib/core/dinero.ts';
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

  const vista = subvista('inversiones', 'portafolio');
  const acciones = new Acciones();
  const inversiones = new Recurso<Inversion[]>();
  const activos = new Recurso<Activo[]>();
  let cajon = $state<'inversion' | 'operacion' | 'activo' | 'registro' | null>(null);
  let editando = $state<Inversion | null>(null);
  let editandoActivo = $state<Activo | null>(null);

  $effect(() => {
    void cambios.version;
    if (vista.actual === 'portafolio') void inversiones.cargar(inversionesListar);
    else void activos.cargar(activosListar);
  });

  // Inversión
  let inv = $state<NuevaInversion>({
    simbolo: '',
    nombre: '',
    tipo: 'stock',
    moneda: 'USD',
    cotizacionEnLinea: false
  });
  function abrirInversion(x: Inversion | null) {
    editando = x;
    inv = x
      ? {
          simbolo: x.simbolo,
          nombre: x.nombre,
          tipo: x.tipo,
          moneda: x.moneda,
          cotizacionEnLinea: x.cotizacionEnLinea
        }
      : { simbolo: '', nombre: '', tipo: 'stock', moneda: 'USD', cotizacionEnLinea: false };
    cajon = 'inversion';
  }
  // Operación. Cantidad y precio se escriben como números y viajan como texto
  // decimal: el runtime los guarda en decimal fijo, sin coma flotante.
  let op = $state<NuevaOperacion>({
    inversion: 0,
    lado: 'buy',
    cantidad: '',
    precio: '',
    comisionMinor: 0,
    fecha: hoyClave(),
    nota: null
  });
  let cantidad = $state<number | null>(null);
  let precio = $state<number | null>(null);
  let comision = $state<number | null>(null);
  let precioManual = $state<number | null>(null);
  function abrirOperacion(x: Inversion) {
    op = {
      inversion: x.id,
      lado: 'buy',
      cantidad: '',
      precio: '',
      comisionMinor: 0,
      fecha: hoyClave(),
      nota: null
    };
    cantidad = null;
    precio = x.ultimoPrecio === null ? null : Number(x.ultimoPrecio);
    comision = null;
    precioManual = precio;
    editando = x;
    cajon = 'operacion';
  }
  // Activo
  let act = $state<NuevoActivo>(nuevoActivo());
  let valorActivo = $state<number | null>(null);
  function nuevoActivo(): NuevoActivo {
    return {
      nombre: '',
      tipo: 'property',
      valorMinor: 0,
      moneda: monedaBase(),
      adquirido: null,
      notas: null,
      enArriendo: false
    };
  }
  function abrirActivo(x: Activo | null) {
    editandoActivo = x;
    act = x
      ? {
          nombre: x.nombre,
          tipo: x.tipo,
          valorMinor: x.valorMinor,
          moneda: x.moneda,
          adquirido: x.adquirido,
          notas: x.notas,
          enArriendo: x.enArriendo
        }
      : nuevoActivo();
    valorActivo = act.valorMinor || null;
    cajon = 'activo';
  }
  // Registro de activo
  let regActivo = $state<Activo | null>(null);
  let regTipo = $state('income');
  let regMonto = $state<number | null>(null);
  let regFecha = $state(hoyClave());
  let regNota = $state('');

  const TIPOS_INV = ['stock', 'etf', 'crypto', 'fund', 'other'] as const;
  const LADOS = ['buy', 'sell', 'dividend', 'fee'] as const;
  const TIPOS_ACT = ['property', 'vehicle', 'equipment', 'other'] as const;
  const REGISTROS = ['income', 'maintenance', 'tax', 'insurance', 'fee', 'other'] as const;
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.inversiones.titulo}</h1>
    <p class="subtitulo">{tc.inversiones.sub}</p>
  </div>
  <div class="acciones">
    {#if vista.actual === 'portafolio'}
      <Boton
        icono="reintentar"
        ocupado={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            const n = await cotizacionesActualizar();
            if (n === 0) notificar.informacion(tc.inversiones.ningunaEnLinea);
            else notificar.exito(tc.comun.actualizadas(n));
          }, false)}>{tc.inversiones.actualizarPrecios}</Boton
      >
      <Boton variante="primario" icono="mas" onclick={() => abrirInversion(null)}
        >{tc.inversiones.nueva}</Boton
      >
    {:else}
      <Boton variante="primario" icono="mas" onclick={() => abrirActivo(null)}
        >{tc.activos.nuevo}</Boton
      >
    {/if}
  </div>
</div>

<Secciones
  clave="inversiones"
  etiqueta={tc.inversiones.titulo}
  opciones={[
    { id: 'portafolio', titulo: tc.inversiones.pestanas.portafolio },
    { id: 'activos', titulo: tc.inversiones.pestanas.activos }
  ]}
  bind:actual={vista.actual}
/>

{#if vista.actual === 'portafolio'}
  <EstadoCarga
    cargando={inversiones.cargando && !inversiones.datos}
    fallo={inversiones.fallo}
    reintentar={() => void inversiones.cargar(inversionesListar)}
  />
  {#if inversiones.datos?.length === 0}<EstadoVacio
      titulo={tc.inversiones.vacio}
      icono="tendencia"
    />{/if}
  <div class="rejilla">
    {#each inversiones.datos ?? [] as x (x.id)}
      {@const g = x.gananciaNoRealizadaMinor}
      {@const costo = x.posicion.costoTotalMinor}
      <article class="panel">
        <header>
          <span class="icono-cat"><Icon nombre="tendencia" tamano={20} /></span>
          <div class="titulo">
            <strong>{x.simbolo} · {x.nombre}</strong>
            <small
              >{tc.inversiones.tipos[x.tipo as keyof typeof tc.inversiones.tipos] ?? x.tipo} · {tc
                .inversiones.peso}
              {porcentaje(x.pesoBp, 1)}</small
            >
          </div>
          <Boton
            variante="texto"
            icono="editar"
            aria-label={tc.comun.editar}
            onclick={() => abrirInversion(x)}
          />
        </header>
        <p class="cifra valor">{dinero(x.valorActualMinor ?? costo, x.moneda)}</p>
        {#if g !== null}
          <p class="cifra" class:positivo={g >= 0} class:negativo={g < 0}>
            {tc.inversiones.noRealizada}: {dinero(g, x.moneda)}{costo > 0
              ? ` (${porcentaje(Math.round((g * 10_000) / costo), 1)})`
              : ''}
          </p>
        {/if}
        <dl class="datos">
          <div>
            <dt>{tc.inversiones.cantidad}</dt>
            <dd class="cifra">{unidades(x.posicion.cantidad)}</dd>
          </div>
          <div>
            <dt>{tc.inversiones.costoPromedio}</dt>
            <dd class="cifra">{precioUnitario(x.posicion.costoPromedio, x.moneda, true)}</dd>
          </div>
          <div>
            <dt>{tc.inversiones.precio}</dt>
            <dd class="cifra">{precioUnitario(x.ultimoPrecio, x.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.inversiones.realizada}</dt>
            <dd class="cifra">{dinero(x.posicion.gananciaRealizadaMinor, x.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.inversiones.dividendos}</dt>
            <dd class="cifra">{dinero(x.posicion.dividendosMinor, x.moneda)}</dd>
          </div>
        </dl>
        <p class="ayuda">
          {x.precioDel
            ? tc.inversiones.precioDel(fechaCorta(x.precioDel, localeActual()))
            : tc.inversiones.sinPrecio}
        </p>
        <div class="acciones">
          <Boton icono="mas" onclick={() => abrirOperacion(x)}>{tc.inversiones.operar}</Boton>
        </div>
      </article>
    {/each}
  </div>
{:else}
  <EstadoCarga
    cargando={activos.cargando && !activos.datos}
    fallo={activos.fallo}
    reintentar={() => void activos.cargar(activosListar)}
  />
  {#if activos.datos?.length === 0}<EstadoVacio titulo={tc.activos.vacio} icono="casa" />{/if}
  <div class="rejilla">
    {#each activos.datos ?? [] as a (a.id)}
      <article class="panel">
        <header>
          <span class="icono-cat"
            ><Icon nombre={a.tipo === 'vehicle' ? 'carro' : 'casa'} tamano={20} /></span
          >
          <div class="titulo">
            <strong>{a.nombre}</strong>
            <small
              >{tc.activos.tipos[a.tipo as keyof typeof tc.activos.tipos] ?? a.tipo}{a.enArriendo
                ? ` · ${tc.activos.enArriendo}`
                : ''}</small
            >
          </div>
          <Boton
            variante="texto"
            icono="editar"
            aria-label={tc.comun.editar}
            onclick={() => abrirActivo(a)}
          />
        </header>
        <p class="cifra valor">{dinero(a.valorMinor, a.moneda)}</p>
        <dl class="datos">
          <div>
            <dt>{tc.activos.ingresos12}</dt>
            <dd class="cifra positivo">{dinero(a.ingresos12mMinor, a.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.activos.egresos12}</dt>
            <dd class="cifra">{dinero(a.egresos12mMinor, a.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.activos.rentabilidad}</dt>
            <dd class="cifra">{porcentaje(a.rentabilidadBp)}</dd>
          </div>
        </dl>
        <ul class="registros">
          {#each a.registros.slice(0, 5) as r (r.id)}
            <li>
              <span class="dato"
                >{tc.activos.registros[r.tipo as keyof typeof tc.activos.registros] ?? r.tipo}<small
                  >{fechaCorta(r.fecha, localeActual())}</small
                ></span
              >
              <span class="cifra"
                >{dinero(r.tipo === 'income' ? r.montoMinor : -r.montoMinor, a.moneda, {
                  signo: true
                })}</span
              >
              <Boton
                variante="texto"
                icono="borrar"
                aria-label={tc.comun.eliminar}
                onclick={() => void acciones.hacer(() => activoBorrarRegistro(r.id), false)}
              />
            </li>
          {/each}
        </ul>
        <Boton
          icono="mas"
          onclick={() => {
            regActivo = a;
            regTipo = 'income';
            regMonto = null;
            regFecha = hoyClave();
            regNota = '';
            cajon = 'registro';
          }}>{tc.activos.registrar}</Boton
        >
      </article>
    {/each}
  </div>
{/if}

{#if cajon === 'inversion'}
  <Cajon
    titulo={editando ? tc.inversiones.editar : tc.inversiones.nueva}
    icono="tendencia"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const datos = {
          ...$state.snapshot(inv),
          simbolo: inv.simbolo.trim().toUpperCase(),
          nombre: inv.nombre.trim()
        };
        void acciones.hacer(async () => {
          if (editando) await inversionEditar(editando.id, datos);
          else await inversionCrear(datos);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label
          >{tc.inversiones.simbolo}<input bind:value={inv.simbolo} maxlength="20" required /></label
        >
        <label>{tc.comun.nombre}<input bind:value={inv.nombre} maxlength="80" required /></label>
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={TIPOS_INV.map((t) => ({
            valor: t as string,
            etiqueta: tc.inversiones.tipos[t]
          }))}
          bind:valor={inv.tipo}
        />
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={inv.moneda}
        />
      </div>
      <label class="check"
        ><input type="checkbox" bind:checked={inv.cotizacionEnLinea} />{tc.inversiones
          .cotizacionEnLinea}</label
      >
      <p class="ayuda">{tc.inversiones.cotizacionEnLineaSub}</p>
      <div class="acciones fin">
        {#if editando}
          {@const id = editando.id}
          <Boton
            variante="texto"
            onclick={() =>
              void acciones.hacer(async () => {
                await inversionArchivar(id, true);
                cajon = null;
              })}>{tc.comun.archivar}</Boton
          >
          <BotonEliminar
            tamano="fila"
            eliminar={async () => {
              await inversionBorrar(id);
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
{:else if cajon === 'operacion' && editando}
  {@const x = editando}
  <Cajon
    titulo={tc.inversiones.operar}
    subtitulo={`${x.simbolo} · ${x.nombre}`}
    icono="tendencia"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        void acciones.hacer(async () => {
          const compraOVenta = op.lado === 'buy' || op.lado === 'sell';
          await inversionOperar({
            ...$state.snapshot(op),
            cantidad: compraOVenta ? aDecimal(cantidad) : '0',
            precio: aDecimal(precio),
            comisionMinor: comision ?? 0,
            nota: op.nota?.trim() || null
          });
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={LADOS.map((l) => ({ valor: l as string, etiqueta: tc.inversiones.lados[l] }))}
          bind:valor={op.lado}
        />
        <label>{tc.comun.fecha}<input type="date" bind:value={op.fecha} required /></label>
        {#if op.lado === 'buy' || op.lado === 'sell'}
          <label
            >{tc.inversiones.cantidad}<input
              type="number"
              min="0"
              step="any"
              bind:value={cantidad}
              required
            /></label
          >
        {/if}
        <label
          >{op.lado === 'buy' || op.lado === 'sell' ? tc.inversiones.precio : tc.comun.monto}<input
            type="number"
            min="0"
            step="any"
            bind:value={precio}
            required
          /></label
        >
        <CampoDinero etiqueta={tc.inversiones.comision} bind:valor={comision} moneda={x.moneda} />
      </div>
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
    <div class="campos">
      <label
        >{tc.inversiones.precioManual}<input
          type="number"
          min="0"
          step="any"
          bind:value={precioManual}
        /></label
      >
      <Boton
        deshabilitado={!precioManual}
        onclick={() =>
          void acciones.hacer(() => inversionFijarPrecio(x.id, aDecimal(precioManual)))}
        >{tc.comun.guardar}</Boton
      >
    </div>
    <h3>{tc.inversiones.operaciones}</h3>
    <ul class="registros">
      {#each x.operaciones as o (o.id)}
        <li>
          <span class="dato"
            >{tc.inversiones.lados[o.lado as keyof typeof tc.inversiones.lados] ?? o.lado}<small
              >{fechaCorta(o.fecha, localeActual())}{o.cantidad !== '0'
                ? ` · ${unidades(o.cantidad)}`
                : ''}</small
            ></span
          >
          <span class="cifra">{precioUnitario(o.precio, x.moneda)}</span>
          <Boton
            variante="texto"
            icono="borrar"
            aria-label={tc.comun.eliminar}
            onclick={() => void acciones.hacer(() => inversionBorrarOperacion(o.id), false)}
          />
        </li>
      {/each}
    </ul>
  </Cajon>
{:else if cajon === 'activo'}
  <Cajon
    titulo={editandoActivo ? tc.activos.editar : tc.activos.nuevo}
    icono="casa"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const datos = {
          ...$state.snapshot(act),
          nombre: act.nombre.trim(),
          valorMinor: valorActivo ?? 0,
          notas: act.notas?.trim() || null
        };
        void acciones.hacer(async () => {
          if (editandoActivo) await activoEditar(editandoActivo.id, datos);
          else await activoCrear(datos);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label>{tc.comun.nombre}<input bind:value={act.nombre} maxlength="80" required /></label>
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={TIPOS_ACT.map((t) => ({ valor: t as string, etiqueta: tc.activos.tipos[t] }))}
          bind:valor={act.tipo}
        />
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={act.moneda}
        />
        <CampoDinero etiqueta={tc.activos.valor} bind:valor={valorActivo} moneda={act.moneda} />
        <label
          >{tc.activos.adquirido}<input
            type="date"
            value={act.adquirido ?? ''}
            oninput={(e) => (act.adquirido = e.currentTarget.value || null)}
          /></label
        >
      </div>
      <label class="check"
        ><input type="checkbox" bind:checked={act.enArriendo} />{tc.activos.enArriendo}</label
      >
      <label
        >{tc.comun.notas}<textarea
          rows="2"
          maxlength="1000"
          value={act.notas ?? ''}
          oninput={(e) => (act.notas = e.currentTarget.value)}></textarea></label
      >
      <div class="acciones fin">
        {#if editandoActivo}
          {@const id = editandoActivo.id}
          <BotonEliminar
            tamano="fila"
            eliminar={async () => {
              await activoBorrar(id);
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
{:else if cajon === 'registro' && regActivo}
  {@const a = regActivo}
  <Cajon
    titulo={tc.activos.registrar}
    subtitulo={a.nombre}
    icono="casa"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!regMonto) return;
        void acciones.hacer(async () => {
          await activoRegistrar(a.id, regTipo, regMonto ?? 0, regFecha, regNota.trim() || null);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={REGISTROS.map((r) => ({
            valor: r as string,
            etiqueta: tc.activos.registros[r]
          }))}
          bind:valor={regTipo}
        />
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={regMonto} moneda={a.moneda} requerido />
        <label>{tc.comun.fecha}<input type="date" bind:value={regFecha} required /></label>
        <label>{tc.comun.nota}<input bind:value={regNota} maxlength="200" /></label>
      </div>
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{/if}

<style>
  /* Cantidades y precios de inversión llevan hasta ocho decimales (cripto) o cifras
     de millones: el ancho compacto de los campos numéricos no les alcanza. */
  .campos input[type='number'] {
    max-width: none;
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr));
    gap: var(--sc-espacio-4);
    margin: var(--sc-espacio-4) 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .titulo {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .titulo small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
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
  .valor {
    font-size: var(--sc-texto-xl);
    font-weight: 700;
    margin: var(--sc-espacio-3) 0 var(--sc-espacio-1);
  }
  .positivo {
    color: var(--sc-ok);
  }
  .negativo {
    color: var(--sc-alerta);
  }
  .datos {
    display: grid;
    gap: var(--sc-espacio-1);
    margin: var(--sc-espacio-3) 0;
  }
  .datos div {
    display: flex;
    justify-content: space-between;
  }
  .datos dt {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .datos dd {
    margin: 0;
  }
  .registros {
    list-style: none;
    padding: 0;
    margin: var(--sc-espacio-2) 0;
  }
  .registros li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--sc-espacio-2);
    font-size: var(--sc-texto-sm);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    margin-bottom: var(--sc-espacio-4);
  }
  .formulario label:not(.check),
  .campos label {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .fin {
    justify-content: flex-end;
  }
  .dato {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
  }
  .dato small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
</style>

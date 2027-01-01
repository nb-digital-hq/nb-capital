<!--
  @component
  Las ventas de un periodo y lo que dejó cada artículo.
-->
<script lang="ts">
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { fechaCorta, hoyClave } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import {
    mostradorMarcarAnulada,
    mostradorResumen,
    mostradorVentas
  } from '#lib/core/ipc/capital.ts';
  import type { Negocio, ResumenDeVentas, Venta } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import ReciboVenta from './ReciboVenta.svelte';
  import { linea } from './reciboVenta.ts';

  let { negocio, moneda }: { negocio: Negocio | null; moneda: string } = $props();
  type Periodo = keyof typeof x.mostrador.periodos;
  const acciones = new Acciones();
  const ventas = new Recurso<Venta[]>();
  const resumen = new Recurso<ResumenDeVentas>();
  let periodo = $state<Periodo>('hoy');
  let abierta = $state<number | null>(null);
  let porAnular = $state<Venta | null>(null);

  function desde(p: Periodo): string {
    const hoy = hoyClave();
    if (p === 'hoy') return hoy;
    if (p === 'mes') return `${hoy.slice(0, 7)}-01`;
    const d = new Date(`${hoy}T12:00:00`);
    d.setDate(d.getDate() - 6);
    return d.toISOString().slice(0, 10);
  }
  function cargar() {
    const [a, b] = [desde(periodo), hoyClave()];
    void ventas.cargar(() => mostradorVentas(a, b), a);
    void resumen.cargar(() => mostradorResumen(a, b), a);
  }
  $effect(() => {
    void cambios.version;
    cargar();
  });
  const r = $derived(resumen.datos);
  const metodoDe = (v: Venta) =>
    x.mostrador.metodos[v.metodo as keyof typeof x.mostrador.metodos] ?? '';
  const que = (v: Venta) => v.lineas.map(linea).join(', ');
</script>

<div class="periodo">
  <Segmentado
    etiqueta={x.mostrador.periodo}
    opciones={(['hoy', 'semana', 'mes'] as const).map((p) => ({
      valor: p,
      etiqueta: x.mostrador.periodos[p]
    }))}
    valor={periodo}
    onchange={(p) => (periodo = p)}
  />
</div>
<EstadoCarga
  cargando={ventas.cargando && !ventas.datos}
  fallo={ventas.fallo ?? resumen.fallo}
  reintentar={cargar}
/>

{#if ventas.datos && r}
  {#if ventas.datos.length === 0}
    <div class="panel"><EstadoVacio titulo={x.mostrador.sinVentas} icono="recibo" /></div>
  {:else}
    <div class="ventas">
      <section class="panel">
        <dl>
          <div>
            <dt>{x.mostrador.vendiste}</dt>
            <dd class="cifra">{dinero(r.totalMinor, moneda)}</dd>
          </div>
          <div>
            <dt>{x.mostrador.ganaste}</dt>
            <dd class="cifra">{dinero(r.gananciaMinor, moneda)}</dd>
          </div>
        </dl>
        <p class="ayuda">
          {x.mostrador.cuantas(r.ventas)}{#if r.sinCosto > 0}. {x.mostrador.sinCosto(
              r.sinCosto
            )}{/if}
        </p>
        {#if r.articulos.length}
          <h3>{x.mostrador.loQueDeja}</h3>
          <ul>
            {#each r.articulos as a, i (i)}
              <li class="renglon">
                <div>
                  <strong>{a.nombre}</strong><small
                    >{x.mostrador.unidades(a.cantidad)} · {dinero(a.vendidoMinor, moneda)}</small
                  >
                </div>
                <span class="cifra" class:suave={a.gananciaMinor === null}
                  >{a.gananciaMinor === null
                    ? x.mostrador.costoSinAnotar
                    : dinero(a.gananciaMinor, moneda)}</span
                >
              </li>
            {/each}
          </ul>
        {/if}
      </section>
      <section class="panel">
        <h3>{x.mostrador.pestanas.ventas}</h3>
        <ul>
          {#each ventas.datos as v (v.id)}
            <li class:anulada={v.anulada}>
              <button
                type="button"
                class="renglon"
                aria-expanded={abierta === v.id}
                onclick={() => (abierta = abierta === v.id ? null : v.id)}
              >
                <div>
                  <strong>{que(v)}</strong>
                  <small
                    >{fechaCorta(v.cuando, localeActual())}, {v.cuando.slice(11, 16)} · {metodoDe(
                      v
                    )}{#if v.cliente}{` · ${v.cliente}`}{/if}{#if v.anulada}
                      · {x.mostrador.anulada}{/if}</small
                  >
                </div>
                <span class="cifra">{dinero(v.totalMinor, v.moneda)}</span>
              </button>
              {#if abierta === v.id && !v.anulada}
                <div class="acciones">
                  <ReciboVenta venta={v} {negocio} />
                  <Boton variante="peligro" icono="borrar" onclick={() => (porAnular = v)}
                    ><span>{x.mostrador.anular}</span></Boton
                  >
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    </div>
  {/if}
{/if}

<DialogoConfirmar
  abierto={porAnular !== null}
  titulo={x.mostrador.anularPregunta}
  mensaje={x.mostrador.anularDetalle}
  textoConfirmar={x.mostrador.anular}
  destructivo
  ocupado={acciones.ocupado}
  onconfirmar={() => {
    const id = porAnular?.id;
    porAnular = null;
    if (id !== undefined) void acciones.hacer(() => mostradorMarcarAnulada(id), false);
  }}
  oncerrar={() => (porAnular = null)}
/>

<style>
  .periodo {
    margin-block-end: var(--sc-espacio-4);
  }
  .ventas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 24rem), 1fr));
    align-items: start;
    gap: var(--sc-espacio-4);
  }
  .panel {
    margin: 0;
  }
  dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9rem, 1fr));
    gap: var(--sc-espacio-3);
    margin: 0;
  }
  dt,
  small,
  .suave {
    color: var(--m3c-on-surface-variant);
  }
  dd {
    margin: 0;
    font-size: var(--sc-texto-xl);
    font-weight: 750;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li + li {
    border-block-start: 1px solid var(--m3c-outline-variant);
  }
  .renglon {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-4);
    inline-size: 100%;
    min-block-size: 3.5rem;
    padding: var(--sc-espacio-2) 0;
    border: none;
    border-radius: var(--sc-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: start;
    white-space: normal;
  }
  .renglon > div {
    display: grid;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .anulada :is(strong, .cifra) {
    text-decoration: line-through;
    color: var(--m3c-on-surface-variant);
  }
  .acciones {
    padding-block-end: var(--sc-espacio-3);
  }
</style>

<!--
  @component
  Perfil: identidad, moneda y país, días de pago, fondo de emergencia, avisos
  discretos y las categorías de movimientos.
-->
<script lang="ts">
  import IdentidadPerfil from '#lib/ui/escritorio/IdentidadPerfil.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import SelectorIcono from '#lib/ui/capital/SelectorIcono.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';
  import { untrack } from 'svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import {
    perfilCambiar,
    type CambioPerfil,
    type Categoria,
    type NuevaCategoria
  } from '#lib/core/ipc/index.ts';
  import { categoriaArchivar, categoriaCrear, categoriaEditar } from '#lib/core/ipc/capital.ts';
  import { resumen, actualizarResumen } from '#lib/core/resumen.svelte.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { MONEDAS, categorias, seguirCompartidos } from '#lib/core/capital.svelte.ts';

  const vista = subvista('perfil', 'dinero');
  const acciones = new Acciones();
  let cambio = $state<CambioPerfil>({
    nombre: null,
    moneda: null,
    pais: null,
    diasDePago: [],
    mesesColchon: 6,
    avisosDiscretos: false
  });
  let nuevoDia = $state<number | null>(null);

  $effect(() => seguirCompartidos());
  /* El borrador se rellena con el perfil confirmado cada vez que llega otro. */
  $effect(() => {
    const p = resumen.datos?.perfil;
    if (!p) return;
    untrack(() => {
      cambio = {
        nombre: null,
        moneda: p.moneda,
        pais: p.pais,
        diasDePago: [...p.diasDePago],
        mesesColchon: p.mesesColchon,
        avisosDiscretos: p.avisosDiscretos
      };
    });
  });
  function agregarDia() {
    const d = nuevoDia;
    const dias = cambio.diasDePago ?? [];
    if (d && d >= 1 && d <= 31 && !dias.includes(d))
      cambio.diasDePago = [...dias, d].sort((a, b) => a - b);
    nuevoDia = null;
  }

  // Categorías
  let tipoCat = $state<'expense' | 'income'>('expense');
  let verArchivadas = $state(false);
  let cajon = $state(false);
  let editando = $state<Categoria | null>(null);
  let nc = $state<NuevaCategoria>({ nombre: '', tipo: 'expense', icono: 'etiqueta' });
  const lista = $derived(
    (categorias.datos ?? []).filter((c) => c.tipo === tipoCat && (verArchivadas || !c.archivada))
  );
  function abrir(c: Categoria | null) {
    editando = c;
    nc = c
      ? { nombre: c.nombre, tipo: c.tipo, icono: c.icono }
      : { nombre: '', tipo: tipoCat, icono: 'etiqueta' };
    cajon = true;
  }
</script>

<IdentidadPerfil />
<Secciones
  clave="perfil"
  etiqueta={textos.nav.perfil}
  opciones={[
    { id: 'dinero', titulo: tc.perfil.pestanas.dinero },
    { id: 'categorias', titulo: tc.perfil.pestanas.categorias }
  ]}
  bind:actual={vista.actual}
/>

{#if vista.actual === 'dinero'}
  <EstadoCarga
    cargando={resumen.cargando && !resumen.datos}
    fallo={resumen.fallo}
    reintentar={() => void actualizarResumen()}
  />
  <form
    class="panel formulario"
    onsubmit={(e) => {
      e.preventDefault();
      void acciones.hacer(async () => {
        await perfilCambiar($state.snapshot(cambio));
        await actualizarResumen();
      });
    }}
  >
    <h2>{tc.perfil.paisMoneda}</h2>
    <div class="campos">
      <Selector
        etiqueta={tc.bienvenida.pais}
        opciones={Object.entries(tc.paises).map(([k, v]) => ({
          valor: k as string | null,
          etiqueta: v
        }))}
        bind:valor={cambio.pais}
      />
      <Selector
        etiqueta={tc.bienvenida.moneda}
        opciones={MONEDAS.map((m) => ({
          valor: m as string | null,
          etiqueta: `${m} · ${tc.monedas[m]}`
        }))}
        bind:valor={cambio.moneda}
      />
    </div>
    <p class="ayuda">{tc.perfil.monedaAyuda}</p>

    <h2>{tc.bienvenida.nomina}</h2>
    <p class="ayuda">{tc.bienvenida.nominaSub}</p>
    <div class="dias">
      {#each cambio.diasDePago ?? [] as d (d)}
        <span class="dia">
          {tc.comun.dia}
          {d}
          <button
            type="button"
            class="quitar"
            aria-label={tc.bienvenida.quitarDia(d)}
            onclick={() => (cambio.diasDePago = (cambio.diasDePago ?? []).filter((x) => x !== d))}
            ><Icon nombre="cerrar" tamano={16} /></button
          >
        </span>
      {/each}
    </div>
    <div class="agregar-dia">
      <label
        >{tc.bienvenida.diasDePago}<input
          type="number"
          min="1"
          max="31"
          bind:value={nuevoDia}
          onkeydown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              agregarDia();
            }
          }}
        /></label
      >
      <Boton type="button" icono="mas" onclick={agregarDia}>{tc.bienvenida.agregarDia}</Boton>
    </div>

    <div class="campos">
      <label
        >{tc.perfil.colchon}<input
          type="number"
          min="1"
          max="24"
          bind:value={cambio.mesesColchon}
        /></label
      >
    </div>
    <p class="ayuda">{tc.perfil.colchonAyuda}</p>

    <label class="check"
      ><input
        type="checkbox"
        checked={!!cambio.avisosDiscretos}
        onchange={(e) => (cambio.avisosDiscretos = e.currentTarget.checked)}
      />{tc.perfil.discretos}</label
    >
    <p class="ayuda">{tc.perfil.discretosAyuda}</p>

    <div class="acciones fin">
      <Boton type="submit" variante="primario" ocupado={acciones.ocupado}>{tc.comun.guardar}</Boton>
    </div>
  </form>
{:else}
  <section class="panel">
    <p class="ayuda">{tc.perfil.categoriasSub}</p>
    <div class="barra">
      <Selector
        etiqueta={tc.movimientos.tipo}
        opciones={(['expense', 'income'] as const).map((t) => ({
          valor: t,
          etiqueta: tc.perfil.tiposCategoria[t]
        }))}
        bind:valor={tipoCat}
      />
      <label class="check"
        ><input type="checkbox" bind:checked={verArchivadas} />{tc.perfil.archivadas}</label
      >
      <Boton variante="primario" icono="mas" onclick={() => abrir(null)}
        >{tc.perfil.nuevaCategoria}</Boton
      >
    </div>
    <ul class="categorias">
      {#each lista as c (c.id)}
        <li class:archivada={c.archivada}>
          <span class="icono-cat"><Icon nombre={iconoDe(c.icono)} tamano={18} /></span>
          <span class="nombre">{c.nombre}</span>
          <Boton
            variante="texto"
            icono="editar"
            aria-label={tc.comun.editar}
            onclick={() => abrir(c)}
          />
          {#if !c.clave}
            <Boton
              variante="texto"
              onclick={() => void acciones.hacer(() => categoriaArchivar(c.id, !c.archivada))}
              >{c.archivada ? tc.comun.desarchivar : tc.comun.archivar}</Boton
            >
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

{#if cajon}
  <Cajon
    titulo={editando ? tc.perfil.editarCategoria : tc.perfil.nuevaCategoria}
    icono="etiqueta"
    oncerrar={() => (cajon = false)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const datos = { ...$state.snapshot(nc), nombre: nc.nombre.trim() };
        void acciones.hacer(async () => {
          if (editando) await categoriaEditar(editando.id, datos);
          else await categoriaCrear(datos);
          cajon = false;
        });
      }}
    >
      <div class="campos">
        <label>{tc.comun.nombre}<input bind:value={nc.nombre} maxlength="40" required /></label>
        {#if !editando}
          <Selector
            etiqueta={tc.movimientos.tipo}
            opciones={(['expense', 'income'] as const).map((t) => ({
              valor: t as string,
              etiqueta: tc.perfil.tiposCategoria[t]
            }))}
            bind:valor={nc.tipo}
          />
        {/if}
      </div>
      <SelectorIcono bind:valor={nc.icono} />
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{/if}

<style>
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .formulario h2 {
    margin: var(--sc-espacio-3) 0 0;
  }
  .formulario label:not(.check) {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .dias {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .dia {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-tinte);
    color: var(--m3c-on-surface);
  }
  .quitar {
    display: grid;
    place-items: center;
    border: none;
    background: transparent;
    color: inherit;
    cursor: pointer;
    min-inline-size: 2rem;
    min-block-size: 2rem;
  }
  .agregar-dia {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .barra {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .categorias {
    list-style: none;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 18rem), 1fr));
    gap: var(--sc-espacio-2);
  }
  .categorias li {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-2);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .archivada {
    opacity: 0.6;
  }
  .nombre {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .icono-cat {
    display: grid;
    place-items: center;
    inline-size: 2rem;
    block-size: 2rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-tinte);
    color: var(--m3c-primary);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

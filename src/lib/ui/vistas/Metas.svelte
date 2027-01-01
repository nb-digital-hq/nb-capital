<!--
  @component
  El tablero de metas vivas y el semáforo de deseos.
-->
<script lang="ts">
  import {
    deseoBorrar,
    deseoCerrar,
    deseoCrear,
    deseoEditar,
    deseosListar,
    hitoBorrar,
    hitoCrear,
    hitoMarcar,
    metaBorrar,
    metaCrear,
    metaEditar,
    metaLograr,
    metaMover,
    metasListar
  } from '#lib/core/ipc/capital.ts';
  import { metaImagen, metaImagenQuitar } from '#lib/core/ipc/index.ts';
  import type { Deseo, Meta, NuevaMeta, NuevoDeseo } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import {
    MONEDAS,
    bolsillos,
    fechaCorta,
    monedaBase,
    seguirCompartidos
  } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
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
  import CampoImagen from '#lib/ui/experiencias/CampoImagen.svelte';
  import SelectorEscena from '#lib/ui/experiencias/SelectorEscena.svelte';
  import { imagenPequena } from '#lib/core/imagen-pequena.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import TarjetaMeta from '#lib/ui/capital/TarjetaMeta.svelte';

  const vista = subvista('metas', 'tablero');
  const acciones = new Acciones();
  const metas = new Recurso<Meta[]>();
  const deseos = new Recurso<Deseo[]>();
  let posiciones = $state<Record<number, [number, number]>>({});
  let cajon = $state<'meta' | 'deseo' | null>(null);
  let abierta = $state<Meta | null>(null);
  let editandoDeseo = $state<Deseo | null>(null);

  $effect(() => seguirCompartidos());
  $effect(() => {
    void cambios.version;
    if (vista.actual === 'tablero') void metas.cargar(metasListar);
    else void deseos.cargar(deseosListar);
  });
  const conPosicion = $derived(
    (metas.datos ?? []).map((m) => {
      const p = posiciones[m.id];
      return p ? { ...m, x: p[0], y: p[1] } : m;
    })
  );

  function mover(m: Meta, x: number, y: number, final: boolean) {
    posiciones = { ...posiciones, [m.id]: [x, y] };
    if (final) void metaMover(m.id, x, y).catch(() => {});
  }

  // Meta
  let meta = $state<NuevaMeta>(nuevaMeta());
  let objetivo = $state<number | null>(null);
  function nuevaMeta(): NuevaMeta {
    return {
      titulo: '',
      historia: null,
      objetivoMinor: 0,
      moneda: monedaBase(),
      fechaLimite: null,
      bolsillo: null,
      ritmo: 'monthly',
      foto: null,
      escena: null
    };
  }
  function abrirMeta(m: Meta | null) {
    abierta = m;
    meta = m
      ? {
          titulo: m.titulo,
          historia: m.historia,
          objetivoMinor: m.objetivoMinor,
          moneda: m.moneda,
          fechaLimite: m.fechaLimite,
          bolsillo: m.bolsillo,
          ritmo: m.ritmo,
          foto: m.foto,
          escena: m.escena
        }
      : nuevaMeta();
    objetivo = meta.objetivoMinor || null;
    cajon = 'meta';
    // Una imagen de antes solo vivía en este equipo: al editar pasa a la meta y se sincroniza.
    if (m?.tieneImagen && !m.foto)
      void metaImagen(m.id)
        .then(async (vieja) => vieja && imagenPequena(await (await fetch(vieja)).blob(), 480))
        .then((nueva) => {
          if (nueva && abierta?.id === m.id && !meta.foto) meta.foto = nueva;
        })
        .catch(() => {});
  }
  let hitoTitulo = $state('');
  let hitoMonto = $state<number | null>(null);

  // Deseo
  let deseo = $state<NuevoDeseo>(nuevoDeseo());
  let precio = $state<number | null>(null);
  function nuevoDeseo(): NuevoDeseo {
    return {
      titulo: '',
      precioMinor: 0,
      moneda: monedaBase(),
      prioridad: 3,
      nivel: 'want',
      bolsillo: null,
      paraCuando: null
    };
  }
  function abrirDeseo(d: Deseo | null) {
    editandoDeseo = d;
    deseo = d
      ? {
          titulo: d.titulo,
          precioMinor: d.precioMinor,
          moneda: d.moneda,
          prioridad: d.prioridad,
          nivel: d.nivel,
          bolsillo: d.bolsillo,
          paraCuando: d.paraCuando
        }
      : nuevoDeseo();
    precio = deseo.precioMinor || null;
    cajon = 'deseo';
  }
  const abiertos = $derived((deseos.datos ?? []).filter((d) => !d.comprado));
  const opcionesBolsillo = $derived([
    { valor: null as number | null, etiqueta: tc.comun.ninguno },
    ...(bolsillos.datos ?? [])
      .filter((b) => !b.archivado)
      .map((b) => ({ valor: b.id as number | null, etiqueta: b.nombre }))
  ]);
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.metas.titulo}</h1>
    <p class="subtitulo">{tc.metas.sub}</p>
  </div>
  <Boton
    variante="primario"
    icono="mas"
    onclick={() => (vista.actual === 'tablero' ? abrirMeta(null) : abrirDeseo(null))}
    >{vista.actual === 'tablero' ? tc.metas.nueva : tc.deseos.nuevo}</Boton
  >
</div>

<Secciones
  clave="metas"
  etiqueta={tc.metas.titulo}
  opciones={[
    { id: 'tablero', titulo: tc.metas.pestanas.tablero },
    { id: 'deseos', titulo: tc.metas.pestanas.deseos }
  ]}
  bind:actual={vista.actual}
/>

{#if vista.actual === 'tablero'}
  <EstadoCarga
    cargando={metas.cargando && !metas.datos}
    fallo={metas.fallo}
    reintentar={() => void metas.cargar(metasListar)}
  />
  {#if metas.datos?.length === 0}
    <EstadoVacio titulo={tc.metas.vacio} icono="metas" />
  {:else if metas.datos}
    <p class="ayuda">{tc.metas.mover}</p>
    <div class="tablero">
      {#each conPosicion as m (m.id)}
        <TarjetaMeta
          meta={m}
          onmover={(x, y, f) => mover(m, x, y, f)}
          onabrir={() => abrirMeta(m)}
        />
      {/each}
    </div>
  {/if}
{:else}
  <p class="ayuda">{tc.deseos.explicacion}</p>
  <EstadoCarga
    cargando={deseos.cargando && !deseos.datos}
    fallo={deseos.fallo}
    reintentar={() => void deseos.cargar(deseosListar)}
  />
  {#if deseos.datos && abiertos.length === 0}<EstadoVacio
      titulo={tc.deseos.vacio}
      icono="semaforo"
    />{/if}
  <ul class="deseos">
    {#each abiertos as d (d.id)}
      <li class="panel" data-luz={d.luz}>
        <span class="luz" aria-hidden="true"></span>
        <div class="texto">
          <strong>{d.titulo}</strong>
          <small
            >{tc.deseos.luces[d.luz]}{d.mesesParaLograrlo !== null && d.luz !== 'verde'
              ? ` · ${tc.deseos.mesesPara(d.mesesParaLograrlo)}`
              : ''}</small
          >
          <small
            >{tc.deseos.niveles[d.nivel as 'need' | 'want'] ?? ''} · {tc.deseos.prioridad}
            {d.prioridad}{d.paraCuando
              ? ` · ${fechaCorta(d.paraCuando, localeActual())}`
              : ''}</small
          >
        </div>
        <span class="cifra precio">{dinero(d.precioMinor, d.moneda)}</span>
        <div class="acciones">
          <Boton
            variante="texto"
            icono="editar"
            aria-label={tc.comun.editar}
            onclick={() => abrirDeseo(d)}
          />
          <Boton
            variante="texto"
            icono="comprobado"
            onclick={() => void acciones.hacer(() => deseoCerrar(d.id, 'bought'))}
            >{tc.deseos.comprado}</Boton
          >
          <Boton
            variante="texto"
            onclick={() => void acciones.hacer(() => deseoCerrar(d.id, 'discarded'))}
            >{tc.deseos.descartado}</Boton
          >
        </div>
      </li>
    {/each}
  </ul>
{/if}

{#if cajon === 'meta'}
  <Cajon
    titulo={abierta ? tc.metas.editar : tc.metas.nueva}
    icono="metas"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!objetivo) return;
        const datos = {
          ...$state.snapshot(meta),
          titulo: meta.titulo.trim(),
          historia: meta.historia?.trim() || null,
          objetivoMinor: objetivo
        };
        void acciones.hacer(async () => {
          if (abierta) {
            await metaEditar(abierta.id, datos);
            if (abierta.tieneImagen) await metaImagenQuitar(abierta.id);
          } else await metaCrear(datos);
          cajon = null;
        });
      }}
    >
      <label>{tc.metas.titulo_}<input bind:value={meta.titulo} maxlength="80" required /></label>
      <label
        >{tc.metas.historia}<textarea
          rows="3"
          maxlength="1000"
          value={meta.historia ?? ''}
          oninput={(e) => (meta.historia = e.currentTarget.value)}></textarea></label
      >
      <div class="campos">
        <CampoDinero
          etiqueta={tc.metas.objetivo}
          bind:valor={objetivo}
          moneda={meta.moneda}
          requerido
        />
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={meta.moneda}
        />
        <label
          >{tc.metas.fechaLimite}<input
            type="date"
            value={meta.fechaLimite ?? ''}
            oninput={(e) => (meta.fechaLimite = e.currentTarget.value || null)}
          /></label
        >
        <Selector
          etiqueta={tc.metas.ritmo}
          opciones={(['monthly', 'weekly'] as const).map((r) => ({
            valor: r as string,
            etiqueta: tc.metas.ritmos[r]
          }))}
          bind:valor={meta.ritmo}
        />
        <Selector
          etiqueta={tc.comun.bolsillo}
          opciones={opcionesBolsillo}
          bind:valor={meta.bolsillo}
        />
      </div>
      <CampoImagen etiqueta={x.metas.foto} bind:valor={meta.foto} icono="metas" lado={480} />
      {#if !meta.foto}<SelectorEscena bind:valor={meta.escena} />{/if}
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
    {#if abierta}
      {@const m = abierta}
      <div class="acciones">
        <Boton
          icono="comprobado"
          onclick={() =>
            void acciones.hacer(async () => {
              await metaLograr(m.id, !m.lograda);
              cajon = null;
            })}>{m.lograda ? tc.comun.desarchivar : tc.metas.marcarLograda}</Boton
        >
        <BotonEliminar
          tamano="fila"
          eliminar={async () => {
            await metaBorrar(m.id);
            cajon = null;
          }}
        />
      </div>
      <h3>{tc.metas.hitos}</h3>
      <ul class="hitos">
        {#each m.hitos as h (h.id)}
          <li>
            <label class="check"
              ><input
                type="checkbox"
                checked={!!h.hecho}
                onchange={(e) =>
                  void acciones.hacer(() => hitoMarcar(h.id, e.currentTarget.checked), false)}
              />{h.titulo}</label
            >
            <span class="cifra">{dinero(h.montoMinor, m.moneda)}</span>
            <Boton
              variante="texto"
              icono="borrar"
              aria-label={tc.comun.eliminar}
              onclick={() => void acciones.hacer(() => hitoBorrar(h.id), false)}
            />
          </li>
        {/each}
      </ul>
      <form
        class="campos"
        onsubmit={(e) => {
          e.preventDefault();
          if (!hitoTitulo.trim()) return;
          void acciones.hacer(async () => {
            await hitoCrear(m.id, hitoTitulo.trim(), hitoMonto ?? 0, null);
            hitoTitulo = '';
            hitoMonto = null;
          }, false);
        }}
      >
        <label>{tc.metas.nuevoHito}<input bind:value={hitoTitulo} maxlength="80" /></label>
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={hitoMonto} moneda={m.moneda} />
        <Boton type="submit" icono="mas">{tc.comun.crear}</Boton>
      </form>
    {/if}
  </Cajon>
{:else if cajon === 'deseo'}
  <Cajon
    titulo={editandoDeseo ? tc.deseos.editar : tc.deseos.nuevo}
    icono="semaforo"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!precio) return;
        const datos = {
          ...$state.snapshot(deseo),
          titulo: deseo.titulo.trim(),
          precioMinor: precio
        };
        void acciones.hacer(async () => {
          if (editandoDeseo) await deseoEditar(editandoDeseo.id, datos);
          else await deseoCrear(datos);
          cajon = null;
        });
      }}
    >
      <label>{tc.deseos.titulo}<input bind:value={deseo.titulo} maxlength="80" required /></label>
      <div class="campos">
        <CampoDinero
          etiqueta={tc.deseos.precio}
          bind:valor={precio}
          moneda={deseo.moneda}
          requerido
        />
        <Selector
          etiqueta={tc.deseos.nivel}
          opciones={(['need', 'want'] as const).map((n) => ({
            valor: n as string,
            etiqueta: tc.deseos.niveles[n]
          }))}
          bind:valor={deseo.nivel}
        />
        <label
          >{tc.deseos.prioridad} (1–5)<input
            type="number"
            min="1"
            max="5"
            bind:value={deseo.prioridad}
          /></label
        >
        <label
          >{tc.deseos.paraCuando}<input
            type="date"
            value={deseo.paraCuando ?? ''}
            oninput={(e) => (deseo.paraCuando = e.currentTarget.value || null)}
          /></label
        >
        <Selector
          etiqueta={tc.comun.bolsillo}
          opciones={opcionesBolsillo}
          bind:valor={deseo.bolsillo}
        />
      </div>
      <div class="acciones fin">
        {#if editandoDeseo}
          {@const id = editandoDeseo.id}
          <BotonEliminar
            tamano="fila"
            eliminar={async () => {
              await deseoBorrar(id);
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
{/if}

<style>
  .tablero {
    container-type: inline-size;
    position: relative;
    min-block-size: 46rem;
    border-radius: var(--nb-radio-tarjeta);
    background:
      radial-gradient(circle at 1px 1px, var(--m3c-outline-variant) 1px, transparent 0) 0 0 / 1.5rem
        1.5rem,
      var(--m3c-surface-container-low);
    overflow: hidden;
    margin-top: var(--sc-espacio-3);
  }
  .deseos {
    list-style: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .deseos li {
    margin: 0;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2) var(--sc-espacio-4);
  }
  .deseos li .acciones {
    grid-column: 2 / -1;
  }
  .luz {
    inline-size: 1rem;
    block-size: 1rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-alerta);
  }
  [data-luz='verde'] .luz {
    background: var(--sc-ok);
  }
  [data-luz='amarillo'] .luz {
    background: var(--sc-aviso);
  }
  /* Sin tasa no hay veredicto: ni verde ni rojo. */
  [data-luz='sinTasa'] .luz {
    background: var(--m3c-outline-variant);
  }
  .texto {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .texto small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .precio {
    font-weight: 650;
  }
  .hitos {
    list-style: none;
    padding: 0;
  }
  .hitos li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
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
</style>

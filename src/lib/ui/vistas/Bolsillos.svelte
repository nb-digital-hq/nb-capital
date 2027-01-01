<!--
  @component
  Presupuesto por sobres: bolsillos, dinero por asignar, reparto de nómina con
  reglas en un clic, mover entre bolsillos y sugerencias de reasignación.
-->
<script lang="ts">
  import {
    bolsilloArchivar,
    bolsilloCrear,
    bolsilloEditar,
    bolsillosDistribuir,
    bolsillosGuardarReglas,
    bolsillosMover,
    bolsillosPorAsignar,
    bolsillosReglas,
    bolsillosSugerencias,
    bolsillosVistaReparto
  } from '#lib/core/ipc/capital.ts';
  import type { Bolsillo, NuevoBolsillo, Regla, Sugerencia } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { bolsillos, monedaBase, seguirCompartidos } from '#lib/core/capital.svelte.ts';
  import { aBp, dinero } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Progreso from '#lib/ui/capital/Progreso.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import SelectorIcono from '#lib/ui/capital/SelectorIcono.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';

  const acciones = new Acciones();
  const porAsignar = new Recurso<number>();
  const reglas = new Recurso<Regla[]>();
  const sugerencias = new Recurso<Sugerencia[]>();
  let cajon = $state<'bolsillo' | 'mover' | 'reparto' | 'reglas' | null>(null);
  let editando = $state<Bolsillo | null>(null);
  const moneda = $derived(monedaBase());

  $effect(() => seguirCompartidos());
  $effect(() => {
    void cambios.version;
    void porAsignar.cargar(bolsillosPorAsignar);
    void reglas.cargar(bolsillosReglas);
    void sugerencias.cargar(bolsillosSugerencias);
  });
  const activos = $derived((bolsillos.datos ?? []).filter((b) => !b.archivado));
  const nombre = (id: number | null) =>
    activos.find((b) => b.id === id)?.nombre ?? tc.bolsillos.sinAsignar;

  // Formulario de bolsillo
  let b = $state<NuevoBolsillo>({
    nombre: '',
    tipo: 'spending',
    metaMensualMinor: 0,
    icono: 'sobre',
    acumula: true
  });
  let metaB = $state<number | null>(null);
  function abrirBolsillo(x: Bolsillo | null) {
    editando = x;
    b = x
      ? {
          nombre: x.nombre,
          tipo: x.tipo,
          metaMensualMinor: x.metaMensualMinor,
          icono: x.icono,
          acumula: x.acumula
        }
      : { nombre: '', tipo: 'spending', metaMensualMinor: 0, icono: 'sobre', acumula: true };
    metaB = b.metaMensualMinor || null;
    cajon = 'bolsillo';
  }

  // Mover
  let desde = $state<number | null>(null);
  let hacia = $state<number | null>(null);
  let montoMover = $state<number | null>(null);

  // Reparto
  let recibido = $state<number | null>(null);
  let vistaReparto = $state<[number, number][]>([]);
  $effect(() => {
    const r = recibido;
    if (!r || cajon !== 'reparto') {
      vistaReparto = [];
      return;
    }
    void bolsillosVistaReparto(r)
      .then((v) => (vistaReparto = v))
      .catch(() => (vistaReparto = []));
  });

  // Reglas
  let borradorReglas = $state<{ bolsillo: number; modo: string; valor: number | null }[]>([]);
  function abrirReglas() {
    borradorReglas = (reglas.datos ?? []).map((r) => ({
      bolsillo: r.bolsillo,
      modo: r.modo,
      valor: r.modo === 'percent' ? r.valor / 100 : r.valor
    }));
    cajon = 'reglas';
  }
  const TIPOS = ['spending', 'savings', 'emergency', 'goal'] as const;
  const MODOS = ['fixed', 'percent', 'remainder'] as const;
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.bolsillos.titulo}</h1>
    <p class="subtitulo">{tc.bolsillos.sub}</p>
  </div>
  <div class="acciones">
    <Boton
      icono="transferir"
      onclick={() => {
        desde = null;
        hacia = activos[0]?.id ?? null;
        montoMover = null;
        cajon = 'mover';
      }}>{tc.bolsillos.mover}</Boton
    >
    <Boton
      icono="nomina"
      onclick={() => {
        recibido = null;
        cajon = 'reparto';
      }}>{tc.bolsillos.reparto}</Boton
    >
    <Boton variante="primario" icono="mas" onclick={() => abrirBolsillo(null)}
      >{tc.bolsillos.nuevo}</Boton
    >
  </div>
</div>

<section class="panel por-asignar" class:negativo={(porAsignar.datos ?? 0) < 0}>
  <div>
    <p class="rotulo-dato"><Icon nombre="sobre" tamano={18} />{tc.bolsillos.porAsignar}</p>
    <p class="cifra grande">{dinero(porAsignar.datos, moneda)}</p>
    <p class="ayuda">{tc.bolsillos.porAsignarSub}</p>
  </div>
  <Boton onclick={abrirReglas} icono="ajustes">{tc.bolsillos.reglas}</Boton>
</section>

<EstadoCarga
  cargando={bolsillos.cargando && !bolsillos.datos}
  fallo={bolsillos.fallo}
  reintentar={() => seguirCompartidos()}
/>
{#if bolsillos.datos && activos.length === 0}<EstadoVacio
    titulo={tc.bolsillos.vacio}
    icono="sobre"
  />{/if}

<div class="rejilla">
  {#each activos as x (x.id)}
    {@const uso = x.metaMensualMinor > 0 ? x.gastadoMesMinor / x.metaMensualMinor : 0}
    <article class="panel bolsillo">
      <header>
        <span class="icono-cat"><Icon nombre={iconoDe(x.icono, 'sobre')} tamano={20} /></span>
        <div class="titulo">
          <strong>{x.nombre}</strong>
          <small>{tc.bolsillos.tipos[x.tipo as keyof typeof tc.bolsillos.tipos] ?? x.tipo}</small>
        </div>
        <Boton
          variante="texto"
          icono="editar"
          aria-label={tc.comun.editar}
          onclick={() => abrirBolsillo(x)}
        />
      </header>
      <p class="cifra saldo" class:negativo={x.saldoMinor < 0}>{dinero(x.saldoMinor, moneda)}</p>
      <p class="ayuda">{tc.bolsillos.disponible}</p>
      {#if x.metaMensualMinor > 0}
        <Progreso
          valor={uso}
          etiqueta={tc.bolsillos.gastadoMes}
          tono={uso > 1 ? 'alerta' : uso > 0.85 ? 'aviso' : 'ok'}
        />
      {/if}
      <dl class="datos">
        <div>
          <dt>{tc.bolsillos.gastadoMes}</dt>
          <dd class="cifra">{dinero(x.gastadoMesMinor, moneda)}</dd>
        </div>
        <div>
          <dt>{tc.bolsillos.metaMensual}</dt>
          <dd class="cifra">{dinero(x.metaMensualMinor, moneda)}</dd>
        </div>
        <div>
          <dt>{tc.bolsillos.promedio}</dt>
          <dd class="cifra">{dinero(x.promedio3mMinor, moneda)}</dd>
        </div>
      </dl>
    </article>
  {/each}
</div>

{#if sugerencias.datos?.length}
  <section class="panel">
    <h2>{tc.bolsillos.sugerencias}</h2>
    <ul class="sugerencias">
      {#each sugerencias.datos as s (s.bolsillo)}
        {@const actual = activos.find((x) => x.id === s.bolsillo)}
        <li>
          <span
            >{tc.bolsillos.sugerencia(
              s.nombre,
              dinero(s.metaActualMinor, moneda),
              dinero(s.metaSugeridaMinor, moneda)
            )}</span
          >
          {#if actual}
            <Boton
              ocupado={acciones.ocupado}
              onclick={() =>
                void acciones.hacer(() =>
                  bolsilloEditar(actual.id, {
                    nombre: actual.nombre,
                    tipo: actual.tipo,
                    metaMensualMinor: s.metaSugeridaMinor,
                    icono: actual.icono,
                    acumula: actual.acumula
                  })
                )}>{tc.bolsillos.aplicar}</Boton
            >
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}

{#if cajon === 'bolsillo'}
  <Cajon
    titulo={editando ? tc.bolsillos.editar : tc.bolsillos.nuevo}
    icono="sobre"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const datos = {
          ...$state.snapshot(b),
          nombre: b.nombre.trim(),
          metaMensualMinor: metaB ?? 0
        };
        void acciones.hacer(async () => {
          if (editando) await bolsilloEditar(editando.id, datos);
          else await bolsilloCrear(datos);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label>{tc.comun.nombre}<input bind:value={b.nombre} maxlength="40" required /></label>
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={TIPOS.map((t) => ({ valor: t as string, etiqueta: tc.bolsillos.tipos[t] }))}
          bind:valor={b.tipo}
        />
        <CampoDinero etiqueta={tc.bolsillos.metaMensual} bind:valor={metaB} {moneda} />
      </div>
      <label class="check"
        ><input type="checkbox" bind:checked={b.acumula} />{tc.bolsillos.acumula}</label
      >
      <SelectorIcono bind:valor={b.icono} />
      <div class="acciones fin">
        {#if editando}
          {@const id = editando.id}
          <Boton
            variante="texto"
            onclick={() =>
              void acciones.hacer(async () => {
                await bolsilloArchivar(id, true);
                cajon = null;
              })}>{tc.comun.archivar}</Boton
          >
        {/if}
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'mover'}
  <Cajon titulo={tc.bolsillos.mover} icono="transferir" oncerrar={() => (cajon = null)}>
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!montoMover || desde === hacia) return;
        void acciones.hacer(async () => {
          await bolsillosMover(desde, hacia, montoMover ?? 0, null);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <Selector
          etiqueta={tc.bolsillos.desde}
          opciones={[
            { valor: null as number | null, etiqueta: tc.bolsillos.sinAsignar },
            ...activos.map((x) => ({ valor: x.id as number | null, etiqueta: x.nombre }))
          ]}
          bind:valor={desde}
        />
        <Selector
          etiqueta={tc.bolsillos.hacia}
          opciones={[
            { valor: null as number | null, etiqueta: tc.bolsillos.sinAsignar },
            ...activos.map((x) => ({ valor: x.id as number | null, etiqueta: x.nombre }))
          ]}
          bind:valor={hacia}
        />
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={montoMover} {moneda} requerido />
      </div>
      <div class="acciones fin">
        <Boton
          type="submit"
          variante="primario"
          ocupado={acciones.ocupado}
          deshabilitado={desde === hacia}>{tc.bolsillos.mover}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'reparto'}
  <Cajon titulo={tc.bolsillos.reparto} icono="nomina" oncerrar={() => (cajon = null)}>
    <p class="ayuda">{tc.bolsillos.repartoSub}</p>
    <div class="campos">
      <CampoDinero etiqueta={tc.bolsillos.recibido} bind:valor={recibido} {moneda} />
    </div>
    {#if vistaReparto.length}
      <h3>{tc.bolsillos.vistaPrevia}</h3>
      <ul class="reparto">
        {#each vistaReparto as [id, monto] (id)}<li>
            <span>{nombre(id)}</span><span class="cifra">{dinero(monto, moneda)}</span>
          </li>{/each}
      </ul>
      <Boton
        variante="primario"
        ocupado={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await bolsillosDistribuir(recibido ?? 0);
            cajon = null;
          })}>{tc.bolsillos.repartir}</Boton
      >
    {:else if recibido}
      <p class="ayuda">{tc.bolsillos.reglasSub}</p>
      <Boton onclick={abrirReglas}>{tc.bolsillos.reglas}</Boton>
    {/if}
  </Cajon>
{:else if cajon === 'reglas'}
  <Cajon titulo={tc.bolsillos.reglas} icono="ajustes" oncerrar={() => (cajon = null)}>
    <p class="ayuda">{tc.bolsillos.reglasSub}</p>
    {#each borradorReglas as r, i (i)}
      <div class="campos regla">
        <Selector
          etiqueta={tc.comun.bolsillo}
          opciones={activos.map((x) => ({ valor: x.id, etiqueta: x.nombre }))}
          bind:valor={r.bolsillo}
        />
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={MODOS.map((m) => ({ valor: m as string, etiqueta: tc.bolsillos.modos[m] }))}
          bind:valor={r.modo}
        />
        {#if r.modo === 'fixed'}
          <CampoDinero etiqueta={tc.bolsillos.valor} bind:valor={r.valor} {moneda} />
        {:else if r.modo === 'percent'}
          <label
            >{tc.bolsillos.valor} (%)<input
              type="number"
              min="0"
              max="100"
              step="0.1"
              bind:value={r.valor}
            /></label
          >
        {/if}
        <Boton
          variante="texto"
          icono="borrar"
          aria-label={tc.comun.eliminar}
          onclick={() => (borradorReglas = borradorReglas.filter((_, j) => j !== i))}
        />
      </div>
    {/each}
    <div class="acciones">
      <Boton
        icono="mas"
        deshabilitado={activos.length === 0}
        onclick={() =>
          (borradorReglas = [
            ...borradorReglas,
            { bolsillo: activos[0]?.id ?? 0, modo: 'fixed', valor: null }
          ])}>{tc.bolsillos.agregarRegla}</Boton
      >
      <Boton
        variante="primario"
        ocupado={acciones.ocupado}
        onclick={() =>
          void acciones.hacer(async () => {
            await bolsillosGuardarReglas(
              borradorReglas.map((r) => ({
                bolsillo: r.bolsillo,
                modo: r.modo,
                valor: r.modo === 'percent' ? aBp(r.valor) : r.modo === 'fixed' ? (r.valor ?? 0) : 0
              }))
            );
            cajon = null;
          })}>{tc.comun.guardar}</Boton
      >
    </div>
  </Cajon>
{/if}

<style>
  .por-asignar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-4);
    margin-bottom: var(--sc-espacio-4);
  }
  .grande {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
    margin: var(--sc-espacio-1) 0;
  }
  .negativo .grande,
  .saldo.negativo {
    color: var(--sc-alerta);
  }
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--sc-espacio-4);
    margin-bottom: var(--sc-espacio-4);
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
  .saldo {
    font-size: var(--sc-texto-xl);
    font-weight: 700;
    margin: var(--sc-espacio-3) 0 0;
  }
  .datos {
    display: grid;
    gap: var(--sc-espacio-1);
    margin: var(--sc-espacio-3) 0 0;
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
  .sugerencias,
  .reparto {
    list-style: none;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .sugerencias li,
  .reparto li {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .formulario label:not(.check),
  .regla label {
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

<!--
  @component
  El cierre del mes: seis pasos cortos y cada uno se resuelve ahí mismo. Se guarda por dónde
  iba, no lleva rachas ni notas, y cerrar un mes no bloquea nada.
-->
<script lang="ts">
  import { goto } from '$app/navigation';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { categorias, fechaCorta, seguirCompartidos } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  import {
    bolsillosDistribuir,
    bolsillosMover,
    bolsillosVistaReparto,
    cierreCerrar,
    cierreMarcarPaso,
    cierreVer,
    hallazgoMarcarRevisado,
    movimientosBorrar,
    movimientosRecategorizar,
    suscripcionCrear,
    suscripcionEditar,
    suscripcionesDetectar,
    suscripcionesListar
  } from '#lib/core/ipc/capital.ts';
  import type {
    Candidata,
    Cierre,
    Repetido,
    SinCategoria,
    SuscripcionDistinta
  } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Progreso from '#lib/ui/capital/Progreso.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe, type NombreDeIcono } from '#lib/ui/iconos.ts';

  const PASOS = [
    'summary',
    'categories',
    'duplicates',
    'subscriptions',
    'pockets',
    'next'
  ] as const;
  type Paso = (typeof PASOS)[number];
  const ICONOS: Record<Paso, NombreDeIcono> = {
    summary: 'tablero',
    categories: 'etiqueta',
    duplicates: 'repetidos',
    subscriptions: 'repetir',
    pockets: 'sobre',
    next: 'cierre'
  };

  const datos = new Recurso<Cierre>();
  const candidatas = new Recurso<Candidata[]>();
  const reparto = new Recurso<[number, number][]>();
  const acciones = new Acciones();
  /** `null`: el mes que toca, que lo decide Rust. */
  let mes = $state<string | null>(null);
  let paso = $state<Paso>('summary');
  let porQuitar = $state<Repetido | null>(null);
  let abrirEn: string | null = null;

  $effect(() => {
    void cambios.version;
    seguirCompartidos();
    const m = mes;
    void datos.cargar(() => cierreVer(m), m ?? 'toca');
    void candidatas.cargar(suscripcionesDetectar);
  });
  const d = $derived(datos.datos);
  $effect(() => {
    // Al llegar a un mes se sigue por el primer paso sin ver.
    if (!d || abrirEn === d.mes) return;
    abrirEn = d.mes;
    paso = PASOS.find((p) => !d.pasosHechos.includes(p)) ?? 'summary';
  });
  $effect(() => {
    const libre = d?.porAsignarMinor ?? 0;
    if (libre > 0) void reparto.cargar(() => bolsillosVistaReparto(libre), libre);
    else reparto.reiniciar();
  });

  const monto = $derived((n: number, moneda = d?.moneda ?? 'COP') => dinero(n, moneda));
  const nombreMes = $derived((clave: string, conAno = true) =>
    new Intl.DateTimeFormat(localeActual(), {
      month: 'long',
      year: conAno ? 'numeric' : undefined
    }).format(new Date(`${clave}-15T12:00:00`))
  );
  const mayuscula = (t: string) => t.charAt(0).toLocaleUpperCase(localeActual()) + t.slice(1);
  const mesSiguiente = $derived.by(() => {
    if (!d) return '';
    const total = Number(d.mes.slice(0, 4)) * 12 + Number(d.mes.slice(5));
    return `${Math.floor(total / 12)}-${String((total % 12) + 1).padStart(2, '0')}`;
  });
  const sinMovimientos = $derived(!!d && d.ingresosMinor === 0 && d.gastosMinor === 0);
  const quedan = $derived(d ? d.ingresosMinor - d.gastosMinor : 0);
  const diferencia = $derived(
    d && d.gastosAntesMinor !== null ? d.gastosMinor - d.gastosAntesMinor : null
  );
  const pendientes = $derived<Record<Paso, number>>({
    summary: 0,
    categories: d?.sinCategoria.length ?? 0,
    duplicates: d?.repetidos.length ?? 0,
    subscriptions: d?.suscripciones.length ?? 0,
    pockets: d?.bolsillos.filter((b) => b.saldoMinor < 0).length ?? 0,
    next: 0
  });
  const indice = $derived(PASOS.indexOf(paso));
  const salidas = $derived(
    d ? -d.loQueViene.filter((e) => e.montoMinor < 0).reduce((s, e) => s + e.montoMinor, 0) : 0
  );
  const nombreCategoria = (id: number | null) =>
    categorias.datos?.find((c) => c.id === id)?.nombre ?? null;
  const opcionesDe = $derived((tipo: string) => [
    { valor: null as number | null, etiqueta: x.cierre.otraCategoria },
    ...(categorias.datos ?? [])
      .filter((c) => c.tipo === tipo && !c.archivada)
      .toSorted((a, b) => b.usos - a.usos)
      .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre, icono: iconoDe(c.icono) }))
  ]);

  async function avanzar() {
    if (!d) return;
    const [m, p] = [d.mes, paso];
    const siguiente = PASOS[indice + 1];
    if (siguiente) paso = siguiente;
    // Al cerrarlo, «el mes que toca» pasa a ser otro: se queda en este para decir que quedó.
    else mes = m;
    await acciones.hacer(async () => {
      await cierreMarcarPaso(m, p, true);
      if (!siguiente) await cierreCerrar(m, true);
    }, false);
  }
  const clasificar = (g: SinCategoria, categoria: number | null) =>
    categoria !== null &&
    void acciones.hacer(() => movimientosRecategorizar(g.movimientos, categoria), false);
  const revisar = (huella: string) =>
    void acciones.hacer(() => hallazgoMarcarRevisado(huella), false);
  const nuevoPrecio = (s: SuscripcionDistinta) =>
    void acciones.hacer(async () => {
      const suya = (await suscripcionesListar()).find((o) => o.id === s.id);
      if (!suya) return;
      const { nombre, moneda, ciclo, proximoCobro, finPrueba, cuenta, categoria, avisarDiasAntes } =
        suya;
      await suscripcionEditar(s.id, {
        nombre,
        moneda,
        ciclo,
        proximoCobro,
        finPrueba,
        cuenta,
        categoria,
        avisarDiasAntes,
        montoMinor: s.cobradoMinor
      });
    });
  const seguir = (c: Candidata) =>
    void acciones.hacer(() =>
      suscripcionCrear({
        nombre: c.comercio,
        montoMinor: c.montoMinor,
        moneda: c.moneda,
        ciclo: 'monthly',
        proximoCobro: c.proximo,
        finPrueba: null,
        cuenta: c.cuenta,
        categoria: null,
        avisarDiasAntes: 2
      })
    );
  function verFuturo() {
    estadoVistas.recordarPestana('futuro', 'cerca');
    void goto('/futuro');
  }
</script>

<div class="cabecera-vista">
  <div>
    <h1>{x.cierre.titulo}</h1>
    <p class="subtitulo">{x.cierre.sub}</p>
  </div>
  {#if d && d.meses.length > 1}
    <div class="mes">
      <Selector
        etiqueta={x.cierre.mes}
        opciones={d.meses.map((m) => ({ valor: m, etiqueta: mayuscula(nombreMes(m)) }))}
        bind:valor={() => d.mes, (m) => (mes = m)}
      />
    </div>
  {/if}
</div>

<EstadoCarga
  cargando={datos.cargando && !d}
  fallo={datos.fallo}
  reintentar={() => void datos.cargar(() => cierreVer(mes))}
/>

{#if d}
  {#if d.cerrado}
    <section class="tarjeta celebra">
      <span class="sello"><Icon nombre="comprobado" tamano={34} /></span>
      <h2>{x.cierre.cerradoTitulo(mayuscula(nombreMes(d.mes)))}</h2>
      {@render cifras(d)}
      <p class="ayuda">{x.cierre.cerradoDetalle}</p>
      <div class="acciones">
        <Boton variante="primario" icono="futuro" onclick={verFuturo}
          ><span>{x.cierre.verFuturo}</span></Boton
        >
        <Boton
          icono="reintentar"
          onclick={() => {
            const m = d.mes;
            abrirEn = null;
            void acciones.hacer(() => cierreCerrar(m, false), false);
          }}><span>{x.cierre.reabrir}</span></Boton
        >
      </div>
    </section>
  {:else if sinMovimientos && d.sinCategoria.length === 0}
    <section class="tarjeta">
      <EstadoVacio titulo={x.cierre.vacio} texto={x.cierre.vacioDetalle} icono="cierre" />
    </section>
  {:else}
    <div class="cierre">
      <nav class="tarjeta pasos" aria-label={x.cierre.pasos}>
        <ol>
          {#each PASOS as p, i (p)}
            {@const hecho = d.pasosHechos.includes(p)}
            <li>
              <button
                type="button"
                class:activo={paso === p}
                aria-current={paso === p ? 'step' : undefined}
                onclick={() => (paso = p)}
              >
                <span class="numero" class:hecho>
                  {#if hecho}<Icon nombre="comprobado" tamano={16} />{:else}{i + 1}{/if}
                </span>
                <span class="texto"
                  >{x.cierre.nombres[p]}{#if hecho}<span class="sr-only">
                      · {x.cierre.listo}</span
                    >{/if}</span
                >
                {#if pendientes[p]}<span class="cuantos">{pendientes[p]}</span>{/if}
              </button>
            </li>
          {/each}
        </ol>
      </nav>

      <section class="tarjeta contenido" aria-live="polite">
        <header>
          <span class="icono"><Icon nombre={ICONOS[paso]} tamano={24} /></span>
          <div>
            <p class="ayuda">
              {x.cierre.paso(indice + 1, PASOS.length)} · {mayuscula(nombreMes(d.mes))}
            </p>
            <h2>{x.cierre.nombres[paso]}</h2>
          </div>
        </header>

        <div class="cuerpo">
          {#if paso === 'summary'}
            {@render cifras(d)}
            {#if diferencia !== null}
              <p class="destacado">
                {diferencia === 0
                  ? x.cierre.igualQueAntes
                  : diferencia > 0
                    ? x.cierre.masQueAntes(monto(diferencia))
                    : x.cierre.menosQueAntes(monto(-diferencia))}
              </p>
            {/if}
            <div class="acciones">
              <Boton icono="rio" onclick={() => void goto('/rio')}
                ><span>{x.cierre.verRio}</span></Boton
              >
            </div>
          {:else if paso === 'categories'}
            {#if d.sinCategoria.length === 0}{@render nada()}{:else}
              <p class="ayuda">{x.cierre.sinCategoriaDetalle}</p>
              <ul class="filas">
                {#each d.sinCategoria as g (g.movimientos[0])}
                  {@const sugerida = nombreCategoria(g.sugerida)}
                  <li>
                    <div class="que">
                      <strong>{g.nombre || x.cierre.sinNombre}</strong>
                      <span>
                        <span class="cifra"
                          >{dinero(g.tipo === 'income' ? g.montoMinor : -g.montoMinor, g.moneda, {
                            signo: true
                          })}</span
                        >
                        · {g.movimientos.length > 1
                          ? x.cierre.juntos(g.movimientos.length)
                          : fechaCorta(g.fecha, localeActual())}
                      </span>
                    </div>
                    <div class="resolver">
                      {#if sugerida}
                        <Boton
                          variante="secundario"
                          icono="comprobado"
                          deshabilitado={acciones.ocupado}
                          onclick={() => clasificar(g, g.sugerida)}
                        >
                          <span>{x.cierre.sugerida(sugerida)}</span>
                        </Boton>
                      {/if}
                      <Selector
                        etiqueta={`${x.cierre.otraCategoria}: ${g.nombre || x.cierre.sinNombre}`}
                        sinRotulo
                        opciones={opcionesDe(g.tipo)}
                        deshabilitado={acciones.ocupado}
                        bind:valor={() => null as number | null, (c) => clasificar(g, c)}
                      />
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
          {:else if paso === 'duplicates'}
            {#if d.repetidos.length === 0}{@render nada()}{:else}
              <p class="ayuda">{x.cierre.repetidosDetalle}</p>
              <ul class="filas">
                {#each d.repetidos as r (r.segundo)}
                  <li>
                    <div class="que">
                      <strong>{r.nombre || x.cierre.sinNombre}</strong>
                      <span
                        ><span class="cifra">{monto(r.montoMinor, r.moneda)}</span> · {fechaCorta(
                          r.fechaPrimero,
                          localeActual()
                        )} · {fechaCorta(r.fechaSegundo, localeActual())}</span
                      >
                    </div>
                    <div class="resolver">
                      <Boton
                        variante="secundario"
                        icono="comprobado"
                        deshabilitado={acciones.ocupado}
                        onclick={() => revisar(r.huella)}><span>{x.cierre.estaBien}</span></Boton
                      >
                      <Boton
                        variante="peligro"
                        icono="borrar"
                        deshabilitado={acciones.ocupado}
                        onclick={() => (porQuitar = r)}><span>{x.cierre.quitarUno}</span></Boton
                      >
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
          {:else if paso === 'subscriptions'}
            {#if d.suscripciones.length}
              <p class="ayuda">{x.cierre.suscripcionesDetalle}</p>
              <ul class="filas">
                {#each d.suscripciones as s (s.huella)}
                  {@const precios = [
                    monto(s.anotadoMinor, s.moneda),
                    monto(s.cobradoMinor, s.moneda)
                  ] as const}
                  <li>
                    <div class="que">
                      <strong>{s.nombre}</strong>
                      <span
                        >{s.cobradoMinor > s.anotadoMinor
                          ? x.cierre.subio(...precios)
                          : x.cierre.bajo(...precios)}</span
                      >
                    </div>
                    <div class="resolver">
                      <Boton
                        variante="secundario"
                        icono="editar"
                        deshabilitado={acciones.ocupado}
                        onclick={() => nuevoPrecio(s)}><span>{x.cierre.actualizar}</span></Boton
                      >
                      <Boton deshabilitado={acciones.ocupado} onclick={() => revisar(s.huella)}
                        ><span>{x.cierre.soloEstaVez}</span></Boton
                      >
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
            {#if candidatas.datos?.length}
              <h3>{x.cierre.parecenSuscripcion}</h3>
              <ul class="filas">
                {#each candidatas.datos.slice(0, 5) as c (c.comercio + c.moneda)}
                  <li>
                    <div class="que">
                      <strong>{c.comercio}</strong><span
                        >{x.cierre.cadaMes(monto(c.montoMinor, c.moneda))}</span
                      >
                    </div>
                    <div class="resolver">
                      <Boton
                        variante="secundario"
                        icono="mas"
                        deshabilitado={acciones.ocupado}
                        onclick={() => seguir(c)}><span>{x.cierre.seguirla}</span></Boton
                      >
                    </div>
                  </li>
                {/each}
              </ul>
            {/if}
            {#if d.suscripciones.length === 0 && !candidatas.datos?.length}{@render nada()}{/if}
          {:else if paso === 'pockets'}
            {#if d.bolsillos.length === 0}
              <EstadoVacio
                titulo={x.cierre.sinBolsillos}
                texto={x.cierre.sinBolsillosDetalle}
                icono="sobre"
              />
              <div class="acciones centradas">
                <Boton icono="sobre" onclick={() => void goto('/bolsillos')}
                  ><span>{x.cierre.irBolsillos}</span></Boton
                >
              </div>
            {:else}
              <p class="ayuda">{x.cierre.bolsillosDetalle}</p>
              <ul class="filas">
                {#each d.bolsillos as b (b.id)}
                  <li>
                    <div class="que ancha">
                      <strong><Icon nombre={iconoDe(b.icono)} tamano={18} />{b.nombre}</strong>
                      <span class="cifra"
                        >{b.metaMinor > 0
                          ? x.cierre.deMeta(monto(b.gastadoMinor), monto(b.metaMinor))
                          : x.cierre.sinMeta(monto(b.gastadoMinor))}</span
                      >
                      {#if b.metaMinor > 0}
                        <Progreso
                          valor={b.gastadoMinor / b.metaMinor}
                          etiqueta={b.nombre}
                          tono={b.gastadoMinor > b.metaMinor ? 'alerta' : 'primario'}
                        />
                      {/if}
                      <span class:falta={b.saldoMinor < 0}
                        >{b.saldoMinor < 0
                          ? x.cierre.enRojo(monto(-b.saldoMinor))
                          : x.cierre.quedan(monto(b.saldoMinor))}</span
                      >
                    </div>
                    {#if b.saldoMinor < 0 && d.porAsignarMinor >= -b.saldoMinor}
                      <div class="resolver">
                        <Boton
                          variante="secundario"
                          icono="transferir"
                          deshabilitado={acciones.ocupado}
                          onclick={() =>
                            void acciones.hacer(() =>
                              bolsillosMover(null, b.id, -b.saldoMinor, null)
                            )}
                        >
                          <span>{x.cierre.cubrir}</span>
                        </Boton>
                      </div>
                    {/if}
                  </li>
                {/each}
              </ul>
            {/if}
          {:else}
            <h3>{x.cierre.loQueViene(nombreMes(mesSiguiente, false))}</h3>
            {#if d.loQueViene.length === 0}
              <p class="ayuda">{x.cierre.sinFecha}</p>
            {:else}
              <ul class="viene">
                {#each d.loQueViene as e, i (i)}
                  <li>
                    <span>{fechaCorta(e.fecha, localeActual())}</span>
                    <strong>{e.nombre || x.futuro.cerca.ingreso}</strong>
                    <span class="cifra" class:mas={e.montoMinor > 0}
                      >{dinero(e.montoMinor, d.moneda, { signo: true })}</span
                    >
                  </li>
                {/each}
              </ul>
            {/if}
            <p class="destacado">
              {#if d.ingresoNormalMinor > 0}{x.cierre.esperas(monto(d.ingresoNormalMinor))}{/if}
              {#if salidas > 0}{x.cierre.comprometido(monto(salidas))}{/if}
            </p>
            {#if d.bolsillos.length && d.porAsignarMinor > 0}
              <div class="libre">
                <h3>{x.cierre.libre(monto(d.porAsignarMinor))}</h3>
                {#if reparto.datos?.length}
                  <p class="ayuda">{x.cierre.repartoAsi}</p>
                  <ul class="viene">
                    {#each reparto.datos as [id, cuanto] (id)}
                      <li class="dos">
                        <strong>{d.bolsillos.find((b) => b.id === id)?.nombre ?? ''}</strong><span
                          class="cifra">{monto(cuanto)}</span
                        >
                      </li>
                    {/each}
                  </ul>
                  <Boton
                    variante="secundario"
                    icono="transferir"
                    ocupado={acciones.ocupado}
                    onclick={() =>
                      void acciones.hacer(() => bolsillosDistribuir(d.porAsignarMinor))}
                  >
                    <span>{x.cierre.repartir}</span>
                  </Boton>
                {:else}
                  <p class="ayuda">{x.cierre.sinReglas}</p>
                  <Boton icono="sobre" onclick={() => void goto('/bolsillos')}
                    ><span>{x.cierre.irBolsillos}</span></Boton
                  >
                {/if}
              </div>
            {/if}
          {/if}
        </div>

        <footer>
          <Boton
            icono="izquierda"
            deshabilitado={indice === 0}
            onclick={() => (paso = PASOS[indice - 1] ?? paso)}
            ><span>{x.cierre.anterior}</span></Boton
          >
          <Boton
            variante="primario"
            icono={indice === PASOS.length - 1 ? 'comprobado' : 'derecha'}
            onclick={() => void avanzar()}
          >
            <span>{indice === PASOS.length - 1 ? x.cierre.cerrar : x.cierre.siguiente}</span>
          </Boton>
        </footer>
      </section>
    </div>
  {/if}
{/if}

{#snippet nada()}
  <EstadoVacio titulo={x.cierre.nadaPendiente} icono="comprobado" />
{/snippet}
{#snippet cifras(c: Cierre)}
  <dl class="cifras">
    <div>
      <dt>{x.cierre.entraron}</dt>
      <dd class="cifra">{monto(c.ingresosMinor)}</dd>
    </div>
    <div>
      <dt>{x.cierre.salieron}</dt>
      <dd class="cifra">{monto(c.gastosMinor)}</dd>
    </div>
    <div class="queda" class:menos={quedan < 0}>
      <dt>{quedan < 0 ? x.cierre.faltaron : x.cierre.quedaron}</dt>
      <dd class="cifra">{monto(Math.abs(quedan))}</dd>
    </div>
  </dl>
{/snippet}

<DialogoConfirmar
  abierto={porQuitar !== null}
  titulo={x.cierre.quitarPregunta}
  mensaje={porQuitar
    ? x.cierre.quitarDetalle(
        porQuitar.nombre || x.cierre.sinNombre,
        monto(porQuitar.montoMinor, porQuitar.moneda),
        fechaCorta(porQuitar.fechaSegundo, localeActual())
      )
    : ''}
  textoConfirmar={x.cierre.quitarUno}
  destructivo
  ocupado={acciones.ocupado}
  onconfirmar={() => {
    const id = porQuitar?.segundo;
    porQuitar = null;
    if (id !== undefined) void acciones.hacer(() => movimientosBorrar([id]));
  }}
  oncerrar={() => (porQuitar = null)}
/>

<style>
  .mes {
    min-inline-size: 13rem;
  }
  .cierre {
    display: grid;
    grid-template-columns: 17rem minmax(0, 1fr);
    align-items: start;
    gap: var(--sc-espacio-4);
  }
  .tarjeta {
    padding: var(--sc-espacio-5);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    border: var(--nb-borde-tarjeta);
    min-width: 0;
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  ol,
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .pasos {
    padding: var(--sc-espacio-3);
  }
  .pasos button {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    inline-size: 100%;
    min-block-size: 3rem;
    padding: 0 var(--sc-espacio-3);
    border: none;
    border-radius: var(--sc-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: start;
    font-weight: 600;
    white-space: normal;
  }
  .pasos button:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
  }
  .pasos button.activo {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .texto {
    flex: 1;
    min-width: 0;
  }
  .numero {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: 1.75rem;
    block-size: 1.75rem;
    border-radius: var(--sc-radio-pleno);
    border: 1.5px solid currentColor;
    font-size: var(--sc-texto-sm);
  }
  .numero.hecho {
    border-color: transparent;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .cuantos {
    min-inline-size: 1.5rem;
    padding: 0.125rem var(--sc-espacio-2);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
    font-size: var(--sc-texto-xs);
    text-align: center;
  }
  .contenido {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-5);
    min-block-size: 26rem;
  }
  .contenido header {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-4);
  }
  .icono,
  .sello {
    display: grid;
    place-items: center;
    flex: none;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .icono {
    inline-size: 3.25rem;
    block-size: 3.25rem;
  }
  .cuerpo {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    padding-block-start: var(--sc-espacio-4);
    border-block-start: 1px solid var(--m3c-outline-variant);
  }
  .cifras {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
    gap: var(--sc-espacio-3);
    inline-size: 100%;
    margin: 0;
  }
  .cifras div {
    padding: var(--sc-espacio-4);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-surface-container-high);
  }
  .cifras dt {
    color: var(--m3c-on-surface-variant);
  }
  .cifras dd {
    margin: var(--sc-espacio-1) 0 0;
    font-size: var(--sc-texto-xl);
    font-weight: 750;
  }
  .cifras .queda {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .cifras .queda dt {
    color: inherit;
  }
  .cifras .queda.menos {
    background: var(--m3c-error-container);
    color: var(--m3c-on-error-container);
  }
  .destacado {
    font-size: var(--sc-texto-lg);
    font-weight: 600;
  }
  .filas {
    display: grid;
    gap: var(--sc-espacio-2);
  }
  .filas li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3) var(--sc-espacio-4);
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-surface-container-high);
  }
  .que {
    display: grid;
    flex: 1 1 14rem;
    min-width: 0;
    gap: var(--sc-espacio-1);
    overflow-wrap: anywhere;
    color: var(--m3c-on-surface-variant);
  }
  .que strong {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    color: var(--m3c-on-surface);
  }
  .falta {
    color: var(--sc-alerta);
    font-weight: 650;
  }
  .resolver {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .resolver > :global(.selector) {
    min-inline-size: 12.5rem;
  }
  .viene li {
    display: grid;
    grid-template-columns: 7rem minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    min-block-size: 2.75rem;
  }
  .viene li.dos {
    grid-template-columns: minmax(0, 1fr) auto;
  }
  .viene li + li {
    border-block-start: 1px solid var(--m3c-outline-variant);
  }
  .viene strong {
    overflow-wrap: anywhere;
  }
  .mas {
    color: var(--sc-ok);
  }
  .libre {
    display: grid;
    justify-items: start;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-4);
    border-radius: var(--sc-radio-lg);
    border: 1px solid var(--m3c-outline-variant);
  }
  .libre ul {
    inline-size: 100%;
  }
  .centradas {
    justify-content: center;
  }
  .celebra {
    display: grid;
    justify-items: center;
    gap: var(--sc-espacio-4);
    text-align: center;
    padding-block: var(--sc-espacio-7);
  }
  .sello {
    inline-size: 5rem;
    block-size: 5rem;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .cierre {
    grid-template-columns: minmax(0, 1fr);
  }
  :global(.carcasa:not([data-ancho='amplio'])) .pasos ol {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));
  }
</style>

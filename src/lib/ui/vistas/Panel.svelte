<!--
  @component
  El panel ejecutivo: patrimonio, flujo del mes, en qué se va el dinero, lo que
  vence y los hallazgos del análisis forense.
-->
<script lang="ts">
  import { agendaProximos, panel, panelInflacion } from '#lib/core/ipc/capital.ts';
  import type { Hallazgo, Panel, Vencimiento } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import { dinero, localeCifras, porcentaje } from '#lib/core/dinero.ts';
  import { goto } from '$app/navigation';
  import { buscar } from '#lib/core/busqueda.svelte.ts';
  import {
    categorias,
    diasHasta,
    fechaCorta,
    seguirCompartidos
  } from '#lib/core/capital.svelte.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe, type NombreDeIcono } from '#lib/ui/iconos.ts';
  import Progreso from '#lib/ui/capital/Progreso.svelte';
  import GraficoMeses from '#lib/ui/capital/GraficoMeses.svelte';
  import Anillo from '#lib/ui/capital/Anillo.svelte';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';

  const datos = new Recurso<Panel>();
  $effect(() => {
    void cambios.version;
    void datos.cargar(panel);
    return () => datos.cancelar();
  });
  const p = $derived(datos.datos);
  const inflacion = new Recurso<[string, number][]>();
  $effect(() => {
    void cambios.version;
    void inflacion.cargar(panelInflacion);
  });
  const agenda = new Recurso<Vencimiento[]>();
  let verAgenda = $state(false);
  $effect(() => {
    void cambios.version;
    if (verAgenda) void agenda.cargar(() => agendaProximos(45));
  });
  const nombre = $derived(resumen.datos?.perfil?.nombre ?? '');
  const metaColchon = $derived(resumen.datos?.perfil?.mesesColchon ?? 3);
  const saludo = $derived.by(() => {
    const h = resumen.datos?.hora ?? 12;
    if (h >= 5 && h < 12) return tc.panel.saludoManana;
    if (h >= 12 && h < 19) return tc.panel.saludoTarde;
    return tc.panel.saludoNoche;
  });
  const hoyLargo = $derived.by(() => {
    const t = new Date().toLocaleDateString(localeActual(), {
      weekday: 'long',
      day: 'numeric',
      month: 'long'
    });
    return t.charAt(0).toLocaleUpperCase(localeActual()) + t.slice(1);
  });
  const tasaAhorro = $derived(
    p && p.ingresosMesMinor > 0
      ? Math.max(0, (p.ingresosMesMinor - p.gastosMesMinor) / p.ingresosMesMinor)
      : 0
  );
  const parteActivos = $derived(
    p ? p.activosMinor / Math.max(1, p.activosMinor + p.pasivosMinor) : 0
  );
  const totalCategorias = $derived(p ? p.porCategoria.reduce((a, c) => a + c.montoMinor, 0) : 0);
  const sinMovimientos = $derived(
    !!p && p.ultimosMeses.length === 0 && p.patrimonioMinor === 0 && p.vencimientos.length === 0
  );

  const ICONOS_VENCIMIENTO: Record<string, NombreDeIcono> = {
    suscripcion: 'repetir',
    pruebaGratis: 'reloj',
    corteTarjeta: 'tarjeta',
    pagoTarjeta: 'tarjeta',
    cuotaDeuda: 'deuda',
    cobroCuaderno: 'cuaderno',
    vencimientoCdt: 'banco'
  };
  /** Cuántas categorías caben junto a la tarjeta de al lado; el resto va resumido. */
  const VISIBLES = 5;
  const hoy = new Date();
  const clave = (dia: number) =>
    `${hoy.getFullYear()}-${String(hoy.getMonth() + 1).padStart(2, '0')}-${String(dia).padStart(2, '0')}`;
  const MOVIMIENTOS_DEL_MES = `/movimientos?desde=${clave(1)}&hasta=${clave(
    new Date(hoy.getFullYear(), hoy.getMonth() + 1, 0).getDate()
  )}`;
  const RUTA_VENCIMIENTO: Record<Vencimiento['tipo'], string> = {
    suscripcion: '/suscripciones',
    pruebaGratis: '/suscripciones',
    corteTarjeta: '/cuentas?vista=tarjetas',
    pagoTarjeta: '/cuentas?vista=tarjetas',
    cuotaDeuda: '/deudas',
    cobroCuaderno: '/cuaderno',
    vencimientoCdt: '/cuentas?vista=cdts'
  };
  /** Los movimientos que explican un hallazgo, ya filtrados. */
  function verDelComercio(comercio: string) {
    if (buscar(comercio)) void goto('/movimientos');
  }
  function verDeLaCategoria(nombre: string) {
    const id = categorias.datos?.find((c) => c.nombre === nombre)?.id;
    void goto(id ? `/movimientos?categoria=${id}` : '/movimientos');
  }
  $effect(() => seguirCompartidos());

  interface Aviso {
    titulo: string;
    detalle: string;
    icono: NombreDeIcono;
    accion: string;
    ver: () => void;
  }
  function hallazgo(h: Hallazgo): Aviso {
    if (h.tipo === 'fuga')
      return {
        titulo: tc.panel.fuga(h.comercio, h.veces),
        detalle: tc.panel.fugaAnual(dinero(h.anualMinor, h.moneda)),
        icono: 'advertencia',
        accion: tc.panel.verMovimientos,
        ver: () => verDelComercio(h.comercio)
      };
    if (h.tipo === 'duplicado')
      return {
        titulo: tc.panel.duplicado(h.comercio),
        detalle: tc.panel.duplicadoDetalle(
          dinero(h.montoMinor, h.moneda),
          fechaCorta(h.fecha, localeActual())
        ),
        icono: 'transferir',
        accion: tc.panel.revisarCargos,
        ver: () => verDelComercio(h.comercio)
      };
    return {
      titulo: tc.panel.inflacion(h.categoria),
      detalle: tc.panel.inflacionDetalle(porcentaje(h.variacionBp, 0)),
      icono: 'tendencia',
      accion: tc.panel.verMovimientos,
      ver: () => verDeLaCategoria(h.categoria)
    };
  }
</script>

<div class="cabecera-vista">
  <div>
    <p class="fecha-hoy">{hoyLargo}</p>
    <h1>{saludo}{nombre ? `, ${nombre}` : ''}.</h1>
    <p class="subtitulo">{tc.panel.sub}</p>
  </div>
  <a class="enlace-discreto" href="/wrapped"
    ><Icon nombre="destello" tamano={18} />{tc.wrapped.titulo}</a
  >
</div>

<EstadoCarga
  cargando={datos.cargando && !p}
  fallo={datos.fallo}
  reintentar={() => void datos.cargar(panel)}
/>

{#if p}
  {#if sinMovimientos}
    <section class="panel vacio-inicial">
      <Icon nombre="billetera" tamano={36} />
      <h2>{tc.panel.primerMovimiento}</h2>
      <p class="ayuda">{tc.panel.primerMovimientoSub}</p>
      <div class="acciones">
        <a class="enlace-accion" href="/movimientos?nuevo=1"
          ><Icon nombre="mas" tamano={18} />{tc.movimientos.nuevo}</a
        >
        <a class="enlace-discreto junto" href="/movimientos?importar=1"
          ><Icon nombre="importar" tamano={18} />{tc.movimientos.importar}</a
        >
      </div>
    </section>
  {/if}

  <div class="tablero">
    <section class="panel patrimonio">
      <p class="rotulo-dato"><Icon nombre="billetera" tamano={18} />{tc.panel.patrimonio}</p>
      <p class="cifra grande" class:negativo={p.patrimonioMinor < 0}>
        {dinero(p.patrimonioMinor, p.moneda)}
      </p>
      <div
        class="composicion"
        role="img"
        aria-label={`${tc.panel.composicion}: ${dinero(p.activosMinor, p.moneda)} / ${dinero(p.pasivosMinor, p.moneda)}`}
      >
        {#if p.activosMinor > 0 || p.pasivosMinor > 0}<span
            class="tiene"
            style:flex-grow={parteActivos}
          ></span><span class="debe" style:flex-grow={1 - parteActivos}></span>{/if}
      </div>
      <dl class="pares">
        <div>
          <dt><span class="punto tiene"></span>{tc.panel.activos}</dt>
          <dd class="cifra">{dinero(p.activosMinor, p.moneda)}</dd>
        </div>
        <div>
          <dt><span class="punto debe"></span>{tc.panel.pasivos}</dt>
          <dd class="cifra">{dinero(p.pasivosMinor, p.moneda)}</dd>
        </div>
      </dl>
      <p class="rotulo-menor">{tc.panel.atajos}</p>
      <div class="atajos">
        <a href="/movimientos?nuevo=1"><Icon nombre="mas" tamano={18} />{tc.movimientos.nuevo}</a>
        <a href="/movimientos?importar=1"
          ><Icon nombre="importar" tamano={18} />{tc.movimientos.importar}</a
        >
        <a href="/bolsillos"><Icon nombre="sobre" tamano={18} />{tc.panel.asignar}</a>
        <a href="/laboratorio"><Icon nombre="porcentaje" tamano={18} />{tc.panel.simular}</a>
      </div>
      {#if p.monedasSinTasa.length}<p class="ayuda">
          {tc.comun.sinTasa(p.monedasSinTasa.join(', '))}
        </p>{/if}
    </section>

    <section class="panel flujo">
      <p class="rotulo-dato"><Icon nombre="tablero" tamano={18} />{tc.panel.flujoMes}</p>
      <div class="flujo-cabeza">
        <Anillo
          valor={tasaAhorro}
          texto={porcentaje(Math.round(tasaAhorro * 100) * 100, 0)}
          unidad={tc.panel.ahorrado}
          etiqueta={tc.panel.tasaAhorro}
          tono={tasaAhorro >= 0.2 ? 'ok' : tasaAhorro > 0 ? 'aviso' : 'alerta'}
        />
        <dl class="pares tres">
          <div>
            <dt>{tc.panel.ingresos}</dt>
            <dd class="cifra positivo">{dinero(p.ingresosMesMinor, p.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.panel.gastos}</dt>
            <dd class="cifra">{dinero(p.gastosMesMinor, p.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.panel.ahorro}</dt>
            <dd class="cifra" class:negativo={p.ingresosMesMinor - p.gastosMesMinor < 0}>
              {dinero(p.ingresosMesMinor - p.gastosMesMinor, p.moneda)}
            </dd>
          </div>
        </dl>
      </div>
      {#if p.ultimosMeses.length}
        <GraficoMeses
          meses={p.ultimosMeses}
          moneda={p.moneda}
          etiqueta={tc.panel.tendencia}
          ingresos={tc.panel.ingresos}
          gastos={tc.panel.gastos}
        />
      {/if}
    </section>

    <section class="panel">
      <p class="rotulo-dato"><Icon nombre="sobre" tamano={18} />{tc.panel.porAsignar}</p>
      <p class="cifra mediana" class:negativo={p.porAsignarMinor < 0}>
        {dinero(p.porAsignarMinor, p.moneda)}
      </p>
      <a class="enlace-discreto" href="/bolsillos"
        >{tc.panel.asignar}<Icon nombre="derecha" tamano={16} /></a
      >
      <hr />
      <p class="rotulo-dato"><Icon nombre="casa" tamano={18} />{tc.panel.colchon}</p>
      <p class="cifra mediana">
        {tc.panel.colchonMeses(
          p.mesesDeColchon.toLocaleString(localeCifras(), { maximumFractionDigits: 1 })
        )}
      </p>
      <Progreso
        valor={p.mesesDeColchon / Math.max(1, metaColchon)}
        etiqueta={tc.panel.colchon}
        tono={p.mesesDeColchon >= metaColchon ? 'ok' : p.mesesDeColchon >= 1 ? 'aviso' : 'alerta'}
      />
      <p class="ayuda">{tc.panel.colchonMeta(metaColchon)}</p>
    </section>

    <section class="panel categorias">
      <p class="rotulo-dato"><Icon nombre="etiqueta" tamano={18} />{tc.panel.porCategoria}</p>
      {#if p.porCategoria.length}
        <ul class="lista">
          {#each p.porCategoria.slice(0, VISIBLES) as c, i (c.categoria ?? 0)}
            <li style:--serie={`var(--sc-serie-${(i % 6) + 1})`}>
              <span class="icono-cat serie"><Icon nombre={iconoDe(c.icono)} tamano={18} /></span>
              <span class="nombre">{c.nombre || tc.comun.sinCategoria}</span>
              <span class="cifra">{dinero(c.montoMinor, p.moneda)}</span>
              <Progreso
                valor={c.montoMinor / Math.max(1, totalCategorias)}
                etiqueta={c.nombre}
                serie={i + 1}
              />
            </li>
          {/each}
        </ul>
        {#if p.porCategoria.length > VISIBLES}
          <a class="enlace-discreto otras" href={MOVIMIENTOS_DEL_MES}
            >{tc.panel.otrasCategorias(
              p.porCategoria.length - VISIBLES,
              dinero(
                p.porCategoria.slice(VISIBLES).reduce((s, c) => s + c.montoMinor, 0),
                p.moneda
              )
            )}<Icon nombre="derecha" tamano={16} /></a
          >
        {/if}
      {:else}<p class="ayuda">{tc.panel.sinGastos}</p>{/if}
    </section>

    <section class="panel">
      <p class="rotulo-dato"><Icon nombre="reloj" tamano={18} />{tc.panel.vencimientos}</p>
      {#if p.vencimientos.length}
        <ul class="lista vencimientos">
          {#each p.vencimientos.slice(0, 6) as v (`${v.tipo}-${v.origen}-${v.fecha}`)}
            {@const dias = diasHasta(v.fecha)}
            <li>
              <a class="destino" class:vencido={dias < 0} href={RUTA_VENCIMIENTO[v.tipo]}>
                <span class="icono-cat"
                  ><Icon nombre={ICONOS_VENCIMIENTO[v.tipo] ?? 'reloj'} tamano={18} /></span
                >
                <span class="nombre">
                  <strong>{v.nombre}</strong>
                  <small
                    >{tc.vencimientos[v.tipo]} · {dias < 0
                      ? tc.comun.haceDias(-dias)
                      : tc.comun.enDias(dias)}</small
                  >
                </span>
                {#if v.montoMinor !== null && v.moneda}<span class="cifra"
                    >{dinero(v.montoMinor, v.moneda)}</span
                  >{/if}
              </a>
            </li>
          {/each}
        </ul>
      {:else}<p class="ayuda">{tc.panel.sinVencimientos}</p>{/if}
      <Boton variante="texto" icono="reloj" onclick={() => (verAgenda = true)}
        >{tc.panel.verAgenda}</Boton
      >
    </section>

    <section class="panel">
      <p class="rotulo-dato"><Icon nombre="buscar" tamano={18} />{tc.panel.hallazgos}</p>
      {#if p.hallazgos.length}
        <ul class="lista">
          {#each p.hallazgos as h, i (i)}
            {@const x = hallazgo(h)}
            <li>
              <button type="button" class="destino" onclick={x.ver}>
                <span class="icono-cat aviso"><Icon nombre={x.icono} tamano={18} /></span>
                <span class="nombre"
                  ><strong>{x.titulo}</strong><small>{x.detalle}</small><span class="accion"
                    >{x.accion}</span
                  ></span
                >
                <Icon nombre="derecha" tamano={18} />
              </button>
            </li>
          {/each}
        </ul>
      {:else}<p class="ayuda">{tc.panel.sinHallazgos}</p>{/if}
    </section>

    {#if inflacion.datos?.length}
      <section class="panel">
        <p class="rotulo-dato">
          <Icon nombre="porcentaje" tamano={18} />{tc.panel.inflacionTitulo}
        </p>
        <p class="ayuda">{tc.panel.inflacionSub}</p>
        <ul class="lista">
          {#each inflacion.datos as [nombreCategoria, bp] (nombreCategoria)}
            <li>
              <span class="nombre"><strong>{nombreCategoria}</strong></span>
              <span class="cifra" class:sube={bp > 0} class:baja={bp < 0}
                >{bp > 0 ? '+' : ''}{porcentaje(bp, 1)}</span
              >
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  </div>
{/if}

{#if verAgenda}
  <Cajon titulo={tc.panel.agenda} icono="reloj" oncerrar={() => (verAgenda = false)}>
    <EstadoCarga
      cargando={agenda.cargando && !agenda.datos}
      fallo={agenda.fallo}
      reintentar={() => void agenda.cargar(() => agendaProximos(45))}
    />
    {#if agenda.datos?.length === 0}<p class="ayuda">{tc.panel.sinVencimientos}</p>{/if}
    <ul class="lista vencimientos">
      {#each agenda.datos ?? [] as v (`${v.tipo}-${v.origen}-${v.fecha}`)}
        {@const dias = diasHasta(v.fecha)}
        <li>
          <a class="destino" class:vencido={dias < 0} href={RUTA_VENCIMIENTO[v.tipo]}>
            <span class="icono-cat"
              ><Icon nombre={ICONOS_VENCIMIENTO[v.tipo] ?? 'reloj'} tamano={18} /></span
            >
            <span class="nombre">
              <strong>{v.nombre}</strong>
              <small>{tc.vencimientos[v.tipo]} · {fechaCorta(v.fecha, localeActual())}</small>
            </span>
            {#if v.montoMinor !== null && v.moneda}<span class="cifra"
                >{dinero(v.montoMinor, v.moneda)}</span
              >{/if}
          </a>
        </li>
      {/each}
    </ul>
  </Cajon>
{/if}

<style>
  .sube {
    color: var(--sc-alerta);
  }
  .baja {
    color: var(--sc-ok);
  }
  /* Como mucho tres columnas: en pantallas muy anchas cinco tarjetas estrechas apretaban
     las cifras contra el borde. Cada tarjeta es contenedor para ajustar sus cifras. */
  .tablero {
    display: grid;
    grid-template-columns: repeat(
      auto-fit,
      minmax(min(100%, max(20rem, calc((100% - 2 * var(--sc-espacio-4)) / 3))), 1fr)
    );
    gap: var(--sc-espacio-4);
  }
  .patrimonio,
  .flujo {
    grid-column: span 1;
  }
  .tablero > :global(.panel) {
    container-type: inline-size;
  }
  .cifra.grande {
    font-size: min(var(--sc-texto-3xl), 10cqi);
    font-weight: 700;
    margin: var(--sc-espacio-2) 0;
  }
  .cifra.mediana {
    font-size: min(var(--sc-texto-xl), 9cqi);
    font-weight: 650;
    margin: var(--sc-espacio-2) 0;
  }
  .negativo {
    color: var(--sc-alerta);
  }
  .positivo {
    color: var(--sc-ok);
  }
  .pares {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: var(--sc-espacio-3);
    margin: var(--sc-espacio-3) 0;
  }
  .pares.tres {
    grid-template-columns: repeat(3, 1fr);
  }
  .pares dt {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .pares dd {
    margin: 0;
    font-weight: 650;
  }
  hr {
    border: none;
    border-top: 1px solid var(--m3c-outline-variant);
    margin: var(--sc-espacio-4) 0;
  }
  .lista {
    list-style: none;
    padding: 0;
    margin: var(--sc-espacio-3) 0 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .lista li {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: var(--sc-espacio-1) var(--sc-espacio-3);
  }
  .lista li :global(.progreso) {
    grid-column: 2 / -1;
  }
  .lista li:has(> .destino) {
    display: block;
  }
  .destino {
    display: grid;
    grid-template-columns: auto 1fr auto;
    align-items: center;
    gap: var(--sc-espacio-1) var(--sc-espacio-3);
    inline-size: calc(100% + 2 * var(--sc-espacio-2));
    min-block-size: 2.75rem;
    margin: 0 calc(-1 * var(--sc-espacio-2));
    padding: var(--sc-espacio-1) var(--sc-espacio-2);
    border: none;
    border-radius: var(--sc-radio-md);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
    text-decoration: none;
    white-space: normal;
  }
  .destino:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
  }
  .destino .accion {
    color: var(--m3c-primary);
    font-size: var(--sc-texto-xs);
    font-weight: 650;
  }
  .nombre {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .nombre small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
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
  .icono-cat.serie {
    background: color-mix(in srgb, var(--serie) 16%, transparent);
    color: var(--serie);
  }
  .fecha-hoy {
    margin: 0;
    color: var(--m3c-primary);
    font-size: var(--sc-texto-sm);
    font-weight: 600;
  }
  .composicion {
    display: flex;
    gap: var(--sc-espacio-1);
    block-size: 0.6rem;
    margin: var(--sc-espacio-3) 0 var(--sc-espacio-1);
  }
  /* Sin nada que comparar, una barra neutra: ni ahorro ni deuda. */
  .composicion:empty {
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-outline-variant);
  }
  .composicion span {
    min-inline-size: 3px;
    border-radius: var(--sc-radio-pleno);
    transition: flex-grow var(--sc-duracion-media) var(--sc-curva);
  }
  .tiene {
    background: var(--sc-ok);
  }
  .debe {
    background: var(--sc-alerta);
  }
  .punto {
    display: inline-block;
    inline-size: 0.55rem;
    block-size: 0.55rem;
    margin-inline-end: 0.4rem;
    border-radius: var(--sc-radio-pleno);
  }
  .rotulo-menor {
    margin: var(--sc-espacio-4) 0 var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .atajos {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sc-espacio-2);
  }
  .atajos a {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
    color: var(--m3c-on-surface);
    font-size: var(--sc-texto-sm);
    font-weight: 600;
    text-decoration: none;
    transition: background var(--sc-duracion-corta);
  }
  .atajos a:hover {
    background: color-mix(in srgb, var(--m3c-primary) 14%, transparent);
  }
  .atajos a :global(svg) {
    color: var(--m3c-primary);
    flex-shrink: 0;
  }
  .flujo-cabeza {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-4);
    margin: var(--sc-espacio-3) 0;
  }
  .flujo-cabeza .pares {
    flex: 1 1 13rem;
    grid-template-columns: 1fr;
    margin: 0;
    gap: var(--sc-espacio-2);
  }
  .flujo-cabeza .pares div {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--sc-espacio-2);
  }
  .flujo-cabeza .pares dt {
    font-size: var(--sc-texto-sm);
  }
  .icono-cat.aviso {
    background: var(--sc-aviso-fondo);
    color: var(--sc-aviso);
  }
  .vencido strong {
    color: var(--sc-alerta);
  }
  .junto {
    margin-top: 0;
    padding-inline: var(--sc-espacio-3);
  }
  .vacio-inicial :is(h2, p) {
    margin: 0;
  }
  .vacio-inicial .acciones {
    margin-top: var(--sc-espacio-2);
  }
  .vacio-inicial {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-4);
  }
</style>

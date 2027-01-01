<!--
  @component
  «Tu futuro» de cerca: el dinero disponible día a día durante los próximos sesenta días.
  Lo primero que se lee es si alcanza y, si no, qué día se acaba y por qué.
-->
<script lang="ts">
  import { dinero, estimado } from '#lib/core/dinero.ts';
  import { marcasRedondas } from '#lib/core/escala.ts';
  import { cerca, type EventoDia } from '#lib/core/futuro.ts';
  import type { PartidaFuturo } from '#lib/core/ipc/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import EstadoVacio from '../EstadoVacio.svelte';
  import Icon from '../Icon.svelte';
  import type { NombreDeIcono } from '../iconos.ts';

  let { partida }: { partida: PartidaFuturo } = $props();

  const ICONOS: Record<EventoDia['tipo'], NombreDeIcono> = {
    ingreso: 'nomina',
    suscripcion: 'repetir',
    deuda: 'deuda',
    tarjeta: 'tarjeta',
    cobro: 'cuaderno',
    cdt: 'banco'
  };

  const datos = $derived(
    cerca(
      partida.disponibleMinor,
      partida.diarioMinor,
      partida.fechas,
      partida.eventos.map((e) => ({
        fecha: e.fecha,
        nombre: e.nombre || x.futuro.cerca.ingreso,
        tipo: e.tipo,
        monto: e.montoMinor
      }))
    )
  );
  const conEventos = $derived(datos.dias.filter((d) => d.eventos.length > 0));
  const monto = (n: number) => dinero(estimado(n), partida.moneda);
  const dia = $derived((clave: string, largo = true) =>
    new Intl.DateTimeFormat(localeActual(), {
      weekday: largo ? 'long' : undefined,
      day: 'numeric',
      month: largo ? 'long' : 'short'
    }).format(new Date(`${clave}T12:00:00`))
  );
  const lista = $derived((nombres: readonly string[]) =>
    new Intl.ListFormat(localeActual(), { type: 'conjunction' }).format([...new Set(nombres)])
  );

  const ALTO = 230;
  const [ARRIBA, ABAJO, LADO] = [14, 24, 8];
  /** Sitio de las cifras del eje: las barras empiezan después y no las tapan. */
  const EJE = 62;
  let ancho = $state(800);
  let caja = $state<HTMLElement>();
  let mirando = $state<number | null>(null);
  const saldos = $derived(datos.dias.map((d) => d.saldo));
  const min = $derived(Math.min(0, ...saldos));
  const max = $derived(Math.max(100, ...saldos) * 1.06);
  const paso = $derived((ancho - EJE - LADO) / Math.max(1, datos.dias.length));
  const X = $derived((i: number) => EJE + i * paso);
  const Y = $derived(
    (m: number) => ARRIBA + (1 - (m - min) / (max - min)) * (ALTO - ARRIBA - ABAJO)
  );
  const semanas = $derived(
    datos.dias.map((_, i) => i).filter((i) => i > 0 && i % (ancho > 620 ? 7 : 14) === 0)
  );
  const elegido = $derived(datos.dias[mirando ?? -1] ?? null);
  const acotar = (i: number) => Math.min(datos.dias.length - 1, Math.max(0, i));
  function mirar(e: PointerEvent) {
    const r = caja?.getBoundingClientRect();
    if (r) mirando = acotar(Math.floor((((e.clientX - r.left) / r.width) * ancho - EJE) / paso));
  }
  const SALTOS: Record<string, number> = {
    ArrowLeft: -1,
    ArrowRight: 1,
    PageDown: -7,
    PageUp: 7,
    Home: -99,
    End: 99
  };
</script>

<section class="tarjeta" class:corto={datos.corto}>
  <div class="frase" role="status">
    <span class="sello"
      ><Icon nombre={datos.corto ? 'advertencia' : 'comprobado'} tamano={26} /></span
    >
    <div>
      {#if datos.corto}
        <h2>{x.futuro.cerca.corto(dia(datos.corto.dia.fecha), monto(-datos.corto.dia.saldo))}</h2>
        {#if datos.corto.causas.length}
          <p>
            {x.futuro.cerca.porque(
              lista(datos.corto.causas.map((c) => `${c.nombre} (${monto(-c.monto)})`))
            )}
          </p>
        {/if}
      {:else}
        <h2>{x.futuro.cerca.alcanza}</h2>
        <p>{x.futuro.cerca.masJusto(dia(datos.minimo.fecha), monto(datos.minimo.saldo))}</p>
      {/if}
    </div>
  </div>

  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="grafica"
    bind:this={caja}
    bind:clientWidth={ancho}
    role="slider"
    tabindex="0"
    aria-label={`${x.futuro.cerca.grafica}. ${x.futuro.cerca.diaQueMiras}`}
    aria-valuemin={0}
    aria-valuemax={datos.dias.length - 1}
    aria-valuenow={mirando ?? 0}
    aria-valuetext={`${dia((elegido ?? datos.dias[0])?.fecha ?? partida.hoy)}: ${monto((elegido ?? datos.dias[0])?.saldo ?? 0)}`}
    onpointermove={mirar}
    onpointerdown={mirar}
    onpointerleave={() => (mirando = null)}
    onblur={() => (mirando = null)}
    onkeydown={(e) => {
      const salto = SALTOS[e.key];
      if (salto === undefined) return;
      e.preventDefault();
      mirando = acotar((mirando ?? 0) + salto);
    }}
  >
    <svg width={ancho} height={ALTO} aria-hidden="true">
      {#each marcasRedondas(min, max, 3) as y (y)}
        <line class="guia" class:cero={y === 0} x1={EJE} x2={ancho - LADO} y1={Y(y)} y2={Y(y)} />
        <text class="eje" x={EJE - 8} y={Y(y) + 4} text-anchor="end"
          >{dinero(y, partida.moneda, { compacto: true })}</text
        >
      {/each}
      {#each datos.dias as d, i (d.fecha)}
        <rect
          class="dia"
          class:negativo={d.saldo < 0}
          class:mirado={mirando === i}
          class:entra={d.eventos.some((e) => e.monto > 0)}
          x={X(i) + 1}
          y={Math.min(Y(0), Y(d.saldo))}
          width={Math.max(1, paso - 2)}
          height={Math.max(1.5, Math.abs(Y(0) - Y(d.saldo)))}
          rx={Math.min(3, paso / 3)}
        />
      {/each}
      {#each semanas as i (i)}
        <text class="eje" x={X(i) + paso / 2} y={ALTO - 6} text-anchor="middle">
          {dia(datos.dias[i]?.fecha ?? '', false)}
        </text>
      {/each}
    </svg>
    {#if elegido && mirando !== null}
      <div
        class="globo"
        class:izquierda={X(mirando) > ancho * 0.6}
        style:left={`${X(mirando)}px`}
        aria-hidden="true"
      >
        <strong>{dia(elegido.fecha)}</strong>
        {#each elegido.eventos as e, i (i)}
          <span class="linea-globo"
            ><span>{e.nombre}</span><span class="cifra"
              >{dinero(e.monto, partida.moneda, { signo: true })}</span
            ></span
          >
        {/each}
        <span class="linea-globo queda"
          ><span>{x.futuro.cerca.quedan(monto(elegido.saldo))}</span></span
        >
      </div>
    {/if}
  </div>
  <p class="ayuda">{x.futuro.cerca.diario(monto(partida.diarioMinor))} {x.futuro.estimacion}</p>
</section>

<section class="tarjeta">
  <h2>{x.futuro.cerca.eventos}</h2>
  {#if conEventos.length === 0}
    <EstadoVacio titulo={x.futuro.cerca.sinEventos} icono="reloj" />
  {:else}
    <ol class="agenda">
      {#each conEventos as d (d.fecha)}
        <li>
          <p class="fecha">{dia(d.fecha)}</p>
          <ul>
            {#each d.eventos as e, i (i)}
              <li class="evento">
                <span class="icono"><Icon nombre={ICONOS[e.tipo]} tamano={18} /></span>
                <span class="nombre">{e.nombre}</span>
                <span class="cifra" class:mas={e.monto > 0}
                  >{dinero(e.monto, partida.moneda, { signo: true })}</span
                >
              </li>
            {/each}
          </ul>
          <p class="cifra saldo" class:falta={d.saldo < 0}>
            {x.futuro.cerca.quedan(monto(d.saldo))}
          </p>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    padding: var(--sc-espacio-5);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    border: var(--nb-borde-tarjeta);
    min-width: 0;
  }
  h2 {
    margin: 0;
  }
  .frase {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-4);
  }
  .frase h2 {
    font-size: var(--sc-texto-xl);
    text-wrap: balance;
  }
  .frase p {
    margin: var(--sc-espacio-1) 0 0;
    color: var(--m3c-on-surface-variant);
  }
  .sello {
    display: grid;
    place-items: center;
    flex: none;
    inline-size: 3.25rem;
    block-size: 3.25rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-ok-fondo);
    color: var(--sc-ok);
  }
  .corto .sello {
    background: var(--sc-alerta-fondo);
    color: var(--sc-alerta);
  }
  .grafica {
    position: relative;
    border-radius: var(--sc-radio-md);
    touch-action: pan-y;
  }
  .grafica:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
  svg {
    display: block;
    max-inline-size: 100%;
  }
  .guia {
    stroke: var(--m3c-outline-variant);
    opacity: 0.5;
  }
  .guia.cero {
    stroke: var(--m3c-on-surface-variant);
    opacity: 1;
  }
  .eje {
    font-size: var(--sc-texto-xs);
    fill: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
  }
  .dia {
    fill: color-mix(in srgb, var(--m3c-primary) 55%, var(--m3c-surface-container));
  }
  .dia.entra,
  .dia.mirado {
    fill: var(--m3c-primary);
  }
  .dia.negativo {
    fill: var(--sc-alerta);
  }
  .globo {
    position: absolute;
    inset-block-start: 0;
    transform: translateX(1rem);
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
    min-inline-size: 12rem;
    max-inline-size: 20rem;
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-highest);
    border: 1px solid var(--m3c-outline-variant);
    font-size: var(--sc-texto-sm);
    pointer-events: none;
    z-index: 2;
  }
  .globo.izquierda {
    transform: translateX(calc(-100% - 0.5rem));
  }
  .globo strong::first-letter,
  .fecha::first-letter {
    text-transform: uppercase;
  }
  .linea-globo {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .queda {
    font-weight: 700;
  }
  .agenda,
  .agenda ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .agenda > li {
    display: grid;
    grid-template-columns: minmax(9rem, 13rem) minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--sc-espacio-4);
    padding-block: var(--sc-espacio-3);
  }
  .agenda > li + li {
    border-block-start: 1px solid var(--m3c-outline-variant);
  }
  .fecha,
  .saldo {
    margin: 0;
    line-height: 2rem;
  }
  .fecha {
    font-weight: 650;
  }
  .saldo {
    color: var(--m3c-on-surface-variant);
    text-align: end;
  }
  .falta {
    color: var(--sc-alerta);
    font-weight: 700;
  }
  .evento {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    min-block-size: 2rem;
  }
  .nombre {
    overflow-wrap: anywhere;
  }
  .icono {
    color: var(--m3c-on-surface-variant);
    display: grid;
  }
  .mas {
    color: var(--sc-ok);
    font-weight: 650;
  }
  @container (max-width: 44rem) {
    .agenda > li {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .agenda > li > ul {
      grid-column: 1 / -1;
      grid-row: 2;
    }
  }
</style>

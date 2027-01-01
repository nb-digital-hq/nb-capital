<!--
  @component
  La línea de «Tu futuro»: la historia, el punto de hoy y lo que viene, con la franja de lo
  más probable. Las decisiones son marcadores que se arrastran por el tiempo o se mueven con
  las flechas; al pasar por encima se lee cualquier mes.
-->
<script lang="ts" module>
  import type { NombreDeIcono } from '../iconos.ts';
  export interface Marcador {
    readonly id: number;
    readonly mes: number;
    readonly icono: NombreDeIcono;
    readonly nombre: string;
  }
</script>

<script lang="ts">
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';
  import { aproximado, dinero } from '#lib/core/dinero.ts';
  import { marcasRedondas, pasoDeMeses, trazo } from '#lib/core/escala.ts';
  import type { Futuro } from '#lib/core/futuro.ts';
  import { mesesEntre, sumarMeses } from '#lib/core/futuro-decisiones.ts';
  import type { MesPasado } from '#lib/core/ipc/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Icon from '../Icon.svelte';

  let {
    historia,
    hoy,
    elegido,
    igual,
    otro,
    marcadores,
    moneda,
    seleccion,
    soltando = null,
    onmover,
    onelegir
  }: {
    historia: readonly MesPasado[];
    hoy: string;
    elegido: Futuro;
    /** Si nada cambia; `null` cuando es la misma línea. */
    igual: Futuro | null;
    otro: Futuro | null;
    marcadores: readonly Marcador[];
    moneda: string;
    seleccion: number | null;
    /** El mes sobre el que se está a punto de soltar una decisión. */
    soltando?: number | null;
    onmover: (id: number, mes: number) => void;
    onelegir: (id: number) => void;
  } = $props();

  const uid = $props.id();
  const MARGEN = { arriba: 30, abajo: 26, izquierda: 8, derecha: 16 };
  let ancho = $state(800);
  let alto = $state(380);
  let caja = $state<HTMLElement>();
  let mirando = $state<number | null>(null);
  let arrastrando = $state<number | null>(null);

  const meses = $derived(elegido.puntos.length - 1);
  // El mes pasado acabó hace tantos días como lleva este.
  const fraccion = $derived(Number(hoy.slice(8, 10)) / 31);
  const pasado = $derived(
    historia
      .map((m) => ({ x: 1 - mesesEntre(m.mes, hoy) - fraccion, y: m.aManoMinor }))
      .filter((p) => p.x >= -Math.max(3, Math.round(meses * 0.3)))
  );
  const desde = $derived(Math.min(-0.5, pasado[0]?.x ?? 0));

  /** Hasta dónde llega el eje: las líneas enteras y de la franja lo que quepa sin aplastarlas. */
  const limites = $derived.by((): [number, number] => {
    const y = [
      0,
      ...pasado.map((p) => p.y),
      ...[elegido, igual, otro].flatMap((f) => f?.puntos.map((p) => p.aMano) ?? [])
    ];
    const [min, max] = [Math.min(...y), Math.max(...y)];
    const aire = Math.max(max - min, 100) * 0.3;
    const abajo = Math.min(
      min,
      Math.max(min - aire, ...elegido.puntos.slice(-1).map((p) => p.bajo))
    );
    const arriba = Math.max(
      max,
      Math.min(max + aire, ...elegido.puntos.slice(-1).map((p) => p.alto))
    );
    return [abajo, arriba + (arriba - abajo) * 0.06 || 1];
  });

  // Todo lo que se mueve va en una sola lista: así la línea, la franja y el eje llegan a la vez.
  const destino = $derived([
    ...limites,
    ...elegido.puntos.flatMap((p) => [p.aMano, p.bajo, p.alto]),
    ...(igual?.puntos.map((p) => p.aMano) ?? []),
    ...(otro?.puntos.map((p) => p.aMano) ?? [])
  ]);
  const vivo = new Tween<number[]>([], { duration: 0, easing: cubicOut });
  let anterior = 0;
  const quieto = () =>
    document.documentElement.dataset.paper === 'true' ||
    matchMedia('(prefers-reduced-motion: reduce)').matches;
  $effect(() => {
    const mismos = destino.length === anterior;
    anterior = destino.length;
    void vivo.set(destino, { duration: mismos && arrastrando === null && !quieto() ? 320 : 0 });
  });
  const v = $derived(vivo.current.length === destino.length ? vivo.current : destino);
  const n = $derived(meses + 1);
  const linea = (inicio: number) => v.slice(inicio, inicio + n);
  const ys = $derived(elegido.puntos.map((_, i) => v[2 + i * 3] ?? 0));
  const bajos = $derived(elegido.puntos.map((_, i) => v[3 + i * 3] ?? 0));
  const altos = $derived(elegido.puntos.map((_, i) => v[4 + i * 3] ?? 0));
  const yIgual = $derived(igual ? linea(2 + n * 3) : []);
  const yOtro = $derived(otro ? linea(2 + n * (igual ? 4 : 3)) : []);

  const X = $derived((mes: number) => {
    const util = ancho - MARGEN.izquierda - MARGEN.derecha;
    return MARGEN.izquierda + ((mes - desde) / (meses - desde)) * util;
  });
  const Y = $derived((monto: number) => {
    const [min = 0, max = 1] = v;
    const util = alto - MARGEN.arriba - MARGEN.abajo;
    return MARGEN.arriba + (1 - (monto - min) / (max - min || 1)) * util;
  });
  const camino = $derived((lista: readonly number[]) =>
    trazo(lista.map((y, i) => [X(i), Y(y)] as const))
  );
  const franja = $derived(
    `${camino(altos)}${trazo(bajos.map((y, i) => [X(i), Y(y)] as const).reverse()).replace('M', 'L')}Z`
  );
  const cero = $derived(Y(0));
  const area = $derived(`${camino(ys)}L${X(meses).toFixed(1)} ${cero}L${X(0).toFixed(1)} ${cero}Z`);

  const marcasY = $derived(marcasRedondas(limites[0], limites[1], alto > 300 ? 5 : 3));
  const paso = $derived(pasoDeMeses(meses - desde, ancho));
  const marcasX = $derived(
    Array.from({ length: meses + 1 }, (_, i) => i).filter((i) => {
      if (i === 0) return false;
      const mes = Number(sumarMeses(hoy, i).slice(5, 7)) - 1;
      const ano = Number(sumarMeses(hoy, i).slice(0, 4));
      return mes % Math.min(paso, 12) === 0 && (paso < 24 || ano % 2 === 0) && X(i) - X(0) > 44;
    })
  );

  const fecha = $derived((mes: number, largo = true) => {
    const d = new Date(`${sumarMeses(hoy, mes)}-15T12:00:00`);
    return new Intl.DateTimeFormat(localeActual(), {
      month: largo ? 'long' : 'short',
      year: 'numeric'
    }).format(d);
  });
  const rotulo = $derived((mes: number) => {
    const clave = sumarMeses(hoy, mes);
    if (paso >= 12) return clave.slice(0, 4);
    const d = new Date(`${clave}-15T12:00:00`);
    const corto = d.toLocaleDateString(localeActual(), { month: 'short' }).replace('.', '');
    return clave.endsWith('-01') || paso === 6 ? `${corto} ${clave.slice(2, 4)}` : corto;
  });

  /** Los marcadores del mismo mes se apilan para que ninguno tape a otro. */
  const puestos = $derived(
    marcadores
      .filter((m) => m.mes <= meses)
      .map((m, i, todos) => {
        const debajo = todos.slice(0, i).filter((o) => Math.abs(X(o.mes) - X(m.mes)) < 30).length;
        const suelo = Y(ys[m.mes] ?? 0);
        const hacia = suelo - 34 * (debajo + 1) < 18 ? 1 : -1;
        return { ...m, x: X(m.mes), suelo, y: suelo + hacia * (28 + 34 * debajo) };
      })
  );

  const acotar = (mes: number, min = 0) => Math.min(meses, Math.max(min, Math.round(mes)));
  function mesDe(clientX: number): number {
    const r = caja?.getBoundingClientRect();
    // Con la interfaz a otra escala, el rectángulo y el dibujo no miden lo mismo.
    const px = r ? ((clientX - r.left) / r.width) * ancho : 0;
    const util = ancho - MARGEN.izquierda - MARGEN.derecha;
    return desde + ((px - MARGEN.izquierda) / util) * (meses - desde);
  }

  /** El mes bajo un punto de la pantalla, o `null` si cae fuera de la gráfica. */
  export function mesEn(clientX: number, clientY: number): number | null {
    const r = caja?.getBoundingClientRect();
    if (!r || clientY < r.top || clientY > r.bottom || clientX < r.left || clientX > r.right)
      return null;
    return acotar(mesDe(clientX), 1);
  }

  const SALTOS: Record<string, number> = {
    ArrowLeft: -1,
    ArrowDown: -1,
    ArrowRight: 1,
    ArrowUp: 1,
    PageDown: -12,
    PageUp: 12,
    Home: -1000,
    End: 1000
  };
  function teclas(e: KeyboardEvent, desdeMes: number, min: number, mover: (mes: number) => void) {
    const salto = SALTOS[e.key];
    if (salto === undefined) return;
    e.preventDefault();
    e.stopPropagation();
    mover(acotar(desdeMes + salto, min));
  }

  let tomadoEn = 0;
  function tomar(e: PointerEvent, id: number) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    tomadoEn = e.clientX;
    arrastrando = id;
  }
  function llevar(e: PointerEvent, m: Marcador) {
    if (arrastrando !== m.id || Math.abs(e.clientX - tomadoEn) < 4) return;
    tomadoEn = Number.NEGATIVE_INFINITY;
    mirando = null;
    const mes = acotar(mesDe(e.clientX), 1);
    if (mes !== m.mes) onmover(m.id, mes);
  }
  function dejar(id: number) {
    if (arrastrando !== id) return;
    arrastrando = null;
    onelegir(id);
  }

  const visto = $derived(mirando ?? soltando);
  const punto = $derived(visto === null ? null : (elegido.puntos[visto] ?? null));
  const texto = $derived((mes: number) => {
    const p = elegido.puntos[mes];
    return p ? `${fecha(mes)}: ${dinero(aproximado(p.aMano), moneda)}` : '';
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  class="grafica"
  class:arrastrando={arrastrando !== null}
  bind:this={caja}
  bind:clientWidth={ancho}
  bind:clientHeight={alto}
  role="slider"
  tabindex="0"
  aria-label={`${x.futuro.grafica}. ${x.futuro.mirar}`}
  aria-valuemin={0}
  aria-valuemax={meses}
  aria-valuenow={mirando ?? meses}
  aria-valuetext={texto(mirando ?? meses)}
  onpointermove={(e) => {
    if (arrastrando === null && e.pointerType !== 'touch') mirando = acotar(mesDe(e.clientX));
  }}
  onpointerdown={(e) => {
    if (arrastrando === null) mirando = acotar(mesDe(e.clientX));
  }}
  onpointerleave={() => (mirando = null)}
  onkeydown={(e) => teclas(e, mirando ?? 0, 0, (m) => (mirando = m))}
  onblur={() => (mirando = null)}
>
  <svg width={ancho} height={alto} aria-hidden="true">
    <defs>
      <linearGradient id={`${uid}-area`} x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" class="tinta-alta" />
        <stop offset="1" class="tinta-baja" />
      </linearGradient>
      <clipPath id={`${uid}-marco`}>
        <rect x="0" y="0" width={ancho} height={alto - MARGEN.abajo} />
      </clipPath>
    </defs>

    {#each marcasY as y (y)}
      <line class="guia" x1={MARGEN.izquierda} x2={ancho - MARGEN.derecha} y1={Y(y)} y2={Y(y)} />
      <text class="eje" x={MARGEN.izquierda} y={Y(y) - 5}
        >{dinero(y, moneda, { compacto: true })}</text
      >
    {/each}
    {#each marcasX as mes (mes)}
      <text class="eje" x={X(mes)} y={alto - 7} text-anchor="middle">{rotulo(mes)}</text>
    {/each}

    <g clip-path={`url(#${uid}-marco)`}>
      {#if limites[0] < 0}
        <rect class="bajo-cero" x="0" y={cero} width={ancho} height={Math.max(0, alto - cero)} />
        <line class="cero" x1="0" x2={ancho} y1={cero} y2={cero} />
        <text class="eje aviso" x={ancho - MARGEN.derecha} y={cero + 15} text-anchor="end">
          {x.futuro.sinDinero}
        </text>
      {/if}
      <path class="franja" d={franja} />
      <path class="area" d={area} fill={`url(#${uid}-area)`} />
      {#if pasado.length}
        <path
          class="pasado"
          d={trazo([
            ...pasado.map((p) => [X(p.x), Y(p.y)] as const),
            [X(0), Y(elegido.puntos[0]?.aMano ?? 0)]
          ])}
        />
      {/if}
      {#if igual}<path class="igual" d={camino(yIgual)} />{/if}
      {#if otro}<path class="otro" d={camino(yOtro)} />{/if}
      <path class="elegido" d={camino(ys)} />
      {#each puestos as m (m.id)}
        <line class="hilo" x1={m.x} x2={m.x} y1={m.y} y2={m.suelo} />
        <circle class="nudo" cx={m.x} cy={m.suelo} r="3.5" />
      {/each}
    </g>

    <line class="hoy" x1={X(0)} x2={X(0)} y1={MARGEN.arriba - 8} y2={alto - MARGEN.abajo} />
    <circle class="punto-hoy" cx={X(0)} cy={Y(ys[0] ?? 0)} r="5.5" />
    <text class="eje fuerte" x={X(0)} y={14} text-anchor={X(0) < 40 ? 'start' : 'middle'}
      >{x.futuro.hoy}</text
    >

    {#if visto !== null}
      <line
        class="mira"
        class:soltar={soltando !== null}
        x1={X(visto)}
        x2={X(visto)}
        y1={MARGEN.arriba - 8}
        y2={alto - MARGEN.abajo}
      />
      <circle class="punto-mira" cx={X(visto)} cy={Y(ys[visto] ?? 0)} r="5" />
    {/if}
  </svg>

  {#each puestos as m (m.id)}
    <div
      class="marcador"
      class:elegida={seleccion === m.id}
      style:left={`${m.x}px`}
      style:top={`${m.y}px`}
      role="slider"
      tabindex="0"
      aria-label={x.futuro.marcador(m.nombre)}
      aria-valuemin={1}
      aria-valuemax={meses}
      aria-valuenow={m.mes}
      aria-valuetext={fecha(m.mes)}
      title={`${m.nombre} · ${fecha(m.mes)}`}
      onpointerdown={(e) => {
        e.stopPropagation();
        tomar(e, m.id);
      }}
      onpointermove={(e) => {
        e.stopPropagation();
        llevar(e, m);
      }}
      onpointerup={() => dejar(m.id)}
      onpointercancel={() => (arrastrando = null)}
      onkeydown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          onelegir(m.id);
        } else teclas(e, m.mes, 1, (mes) => onmover(m.id, mes));
      }}
    >
      <Icon nombre={m.icono} tamano={18} />
    </div>
  {/each}

  {#if punto && visto !== null}
    <div
      class="globo"
      class:izquierda={X(visto) > ancho * 0.6}
      style:left={`${X(visto)}px`}
      aria-hidden="true"
    >
      <strong
        >{soltando !== null && mirando === null
          ? x.futuro.soltarAqui(fecha(visto))
          : fecha(visto)}</strong
      >
      <dl>
        <dt>{x.futuro.globo.aMano}</dt>
        <dd class="cifra principal">{dinero(aproximado(punto.aMano), moneda)}</dd>
        {#if punto.alto > punto.bajo}
          <dt>{x.futuro.globo.rango}</dt>
          <dd class="cifra">
            {dinero(punto.bajo, moneda, { compacto: true })} · {dinero(punto.alto, moneda, {
              compacto: true
            })}
          </dd>
        {/if}
        {#if punto.deuda > 0}
          <dt>{x.futuro.globo.deuda}</dt>
          <dd class="cifra">{dinero(aproximado(punto.deuda), moneda)}</dd>
        {/if}
        {#if punto.mes > 0}
          <dt>{x.futuro.globo.entra}</dt>
          <dd class="cifra">{dinero(punto.entra, moneda)}</dd>
          <dt>{x.futuro.globo.sale}</dt>
          <dd class="cifra">{dinero(punto.sale, moneda)}</dd>
        {/if}
      </dl>
    </div>
  {/if}
</div>

<style>
  .grafica {
    position: relative;
    inline-size: 100%;
    block-size: clamp(17rem, 56vh - 7rem, 34rem);
    border-radius: var(--sc-radio-md);
    touch-action: pan-y;
    user-select: none;
    cursor: crosshair;
  }
  .grafica.arrastrando {
    cursor: grabbing;
  }
  svg {
    display: block;
    position: absolute;
    inset: 0;
    overflow: visible;
  }
  .guia {
    stroke: var(--m3c-outline-variant);
    stroke-width: 1;
    opacity: 0.45;
  }
  .eje {
    font-size: var(--sc-texto-xs);
    fill: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
  }
  .eje.fuerte {
    fill: var(--m3c-on-surface);
    font-weight: 700;
  }
  .eje.aviso {
    fill: var(--sc-alerta);
    font-weight: 650;
  }
  .tinta-alta {
    stop-color: var(--m3c-primary);
    stop-opacity: 0.3;
  }
  .tinta-baja {
    stop-color: var(--m3c-primary);
    stop-opacity: 0;
  }
  .franja {
    fill: var(--m3c-primary);
    opacity: 0.13;
  }
  .elegido,
  .otro,
  .igual,
  .pasado {
    fill: none;
    stroke-linejoin: round;
    stroke-linecap: round;
  }
  .elegido {
    stroke: var(--m3c-primary);
    stroke-width: 3;
  }
  .pasado {
    stroke: var(--m3c-on-surface-variant);
    stroke-width: 2.5;
  }
  .igual {
    stroke: var(--m3c-on-surface-variant);
    stroke-width: 1.75;
    stroke-dasharray: 2 6;
  }
  .otro {
    stroke: var(--m3c-tertiary);
    stroke-width: 2.5;
    stroke-dasharray: 9 5;
  }
  .bajo-cero {
    fill: var(--sc-alerta-fondo);
  }
  .cero {
    stroke: var(--sc-alerta);
    stroke-width: 1.25;
  }
  .hoy {
    stroke: var(--m3c-on-surface);
    stroke-width: 1.25;
    opacity: 0.55;
  }
  .punto-hoy,
  .punto-mira {
    fill: var(--m3c-surface);
    stroke: var(--m3c-on-surface);
    stroke-width: 2.5;
  }
  .punto-mira {
    stroke: var(--m3c-primary);
  }
  .mira {
    stroke: var(--m3c-primary);
    stroke-width: 1;
    opacity: 0.7;
  }
  .mira.soltar {
    stroke-width: 2.5;
    stroke-dasharray: 6 5;
    opacity: 1;
  }
  .hilo {
    stroke: var(--m3c-on-surface-variant);
    stroke-width: 1.5;
  }
  .nudo {
    fill: var(--m3c-on-surface-variant);
  }
  .marcador {
    position: absolute;
    display: grid;
    place-items: center;
    inline-size: 2rem;
    block-size: 2rem;
    margin: -1rem 0 0 -1rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    border: 2px solid var(--m3c-surface-container);
    cursor: grab;
    touch-action: none;
  }
  /* La zona para tocarlo es mayor que el dibujo. */
  .marcador::after {
    content: '';
    position: absolute;
    inset: -0.45rem;
  }
  .marcador:hover {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .marcador.elegida {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  .grafica:focus-visible,
  .marcador:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }
  .globo {
    position: absolute;
    inset-block-start: 1.75rem;
    transform: translateX(0.9rem);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
    border: 1px solid var(--m3c-outline-variant);
    font-size: var(--sc-texto-sm);
    white-space: nowrap;
    pointer-events: none;
    z-index: 2;
  }
  .globo.izquierda {
    transform: translateX(calc(-100% - 0.9rem));
  }
  .globo strong::first-letter {
    text-transform: uppercase;
  }
  dl {
    display: grid;
    grid-template-columns: auto auto;
    gap: var(--sc-espacio-1) var(--sc-espacio-4);
    margin: var(--sc-espacio-2) 0 0;
  }
  dt {
    color: var(--m3c-on-surface-variant);
  }
  dd {
    margin: 0;
    text-align: end;
  }
  .principal {
    font-weight: 750;
  }
</style>

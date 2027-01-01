<!--
  @component
  El río del dinero: lo que entra corre de izquierda a derecha y se reparte en ramas. Se
  mira el año entero o se reproduce mes a mes, y se entra en una rama tocándola.
-->
<script lang="ts">
  import { cubicInOut } from 'svelte/easing';
  import { Tween } from 'svelte/motion';
  import { goto } from '$app/navigation';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { dinero, porcentaje } from '#lib/core/dinero.ts';
  import { rio, rioRama } from '#lib/core/ipc/capital.ts';
  import type { LugarDeRama, Rio } from '#lib/core/ipc/index.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import {
    AHORROS,
    bandas,
    type Cauce,
    cauces,
    cinta,
    FUENTES_PROPIAS,
    hilo,
    HUECO,
    QUEDA,
    RAMAS_PROPIAS,
    repartir,
    RESTO
  } from '#lib/core/rio.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';

  const PASO_MS = 1700;
  let ano = $state(new Date().getFullYear());
  const datos = new Recurso<Rio>();
  $effect(() => {
    void cambios.version;
    const a = ano;
    void datos.cargar(() => rio(a), a);
  });
  const d = $derived(datos.datos);
  const anos = $derived([...new Set([ano, ...(d?.anos ?? [])])].sort((a, b) => b - a));

  /** 0 es el año entero; de 1 a 12, un mes. */
  let mirando = $state(0);
  let corriendo = $state(false);
  let dentro = $state<{ cauce: Cauce; entra: boolean } | null>(null);
  const lugares = new Recurso<LugarDeRama[]>();

  const fuentes = $derived(cauces(d?.meses.map((m) => m.entradas) ?? [], FUENTES_PROPIAS));
  const ramas = $derived(cauces(d?.meses.map((m) => m.ramas) ?? [], RAMAS_PROPIAS));
  const claveMes = $derived((n: number) => `${ano}-${String(n).padStart(2, '0')}`);
  const elegidos = $derived(
    d?.meses.filter((m) => mirando === 0 || m.mes === claveMes(mirando)) ?? []
  );
  const reparto = $derived(repartir(fuentes, ramas, elegidos));
  /** Con la misma escala para todos los meses se ve cuáles vienen crecidos. */
  const mayor = $derived.by(() => {
    if (mirando === 0) return Math.max(reparto.entra, reparto.sale, 1);
    return Math.max(
      1,
      ...(d?.meses.map((m) => {
        const r = repartir(fuentes, ramas, [m]);
        return Math.max(r.entra, r.sale);
      }) ?? [])
    );
  });

  let ancho = $state(900);
  const orillas = $derived(Math.max(fuentes.length, ramas.length) + 1);
  const alto = $derived(Math.max(420, orillas * HUECO + 190));
  /** En cada orilla caben enteros los nombres de fábrica, en los tres idiomas, y su monto. */
  const izquierda = $derived(Math.min(210, Math.max(136, ancho * 0.2)));
  const derecha = $derived(ancho - Math.min(230, Math.max(188, ancho * 0.24)));
  const tronco = $derived([
    izquierda + (derecha - izquierda) * 0.42,
    izquierda + (derecha - izquierda) * 0.56
  ] as const);

  const quieto = () =>
    document.documentElement.dataset.paper === 'true' ||
    matchMedia('(prefers-reduced-motion: reduce)').matches;
  const vivo = new Tween<number[]>([], { duration: 0, easing: cubicInOut });
  let largo = 0;
  const destino = $derived([mayor, ...reparto.fuentes, ...reparto.ramas]);
  $effect(() => {
    const mismos = destino.length === largo;
    largo = destino.length;
    void vivo.set(destino, { duration: mismos && !quieto() ? 900 : 0 });
  });
  const v = $derived(vivo.current.length === destino.length ? vivo.current : destino);
  const escala = $derived((alto - orillas * HUECO) / (v[0] ?? 1));
  const izq = $derived(bandas(v.slice(1, fuentes.length + 2), escala, alto));
  const der = $derived(bandas(v.slice(fuentes.length + 2), escala, alto));
  const grosor = $derived(izq.reduce((s, b) => s + b.grueso, 0));

  const COLORES = [
    'var(--sc-serie-2)',
    'var(--sc-serie-3)',
    'var(--sc-serie-4)',
    'var(--sc-serie-5)',
    'var(--sc-serie-6)',
    'var(--m3c-tertiary)'
  ];
  const conQueda = $derived<Cauce[]>([...ramas, { clave: QUEDA, nombre: '', icono: 'metas' }]);
  const conAhorros = $derived<Cauce[]>([
    ...fuentes,
    { clave: AHORROS, nombre: '', icono: 'billetera' }
  ]);
  const color = (c: Cauce, i: number) =>
    c.clave === QUEDA ? 'var(--sc-ok)' : (COLORES[i % COLORES.length] ?? 'var(--m3c-primary)');
  const nombre = $derived((c: Cauce) => {
    if (c.clave === QUEDA) return x.rio.queda;
    if (c.clave === AHORROS) return x.rio.ahorros;
    if (c.clave === RESTO) return x.rio.resto;
    if (c.clave === 'deudas') return x.rio.deudas;
    return c.nombre || x.rio.sinCategoria;
  });
  const monto = $derived((n: number) => dinero(n, d?.moneda ?? 'COP'));
  /** Algo que sí se movió nunca es «0 %». */
  const deCien = (n: number, total: number) => {
    const bp = total > 0 ? (n / total) * 10_000 : 0;
    return bp > 0 && bp < 50 ? `<\u00a0${porcentaje(100)}` : porcentaje(bp, 0);
  };
  const nombreMes = $derived((n: number, formato: 'long' | 'short' = 'long') =>
    new Intl.DateTimeFormat(localeActual(), { month: formato })
      .format(new Date(`${claveMes(n)}-15T12:00:00`))
      .replace('.', '')
  );
  const cuando = $derived(mirando === 0 ? String(ano) : `${nombreMes(mirando)} ${ano}`);
  const mayorRama = $derived.by(() => {
    const soloRamas = reparto.ramas.slice(0, -1);
    const i = soloRamas.indexOf(Math.max(...soloRamas));
    const c = ramas[i];
    return c && (soloRamas[i] ?? 0) > 0 ? { c, monto: soloRamas[i] ?? 0 } : null;
  });
  const queda = $derived(reparto.entra - reparto.sale);

  /** Se reproducen los meses con movimientos: quien empezó en mayo no ve cuatro vacíos. */
  const conMovimiento = $derived(d?.meses.map((m) => Number(m.mes.slice(5))) ?? []);
  const mesSiguiente = () => conMovimiento.find((m) => m > mirando) ?? 0;

  function alternar() {
    if (corriendo) {
      corriendo = false;
      return;
    }
    mirando = mesSiguiente() || (conMovimiento[0] ?? 0);
    corriendo = mirando > 0;
  }
  $effect(() => {
    if (!corriendo) return;
    const reloj = setInterval(() => {
      mirando = mesSiguiente();
      if (mirando === 0) corriendo = false;
    }, PASO_MS);
    return () => clearInterval(reloj);
  });

  // El agua corre un rato tras cada cambio y se queda quieta: mirar no debe gastar batería.
  let conAgua = $state(true);
  $effect(() => {
    void mirando;
    void d;
    conAgua = true;
    const reloj = setTimeout(() => (conAgua = false), 9000);
    return () => clearTimeout(reloj);
  });

  const desde = $derived(mirando === 0 ? `${ano}-01-01` : `${claveMes(mirando)}-01`);
  const hasta = $derived(mirando === 0 ? `${ano}-12-31` : `${claveMes(mirando)}-31`);
  const seEntra = (c: Cauce) => ![QUEDA, AHORROS, RESTO].includes(c.clave);
  function entrar(cauce: Cauce, entra: boolean) {
    corriendo = false;
    dentro = { cauce, entra };
    const [a, b] = [desde, hasta];
    void lugares.cargar(() => rioRama(cauce.clave, a, b), `${cauce.clave}:${a}:${b}`);
  }
  const montoDentro = $derived.by(() => {
    if (!dentro) return 0;
    const [lista, montos] = dentro.entra ? [fuentes, reparto.fuentes] : [ramas, reparto.ramas];
    return montos[lista.findIndex((c) => c.clave === dentro?.cauce.clave)] ?? 0;
  });
</script>

<div class="cabecera-vista">
  <div>
    <h1>{x.rio.titulo}</h1>
    <p class="subtitulo">{x.rio.sub}</p>
  </div>
  <div class="ano">
    <Selector
      etiqueta={x.rio.ano}
      opciones={anos.map((a) => ({ valor: a, etiqueta: String(a) }))}
      bind:valor={
        () => ano,
        (a) => {
          corriendo = false;
          mirando = 0;
          ano = a;
        }
      }
    />
  </div>
</div>

<EstadoCarga
  cargando={datos.cargando && !d}
  fallo={datos.fallo}
  reintentar={() => void datos.cargar(() => rio(ano), ano)}
/>

{#if d && d.meses.length === 0}
  <section class="tarjeta">
    <EstadoVacio titulo={x.rio.vacio} texto={x.rio.vacioDetalle} icono="rio" />
  </section>
{:else if d}
  <section class="tarjeta">
    {#if d.monedasSinTasa.length}
      <p class="nota">
        <Icon nombre="advertencia" tamano={18} /><span
          >{x.futuro.monedasSinTasa(d.monedasSinTasa.join(', '))}</span
        >
      </p>
    {/if}
    <div class="frase" aria-live={corriendo ? 'off' : 'polite'}>
      <h2>{x.rio.entraron(cuando, monto(reparto.entra))}</h2>
      <p>
        {#if elegidos.length === 0}{x.rio.mesVacio}{:else}
          {#if mayorRama}{x.rio.seFue(
              nombre(mayorRama.c),
              deCien(mayorRama.monto, reparto.sale)
            )}{/if}
          {#if queda > 0}<strong>{x.rio.quedo(monto(queda))}</strong>
          {:else if queda < 0}<strong>{x.rio.tomaste(monto(-queda))}</strong>{/if}
        {/if}
      </p>
    </div>

    <div
      class="rio"
      class:agua={conAgua || corriendo}
      bind:clientWidth={ancho}
      style:block-size={`${alto}px`}
    >
      <svg width={ancho} height={alto} aria-hidden="true">
        <rect
          class="cauce"
          x={tronco[0] - 0.5}
          y={(alto - grosor) / 2}
          width={tronco[1] - tronco[0] + 1}
          height={Math.max(0, grosor)}
        />
        {#each izq as b, i (conAhorros[i]?.clave ?? i)}
          {#if b.grueso > 0.3}
            <path
              class="cauce"
              class:prestado={i === fuentes.length}
              d={cinta(izquierda, b.centro, tronco[0], b.tronco, b.grueso)}
            />
            <path class="hilo" d={hilo(izquierda, b.centro, tronco[0], b.tronco)} />
          {/if}
        {/each}
        {#each der as b, i (conQueda[i]?.clave ?? i)}
          {@const c = conQueda[i]}
          {#if c && b.grueso > 0.3}
            <path
              class="rama"
              style:fill={color(c, i)}
              d={cinta(tronco[1], b.tronco, derecha, b.centro, b.grueso)}
            />
            <path class="hilo" d={hilo(tronco[1], b.tronco, derecha, b.centro)} />
          {/if}
        {/each}
      </svg>
      <ul aria-label={x.rio.fuentes}>
        {#each izq as b, i (conAhorros[i]?.clave ?? i)}
          {@const c = conAhorros[i]}
          {#if c && (reparto.fuentes[i] ?? 0) > 0}
            <li
              class="orilla de-izquierda"
              style:top={`${b.centro}px`}
              style:inline-size={`${izquierda - 8}px`}
            >
              {@render rotulo(c, reparto.fuentes[i] ?? 0, reparto.entra, true)}
            </li>
          {/if}
        {/each}
      </ul>
      <ul aria-label={x.rio.ramas}>
        {#each der as b, i (conQueda[i]?.clave ?? i)}
          {@const c = conQueda[i]}
          {#if c && (reparto.ramas[i] ?? 0) > 0}
            <li
              class="orilla"
              style:top={`${b.centro}px`}
              style:left={`${derecha + 8}px`}
              style:inline-size={`${ancho - derecha - 8}px`}
            >
              {@render rotulo(
                c,
                reparto.ramas[i] ?? 0,
                Math.max(reparto.entra, reparto.sale),
                false
              )}
            </li>
          {/if}
        {/each}
      </ul>
    </div>

    <div class="tiempo">
      <Boton
        variante="primario"
        icono={corriendo ? 'pausa' : 'reproducir'}
        aria-label={corriendo ? x.rio.pausar : x.rio.reproducir}
        title={corriendo ? x.rio.pausar : x.rio.reproducir}
        onclick={alternar}
      />
      <div class="meses" role="radiogroup" aria-label={x.rio.mes}>
        {#each Array.from({ length: 13 }, (_, i) => i) as n (n)}
          <button
            type="button"
            role="radio"
            aria-checked={mirando === n}
            aria-label={n === 0 ? undefined : nombreMes(n)}
            tabindex={mirando === n ? 0 : -1}
            class:entero={n === 0}
            class:seco={n > 0 && !d.meses.some((m) => m.mes === claveMes(n))}
            onclick={() => {
              corriendo = false;
              mirando = n;
            }}
            onkeydown={(e) => {
              const paso = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
              if (!paso) return;
              e.preventDefault();
              corriendo = false;
              mirando = (mirando + paso + 13) % 13;
              const botones = e.currentTarget.parentElement?.querySelectorAll('button');
              botones?.[mirando]?.focus();
            }}>{n === 0 ? x.rio.todoElAno : nombreMes(n, 'short')}</button
          >
        {/each}
      </div>
    </div>
  </section>
{/if}

{#snippet rotulo(c: Cauce, cuanto: number, total: number, entra: boolean)}
  {#if seEntra(c)}
    <button
      type="button"
      class="nombre"
      aria-label={`${x.rio.entrar(nombre(c))}: ${monto(cuanto)}`}
      onclick={() => entrar(c, entra)}
    >
      <strong>{nombre(c)}</strong><span class="cifra"
        >{monto(cuanto)}{#if !entra}{` · ${deCien(cuanto, total)}`}{/if}</span
      >
    </button>
  {:else}
    <div class="nombre">
      <strong>{nombre(c)}</strong><span class="cifra"
        >{monto(cuanto)}{#if !entra}{` · ${deCien(cuanto, total)}`}{/if}</span
      >
    </div>
  {/if}
{/snippet}

{#if dentro}
  {@const cauce = dentro.cauce}
  <Cajon
    titulo={nombre(cauce)}
    subtitulo={cuando}
    icono={iconoDe(cauce.icono)}
    oncerrar={() => (dentro = null)}
  >
    <p class="cifra enorme">{monto(montoDentro)}</p>
    <h3>{dentro.entra ? x.rio.deDonde : x.rio.lugares}</h3>
    <EstadoCarga
      cargando={lugares.cargando && !lugares.datos}
      fallo={lugares.fallo}
      reintentar={() => entrar(cauce, dentro?.entra ?? false)}
    />
    <ol class="lugares">
      {#each lugares.datos ?? [] as l (l.nombre)}
        <li>
          <span class="lugar"><strong>{l.nombre}</strong><small>{x.rio.veces(l.veces)}</small></span
          >
          <span class="cifra">{monto(l.montoMinor)}</span>
          <span
            class="barra"
            style:inline-size={`${montoDentro > 0 ? Math.min(100, (l.montoMinor / montoDentro) * 100) : 0}%`}
          ></span>
        </li>
      {/each}
    </ol>
    {#if Number(cauce.clave) > 0}
      <Boton
        variante="secundario"
        icono="lista"
        onclick={() =>
          void goto(`/movimientos?categoria=${cauce.clave}&desde=${desde}&hasta=${hasta}`)}
      >
        <span>{x.rio.verMovimientos}</span>
      </Boton>
    {/if}
  </Cajon>
{/if}

<style>
  .ano {
    min-inline-size: 8rem;
  }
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
  h2,
  h3,
  p {
    margin: 0;
  }
  .frase h2 {
    font-size: var(--sc-texto-xl);
    line-height: 1.25;
    text-wrap: balance;
  }
  .frase p {
    min-block-size: 1.5em;
    margin-block-start: var(--sc-espacio-1);
    color: var(--m3c-on-surface-variant);
  }
  .frase strong {
    color: var(--m3c-on-surface);
  }
  .rio {
    position: relative;
    inline-size: 100%;
  }
  .rio ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  svg {
    position: absolute;
    inset: 0;
  }
  .cauce {
    fill: color-mix(in srgb, var(--m3c-primary) 72%, var(--m3c-surface-container));
  }
  .cauce.prestado {
    fill: color-mix(in srgb, var(--sc-aviso) 70%, var(--m3c-surface-container));
  }
  .rama {
    opacity: 0.72;
  }
  .hilo {
    fill: none;
    stroke: var(--m3c-surface);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-dasharray: 10 34;
    opacity: 0.55;
  }
  .agua .hilo {
    animation: corre 1.6s linear 24;
  }
  @keyframes corre {
    to {
      stroke-dashoffset: -44;
    }
  }
  :global([data-paper='true']) .hilo {
    animation: none;
  }
  .orilla {
    position: absolute;
    transform: translateY(-50%);
  }
  .de-izquierda {
    left: 0;
    text-align: end;
  }
  .nombre {
    display: grid;
    justify-content: stretch;
    inline-size: 100%;
    min-block-size: 2.25rem;
    align-content: center;
    gap: 0;
    padding: 0 var(--sc-espacio-2);
    border: none;
    border-radius: var(--sc-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: inherit;
    font-weight: 400;
    font-size: var(--sc-texto-sm);
    line-height: 1.25;
    white-space: normal;
  }
  li:not(.de-izquierda) > .nombre {
    text-align: start;
  }
  button.nombre:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 8%, transparent);
  }
  .nombre strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nombre span {
    color: var(--m3c-on-surface-variant);
  }
  .tiempo {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .meses {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    gap: 0.125rem;
    padding: 0.1875rem;
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
  }
  .meses button {
    flex: 1 1 2.75rem;
    min-block-size: 2.25rem;
    padding: 0 var(--sc-espacio-2);
    border: none;
    border-radius: var(--nb-radio-segmento);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font-weight: 600;
    white-space: nowrap;
  }
  .meses button.entero {
    flex-grow: 2;
  }
  .meses button.seco {
    opacity: 0.6;
  }
  .meses button:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
  }
  .meses button[aria-checked='true'] {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    opacity: 1;
  }
  .nota {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    color: var(--sc-aviso);
  }
  .nota span {
    color: var(--m3c-on-surface);
  }
  .enorme {
    font-size: var(--sc-texto-3xl);
    font-weight: 800;
  }
  .lugares {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--sc-espacio-3);
  }
  .lugares li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-1) var(--sc-espacio-3);
  }
  .lugar {
    display: grid;
    overflow-wrap: anywhere;
  }
  .lugar small {
    color: var(--m3c-on-surface-variant);
  }
  .barra {
    grid-column: 1 / -1;
    block-size: 0.375rem;
    min-inline-size: 0.375rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary);
  }
</style>

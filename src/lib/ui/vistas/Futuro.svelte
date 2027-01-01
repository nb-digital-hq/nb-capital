<!--
  @component
  «Tu futuro»: la historia de la persona sigue hacia delante y se le sueltan decisiones. La
  línea se calcula aquí (`core/futuro.ts`) para que se mueva mientras se arrastra.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { aproximado, dinero, estimado, porcentaje } from '#lib/core/dinero.ts';
  import { estadoVistas } from '#lib/core/estadoVistas.svelte.ts';
  import { type Hito, proyectar } from '#lib/core/futuro.ts';
  import {
    aDecision,
    aPartida,
    mesesEntre,
    nueva,
    PLANTILLAS,
    plantillaDe,
    type Plantilla,
    sumarMeses
  } from '#lib/core/futuro-decisiones.ts';
  import { DECISIONES_POR_PLAN, Futuros } from '#lib/core/futuros.svelte.ts';
  import type { DecisionFutura, SupuestosFuturo } from '#lib/core/ipc/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import CercaFuturo from '#lib/ui/experiencias/CercaFuturo.svelte';
  import EditorDecision from '#lib/ui/experiencias/EditorDecision.svelte';
  import LineaFuturo from '#lib/ui/experiencias/LineaFuturo.svelte';
  import Supuestos from '#lib/ui/experiencias/Supuestos.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';
  import Segmentado from '#lib/ui/Segmentado.svelte';

  const MESES = { m12: 12, m36: 36, m60: 60, m120: 120 } as const;
  type Vista = 'cerca' | keyof typeof MESES;
  const VISTAS: readonly Vista[] = ['cerca', 'm12', 'm36', 'm60', 'm120'];

  const f = new Futuros();
  $effect(() => {
    void cambios.version;
    untrack(() => void f.leer());
  });
  $effect(() => () => f.cerrar());

  const guardada = estadoVistas.pestanas.futuro as Vista | undefined;
  let vista = $state<Vista>(guardada && VISTAS.includes(guardada) ? guardada : 'm36');
  let plan = $state(estadoVistas.pestanas.futuroPlan === '2' ? 2 : 1);
  let comparar = $state(false);
  let elegida = $state<number | null>(null);
  let recienSoltada = $state<number | null>(null);
  let conSupuestos = $state(false);

  // Los supuestos se escriben aquí y la línea los sigue antes de que lleguen a la base.
  let supuestos = $state.raw<SupuestosFuturo>({
    ingresoMinor: null,
    gastoMinor: null,
    variacionMinor: null,
    rendimientoBp: 0
  });
  const p = $derived(f.partida.datos);
  $effect(() => {
    if (p) supuestos = p.supuestos;
  });

  const partida = $derived(p ? aPartida({ ...p, supuestos }) : null);
  const vacia = $derived(
    !!p && p.mesesVistos === 0 && supuestos.ingresoMinor === null && supuestos.gastoMinor === null
  );
  const meses = $derived(vista === 'cerca' ? 12 : MESES[vista]);
  const futuroDe = $derived((n: number) => {
    if (!partida || !p) return null;
    const suyas = f.del(n).flatMap((d) => aDecision(d, p.hoy) ?? []);
    return proyectar(partida, suyas, meses);
  });
  const lista = $derived(f.del(plan));
  const cuentan = $derived(lista.some((d) => d.activa));
  const elegido = $derived(futuroDe(plan));
  const igual = $derived(partida && cuentan ? proyectar(partida, [], meses) : null);
  const otro = $derived(comparar ? futuroDe(plan === 1 ? 2 : 1) : null);
  const abierta = $derived(lista.find((d) => d.id === elegida) ?? null);

  const monto = $derived((n: number) => dinero(estimado(n), p?.moneda ?? 'COP'));
  const cerca = $derived((n: number) => dinero(aproximado(n), p?.moneda ?? 'COP'));
  const nombrar = $derived(
    (d: DecisionFutura) => d.titulo || x.futuro.plantillas[plantillaDe(d).id as Plantilla]
  );
  const fecha = $derived((mes: number) =>
    new Intl.DateTimeFormat(localeActual(), { month: 'long', year: 'numeric' }).format(
      new Date(`${sumarMeses(p?.hoy ?? '2027-01', mes)}-15T12:00:00`)
    )
  );
  const final = $derived(elegido?.puntos.at(-1) ?? null);
  const diferencia = $derived(
    final && igual ? final.aMano - (igual.puntos.at(-1)?.aMano ?? 0) : null
  );
  const falta = $derived(elegido?.hitos.find((h) => h.tipo === 'faltaDinero') ?? null);

  const marcadores = $derived(
    lista
      .filter((d) => d.activa && d.id !== null)
      .map((d) => ({
        id: d.id ?? 0,
        mes: Math.max(1, mesesEntre(p?.hoy ?? '', d.empieza)),
        icono: plantillaDe(d).icono,
        nombre: nombrar(d)
      }))
  );

  function resumenDe(d: DecisionFutura): string {
    const r = x.futuro.resumenDecision;
    const alMes = d.mensualMinor > 0 ? r.mensual(monto(d.mensualMinor)) : '';
    const unaVez = d.unicoMinor > 0 ? r.unico(monto(d.unicoMinor)) : '';
    switch (d.tipo) {
      case 'purchase':
        return r.compra(monto(d.precioMinor));
      case 'job':
        return r.trabajo(monto(d.ingresoMinor));
      case 'pause':
        return r.pausa(d.meses, porcentaje(d.parteBp, 0));
      case 'cut':
        return r.menos(monto(d.mensualMinor));
      default:
        return [unaVez, alMes].filter(Boolean).join(' · ');
    }
  }

  const ICONO_HITO: Record<Hito['tipo'], NombreDeIcono> = {
    deudaPagada: 'comprobado',
    sinDeudas: 'favorito',
    faltaDinero: 'advertencia',
    seRecupera: 'tendencia'
  };
  const textoHito = (h: Hito) =>
    h.tipo === 'deudaPagada' ? x.futuro.hito.deudaPagada(h.nombre) : x.futuro.hito[h.tipo];

  // --- Soltar decisiones ------------------------------------------------------

  let grafica = $state<LineaFuturo>();
  let soltando = $state<{
    plantilla: Plantilla;
    icono: NombreDeIcono;
    x: number;
    y: number;
  } | null>(null);
  let mesDeSoltar = $state<number | null>(null);
  let inicio: { x: number; y: number } | null = null;
  let arrastro = false;

  async function soltar(plantilla: Plantilla, mes: number) {
    if (!p || !partida) return;
    if (lista.length >= DECISIONES_POR_PLAN) {
      notificar.informacion(x.futuro.lleno);
      return;
    }
    const deuda = p.deudas[0] ?? null;
    if (plantilla === 'prepay' && !deuda) {
      notificar.informacion(x.futuro.sinDeudas);
      return;
    }
    const d = nueva(plantilla, plan, sumarMeses(p.hoy, mes), partida.ingreso, deuda);
    const id = await f.crear(d);
    if (id === null) return;
    recienSoltada = id;
    elegida = id;
  }
  function tomar(e: PointerEvent) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    inicio = { x: e.clientX, y: e.clientY };
    arrastro = false;
  }
  function llevar(e: PointerEvent, plantilla: Plantilla, icono: NombreDeIcono) {
    if (!inicio) return;
    if (!arrastro && Math.hypot(e.clientX - inicio.x, e.clientY - inicio.y) < 6) return;
    arrastro = true;
    soltando = { plantilla, icono, x: e.clientX, y: e.clientY };
    mesDeSoltar = grafica?.mesEn(e.clientX, e.clientY) ?? null;
  }
  /** Se arrepiente a medio camino: no se suelta nada. */
  function dejar() {
    inicio = null;
    soltando = null;
    mesDeSoltar = null;
  }
  function terminar(plantilla: Plantilla) {
    const mes = mesDeSoltar;
    dejar();
    if (arrastro && mes !== null) void soltar(plantilla, mes);
    // El clic que cierra el arrastre llega antes que esto; lo siguiente ya es otra pulsación.
    setTimeout(() => (arrastro = false));
  }

  async function copiarAlOtro() {
    const hacia = plan === 1 ? 2 : 1;
    const caben = DECISIONES_POR_PLAN - f.del(hacia).length;
    for (const d of lista.slice(0, caben)) await f.crear({ ...d, id: null, plan: hacia });
    if (lista.length > caben) notificar.informacion(x.futuro.lleno);
    comparar = true;
  }
  function elegirPlan(n: number) {
    plan = n;
    elegida = null;
    estadoVistas.recordarPestana('futuroPlan', String(n));
  }
</script>

<div class="cabecera-vista">
  <div>
    <h1>{x.futuro.titulo}</h1>
    <p class="subtitulo">{x.futuro.sub}</p>
  </div>
  {#if p && !vacia}
    <Segmentado
      etiqueta={x.futuro.vista}
      opciones={VISTAS.map((v) => ({ valor: v, etiqueta: x.futuro.vistas[v] }))}
      valor={vista}
      onchange={(v) => {
        vista = v;
        estadoVistas.recordarPestana('futuro', v);
      }}
    />
  {/if}
</div>

<EstadoCarga
  cargando={f.partida.cargando && !p}
  fallo={f.partida.fallo}
  reintentar={() => void f.leer()}
/>

{#if p && partida && elegido && final}
  <div class="futuro">
    {#if p.monedasSinTasa.length}
      <p class="nota">
        <Icon nombre="advertencia" tamano={18} /><span
          >{x.futuro.monedasSinTasa(p.monedasSinTasa.join(', '))}</span
        >
      </p>
    {/if}
    {#if vacia && !conSupuestos}
      <section class="tarjeta centrada">
        <EstadoVacio
          titulo={x.futuro.sinHistoria}
          texto={x.futuro.sinHistoriaDetalle}
          icono="futuro"
        />
        <Boton variante="primario" icono="editar" onclick={() => (conSupuestos = true)}>
          <span>{x.futuro.escribirSupuestos}</span>
        </Boton>
      </section>
    {:else if vacia}
      <section class="tarjeta estrecha">
        <h2>{x.futuro.supuestos}</h2>
        <Supuestos partida={p} bind:supuestos />
      </section>
    {:else if vista === 'cerca'}
      <CercaFuturo partida={p} />
    {:else}
      <div class="escena">
        <section class="tarjeta principal">
          <div class="encabezado">
            <div class="frase" role="status">
              <h2>{x.futuro.resumen(fecha(meses), cerca(final.aMano))}</h2>
              <p>
                {#if falta}
                  <span class="alerta"
                    ><Icon nombre="advertencia" tamano={18} />{x.futuro.faltaria(
                      fecha(falta.mes),
                      cerca(elegido.puntos[falta.mes]?.aMano ?? 0)
                    )}</span
                  >
                {:else if final.alto > final.bajo}
                  <span>{x.futuro.entre(cerca(final.bajo), cerca(final.alto))}</span>
                {/if}
                {#if diferencia !== null}
                  <strong>
                    {diferencia === 0
                      ? x.futuro.diferenciaIgual
                      : diferencia > 0
                        ? x.futuro.diferenciaMas(cerca(diferencia))
                        : x.futuro.diferenciaMenos(cerca(-diferencia))}
                  </strong>
                {/if}
              </p>
            </div>
            <div class="planes">
              <Segmentado
                etiqueta={x.futuro.plan}
                opciones={[1, 2].map((n) => ({ valor: n, etiqueta: x.futuro.planes[n as 1 | 2] }))}
                valor={plan}
                onchange={elegirPlan}
              />
              <label class="check">
                <input type="checkbox" bind:checked={comparar} />
                <span>{x.futuro.comparar}</span>
              </label>
            </div>
          </div>

          <LineaFuturo
            bind:this={grafica}
            historia={p.historia}
            hoy={p.hoy}
            {elegido}
            {igual}
            {otro}
            {marcadores}
            moneda={p.moneda}
            seleccion={elegida}
            soltando={mesDeSoltar}
            onmover={(id, mes) => f.cambiar(id, { empieza: sumarMeses(p.hoy, mes) })}
            onelegir={(id) => (elegida = id)}
          />

          <ul class="leyenda">
            {#if p.historia.length}<li><i class="pasado"></i>{x.futuro.leyenda.pasado}</li>{/if}
            <li><i class="elegido"></i>{x.futuro.leyenda.elegido}</li>
            {#if final.alto > final.bajo}<li>
                <i class="franja"></i>{x.futuro.leyenda.franja}
              </li>{/if}
            {#if igual}<li><i class="igual"></i>{x.futuro.leyenda.igual}</li>{/if}
            {#if otro}<li><i class="otro"></i>{x.futuro.leyenda.otro}</li>{/if}
          </ul>

          <div class="paleta">
            <div>
              <h3>{x.futuro.soltar}</h3>
              <p class="ayuda">{x.futuro.soltarAyuda}</p>
            </div>
            <div class="fichas">
              {#each PLANTILLAS as t (t.id)}
                <button
                  type="button"
                  class="ficha"
                  class:tomada={soltando?.plantilla === t.id}
                  onpointerdown={tomar}
                  onpointermove={(e) => llevar(e, t.id, t.icono)}
                  onpointerup={() => terminar(t.id)}
                  onpointercancel={dejar}
                  onkeydown={(e) => {
                    if (e.key === 'Escape' && soltando) dejar();
                  }}
                  onclick={() => {
                    if (!arrastro) void soltar(t.id, 6);
                  }}
                >
                  <Icon nombre={t.icono} tamano={18} /><span>{x.futuro.plantillas[t.id]}</span>
                </button>
              {/each}
            </div>
          </div>
        </section>

        <aside class="tarjeta lado" aria-label={x.futuro.decisiones}>
          {#if abierta}
            {#key abierta.id}
              <EditorDecision
                decision={abierta}
                moneda={p.moneda}
                hoy={p.hoy}
                mesesMaximos={120}
                deudas={p.deudas}
                deEjemplo={recienSoltada === abierta.id}
                oncambio={(c) => f.cambiar(abierta.id ?? 0, c)}
                onquitar={() => {
                  const id = abierta.id ?? 0;
                  elegida = null;
                  void f.quitar(id);
                }}
                onvolver={() => {
                  elegida = null;
                  recienSoltada = null;
                }}
              />
            {/key}
          {:else}
            <h2>{x.futuro.decisiones}</h2>
            {#if f.quitada}
              <p class="quitada" role="status">
                <span>{x.futuro.quitada}</span>
                <Boton variante="texto" icono="reintentar" onclick={() => void f.deshacer()}>
                  <span>{x.futuro.deshacer}</span>
                </Boton>
              </p>
            {/if}
            {#if lista.length === 0}
              <EstadoVacio
                titulo={x.futuro.sinDecisiones}
                texto={x.futuro.sinDecisionesDetalle}
                icono="futuro"
              />
            {:else}
              <ul class="decisiones">
                {#each lista as d (d.id)}
                  <li class:apagada={!d.activa}>
                    <button type="button" class="decision" onclick={() => (elegida = d.id)}>
                      <span class="icono"><Icon nombre={plantillaDe(d).icono} tamano={20} /></span>
                      <span class="datos">
                        <strong>{nombrar(d)}</strong>
                        <span>{resumenDe(d)}</span>
                        <span>{fecha(mesesEntre(p.hoy, d.empieza))}</span>
                      </span>
                    </button>
                    <input
                      type="checkbox"
                      checked={d.activa}
                      aria-label={`${x.futuro.activa}: ${nombrar(d)}`}
                      onchange={(e) => f.cambiar(d.id ?? 0, { activa: e.currentTarget.checked })}
                    />
                  </li>
                {/each}
              </ul>
              <Boton variante="texto" icono="transferir" onclick={() => void copiarAlOtro()}>
                <span>{x.futuro.copiarAlOtro}</span>
              </Boton>
            {/if}
            <details class="plegado" bind:open={conSupuestos}>
              <summary><Icon nombre="abajo" tamano={18} />{x.futuro.supuestos}</summary>
              <Supuestos partida={p} bind:supuestos />
            </details>
          {/if}
        </aside>
      </div>

      <section class="tarjeta">
        {#if p.mesesVistos === 1}<p class="nota">
            <Icon nombre="informacion" tamano={18} /><span>{x.futuro.pocaHistoria}</span>
          </p>{/if}
        {#each elegido.noBajan as nombre (nombre)}
          <p class="nota">
            <Icon nombre="advertencia" tamano={18} /><span>{x.futuro.noBajan(nombre)}</span>
          </p>
        {/each}
        {#if elegido.hitos.length}
          <h2>{x.futuro.hitos}</h2>
          <ol class="hitos">
            {#each elegido.hitos as h, i (i)}
              <li class:malo={h.tipo === 'faltaDinero'}>
                <Icon nombre={ICONO_HITO[h.tipo]} tamano={20} />
                <span><strong>{textoHito(h)}</strong><small>{fecha(h.mes)}</small></span>
              </li>
            {/each}
          </ol>
        {/if}
        {#if elegido.intereses > 0}<p class="dato">
            {x.futuro.intereses(cerca(elegido.intereses))}
          </p>{/if}
        <p class="ayuda">{x.futuro.estimacion} {x.futuro.enDineroDeHoy}</p>
        <table class="sr-only">
          <caption>{x.futuro.tabla}</caption>
          <tbody>
            {#each elegido.puntos as q (q.mes)}
              <tr><th scope="row">{fecha(q.mes)}</th><td>{cerca(q.aMano)}</td></tr>
            {/each}
          </tbody>
        </table>
      </section>
    {/if}
  </div>
{/if}

{#if soltando}
  <span
    class="volando"
    style:left={`${soltando.x}px`}
    style:top={`${soltando.y}px`}
    aria-hidden="true"
  >
    <Icon nombre={soltando.icono} tamano={18} />{x.futuro.plantillas[soltando.plantilla]}
  </span>
{/if}

<style>
  .futuro {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .escena {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 21rem;
    align-items: start;
    gap: var(--sc-espacio-4);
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
  .centrada {
    align-items: center;
  }
  .estrecha {
    inline-size: 100%;
    max-inline-size: 34rem;
    margin-inline: auto;
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--sc-texto-md);
  }
  .encabezado {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--sc-espacio-3) var(--sc-espacio-5);
  }
  .frase {
    flex: 1 1 22rem;
    min-width: 0;
  }
  .frase h2 {
    font-size: var(--sc-texto-xl);
    line-height: 1.25;
    text-wrap: balance;
  }
  .frase p {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-1) var(--sc-espacio-4);
    margin-block-start: var(--sc-espacio-2);
    color: var(--m3c-on-surface-variant);
  }
  .frase strong {
    color: var(--m3c-on-surface);
  }
  .alerta {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    color: var(--sc-alerta);
    font-weight: 650;
  }
  .planes {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .leyenda {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2) var(--sc-espacio-4);
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: var(--sc-texto-sm);
    color: var(--m3c-on-surface-variant);
  }
  .leyenda li {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .leyenda i {
    inline-size: 1.4rem;
    border-block-start: 3px solid var(--m3c-primary);
  }
  .leyenda .pasado {
    border-color: var(--m3c-on-surface-variant);
  }
  .leyenda .igual {
    border-block-start: 2px dotted var(--m3c-on-surface-variant);
  }
  .leyenda .otro {
    border-block-start: 3px dashed var(--m3c-tertiary);
  }
  .leyenda .franja {
    block-size: 0.7rem;
    border: none;
    border-radius: calc(var(--sc-radio-sm) / 2);
    background: color-mix(in srgb, var(--m3c-primary) 22%, transparent);
  }
  .paleta {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
  }
  .fichas {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .ficha {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    min-block-size: 2.75rem;
    padding: 0 var(--sc-espacio-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font-weight: 600;
    cursor: grab;
    touch-action: none;
  }
  .ficha:hover {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .ficha.tomada {
    opacity: 0.45;
    cursor: grabbing;
  }
  .volando {
    position: fixed;
    z-index: 50;
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    transform: translate(-50%, -130%);
    padding: var(--sc-espacio-2) var(--sc-espacio-4);
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font-weight: 650;
    pointer-events: none;
    white-space: nowrap;
  }
  .decisiones,
  .hitos {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--sc-espacio-2);
  }
  .decisiones li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2);
    padding-inline-end: var(--sc-espacio-3);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-surface-container-high);
  }
  .decision {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-3);
    border: none;
    border-radius: inherit;
    background: transparent;
    color: inherit;
    text-align: start;
    white-space: normal;
  }
  .datos {
    display: grid;
    font-size: var(--sc-texto-sm);
    color: var(--m3c-on-surface-variant);
    overflow-wrap: anywhere;
  }
  .datos strong {
    font-size: var(--sc-texto-md);
    color: var(--m3c-on-surface);
  }
  .icono {
    display: grid;
    place-items: center;
    inline-size: 2.5rem;
    block-size: 2.5rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .apagada .icono {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface-variant);
  }
  .apagada strong {
    text-decoration: line-through;
  }
  .quitada {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-inline-start: var(--sc-espacio-4);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-surface-container-highest);
  }
  .plegado {
    border-block-start: 1px solid var(--m3c-outline-variant);
    padding-block-start: var(--sc-espacio-3);
  }
  .plegado summary {
    min-block-size: 2.5rem;
    display: flex;
    align-items: center;
    font-weight: 700;
    cursor: pointer;
  }
  .plegado[open] summary {
    margin-block-end: var(--sc-espacio-2);
  }
  .hitos {
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 17rem), 1fr));
  }
  .hitos li {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-surface-container-high);
    color: var(--sc-ok);
  }
  .hitos li.malo {
    color: var(--sc-alerta);
  }
  .hitos span {
    display: grid;
    color: var(--m3c-on-surface);
  }
  .hitos small {
    color: var(--m3c-on-surface-variant);
  }
  .hitos small::first-letter {
    text-transform: uppercase;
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
  .dato {
    font-weight: 650;
  }
  @container (max-width: 60rem) {
    .escena {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>

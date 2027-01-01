<!--
  @component
  Laboratorio financiero: amortización, interés compuesto, abono a capital, CDT y
  conversor de monedas con sus tasas.
-->
<script lang="ts">
  import {
    convertir,
    labAbonoCapital,
    labAmortizar,
    labCdt,
    labInteresCompuesto,
    tasaFijar,
    tasasListar
  } from '#lib/core/ipc/capital.ts';
  import { tasasActualizar } from '#lib/core/ipc/index.ts';
  import type {
    Amortizacion,
    Crecimiento,
    ImpactoAbonoCapital,
    Tasa
  } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import { MONEDAS, fechaCorta, monedaBase } from '#lib/core/capital.svelte.ts';
  import { aBp, dinero, localeCifras } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Secciones from '#lib/ui/Secciones.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Barras from '#lib/ui/capital/Barras.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';

  const vista = subvista('laboratorio', 'amortizacion');
  const acciones = new Acciones();
  const moneda = $derived(monedaBase());

  /** Corre un cálculo cuando sus entradas están completas; los fallos dejan el resultado vacío. */
  function calcular<T>(listo: boolean, trabajo: () => Promise<T>, poner: (v: T | null) => void) {
    if (!listo) {
      poner(null);
      return;
    }
    const t = setTimeout(
      () =>
        void trabajo()
          .then(poner)
          .catch(() => poner(null)),
      150
    );
    return () => clearTimeout(t);
  }

  /**
   * Cada calculadora abre con un ejemplo realista para que se vea el resultado
   * de inmediato; la persona cambia las cifras por las suyas. En monedas de
   * poco valor por unidad (peso colombiano, chileno…) el ejemplo se escala.
   */
  const ESCALA: Record<string, number> = { COP: 4000, CLP: 900, ARS: 1000, PYG: 7000, MXN: 18 };
  const ejemplo = (usd: number) => Math.round(usd * (ESCALA[monedaBase()] ?? 1)) * 100;

  // Amortización
  let aCapital = $state<number | null>(ejemplo(5_000));
  let aTasa = $state<number | null>(18);
  let aPlazo = $state(36);
  let aExtra = $state<number | null>(null);
  let amort = $state<Amortizacion | null>(null);
  $effect(() => {
    const c = aCapital,
      t = aTasa,
      p = aPlazo,
      x = aExtra;
    return calcular(
      !!c && t !== null && p > 0,
      () => labAmortizar(c ?? 0, aBp(t), p, x ?? 0),
      (v) => (amort = v)
    );
  });

  // Interés compuesto
  let cInicial = $state<number | null>(ejemplo(1_000));
  let cAporte = $state<number | null>(ejemplo(100));
  let cTasa = $state<number | null>(10);
  let cAnos = $state(10);
  let crec = $state<Crecimiento | null>(null);
  $effect(() => {
    const i = cInicial,
      a = cAporte,
      t = cTasa,
      n = cAnos;
    return calcular(
      (!!i || !!a) && t !== null && n > 0,
      () => labInteresCompuesto(i ?? 0, a ?? 0, aBp(t), n),
      (v) => (crec = v)
    );
  });
  /** Lo que falta por pagar hoy y al cerrar cada año del crédito. */
  const saldoPorAno = $derived(
    amort
      ? [aCapital ?? 0, ...amort.tabla.filter((x) => x.mes % 12 === 0).map((x) => x.saldoMinor)]
      : []
  );
  const anoActual = new Date().getFullYear();

  // Abono a capital
  let bSaldo = $state<number | null>(ejemplo(8_000));
  let bTasa = $state<number | null>(18);
  let bMeses = $state(48);
  let bAbono = $state<number | null>(ejemplo(1_000));
  let impacto = $state<ImpactoAbonoCapital | null>(null);
  $effect(() => {
    const s = bSaldo,
      t = bTasa,
      m = bMeses,
      a = bAbono;
    return calcular(
      !!s && !!a && t !== null && m > 0,
      () => labAbonoCapital(s ?? 0, aBp(t), m, a ?? 0),
      (v) => (impacto = v)
    );
  });

  // CDT
  let dCapital = $state<number | null>(ejemplo(2_500));
  let dTasa = $state<number | null>(10);
  let dDias = $state(360);
  let dRet = $state<number | null>(4);
  let bruto = $state<number | null>(null);
  $effect(() => {
    const c = dCapital,
      t = dTasa,
      d = dDias;
    return calcular(
      !!c && t !== null && d > 0,
      () => labCdt(c ?? 0, aBp(t), d),
      (v) => (bruto = v)
    );
  });
  const retenido = $derived(bruto === null ? null : Math.round((bruto * aBp(dRet)) / 10_000));

  // Divisas
  const tasas = new Recurso<Tasa[]>();
  $effect(() => {
    void cambios.version;
    if (vista.actual === 'divisas') void tasas.cargar(tasasListar);
  });
  let xMonto = $state<number | null>(10_000);
  let xDe = $state('USD');
  let xA = $state(monedaBase());
  let convertido = $state<number | null>(null);
  let sinTasa = $state(false);
  $effect(() => {
    void cambios.version;
    const m = xMonto,
      de = xDe,
      a = xA;
    return calcular(
      !!m,
      () => convertir(m ?? 0, de, a),
      (v) => {
        convertido = v;
        sinTasa = !!m && v === null;
      }
    );
  });
  let tMoneda = $state('USD');
  let tValor = $state<number | null>(null);
  const opcionesMoneda = MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }));
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.laboratorio.titulo}</h1>
    <p class="subtitulo">{tc.laboratorio.sub}</p>
  </div>
</div>

<Secciones
  clave="laboratorio"
  etiqueta={tc.laboratorio.titulo}
  opciones={[
    { id: 'amortizacion', titulo: tc.laboratorio.pestanas.amortizacion },
    { id: 'compuesto', titulo: tc.laboratorio.pestanas.compuesto },
    { id: 'abono', titulo: tc.laboratorio.pestanas.abono },
    { id: 'cdt', titulo: tc.laboratorio.pestanas.cdt },
    { id: 'divisas', titulo: tc.laboratorio.pestanas.divisas }
  ]}
  bind:actual={vista.actual}
/>

<section class="panel">
  {#if vista.actual === 'amortizacion'}
    <div class="campos">
      <CampoDinero etiqueta={tc.laboratorio.capital} bind:valor={aCapital} {moneda} />
      <label
        >{tc.comun.tasaEa}<input
          type="number"
          min="0"
          max="300"
          step="0.01"
          bind:value={aTasa}
        /></label
      >
      <label
        >{tc.laboratorio.plazo}<input type="number" min="1" max="600" bind:value={aPlazo} /></label
      >
      <CampoDinero etiqueta={tc.laboratorio.extraMensual} bind:valor={aExtra} {moneda} />
    </div>
    <div class="salida">
      {#if amort}
        <div class="metricas">
          <div>
            <p class="rotulo-dato">{tc.laboratorio.cuota}</p>
            <p class="cifra">{dinero(amort.cuotaMinor, moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.laboratorio.totalIntereses}</p>
            <p class="cifra">{dinero(amort.totalInteresesMinor, moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.laboratorio.plazoResultado}</p>
            <p class="cifra">{tc.comun.meses(amort.meses)}</p>
          </div>
        </div>
        <Barras
          etiqueta={tc.laboratorio.saldoPorAno}
          {moneda}
          valores={saldoPorAno}
          etiquetas={saldoPorAno.map((_, i) => String(anoActual + i))}
        />
        <div class="tabla-scroll">
          <table class="tabla">
            <thead
              ><tr
                ><th>{tc.laboratorio.mes}</th><th>{tc.laboratorio.cuota}</th><th
                  >{tc.laboratorio.interes}</th
                ><th>{tc.laboratorio.abonoCapital}</th><th>{tc.laboratorio.saldo}</th></tr
              ></thead
            >
            <tbody>
              {#each amort.tabla as f (f.mes)}
                <tr
                  ><td>{f.mes}</td><td class="cifra">{dinero(f.cuotaMinor, moneda)}</td><td
                    class="cifra">{dinero(f.interesMinor, moneda)}</td
                  ><td class="cifra">{dinero(f.capitalMinor, moneda)}</td><td class="cifra"
                    >{dinero(f.saldoMinor, moneda)}</td
                  ></tr
                >
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </div>
  {:else if vista.actual === 'compuesto'}
    <div class="campos">
      <CampoDinero etiqueta={tc.laboratorio.inicial} bind:valor={cInicial} {moneda} />
      <CampoDinero etiqueta={tc.laboratorio.aporte} bind:valor={cAporte} {moneda} />
      <label
        >{tc.comun.tasaEa}<input
          type="number"
          min="0"
          max="100"
          step="0.01"
          bind:value={cTasa}
        /></label
      >
      <label>{tc.laboratorio.anos}<input type="number" min="1" max="60" bind:value={cAnos} /></label
      >
    </div>
    <div class="salida">
      {#if crec}
        <div class="metricas">
          <div>
            <p class="rotulo-dato">{tc.laboratorio.final}</p>
            <p class="cifra">{dinero(crec.finalMinor, moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.laboratorio.aportado}</p>
            <p class="cifra">{dinero(crec.aportadoMinor, moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.laboratorio.rendimiento}</p>
            <p class="cifra positivo">{dinero(crec.rendimientoMinor, moneda)}</p>
          </div>
        </div>
        <Barras
          etiqueta={tc.laboratorio.final}
          {moneda}
          valores={crec.porAno}
          etiquetas={crec.porAno.map((_, i) => String(anoActual + i + 1))}
        />
      {/if}
    </div>
  {:else if vista.actual === 'abono'}
    <div class="campos">
      <CampoDinero etiqueta={tc.laboratorio.saldoActual} bind:valor={bSaldo} {moneda} />
      <label
        >{tc.comun.tasaEa}<input
          type="number"
          min="0"
          max="300"
          step="0.01"
          bind:value={bTasa}
        /></label
      >
      <label
        >{tc.laboratorio.mesesRestantes}<input
          type="number"
          min="1"
          max="600"
          bind:value={bMeses}
        /></label
      >
      <CampoDinero etiqueta={tc.laboratorio.abono} bind:valor={bAbono} {moneda} />
    </div>
    <div class="salida">
      {#if impacto}
        <div class="dos-columnas opciones">
          <div class="opcion">
            <h3>{tc.laboratorio.reducirPlazo}</h3>
            <p>{tc.laboratorio.mesesMenos(impacto.mesesAntes, impacto.mesesDespues)}</p>
            <p class="positivo">
              {tc.laboratorio.ahorro(dinero(impacto.interesesAhorradosPlazoMinor, moneda))}
            </p>
          </div>
          <div class="opcion">
            <h3>{tc.laboratorio.reducirCuota}</h3>
            <p>{tc.laboratorio.cuotaNueva(dinero(impacto.cuotaNuevaMinor, moneda))}</p>
            <p class="positivo">
              {tc.laboratorio.ahorro(dinero(impacto.interesesAhorradosCuotaMinor, moneda))}
            </p>
          </div>
        </div>
      {/if}
    </div>
  {:else if vista.actual === 'cdt'}
    <div class="campos">
      <CampoDinero etiqueta={tc.laboratorio.capital} bind:valor={dCapital} {moneda} />
      <label
        >{tc.comun.tasaEa}<input
          type="number"
          min="0"
          max="100"
          step="0.01"
          bind:value={dTasa}
        /></label
      >
      <label
        >{tc.laboratorio.dias}<input type="number" min="1" max="3650" bind:value={dDias} /></label
      >
      <label
        >{tc.cdts.retencion}<input
          type="number"
          min="0"
          max="50"
          step="0.01"
          bind:value={dRet}
        /></label
      >
    </div>
    <div class="salida">
      {#if bruto !== null}
        <div class="metricas">
          <div>
            <p class="rotulo-dato">{tc.laboratorio.rendimientoBruto}</p>
            <p class="cifra">{dinero(bruto, moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.cdts.retenido}</p>
            <p class="cifra">{dinero(retenido, moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.cdts.neto}</p>
            <p class="cifra positivo">{dinero(bruto - (retenido ?? 0), moneda)}</p>
          </div>
          <div>
            <p class="rotulo-dato">{tc.comun.total}</p>
            <p class="cifra">{dinero((dCapital ?? 0) + bruto - (retenido ?? 0), moneda)}</p>
          </div>
        </div>
      {/if}
    </div>
  {:else}
    <div class="campos">
      <CampoDinero etiqueta={tc.comun.monto} bind:valor={xMonto} moneda={xDe} />
      <Selector etiqueta={tc.laboratorio.de} opciones={opcionesMoneda} bind:valor={xDe} />
      <Selector etiqueta={tc.laboratorio.a} opciones={opcionesMoneda} bind:valor={xA} />
    </div>
    <div class="salida">
      {#if convertido !== null}
        <div class="metricas">
          <div>
            <p class="rotulo-dato">{tc.laboratorio.resultado}</p>
            <p class="cifra">{dinero(convertido, xA)}</p>
          </div>
        </div>
      {:else if sinTasa}
        <p class="ayuda alerta">{tc.laboratorio.sinTasa}</p>
      {/if}

      <h2>{tc.laboratorio.tasas}</h2>
      <div class="acciones">
        <Boton
          icono="reintentar"
          ocupado={acciones.ocupado}
          onclick={() =>
            void acciones.hacer(
              async () => notificar.exito(tc.comun.actualizadas(await tasasActualizar())),
              false
            )}>{tc.comun.enLinea}</Boton
        >
      </div>
      <form
        class="campos"
        onsubmit={(e) => {
          e.preventDefault();
          if (!tValor || tMoneda === monedaBase()) return;
          void acciones.hacer(async () => {
            await tasaFijar(tMoneda, monedaBase(), tValor ?? 0);
            tValor = null;
          });
        }}
      >
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={opcionesMoneda.filter((o) => o.valor !== monedaBase())}
          bind:valor={tMoneda}
        />
        <label
          >{tc.laboratorio.tasa(tMoneda, monedaBase())}<input
            type="number"
            min="0"
            step="any"
            bind:value={tValor}
          /></label
        >
        <Boton type="submit">{tc.laboratorio.fijar}</Boton>
      </form>
      <ul class="tasas">
        {#each tasas.datos ?? [] as t (t.moneda + t.base)}
          <li>
            <span>{tc.laboratorio.tasa(t.moneda, t.base)}</span>
            <span class="cifra"
              >{t.tasa.toLocaleString(localeCifras(), {
                maximumFractionDigits: 6,
                useGrouping: 'always'
              })}</span
            >
            <small
              >{tc.laboratorio.origen[t.origen as 'manual' | 'online'] ?? t.origen} · {fechaCorta(
                t.fecha,
                localeActual()
              )}</small
            >
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</section>

<style>
  /* A lo ancho, los datos a la izquierda y lo que resulta a la derecha; estrecho, uno
     debajo del otro. */
  section.panel {
    margin-top: var(--sc-espacio-4);
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--sc-espacio-5) var(--sc-espacio-6);
  }
  section.panel > .campos {
    flex: 1 1 17rem;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
    margin: 0;
  }
  .salida {
    flex: 3 1 34rem;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
    min-inline-size: 0;
  }
  .salida .metricas {
    display: flex;
    flex-wrap: wrap;
    margin: 0;
  }
  .salida .metricas > div {
    flex: 1 1 11rem;
    padding: var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .salida .metricas .cifra {
    margin: var(--sc-espacio-1) 0 0;
    font-size: var(--sc-texto-xl);
    font-weight: 700;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .tabla-scroll {
    max-block-size: 28rem;
    overflow: auto;
  }
  .tabla {
    inline-size: 100%;
    border-collapse: collapse;
    font-size: var(--sc-texto-sm);
  }
  .tabla th,
  .tabla td {
    padding: var(--sc-espacio-1) var(--sc-espacio-2);
    text-align: end;
    border-block-end: 1px solid var(--m3c-outline-variant);
  }
  .tabla thead th {
    position: sticky;
    top: 0;
    background: var(--m3c-surface-container);
  }
  .opcion {
    padding: var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-high);
  }
  .positivo {
    color: var(--sc-ok);
  }
  .alerta {
    color: var(--sc-alerta);
  }
  .tasas {
    list-style: none;
    padding: 0;
  }
  .tasas li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-1) 0;
  }
  .tasas small {
    color: var(--m3c-on-surface-variant);
  }
  .metricas .cifra {
    margin: var(--sc-espacio-1) 0 0;
    font-size: var(--sc-texto-xl);
    font-weight: 700;
    letter-spacing: -0.02em;
  }
</style>

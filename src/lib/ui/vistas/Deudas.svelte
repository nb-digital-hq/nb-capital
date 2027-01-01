<!--
  @component
  Deudas: avance, pagos, el descompresor (bola de nieve frente a avalancha) y el
  impacto de un abono extra mensual.
-->
<script lang="ts">
  import {
    deudaAbonar,
    deudaBorrar,
    deudaCrear,
    deudaDeshacerAbono,
    deudaEditar,
    deudaImpactoAbono,
    deudasListar,
    deudasSimular
  } from '#lib/core/ipc/capital.ts';
  import type { Deuda, ImpactoAbono, NuevaDeuda, Plan } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import {
    MONEDAS,
    cuentas,
    fechaCorta,
    hoyClave,
    monedaBase,
    seguirCompartidos
  } from '#lib/core/capital.svelte.ts';
  import { aBp, dinero, enPorciento, porcentaje } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import DialogoConfirmar from '#lib/ui/DialogoConfirmar.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Progreso from '#lib/ui/capital/Progreso.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';

  const acciones = new Acciones();
  const deudas = new Recurso<Deuda[]>();
  let cajon = $state<'deuda' | 'pago' | null>(null);
  let editando = $state<Deuda | null>(null);
  const moneda = $derived(monedaBase());

  $effect(() => seguirCompartidos());
  $effect(() => {
    void cambios.version;
    void deudas.cargar(deudasListar);
  });
  const abiertas = $derived((deudas.datos ?? []).filter((d) => !d.cerrada));
  const cerradas = $derived((deudas.datos ?? []).filter((d) => d.cerrada));
  /** Las cuotas mínimas en la moneda principal: el presupuesto es uno para todas. */
  const minimos = $derived(abiertas.reduce((a, d) => a + (d.cuotaBaseMinor ?? 0), 0));
  let deshaciendo = $state<Deuda | null>(null);

  // Descompresor
  let presupuesto = $state<number | null>(null);
  let bola = $state<Plan | null>(null);
  let avalancha = $state<Plan | null>(null);
  $effect(() => {
    const p = presupuesto ?? minimos;
    void cambios.version;
    if (!p || abiertas.length === 0) {
      bola = avalancha = null;
      return;
    }
    void Promise.all([deudasSimular(p, 'bolaDeNieve'), deudasSimular(p, 'avalancha')])
      .then(([b, a]) => {
        bola = b;
        avalancha = a;
      })
      .catch(() => (bola = avalancha = null));
  });
  let estrategia = $state<'bolaDeNieve' | 'avalancha'>('avalancha');
  const plan = $derived(estrategia === 'avalancha' ? avalancha : bola);

  // Impacto de un abono extra
  let impactoDe = $state<number | null>(null);
  let extraMensual = $state<number | null>(null);
  let impacto = $state<ImpactoAbono | null>(null);
  /** El abono extra se escribe en la moneda de la deuda elegida. */
  const monedaImpacto = $derived(abiertas.find((x) => x.id === impactoDe)?.moneda ?? moneda);
  $effect(() => {
    const id = impactoDe;
    const x = extraMensual;
    if (!id || !x) {
      impacto = null;
      return;
    }
    void deudaImpactoAbono(id, x)
      .then((r) => (impacto = r))
      .catch(() => (impacto = null));
  });

  // Formulario
  function nueva(): NuevaDeuda {
    return {
      nombre: '',
      acreedor: null,
      tipo: 'loan',
      capitalInicialMinor: 0,
      saldoMinor: 0,
      moneda: monedaBase(),
      tasaEaBp: 0,
      cuotaMinimaMinor: 0,
      diaPago: null,
      plazoMeses: null,
      inicio: hoyClave(),
      cuenta: null
    };
  }
  let d = $state<NuevaDeuda>(nueva());
  let capital = $state<number | null>(null);
  let saldo = $state<number | null>(null);
  let cuota = $state<number | null>(null);
  let tasa = $state<number | null>(null);
  function abrir(x: Deuda | null) {
    editando = x;
    d = x
      ? {
          nombre: x.nombre,
          acreedor: x.acreedor,
          tipo: x.tipo,
          capitalInicialMinor: x.capitalInicialMinor,
          saldoMinor: x.saldoMinor,
          moneda: x.moneda,
          tasaEaBp: x.tasaEaBp,
          cuotaMinimaMinor: x.cuotaMinimaMinor,
          diaPago: x.diaPago,
          plazoMeses: x.plazoMeses,
          inicio: x.inicio,
          cuenta: x.cuenta
        }
      : nueva();
    capital = d.capitalInicialMinor || null;
    saldo = d.saldoMinor || null;
    cuota = d.cuotaMinimaMinor || null;
    tasa = d.tasaEaBp ? d.tasaEaBp / 100 : null;
    cajon = 'deuda';
  }
  // Pago
  let pagando = $state<Deuda | null>(null);
  let pago = $state<number | null>(null);
  let extraPago = $state<number | null>(null);
  let fechaPago = $state(hoyClave());
  let cuentaPago = $state<number | null>(null);
  const TIPOS = ['loan', 'credit_card', 'personal', 'mortgage', 'vehicle', 'student'] as const;
  const cuentasActivas = $derived((cuentas.datos ?? []).filter((c) => !c.archivada));
</script>

{#snippet ultimoPago(x: Deuda, fecha: string)}
  <p class="ayuda ultimo-pago">
    <span>{tc.deudas.ultimoPago(fechaCorta(fecha, localeActual()))}</span>
    <Boton variante="texto" icono="reintentar" onclick={() => (deshaciendo = x)}
      >{tc.deudas.deshacer}</Boton
    >
  </p>
{/snippet}

<div class="cabecera-vista">
  <div>
    <h1>{tc.deudas.titulo}</h1>
    <p class="subtitulo">{tc.deudas.sub}</p>
  </div>
  <Boton variante="primario" icono="mas" onclick={() => abrir(null)}>{tc.deudas.nueva}</Boton>
</div>

<EstadoCarga
  cargando={deudas.cargando && !deudas.datos}
  fallo={deudas.fallo}
  reintentar={() => void deudas.cargar(deudasListar)}
/>
{#if deudas.datos?.length === 0}<EstadoVacio titulo={tc.deudas.vacio} icono="deuda" />{/if}

<div class="rejilla">
  {#each abiertas as x, i (x.id)}
    <!-- Sin rojo de alarma: una deuda es un plan en curso, no una falta (filosofía de producto). -->
    <article class="panel deuda con-serie" style:--serie={`var(--sc-serie-${(i % 6) + 1})`}>
      <header>
        <span class="icono-cat"><Icon nombre="deuda" tamano={20} /></span>
        <div class="titulo">
          <strong>{x.nombre}</strong>
          <small
            >{tc.deudas.tipos[x.tipo as keyof typeof tc.deudas.tipos] ?? x.tipo}{x.acreedor
              ? ` · ${x.acreedor}`
              : ''} · {porcentaje(x.tasaEaBp)}
            {tc.comun.ea}</small
          >
        </div>
        <Boton
          variante="texto"
          icono="editar"
          aria-label={tc.comun.editar}
          onclick={() => abrir(x)}
        />
      </header>
      <p class="cifra saldo">{dinero(x.saldoMinor, x.moneda)}</p>
      <Progreso
        valor={x.avancePct / 100}
        etiqueta={tc.deudas.avance(enPorciento(Math.round(x.avancePct)))}
        tono="ok"
      />
      <p class="ayuda">
        {tc.deudas.avance(enPorciento(Math.round(x.avancePct)))} · {tc.deudas.cuotaMinima}: {dinero(
          x.cuotaMinimaMinor,
          x.moneda
        )}
      </p>
      <p class="ayuda">{tc.deudas.interesesPagados}: {dinero(x.interesesPagadosMinor, x.moneda)}</p>
      {#if x.ultimoPago}{@render ultimoPago(x, x.ultimoPago)}{/if}
      <div class="pie">
        <Boton
          icono="moneda"
          onclick={() => {
            pagando = x;
            pago = x.cuotaMinimaMinor || null;
            extraPago = null;
            fechaPago = hoyClave();
            cuentaPago = x.cuenta;
            cajon = 'pago';
          }}>{tc.deudas.abonar}</Boton
        >
      </div>
    </article>
  {/each}
</div>

{#if abiertas.length}
  <section class="panel">
    <h2>{tc.deudas.estrategia}</h2>
    <p class="ayuda">{tc.deudas.estrategiaSub}</p>
    <div class="campos">
      <CampoDinero etiqueta={tc.deudas.presupuesto} bind:valor={presupuesto} {moneda} />
    </div>
    <div class="estrategias">
      {#each [['avalancha', tc.deudas.avalancha, tc.deudas.avalanchaSub, avalancha], ['bolaDeNieve', tc.deudas.bolaDeNieve, tc.deudas.bolaDeNieveSub, bola]] as const as [id, titulo, sub, p] (id)}
        <button
          type="button"
          class="estrategia"
          class:activa={estrategia === id}
          aria-pressed={estrategia === id}
          onclick={() => (estrategia = id)}
        >
          <strong>{titulo}</strong>
          <small>{sub}</small>
          {#if p}
            {#if p.alcanza}
              <span class="cifra">{tc.deudas.libreEn(tc.comun.meses(p.meses))}</span>
              <span class="cifra"
                >{tc.deudas.interesesTotales}: {dinero(p.interesesMinor, moneda)}</span
              >
            {:else}<span class="alerta">{tc.deudas.noAlcanza}</span>{/if}
          {/if}
        </button>
      {/each}
    </div>
    {#if bola?.alcanza && avalancha?.alcanza}
      <p class="ayuda">
        {tc.deudas.comparar(
          Math.max(0, bola.meses - avalancha.meses),
          dinero(Math.max(0, bola.interesesMinor - avalancha.interesesMinor), moneda)
        )}
      </p>
    {/if}
    {#if plan?.sinTasa.length}
      <p class="ayuda">{tc.comun.sinTasa(plan.sinTasa.join(', '))}</p>
    {/if}
    {#if plan?.alcanza}
      <h3>{tc.deudas.orden}</h3>
      <ol class="orden">
        {#each plan.orden as l (l.deuda)}<li>
            <span>{l.nombre}</span><small>{tc.deudas.liquidadaEn(l.mes)}</small>
          </li>{/each}
      </ol>
    {/if}
  </section>

  <section class="panel">
    <h2>{tc.deudas.impacto}</h2>
    <div class="campos">
      <Selector
        etiqueta={tc.deudas.titulo}
        opciones={[
          { valor: null as number | null, etiqueta: tc.comun.ninguna },
          ...abiertas.map((x) => ({ valor: x.id as number | null, etiqueta: x.nombre }))
        ]}
        bind:valor={impactoDe}
      />
      <CampoDinero
        etiqueta={tc.deudas.extraMensual}
        bind:valor={extraMensual}
        moneda={monedaImpacto}
      />
    </div>
    {#if impacto}
      <p class="resultado">
        {tc.deudas.ahorras(
          impacto.mesesSin - impacto.mesesCon,
          dinero(impacto.interesesSinMinor - impacto.interesesConMinor, monedaImpacto)
        )}
      </p>
    {/if}
  </section>
{/if}

{#if cerradas.length}
  <section class="panel">
    <h2>{tc.deudas.cerrada}</h2>
    <ul class="cerradas">
      {#each cerradas as x (x.id)}
        <li>
          <Icon nombre="comprobado" tamano={16} /><span class="nombre">{x.nombre}</span>
          {#if x.ultimoPago}{@render ultimoPago(x, x.ultimoPago)}{/if}
          <BotonEliminar tamano="fila" eliminar={() => deudaBorrar(x.id)} />
        </li>
      {/each}
    </ul>
  </section>
{/if}

<DialogoConfirmar
  abierto={deshaciendo !== null}
  titulo={tc.deudas.deshacer}
  mensaje={tc.deudas.deshacerMensaje}
  textoConfirmar={tc.deudas.deshacer}
  destructivo
  ocupado={acciones.ocupado}
  oncerrar={() => (deshaciendo = null)}
  onconfirmar={() => {
    const id = deshaciendo?.id;
    if (id === undefined) return;
    void acciones.hacer(async () => {
      await deudaDeshacerAbono(id);
      deshaciendo = null;
    });
  }}
/>

{#if cajon === 'deuda'}
  <Cajon
    titulo={editando ? tc.deudas.editar : tc.deudas.nueva}
    icono="deuda"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!saldo) return;
        const datos: NuevaDeuda = {
          ...$state.snapshot(d),
          nombre: d.nombre.trim(),
          acreedor: d.acreedor?.trim() || null,
          capitalInicialMinor: capital ?? saldo,
          saldoMinor: saldo,
          cuotaMinimaMinor: cuota ?? 0,
          tasaEaBp: aBp(tasa)
        };
        void acciones.hacer(async () => {
          if (editando) await deudaEditar(editando.id, datos);
          else await deudaCrear(datos);
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label>{tc.comun.nombre}<input bind:value={d.nombre} maxlength="60" required /></label>
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={TIPOS.map((t) => ({ valor: t as string, etiqueta: tc.deudas.tipos[t] }))}
          bind:valor={d.tipo}
        />
        <label
          >{tc.deudas.acreedor}<input
            value={d.acreedor ?? ''}
            oninput={(e) => (d.acreedor = e.currentTarget.value)}
            maxlength="60"
          /></label
        >
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={d.moneda}
        />
        <CampoDinero etiqueta={tc.deudas.capitalInicial} bind:valor={capital} moneda={d.moneda} />
        <CampoDinero
          etiqueta={tc.deudas.saldoActual}
          bind:valor={saldo}
          moneda={d.moneda}
          requerido
        />
        <label
          >{tc.comun.tasaEa}<input
            type="number"
            min="0"
            max="300"
            step="0.01"
            bind:value={tasa}
          /></label
        >
        <CampoDinero etiqueta={tc.deudas.cuotaMinima} bind:valor={cuota} moneda={d.moneda} />
        <label
          >{tc.cuentas.diaPago}<input
            type="number"
            min="1"
            max="31"
            value={d.diaPago ?? ''}
            oninput={(e) => (d.diaPago = Number(e.currentTarget.value) || null)}
          /></label
        >
        <label
          >{tc.deudas.plazo}<input
            type="number"
            min="1"
            max="600"
            value={d.plazoMeses ?? ''}
            oninput={(e) => (d.plazoMeses = Number(e.currentTarget.value) || null)}
          /></label
        >
        <label>{tc.deudas.inicio}<input type="date" bind:value={d.inicio} required /></label>
      </div>
      <div class="acciones fin">
        {#if editando}
          {@const id = editando.id}
          <BotonEliminar
            tamano="fila"
            eliminar={async () => {
              await deudaBorrar(id);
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
{:else if cajon === 'pago' && pagando}
  {@const x = pagando}
  <Cajon
    titulo={tc.deudas.abonar}
    subtitulo={x.nombre}
    icono="moneda"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!pago) return;
        void acciones.hacer(async () => {
          await deudaAbonar(
            x.id,
            pago ?? 0,
            Math.min(extraPago ?? 0, pago ?? 0),
            fechaPago,
            cuentaPago
          );
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={pago} moneda={x.moneda} requerido />
        <CampoDinero etiqueta={tc.deudas.extra} bind:valor={extraPago} moneda={x.moneda} />
        <label>{tc.comun.fecha}<input type="date" bind:value={fechaPago} required /></label>
        <Selector
          etiqueta={tc.deudas.desdeCuenta}
          opciones={[
            { valor: null as number | null, etiqueta: tc.comun.ninguna },
            ...cuentasActivas.map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
          ]}
          bind:valor={cuentaPago}
        />
      </div>
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{/if}

<style>
  .rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr));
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
    background: color-mix(in srgb, var(--serie, var(--m3c-primary)) 16%, transparent);
    color: var(--serie, var(--m3c-primary));
  }
  .deuda {
    display: flex;
    flex-direction: column;
  }
  /* El botón queda a la misma altura en todas las tarjetas de la fila. */
  .pie {
    margin-top: auto;
    padding-top: var(--sc-espacio-3);
  }
  .saldo {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
    margin: var(--sc-espacio-3) 0;
  }
  section.panel {
    margin-bottom: var(--sc-espacio-4);
  }
  .estrategias {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--sc-espacio-3);
  }
  .estrategia {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    border: 2px solid var(--m3c-outline-variant);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    text-align: start;
    cursor: pointer;
  }
  .estrategia.activa {
    border-color: var(--m3c-primary);
  }
  .estrategia small {
    color: var(--m3c-on-surface-variant);
  }
  .alerta {
    color: var(--sc-alerta);
  }
  .orden {
    padding-inline-start: var(--sc-espacio-5);
  }
  .orden li {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-1) 0;
  }
  .orden small {
    color: var(--m3c-on-surface-variant);
  }
  .ultimo-pago {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-1) var(--sc-espacio-3);
    margin: 0;
  }
  .cerradas {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .cerradas li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sc-espacio-1) var(--sc-espacio-3);
  }
  .cerradas li > :global(svg) {
    color: var(--sc-ok);
  }
  .cerradas .nombre {
    flex: 1;
    min-width: 8rem;
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .formulario label {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

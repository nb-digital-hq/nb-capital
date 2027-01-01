<!--
  @component
  Cuentas, tarjetas de crédito (pronósticos y simulador de cuotas) y CDT.
-->
<script lang="ts">
  import {
    cdtBorrar,
    cdtCerrar,
    cdtCrear,
    cdtsListar,
    cuentaArchivar,
    cuentaBorrar,
    cuentasOrdenar,
    cuentasListar,
    tarjetaCostoAvance,
    tarjetaCostoCuotas,
    tarjetasListar
  } from '#lib/core/ipc/capital.ts';
  import type {
    Cdt,
    CostoAvance,
    CostoCuotas,
    Cuenta,
    NuevoCdt,
    Tarjeta
  } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { subvista } from '#lib/core/subvista.svelte.ts';
  import {
    MONEDAS,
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
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import type { NombreDeIcono } from '#lib/ui/iconos.ts';
  import Secciones from '#lib/ui/Secciones.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import FormCuenta from '#lib/ui/capital/FormCuenta.svelte';
  import Progreso from '#lib/ui/capital/Progreso.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';

  const vista = subvista('cuentas', 'cuentas');
  const acciones = new Acciones();
  const lista = new Recurso<Cuenta[]>();
  const tarjetas = new Recurso<Tarjeta[]>();
  const cdts = new Recurso<Cdt[]>();
  let archivadas = $state(false);
  let cajon = $state<'cuenta' | 'cdt' | null>(null);
  let editando = $state<Cuenta | null>(null);

  $effect(() => seguirCompartidos());
  /** Intercambia una cuenta con su vecina y guarda el orden completo. */
  function mover(i: number, paso: number): Promise<void> {
    const ids = (lista.datos ?? []).map((c) => c.id);
    const j = i + paso;
    const a = ids[i];
    const b = ids[j];
    if (a === undefined || b === undefined) return Promise.resolve();
    ids[i] = b;
    ids[j] = a;
    return cuentasOrdenar(ids);
  }
  $effect(() => {
    void cambios.version;
    const a = archivadas;
    if (vista.actual === 'cuentas') void lista.cargar(() => cuentasListar(a), String(a));
    if (vista.actual === 'tarjetas') void tarjetas.cargar(tarjetasListar);
    if (vista.actual === 'cdts') void cdts.cargar(cdtsListar);
  });

  // Simulador de cuotas
  let compra = $state<number | null>(null);
  let numeroCuotas = $state(12);
  let tasaSim = $state<number | null>(28);
  let costo = $state<CostoCuotas | null>(null);
  $effect(() => {
    const c = compra;
    const n = numeroCuotas;
    const t = tasaSim;
    if (!c || !n || t === null) {
      costo = null;
      return;
    }
    void tarjetaCostoCuotas(c, Math.max(1, Math.min(72, n)), aBp(t))
      .then((r) => (costo = r))
      .catch(() => (costo = null));
  });

  // Simulador de adelantos: intereses desde el primer día y comisión por retiro.
  let avance = $state<number | null>(null);
  let cuotasAvance = $state(1);
  let tasaAvance = $state<number | null>(28);
  let comisionAvance = $state<number | null>(null);
  let costoAvance = $state<CostoAvance | null>(null);
  $effect(() => {
    const m = avance;
    const n = cuotasAvance;
    const t = tasaAvance;
    const c = comisionAvance ?? 0;
    if (!m || !n || t === null) {
      costoAvance = null;
      return;
    }
    void tarjetaCostoAvance(m, Math.max(1, Math.min(72, n)), aBp(t), c)
      .then((r) => (costoAvance = r))
      .catch(() => (costoAvance = null));
  });

  // CDT nuevo
  let cdt = $state<NuevoCdt>({
    entidad: '',
    capitalMinor: 0,
    moneda: monedaBase(),
    tasaEaBp: 0,
    plazoDias: 360,
    retencionBp: 400,
    apertura: hoyClave(),
    renovacionAutomatica: false
  });
  let cdtCapital = $state<number | null>(null);
  let cdtTasa = $state<number | null>(null);
  let cdtRetencion = $state<number | null>(4);
  /** Un color por tipo de cuenta, para reconocerlas de un vistazo. */
  const SERIE_CUENTA: Record<string, number> = {
    cash: 3,
    bank: 2,
    savings: 1,
    credit_card: 6,
    digital_wallet: 4,
    investment: 5,
    loan: 6
  };
  const ICONO_CUENTA: Record<string, NombreDeIcono> = {
    cash: 'moneda',
    bank: 'banco',
    savings: 'sobre',
    credit_card: 'tarjeta',
    digital_wallet: 'billetera',
    investment: 'tendencia',
    loan: 'deuda'
  };
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.cuentas.titulo}</h1>
    <p class="subtitulo">{tc.cuentas.sub}</p>
  </div>
  <div class="acciones">
    {#if vista.actual === 'cuentas'}
      <Boton
        variante="primario"
        icono="mas"
        onclick={() => {
          editando = null;
          cajon = 'cuenta';
        }}>{tc.cuentas.nueva}</Boton
      >
    {:else if vista.actual === 'cdts'}
      <Boton variante="primario" icono="mas" onclick={() => (cajon = 'cdt')}>{tc.cdts.nuevo}</Boton>
    {/if}
  </div>
</div>

<Secciones
  clave="cuentas"
  etiqueta={tc.cuentas.titulo}
  opciones={[
    { id: 'cuentas', titulo: tc.cuentas.pestanas.cuentas },
    { id: 'tarjetas', titulo: tc.cuentas.pestanas.tarjetas },
    { id: 'cdts', titulo: tc.cuentas.pestanas.cdts }
  ]}
  bind:actual={vista.actual}
/>

{#if vista.actual === 'cuentas'}
  <label class="check"
    ><input type="checkbox" bind:checked={archivadas} />{tc.cuentas.archivadas}</label
  >
  <EstadoCarga
    cargando={lista.cargando && !lista.datos}
    fallo={lista.fallo}
    reintentar={() => void lista.cargar(() => cuentasListar(archivadas))}
  />
  {#if lista.datos?.length === 0}<EstadoVacio titulo={tc.cuentas.vacio} icono="banco" />{/if}
  <div class="rejilla">
    {#each lista.datos ?? [] as c, i (c.id)}
      <article
        class="panel cuenta con-serie"
        class:archivada={c.archivada}
        style:--serie={`var(--sc-serie-${SERIE_CUENTA[c.tipo] ?? 1})`}
      >
        <header>
          <span class="icono-cat serie"
            ><Icon nombre={ICONO_CUENTA[c.tipo] ?? 'banco'} tamano={20} /></span
          >
          <div class="titulo">
            <strong>{c.nombre}</strong>
            <small
              >{tc.cuentas.tipos[c.tipo as keyof typeof tc.cuentas.tipos] ?? c.tipo}{c.entidad
                ? ` · ${c.entidad}`
                : ''}{c.ultimosCuatro ? ` · ${c.ultimosCuatro}` : ''}</small
            >
          </div>
        </header>
        <p class="cifra saldo" class:negativo={c.saldoMinor < 0}>
          {dinero(c.saldoMinor, c.moneda)}
        </p>
        <div class="acciones pie">
          <Boton
            variante="texto"
            icono="editar"
            onclick={() => {
              editando = c;
              cajon = 'cuenta';
            }}>{tc.comun.editar}</Boton
          >
          <Boton
            variante="texto"
            onclick={() => void acciones.hacer(() => cuentaArchivar(c.id, !c.archivada))}
            >{c.archivada ? tc.comun.desarchivar : tc.comun.archivar}</Boton
          >
          <BotonEliminar
            tamano="fila"
            titulo={tc.cuentas.borrarMensaje}
            eliminar={() => cuentaBorrar(c.id)}
          />

          <div class="orden">
            <Boton
              variante="texto"
              icono="arriba"
              aria-label={tc.comun.subir}
              deshabilitado={i === 0}
              onclick={() => void acciones.hacer(() => mover(i, -1), false)}
            />
            <Boton
              variante="texto"
              icono="abajo"
              aria-label={tc.comun.bajar}
              deshabilitado={i === (lista.datos?.length ?? 0) - 1}
              onclick={() => void acciones.hacer(() => mover(i, 1), false)}
            />
          </div>
        </div>
      </article>
    {/each}
  </div>
{:else if vista.actual === 'tarjetas'}
  <EstadoCarga
    cargando={tarjetas.cargando && !tarjetas.datos}
    fallo={tarjetas.fallo}
    reintentar={() => void tarjetas.cargar(tarjetasListar)}
  />
  {#if tarjetas.datos?.length === 0}<EstadoVacio titulo={tc.tarjetas.vacio} icono="tarjeta" />{/if}
  <div class="rejilla">
    {#each tarjetas.datos ?? [] as t (t.cuenta)}
      <article class="panel">
        <header>
          <span class="icono-cat"><Icon nombre="tarjeta" tamano={20} /></span>
          <div class="titulo"><strong>{t.nombre}</strong></div>
        </header>
        <dl class="datos">
          <div>
            <dt>{tc.tarjetas.deuda}</dt>
            <dd class="cifra">{dinero(t.deudaMinor, t.moneda)}</dd>
          </div>
          {#if t.cupoMinor !== null}<div>
              <dt>{tc.cuentas.cupo}</dt>
              <dd class="cifra">{dinero(t.cupoMinor, t.moneda)}</dd>
            </div>{/if}
          <div>
            <dt>{tc.tarjetas.proximoCorte}</dt>
            <dd>{fechaCorta(t.proximoCorte, localeActual())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.proximoPago}</dt>
            <dd>{fechaCorta(t.proximoPago, localeActual())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.diaOptimo}</dt>
            <dd>{fechaCorta(t.diaOptimo, localeActual())}</dd>
          </div>
          {#if t.cuotaManejoAnualMinor !== null}<div>
              <dt>{tc.tarjetas.manejoAnual}</dt>
              <dd class="cifra">{dinero(t.cuotaManejoAnualMinor, t.moneda)}</dd>
            </div>{/if}
        </dl>
        {#if t.usoPct !== null}
          <p class="ayuda">{tc.tarjetas.uso}: {enPorciento(Math.round(t.usoPct))}</p>
          <Progreso
            valor={t.usoPct / 100}
            etiqueta={tc.tarjetas.uso}
            tono={t.usoPct > 70 ? 'alerta' : t.usoPct > 30 ? 'aviso' : 'ok'}
          />
        {/if}
        {#if t.diasDeGraciaHoy !== null}<p class="ayuda">
            {tc.tarjetas.graciaHoy(t.diasDeGraciaHoy)}
          </p>{/if}
        <p class="ayuda">{tc.tarjetas.diaOptimoSub}</p>
      </article>
    {/each}
  </div>
  <div class="dos-columnas">
    <section class="panel simulador">
      <h2>{tc.tarjetas.simulador}</h2>
      <p class="ayuda">{tc.tarjetas.simuladorSub}</p>
      <div class="campos">
        <CampoDinero etiqueta={tc.tarjetas.compra} bind:valor={compra} moneda={monedaBase()} />
        <label
          >{tc.tarjetas.numeroCuotas}<input
            type="number"
            min="1"
            max="72"
            bind:value={numeroCuotas}
          /></label
        >
        <label
          >{tc.comun.tasaEa}<input
            type="number"
            min="0"
            max="200"
            step="0.01"
            bind:value={tasaSim}
          /></label
        >
      </div>
      {#if costo}
        <dl class="datos resultado">
          <div>
            <dt>{tc.tarjetas.cuotaMensual}</dt>
            <dd class="cifra">{dinero(costo.cuotaMinor, monedaBase())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.totalPagado}</dt>
            <dd class="cifra">{dinero(costo.totalMinor, monedaBase())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.intereses}</dt>
            <dd class="cifra negativo">{dinero(costo.interesesMinor, monedaBase())}</dd>
          </div>
        </dl>
      {/if}
    </section>
    <section class="panel simulador">
      <h2>{tc.tarjetas.avance}</h2>
      <p class="ayuda">{tc.tarjetas.avanceSub}</p>
      <div class="campos">
        <CampoDinero etiqueta={tc.tarjetas.montoAvance} bind:valor={avance} moneda={monedaBase()} />
        <label
          >{tc.tarjetas.numeroCuotas}<input
            type="number"
            min="1"
            max="72"
            bind:value={cuotasAvance}
          /></label
        >
        <label
          >{tc.comun.tasaEa}<input
            type="number"
            min="0"
            max="200"
            step="0.01"
            bind:value={tasaAvance}
          /></label
        >
        <CampoDinero
          etiqueta={tc.tarjetas.comision}
          bind:valor={comisionAvance}
          moneda={monedaBase()}
        />
      </div>
      {#if costoAvance}
        <dl class="datos resultado">
          <div>
            <dt>{tc.tarjetas.cuotaMensual}</dt>
            <dd class="cifra">{dinero(costoAvance.cuotaMinor, monedaBase())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.intereses}</dt>
            <dd class="cifra negativo">{dinero(costoAvance.interesesMinor, monedaBase())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.comision}</dt>
            <dd class="cifra negativo">{dinero(costoAvance.comisionMinor, monedaBase())}</dd>
          </div>
          <div>
            <dt>{tc.tarjetas.totalPagado}</dt>
            <dd class="cifra">{dinero(costoAvance.totalMinor, monedaBase())}</dd>
          </div>
        </dl>
        <p class="ayuda">{tc.tarjetas.sobrecosto(porcentaje(costoAvance.sobrecostoBp, 1))}</p>
      {/if}
    </section>
  </div>
{:else}
  <EstadoCarga
    cargando={cdts.cargando && !cdts.datos}
    fallo={cdts.fallo}
    reintentar={() => void cdts.cargar(cdtsListar)}
  />
  {#if cdts.datos?.length === 0}<EstadoVacio titulo={tc.cdts.vacio} icono="banco" />{/if}
  <div class="rejilla">
    {#each cdts.datos ?? [] as x (x.id)}
      <article class="panel" class:archivada={x.cerrado}>
        <header>
          <span class="icono-cat"><Icon nombre="banco" tamano={20} /></span>
          <div class="titulo">
            <strong>{x.entidad}</strong>
            <small>{porcentaje(x.tasaEaBp)} {tc.comun.ea} · {tc.comun.dias(x.plazoDias)}</small>
          </div>
        </header>
        <p class="cifra saldo">{dinero(x.capitalMinor, x.moneda)}</p>
        <Progreso
          valor={x.cerrado ? 1 : 1 - Math.max(0, x.diasRestantes) / Math.max(1, x.plazoDias)}
          etiqueta={tc.cdts.vence}
          tono="ok"
        />
        <dl class="datos">
          <div>
            <dt>{tc.cdts.vence}</dt>
            <dd>
              {fechaCorta(x.vencimiento, localeActual())}{x.cerrado
                ? ''
                : ` · ${tc.comun.enDias(Math.max(0, x.diasRestantes))}`}
            </dd>
          </div>
          <div>
            <dt>{tc.cdts.bruto}</dt>
            <dd class="cifra">{dinero(x.rendimientoBrutoMinor, x.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.cdts.retenido}</dt>
            <dd class="cifra">{dinero(x.retencionMinor, x.moneda)}</dd>
          </div>
          <div>
            <dt>{tc.cdts.neto}</dt>
            <dd class="cifra positivo">{dinero(x.rendimientoNetoMinor, x.moneda)}</dd>
          </div>
        </dl>
        <div class="acciones">
          <Boton
            variante="texto"
            onclick={() => void acciones.hacer(() => cdtCerrar(x.id, !x.cerrado))}
            >{x.cerrado ? tc.cdts.reabrir : tc.cdts.cerrar}</Boton
          >
          <BotonEliminar tamano="fila" eliminar={() => cdtBorrar(x.id)} />
        </div>
      </article>
    {/each}
  </div>
{/if}

{#if cajon === 'cuenta'}
  <Cajon
    titulo={editando ? tc.cuentas.editar : tc.cuentas.nueva}
    icono="banco"
    oncerrar={() => (cajon = null)}
  >
    <FormCuenta cuenta={editando} onlisto={() => (cajon = null)} />
  </Cajon>
{:else if cajon === 'cdt'}
  <Cajon titulo={tc.cdts.nuevo} icono="banco" oncerrar={() => (cajon = null)}>
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!cdtCapital || cdtTasa === null) return;
        void acciones.hacer(async () => {
          await cdtCrear({
            ...$state.snapshot(cdt),
            entidad: cdt.entidad.trim(),
            capitalMinor: cdtCapital ?? 0,
            tasaEaBp: aBp(cdtTasa),
            retencionBp: aBp(cdtRetencion)
          });
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label>{tc.cdts.entidad}<input bind:value={cdt.entidad} maxlength="60" required /></label>
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={cdt.moneda}
        />
        <CampoDinero
          etiqueta={tc.cdts.capital}
          bind:valor={cdtCapital}
          moneda={cdt.moneda}
          requerido
        />
        <label
          >{tc.comun.tasaEa}<input
            type="number"
            min="0"
            max="100"
            step="0.01"
            bind:value={cdtTasa}
            required
          /></label
        >
        <label
          >{tc.cdts.plazo}<input
            type="number"
            min="1"
            max="3650"
            bind:value={cdt.plazoDias}
            required
          /></label
        >
        <label
          >{tc.cdts.retencion}<input
            type="number"
            min="0"
            max="50"
            step="0.01"
            bind:value={cdtRetencion}
          /></label
        >
        <label>{tc.cdts.apertura}<input type="date" bind:value={cdt.apertura} required /></label>
      </div>
      <label class="check"
        ><input type="checkbox" bind:checked={cdt.renovacionAutomatica} />{tc.cdts
          .renovacion}</label
      >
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
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 21rem), 1fr));
    gap: var(--sc-espacio-4);
    margin: var(--sc-espacio-4) 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .titulo {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }
  .orden {
    display: flex;
    flex-shrink: 0;
    margin-inline-start: auto;
    opacity: 0.35;
    transition: opacity var(--sc-duracion-corta);
  }
  /* Ordenar es secundario: se ve al pasar o al llegar con el teclado. */
  .cuenta:hover .orden,
  .cuenta:focus-within .orden {
    opacity: 1;
  }
  .cuenta {
    display: flex;
    flex-direction: column;
  }
  .icono-cat.serie {
    background: color-mix(in srgb, var(--serie) 16%, transparent);
    color: var(--serie);
  }
  .pie {
    margin-block-start: auto;
    padding-block-start: var(--sc-espacio-2);
    border-block-start: 1px solid var(--m3c-outline-variant);
  }
  .titulo small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-xs);
  }
  .saldo {
    font-size: var(--sc-texto-2xl);
    font-weight: 700;
    letter-spacing: -0.02em;
    margin: var(--sc-espacio-4) 0;
  }
  .negativo {
    color: var(--sc-alerta);
  }
  .positivo {
    color: var(--sc-ok);
  }
  .archivada {
    opacity: 0.6;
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
  /* Una columna en una tarjeta normal; varias cuando la tarjeta tiene la fila para ella. */
  .datos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 17rem), 1fr));
    gap: var(--sc-espacio-2) var(--sc-espacio-6);
    margin: var(--sc-espacio-3) 0;
  }
  .datos div {
    display: flex;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .datos dt {
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .datos dd {
    margin: 0;
    font-weight: 600;
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin: var(--sc-espacio-3) 0;
  }
  .simulador label,
  .formulario label:not(.check) {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

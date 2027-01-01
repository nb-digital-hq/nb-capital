<!--
  @component
  La caja de un día: lo que debe haber, lo que hay y la diferencia.
-->
<script lang="ts">
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { hoyClave } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { mostradorCaja, mostradorCerrarCaja } from '#lib/core/ipc/capital.ts';
  import type { Caja } from '#lib/core/ipc/index.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import Icon from '#lib/ui/Icon.svelte';

  let { moneda }: { moneda: string } = $props();
  const acciones = new Acciones();
  const caja = new Recurso<Caja>();
  let dia = $state(hoyClave());
  let base = $state<number | null>(0);
  let contado = $state<number | null>(null);
  let nota = $state('');
  let cargado = '';

  const cargar = () => {
    const d = dia;
    void caja.cargar(() => mostradorCaja(d), d);
  };
  $effect(() => {
    void cambios.version;
    cargar();
  });
  const c = $derived(caja.datos?.dia === dia ? caja.datos : null);
  $effect(() => {
    // Una venta nueva refresca las cifras sin borrar lo que se está escribiendo.
    if (!c || cargado === c.dia) return;
    cargado = c.dia;
    [base, contado, nota] = [c.baseMinor, c.contadoMinor, c.nota ?? ''];
  });
  const esperado = $derived((base ?? 0) + (c?.efectivoMinor ?? 0));
  const diferencia = $derived(contado === null ? null : contado - esperado);
</script>

<label class="dia"
  >{x.mostrador.cajaDe}<input
    type="date"
    max={hoyClave()}
    bind:value={() => dia, (d) => d && (dia = d)}
  /></label
>
<EstadoCarga cargando={caja.cargando && !c} fallo={caja.fallo} reintentar={cargar} />

{#if c}
  <div class="caja">
    <section class="panel">
      <p class="ayuda">{x.mostrador.vendiste}</p>
      <p class="cifra total">{dinero(c.totalMinor, moneda)}</p>
      <p class="ayuda">{x.mostrador.cuantas(c.ventas)}</p>
      <dl>
        {#each [['cash', c.efectivoMinor], ['transfer', c.transferenciasMinor], ['card', c.tarjetasMinor], ['credit', c.fiadoMinor]] as const as [m, monto] (m)}
          <div>
            <dt>{x.mostrador.metodos[m]}</dt>
            <dd class="cifra">{dinero(monto, moneda)}</dd>
          </div>
        {/each}
      </dl>
    </section>
    <form
      class="panel"
      onsubmit={(e) => {
        e.preventDefault();
        const total = contado;
        if (total === null) return;
        void acciones.hacer(() =>
          mostradorCerrarCaja(c.dia, base ?? 0, total, nota.trim() || null)
        );
      }}
    >
      {#if c.contadoMinor !== null}<p class="cerrada">
          <Icon nombre="comprobado" tamano={18} />{x.mostrador.cajaCerrada}
        </p>{/if}
      <CampoDinero etiqueta={x.mostrador.base} bind:valor={base} {moneda} />
      <div class="debe">
        <span>{x.mostrador.debeHaber}</span><strong class="cifra">{dinero(esperado, moneda)}</strong
        >
      </div>
      <CampoDinero etiqueta={x.mostrador.contado} bind:valor={contado} {moneda} requerido grande />
      {#if diferencia !== null}
        <p class="diferencia" class:falta={diferencia < 0} role="status">
          {diferencia === 0
            ? x.mostrador.cuadra
            : diferencia > 0
              ? x.mostrador.sobra(dinero(diferencia, moneda))
              : x.mostrador.faltan(dinero(-diferencia, moneda))}
        </p>
      {/if}
      <label>{x.mostrador.nota}<input bind:value={nota} maxlength="200" /></label>
      <div class="acciones">
        <Boton
          type="submit"
          variante="primario"
          icono="comprobado"
          ocupado={acciones.ocupado}
          deshabilitado={contado === null}
        >
          <span>{c.contadoMinor === null ? x.mostrador.cerrarCaja : x.mostrador.corregirCaja}</span>
        </Boton>
      </div>
    </form>
  </div>
{/if}

<style>
  .dia {
    margin-block-end: var(--sc-espacio-4);
    max-inline-size: 14rem;
  }
  .caja {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
    align-items: start;
    gap: var(--sc-espacio-4);
  }
  .panel {
    margin: 0;
  }
  form.panel {
    display: grid;
    gap: var(--sc-espacio-4);
  }
  p {
    margin: 0;
  }
  .total {
    font-size: var(--sc-texto-2xl);
    font-weight: 780;
  }
  dl {
    margin: var(--sc-espacio-4) 0 0;
  }
  dl div,
  .debe {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    min-block-size: 2.75rem;
  }
  dl div + div {
    border-block-start: 1px solid var(--m3c-outline-variant);
  }
  dt {
    color: var(--m3c-on-surface-variant);
  }
  dd {
    margin: 0;
    font-weight: 650;
  }
  .debe strong {
    font-size: var(--sc-texto-lg);
  }
  .cerrada {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    color: var(--sc-ok);
    font-weight: 650;
  }
  .diferencia {
    padding: var(--sc-espacio-3) var(--sc-espacio-4);
    border-radius: var(--sc-radio-lg);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
    font-weight: 700;
    text-align: center;
  }
  .diferencia.falta {
    background: var(--m3c-error-container);
    color: var(--m3c-on-error-container);
  }
</style>

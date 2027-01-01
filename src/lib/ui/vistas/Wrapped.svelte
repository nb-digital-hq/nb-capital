<!--
  @component
  «Tu año en dinero»: el resumen anual, disponible en cualquier momento del año.
-->
<script lang="ts">
  import { panelWrapped } from '#lib/core/ipc/capital.ts';
  import type { Wrapped } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { Recurso } from '#lib/core/recurso.svelte.ts';
  import { mesCorto } from '#lib/core/capital.svelte.ts';
  import { dinero, porcentaje } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import { textosExperiencias as x } from '#lib/i18n/experiencias/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import HistoriaAno from '#lib/ui/experiencias/HistoriaAno.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import { iconoDe } from '#lib/ui/iconos.ts';
  import Selector from '#lib/ui/capital/Selector.svelte';

  const actual = new Date().getFullYear();
  let ano = $state(actual);
  const w = new Recurso<Wrapped>();
  $effect(() => {
    void cambios.version;
    const a = ano;
    void w.cargar(() => panelWrapped(a), String(a));
  });
  let historia = $state(false);
  const anos = Array.from({ length: 6 }, (_, i) => actual - i);
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.wrapped.titulo}</h1>
    <p class="subtitulo">{tc.wrapped.sub}</p>
  </div>
  <div class="ano">
    {#if w.datos?.movimientos}
      <Boton variante="primario" icono="reproducir" onclick={() => (historia = true)}
        >{x.ano.ver}</Boton
      >
    {/if}
    <Selector
      etiqueta={tc.wrapped.ano}
      opciones={anos.map((a) => ({ valor: a, etiqueta: String(a) }))}
      bind:valor={ano}
    />
  </div>
</div>

<EstadoCarga
  cargando={w.cargando && !w.datos}
  fallo={w.fallo}
  reintentar={() => void w.cargar(() => panelWrapped(ano))}
/>
{#if w.datos}
  {@const d = w.datos}
  {#if d.movimientos === 0}
    <EstadoVacio titulo={tc.wrapped.vacio} icono="destello" />
  {:else}
    <div class="tarjetas">
      <article class="tarjeta destacada">
        <p class="rotulo-dato">{tc.wrapped.ganaste}</p>
        <p class="cifra enorme">{dinero(d.ingresosMinor, d.moneda)}</p>
        <p class="rotulo-dato">{tc.wrapped.gastaste}</p>
        <p class="cifra grande">{dinero(d.gastosMinor, d.moneda)}</p>
        {#if d.ahorroBp > 0}<p class="frase">
            {tc.wrapped.ahorraste(porcentaje(d.ahorroBp, 0))}
          </p>{/if}
        <p class="ayuda">{tc.wrapped.movimientos(d.movimientos)}</p>
      </article>

      {#if d.topCategorias.length}
        <article class="tarjeta">
          <h2>{tc.wrapped.topCategorias}</h2>
          <ol class="ranking">
            {#each d.topCategorias as c, i (c.categoria ?? `s${i}`)}
              <li>
                <span class="icono-cat"><Icon nombre={iconoDe(c.icono)} tamano={18} /></span>
                <span>{c.nombre}</span>
                <span class="cifra">{dinero(c.montoMinor, d.moneda)}</span>
              </li>
            {/each}
          </ol>
        </article>
      {/if}

      {#if d.topComercios.length}
        <article class="tarjeta">
          <h2>{tc.wrapped.topComercios}</h2>
          <ol class="ranking">
            {#each d.topComercios as [comercio, veces] (comercio)}
              <li>
                <span class="icono-cat"><Icon nombre="carrito" tamano={18} /></span><span
                  >{comercio}</span
                ><span>{tc.wrapped.vecesComercio(veces)}</span>
              </li>
            {/each}
          </ol>
        </article>
      {/if}

      <article class="tarjeta datos">
        {#if d.mesMasCaro}<div>
            <p class="rotulo-dato">{tc.wrapped.mesMasCaro}</p>
            <p class="grande">{mesCorto(d.mesMasCaro, localeActual())}</p>
          </div>{/if}
        {#if d.mesMasAhorrador}<div>
            <p class="rotulo-dato">{tc.wrapped.mesMasAhorrador}</p>
            <p class="grande">{mesCorto(d.mesMasAhorrador, localeActual())}</p>
          </div>{/if}
        {#if d.diaFavoritoParaGastar !== null}<div>
            <p class="rotulo-dato">{tc.wrapped.diaFavorito}</p>
            <p class="grande">{tc.wrapped.diasSemana[d.diaFavoritoParaGastar] ?? ''}</p>
          </div>{/if}
      </article>

      <article class="tarjeta datos">
        {#if d.metasLogradas}<p class="frase">
            <Icon nombre="metas" tamano={20} />{tc.wrapped.metas(d.metasLogradas)}
          </p>{/if}
        {#if d.deudasLiquidadas}<p class="frase">
            <Icon nombre="deuda" tamano={20} />{tc.wrapped.deudas(d.deudasLiquidadas)}
          </p>{/if}
        <div>
          <p class="rotulo-dato">{tc.wrapped.intereses}</p>
          <p class="cifra grande">{dinero(d.interesesPagadosMinor, d.moneda)}</p>
        </div>
        <div>
          <p class="rotulo-dato">{tc.wrapped.suscripciones}</p>
          <p class="cifra grande">{dinero(d.suscripcionesAnualesMinor, d.moneda)}</p>
        </div>
      </article>
    </div>
  {/if}
{/if}

{#if historia && w.datos}
  <HistoriaAno datos={w.datos} oncerrar={() => (historia = false)} />
{/if}

<style>
  .ano {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--sc-espacio-3);
    min-inline-size: 8rem;
  }
  .tarjetas {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
    gap: var(--sc-espacio-4);
  }
  .tarjeta {
    padding: var(--sc-espacio-5);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
    border: var(--nb-borde-tarjeta);
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .destacada {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .destacada .rotulo-dato,
  .destacada .ayuda {
    color: inherit;
  }
  .enorme {
    font-size: var(--sc-texto-3xl);
    font-weight: 800;
    margin: 0;
  }
  .grande {
    font-size: var(--sc-texto-xl);
    font-weight: 700;
    margin: 0;
  }
  .grande::first-letter {
    text-transform: uppercase;
  }
  .frase {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    font-size: var(--sc-texto-lg);
    font-weight: 650;
  }
  .ranking {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .ranking li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .icono-cat {
    display: grid;
    place-items: center;
    inline-size: 2rem;
    block-size: 2rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }
  .datos {
    gap: var(--sc-espacio-4);
  }
</style>

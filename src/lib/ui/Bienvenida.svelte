<!--
  @component
  Primera ejecución. Abre con una portada: qué es NB Capital y tres caminos claros
  (empezar, traer el teléfono o restaurar una copia). «Empezar» lleva a un asistente
  de tres pasos: nombre, país y moneda; días de pago; y cuentas.
-->
<script lang="ts">
  import Boton from '#lib/ui/Boton.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import { textos } from '#lib/i18n/index.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { perfilBienvenida, type Bienvenida, type NuevaCuenta } from '#lib/core/ipc/index.ts';
  import { MONEDAS } from '#lib/core/capital.svelte.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import CampoDinero from './capital/CampoDinero.svelte';
  import Selector from './capital/Selector.svelte';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
  import type { NombreDeIcono } from './iconos.ts';

  const acciones = new Acciones();
  const MONEDA_DE: Record<string, string> = {
    CO: 'COP',
    MX: 'MXN',
    AR: 'ARS',
    CL: 'CLP',
    PE: 'PEN',
    UY: 'UYU',
    GT: 'GTQ',
    CR: 'CRC',
    DO: 'DOP',
    BR: 'BRL',
    US: 'USD',
    ES: 'EUR',
    PT: 'EUR'
  };
  const regionInicial = (() => {
    try {
      return new Intl.Locale(navigator.language).maximize().region ?? 'CO';
    } catch {
      return 'CO';
    }
  })();
  const paisInicial = Object.keys(tc.paises).includes(regionInicial) ? regionInicial : 'CO';
  let b = $state<Bienvenida>({
    nombre: '',
    moneda: MONEDA_DE[paisInicial] ?? 'USD',
    pais: paisInicial,
    diasDePago: [30],
    cuentas: []
  });
  let cuentas = $state<NuevaCuenta[]>([]);
  let nuevoDia = $state<number | null>(null);

  function cuenta(nombre: string, tipo: string): NuevaCuenta {
    return {
      nombre,
      tipo,
      entidad: null,
      moneda: b?.moneda ?? 'COP',
      saldoInicialMinor: 0,
      cupoMinor: null,
      diaCorte: null,
      diaPago: null,
      tasaEaBp: null,
      cuotaManejoMinor: null,
      ultimosCuatro: null,
      enPatrimonio: true
    };
  }

  /** Las cuentas de partida se nombran al empezar, en el idioma que haya entonces. */
  function empezar() {
    if (!cuentas.length)
      cuentas = [
        cuenta(tc.bienvenida.cuentaBancaria, 'bank'),
        cuenta(tc.bienvenida.efectivo, 'cash')
      ];
    paso = 1;
  }

  const TOTAL = 3;
  /** 0 es la portada. */
  let paso = $state(0);
  let traer = $state<'telefono' | 'copia' | null>(null);
  let formulario = $state<HTMLFormElement | null>(null);

  const titulos = $derived([
    [tc.bienvenida.sobreTi, tc.bienvenida.sobreTiSub],
    [tc.bienvenida.nomina, tc.bienvenida.nominaSub],
    [tc.bienvenida.cuentas, tc.bienvenida.cuentasSub]
  ] as const);

  /** Solo se avanza con el paso actual válido: los avisos del navegador señalan qué falta. */
  function avanzar() {
    const campos = formulario?.querySelectorAll<HTMLInputElement>(`[data-paso='${paso}'] input`);
    for (const c of campos ?? []) if (!c.reportValidity()) return;
    paso = Math.min(TOTAL, paso + 1);
  }
  function agregarDia() {
    const d = nuevoDia;
    if (d && d >= 1 && d <= 31 && !b.diasDePago.includes(d))
      b.diasDePago = [...b.diasDePago, d].sort((x, y) => x - y);
    nuevoDia = null;
  }
  const TIPOS = ['bank', 'savings', 'cash', 'digital_wallet', 'credit_card'] as const;
</script>

{#snippet camino(
  icono: NombreDeIcono,
  titulo: string,
  texto: string,
  accion: () => void,
  principal = false
)}
  <li>
    <button type="button" class="camino" class:principal onclick={accion}>
      <span class="icono"><Icon nombre={icono} tamano={26} /></span>
      <strong>{titulo}</strong>
      <span class="texto">{texto}</span>
    </button>
  </li>
{/snippet}

<div class="bienvenida" class:portada={paso === 0}>
  <header class="presentacion">
    <Logo />
    <p class="ceja">{textos.app.nombre}</p>
    <h1>{textos.ui.bienvenida}</h1>
    <p class="subtitulo">{textos.ui.bienvenidaSub}</p>
  </header>

  {#if paso === 0}
    <ul class="caminos">
      {@render camino('billetera', tc.bienvenida.empezar, tc.bienvenida.empezarSub, empezar, true)}
      {@render camino(
        'telefono',
        tc.bienvenida.telefono,
        tc.bienvenida.telefonoSub,
        () => (traer = 'telefono')
      )}
      {@render camino(
        'importar',
        tc.bienvenida.copia,
        tc.bienvenida.copiaSub,
        () => (traer = 'copia')
      )}
    </ul>
  {/if}

  <form
    class="panel asistente"
    hidden={paso === 0}
    bind:this={formulario}
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      if (paso < TOTAL) return avanzar();
      if (cuentas.length === 0) return;
      const datos = $state.snapshot(b);
      void acciones.hacer(
        () =>
          perfilBienvenida({
            ...datos,
            nombre: datos.nombre.trim(),
            cuentas: $state
              .snapshot(cuentas)
              .map((c) => ({ ...c, nombre: c.nombre.trim(), moneda: datos.moneda }))
          }),
        // El saludo del Panel ya confirma que todo quedó listo.
        false
      );
    }}
  >
    <div class="progreso" aria-hidden="true">
      {#each { length: TOTAL } as _, i (i)}<span class:hecho={i < paso}></span>{/each}
    </div>
    <p class="paso" aria-live="polite">{tc.bienvenida.pasoDe(paso, TOTAL)}</p>
    <h2>{titulos[paso - 1]?.[0]}</h2>
    <p class="ayuda">{titulos[paso - 1]?.[1]}</p>

    <div class="campos" data-paso="1" hidden={paso !== 1}>
      <label class="ancho-completo"
        >{tc.bienvenida.nombre}<input
          bind:value={b.nombre}
          maxlength="60"
          required
          autocomplete="given-name"
        /></label
      >
      <Selector
        etiqueta={tc.bienvenida.pais}
        opciones={Object.entries(tc.paises).map(([k, v]) => ({ valor: k, etiqueta: v }))}
        bind:valor={b.pais}
        onchange={(p) => {
          const m = MONEDA_DE[p];
          if (m) b.moneda = m;
        }}
      />
      <Selector
        etiqueta={tc.bienvenida.moneda}
        opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: `${m} · ${tc.monedas[m]}` }))}
        bind:valor={b.moneda}
      />
    </div>

    <div class="campos" data-paso="2" hidden={paso !== 2}>
      <div class="ancho-completo dias">
        {#each b.diasDePago as d (d)}
          <span class="dia">
            {tc.comun.dia}
            {d}
            <button
              type="button"
              class="quitar"
              aria-label={tc.bienvenida.quitarDia(d)}
              onclick={() => (b.diasDePago = b.diasDePago.filter((x) => x !== d))}
              ><Icon nombre="cerrar" tamano={16} /></button
            >
          </span>
        {/each}
      </div>
      <label
        >{tc.bienvenida.diasDePago}<input
          type="number"
          min="1"
          max="31"
          bind:value={nuevoDia}
          onkeydown={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault();
              agregarDia();
            }
          }}
        /></label
      >
      <div class="alinear">
        <Boton type="button" icono="mas" onclick={agregarDia}>{tc.bienvenida.agregarDia}</Boton>
      </div>
    </div>

    <div class="cuentas" data-paso="3" hidden={paso !== 3}>
      {#each cuentas as c, i (i)}
        <div class="cuenta">
          <label>{tc.comun.nombre}<input bind:value={c.nombre} maxlength="60" required /></label>
          <Selector
            etiqueta={tc.movimientos.tipo}
            opciones={TIPOS.map((t) => ({ valor: t as string, etiqueta: tc.cuentas.tipos[t] }))}
            bind:valor={c.tipo}
          />
          <CampoDinero
            etiqueta={c.tipo === 'credit_card' ? tc.tarjetas.deuda : tc.cuentas.saldoInicial}
            bind:valor={
              () => (c.tipo === 'credit_card' ? -c.saldoInicialMinor : c.saldoInicialMinor) || null,
              (v) => (c.saldoInicialMinor = c.tipo === 'credit_card' ? -(v ?? 0) : (v ?? 0))
            }
            moneda={b.moneda}
          />
          <button
            type="button"
            class="quitar"
            aria-label={tc.bienvenida.quitarCuenta}
            onclick={() => (cuentas = cuentas.filter((_, j) => j !== i))}
            ><Icon nombre="cerrar" tamano={16} /></button
          >
        </div>
      {/each}
      <Boton type="button" icono="mas" onclick={() => (cuentas = [...cuentas, cuenta('', 'bank')])}
        >{tc.bienvenida.agregarCuenta}</Boton
      >
    </div>

    <div class="navegacion">
      {#if paso > 0}<Boton type="button" variante="texto" onclick={() => (paso -= 1)}
          >{tc.bienvenida.atras}</Boton
        >{/if}
      <Boton type="submit" variante="primario" disabled={acciones.ocupado}
        >{paso < TOTAL ? tc.bienvenida.siguiente : tc.bienvenida.crear}</Boton
      >
    </div>
  </form>
</div>

{#if traer}<Cajon
    titulo={traer === 'telefono' ? tc.bienvenida.telefono : tc.bienvenida.copia}
    icono={traer === 'telefono' ? 'telefono' : 'importar'}
    oncerrar={() => (traer = null)}
  >
    {#if traer === 'telefono'}{#await import('./BloqueTelefono.svelte') then m}<m.default
        />{/await}{:else}{#await import('./BloqueCopia.svelte') then m}<m.default />{/await}{/if}
  </Cajon>{/if}

<style>
  .bienvenida {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--sc-espacio-5);
    min-height: 100%;
    width: min(42rem, 100%);
    margin: 0 auto;
    padding: var(--sc-espacio-6) var(--sc-espacio-4);
  }
  .bienvenida.portada {
    width: min(64rem, 100%);
    gap: var(--sc-espacio-6);
  }
  .portada .presentacion {
    --logo-tamano: 6rem;
  }
  .portada h1 {
    font-size: clamp(var(--sc-texto-2xl), 5vw, var(--sc-texto-3xl));
  }
  .caminos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--sc-espacio-4);
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .camino {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: flex-start;
    gap: var(--sc-espacio-2);
    width: 100%;
    height: 100%;
    padding: var(--sc-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
    color: var(--m3c-on-surface);
    text-align: start;
    white-space: normal;
  }
  .camino.principal {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
  .camino .icono {
    display: grid;
    place-items: center;
    width: 3rem;
    height: 3rem;
    margin-bottom: var(--sc-espacio-2);
    border-radius: var(--sc-radio-md);
    background: color-mix(in srgb, currentcolor 14%, transparent);
  }
  .camino strong {
    font-size: var(--sc-texto-lg);
  }
  .camino .texto {
    font-size: var(--sc-texto-sm);
    font-weight: 400;
    line-height: 1.5;
    opacity: 0.86;
  }
  .presentacion {
    text-align: center;
    --logo-tamano: 4rem;
  }
  .presentacion :global(.logo) {
    margin-inline: auto;
  }
  .presentacion h1 {
    margin: var(--sc-espacio-2) 0;
  }
  .ceja {
    color: var(--m3c-primary);
    font-weight: 650;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    font-size: var(--sc-texto-xs);
  }
  .asistente {
    width: 100%;
    margin: 0;
  }
  .asistente h2 {
    margin: var(--sc-espacio-1) 0;
  }
  .progreso {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
  }
  .progreso span {
    height: 0.3rem;
    border-radius: var(--sc-radio-pleno);
    background: var(--m3c-surface-container-highest);
  }
  .progreso span.hecho {
    background: var(--m3c-primary);
  }
  .paso {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--sc-texto-sm);
  }
  .campos {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 13rem), 1fr));
    gap: var(--sc-espacio-3) var(--sc-espacio-4);
    margin: var(--sc-espacio-4) 0;
  }
  .asistente[hidden],
  .campos[hidden] {
    display: none;
  }
  .campos label:not(.check) {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  /* Dentro del asistente los números ocupan su columna entera: el límite global
     de 9rem descuadraba las filas. */
  .campos input:not([type='checkbox']) {
    width: 100%;
    max-width: none;
  }
  .cuentas {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-3);
    margin: var(--sc-espacio-4) 0;
  }
  .cuentas[hidden] {
    display: none;
  }
  .cuenta {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1.2fr) minmax(0, 1fr) auto;
    align-items: end;
    gap: var(--sc-espacio-2);
  }
  .dias {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-2);
  }
  .dia {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
    padding: var(--sc-espacio-1) var(--sc-espacio-3);
    border-radius: var(--sc-radio-pleno);
    background: var(--sc-tinte);
    color: var(--m3c-on-surface);
  }
  .quitar {
    border: none;
    background: transparent;
    color: inherit;
    cursor: pointer;
    font-size: var(--sc-texto-lg);
    min-inline-size: 2rem;
    min-block-size: 2rem;
  }
  .alinear {
    display: flex;
    align-items: flex-end;
  }
  .ancho-completo {
    grid-column: 1 / -1;
  }
  .navegacion {
    display: flex;
    justify-content: flex-end;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-4);
  }
</style>

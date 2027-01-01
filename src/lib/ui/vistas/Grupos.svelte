<!--
  @component
  Gastos compartidos: grupos, quién pagó qué, saldos y las transferencias mínimas
  para quedar a paz y salvo.
-->
<script lang="ts">
  import {
    grupoBorrar,
    grupoBorrarGasto,
    grupoCerrar,
    grupoCrear,
    grupoGastar,
    grupoIntegrante,
    grupoResumen,
    gruposListar
  } from '#lib/core/ipc/capital.ts';
  import type { Grupo, NuevoGrupo, Transferencia } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { MONEDAS, fechaCorta, hoyClave, monedaBase } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import Segmentado from '#lib/ui/Segmentado.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';

  const acciones = new Acciones();
  const grupos = new Recurso<Grupo[]>();
  let elegido = $state<number | null>(null);
  let cajon = $state<'grupo' | 'gasto' | null>(null);

  $effect(() => {
    void cambios.version;
    void grupos.cargar(gruposListar);
  });
  $effect(() => {
    if (elegido === null && grupos.datos?.length) elegido = grupos.datos[0]?.id ?? null;
  });
  const grupo = $derived(grupos.datos?.find((g) => g.id === elegido) ?? null);
  const nombre = (g: Grupo, id: number) => {
    const i = g.integrantes.find((x) => x.id === id);
    return i ? (i.soyYo ? tc.grupos.yo : i.nombre) : '';
  };

  // Grupo nuevo
  let ng = $state<NuevoGrupo>({ nombre: '', moneda: monedaBase(), tipo: 'trip', integrantes: [] });
  let integrantesTexto = $state('');
  let nuevoIntegrante = $state('');

  // Gasto
  let pagador = $state(0);
  let descripcion = $state('');
  let monto = $state<number | null>(null);
  let fecha = $state(hoyClave());
  let modo = $state<'iguales' | 'exactos'>('iguales');
  let entre = $state<number[]>([]);
  let partes = $state<Record<number, number | null>>({});
  const parte = (id: number) => partes[id] ?? null;
  const repartido = $derived(Object.values(partes).reduce<number>((a, v) => a + (v ?? 0), 0));
  const diferencia = $derived((monto ?? 0) - repartido);
  function abrirGasto(g: Grupo) {
    pagador = g.integrantes.find((i) => i.soyYo)?.id ?? g.integrantes[0]?.id ?? 0;
    descripcion = '';
    monto = null;
    fecha = hoyClave();
    modo = 'iguales';
    entre = g.integrantes.map((i) => i.id);
    partes = Object.fromEntries(g.integrantes.map((i) => [i.id, null]));
    cajon = 'gasto';
  }
  /** «Sofía te paga» o «Le pagas a Ana» cuando participa quien usa la app. */
  function frase(g: Grupo, t: Transferencia): string {
    const yo = g.integrantes.find((x) => x.soyYo)?.id;
    if (t.para === yo) return tc.grupos.teTocaRecibir(nombre(g, t.de));
    if (t.de === yo) return tc.grupos.teTocaPagar(nombre(g, t.para));
    return tc.grupos.transferencia(nombre(g, t.de), nombre(g, t.para));
  }
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.grupos.titulo}</h1>
    <p class="subtitulo">{tc.grupos.sub}</p>
  </div>
  <Boton
    variante="primario"
    icono="mas"
    onclick={() => {
      ng = { nombre: '', moneda: monedaBase(), tipo: 'trip', integrantes: [] };
      integrantesTexto = '';
      cajon = 'grupo';
    }}>{tc.grupos.nuevo}</Boton
  >
</div>

<EstadoCarga
  cargando={grupos.cargando && !grupos.datos}
  fallo={grupos.fallo}
  reintentar={() => void grupos.cargar(gruposListar)}
/>
{#if grupos.datos?.length === 0}
  <EstadoVacio titulo={tc.grupos.vacio} icono="grupo" />
{:else if grupos.datos}
  <div class="maestro-detalle">
    <aside class="panel lista" aria-label={tc.grupos.titulo}>
      <ul>
        {#each grupos.datos as g (g.id)}
          <li>
            <button
              type="button"
              class="item"
              class:activo={elegido === g.id}
              aria-pressed={elegido === g.id}
              onclick={() => (elegido = g.id)}
            >
              <strong>{g.nombre}</strong>
              <small
                >{tc.grupos.tipos[g.tipo as keyof typeof tc.grupos.tipos] ?? g.tipo} · {dinero(
                  g.totalMinor,
                  g.moneda
                )}{g.cerrado ? ` · ${tc.grupos.cerrado}` : ''}</small
              >
            </button>
          </li>
        {/each}
      </ul>
    </aside>
    {#if grupo}
      {@const g = grupo}
      <section class="detalle">
        <div class="panel encabezado">
          <div>
            <h2>{g.nombre}</h2>
            <p class="ayuda">
              {tc.comun.total}: <span class="cifra">{dinero(g.totalMinor, g.moneda)}</span>
            </p>
          </div>
          <div class="acciones">
            {#if !g.cerrado}<Boton variante="primario" icono="mas" onclick={() => abrirGasto(g)}
                >{tc.grupos.gasto}</Boton
              >{/if}
            <Boton
              variante="texto"
              icono="recibo"
              onclick={() =>
                void acciones.hacer(async () => {
                  await navigator.clipboard.writeText(await grupoResumen(g.id));
                  notificar.exito(tc.comun.copiado);
                }, false)}>{tc.comun.compartir}</Boton
            >
            <!-- Juntos: el menú de la tarjeta no queda suelto en su propia línea. -->
            <span class="juntos">
              <Boton
                variante="texto"
                onclick={() => void acciones.hacer(() => grupoCerrar(g.id, !g.cerrado))}
                >{g.cerrado ? tc.grupos.reabrir : tc.grupos.cerrar}</Boton
              >
              <BotonEliminar
                tamano="fila"
                eliminar={async () => {
                  await grupoBorrar(g.id);
                  elegido = null;
                }}
              />
            </span>
          </div>
        </div>

        <div class="panel">
          <h3>{tc.grupos.paraSaldar}</h3>
          {#if g.transferencias.length === 0}
            <p class="ayuda"><Icon nombre="comprobado" tamano={16} /> {tc.grupos.enPaz}</p>
          {:else}
            <ul class="transferencias">
              {#each g.transferencias as t, i (i)}
                <li>
                  <Icon nombre="transferir" tamano={18} /><span>{frase(g, t)}</span><span
                    class="cifra">{dinero(t.montoMinor, g.moneda)}</span
                  >
                </li>
              {/each}
            </ul>
          {/if}
        </div>

        <div class="panel">
          <h3>{tc.grupos.integrantes}</h3>
          <table class="tabla">
            <thead
              ><tr
                ><th></th><th>{tc.grupos.pagado}</th><th>{tc.grupos.leToca}</th><th
                  >{tc.grupos.saldo}</th
                ></tr
              ></thead
            >
            <tbody>
              {#each g.integrantes as p (p.id)}
                <tr>
                  <th scope="row">{p.soyYo ? tc.grupos.yo : p.nombre}</th>
                  <td class="cifra">{dinero(p.pagadoMinor, g.moneda)}</td>
                  <td class="cifra">{dinero(p.leTocaMinor, g.moneda)}</td>
                  <td
                    class="cifra"
                    class:positivo={p.saldoMinor > 0}
                    class:negativo={p.saldoMinor < 0}
                    >{dinero(p.saldoMinor, g.moneda, { signo: true })}</td
                  >
                </tr>
              {/each}
            </tbody>
          </table>
          {#if !g.cerrado}
            <form
              class="agregar"
              onsubmit={(e) => {
                e.preventDefault();
                if (!nuevoIntegrante.trim()) return;
                void acciones.hacer(async () => {
                  await grupoIntegrante(g.id, nuevoIntegrante.trim());
                  nuevoIntegrante = '';
                }, false);
              }}
            >
              <label class="sr-only" for="nuevo-integrante">{tc.grupos.agregarIntegrante}</label>
              <input
                id="nuevo-integrante"
                bind:value={nuevoIntegrante}
                maxlength="40"
                placeholder={tc.grupos.agregarIntegrante}
              />
              <Boton type="submit" icono="mas">{tc.comun.crear}</Boton>
            </form>
          {/if}
        </div>

        <div class="panel">
          <h3>{tc.grupos.gastos}</h3>
          <ul class="gastos">
            {#each g.gastos as x (x.id)}
              <li>
                <div class="texto">
                  <strong>{x.descripcion}</strong><small
                    >{tc.grupos.pago}
                    {nombre(g, x.pagador)} · {fechaCorta(x.fecha, localeActual())}</small
                  >
                </div>
                <span class="cifra">{dinero(x.montoMinor, g.moneda)}</span>
                {#if !g.cerrado}<Boton
                    variante="texto"
                    icono="borrar"
                    aria-label={tc.comun.eliminar}
                    onclick={() => void acciones.hacer(() => grupoBorrarGasto(x.id), false)}
                  />{/if}
              </li>
            {/each}
          </ul>
        </div>
      </section>
    {/if}
  </div>
{/if}

{#if cajon === 'grupo'}
  <Cajon titulo={tc.grupos.nuevo} icono="grupo" oncerrar={() => (cajon = null)}>
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const integrantes = integrantesTexto
          .split('\n')
          .map((l) => l.trim())
          .filter(Boolean);
        void acciones.hacer(async () => {
          elegido = await grupoCrear({
            ...$state.snapshot(ng),
            nombre: ng.nombre.trim(),
            integrantes
          });
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label>{tc.comun.nombre}<input bind:value={ng.nombre} maxlength="60" required /></label>
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={(['trip', 'outing', 'home'] as const).map((t) => ({
            valor: t as string,
            etiqueta: tc.grupos.tipos[t]
          }))}
          bind:valor={ng.tipo}
        />
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={ng.moneda}
        />
      </div>
      <label
        >{tc.grupos.integrantes}<textarea rows="5" bind:value={integrantesTexto}></textarea></label
      >
      <p class="ayuda">{tc.grupos.integrantesAyuda}</p>
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'gasto' && grupo}
  {@const g = grupo}
  <Cajon
    titulo={tc.grupos.gasto}
    subtitulo={g.nombre}
    icono="grupo"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (
          !monto ||
          (modo === 'exactos' && diferencia !== 0) ||
          (modo === 'iguales' && entre.length === 0)
        )
          return;
        void acciones.hacer(async () => {
          await grupoGastar({
            grupo: g.id,
            pagador,
            descripcion: descripcion.trim(),
            montoMinor: monto ?? 0,
            fecha,
            partes:
              modo === 'exactos'
                ? Object.entries(partes)
                    .filter(([, v]) => (v ?? 0) > 0)
                    .map(([k, v]) => [Number(k), v ?? 0])
                : [],
            entre: modo === 'iguales' ? entre : []
          });
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <label
          >{tc.comun.descripcion}<input bind:value={descripcion} maxlength="120" required /></label
        >
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={monto} moneda={g.moneda} requerido />
        <Selector
          etiqueta={tc.grupos.pago}
          opciones={g.integrantes.map((i) => ({
            valor: i.id,
            etiqueta: i.soyYo ? tc.grupos.yo : i.nombre
          }))}
          bind:valor={pagador}
        />
        <label>{tc.comun.fecha}<input type="date" bind:value={fecha} required /></label>
      </div>
      <Segmentado
        etiqueta={tc.grupos.reparto}
        opciones={[
          { valor: 'iguales', etiqueta: tc.grupos.iguales },
          { valor: 'exactos', etiqueta: tc.grupos.exactos }
        ]}
        valor={modo}
        onchange={(v) => (modo = v)}
      />
      {#if modo === 'iguales'}
        <fieldset>
          <legend>{tc.grupos.entre}</legend>
          {#each g.integrantes as i (i.id)}
            <label class="check"
              ><input type="checkbox" value={i.id} bind:group={entre} />{i.soyYo
                ? tc.grupos.yo
                : i.nombre}</label
            >
          {/each}
        </fieldset>
      {:else}
        <div class="campos">
          {#each g.integrantes as i (i.id)}
            <CampoDinero
              etiqueta={i.soyYo ? tc.grupos.yo : i.nombre}
              bind:valor={() => parte(i.id), (v) => (partes[i.id] = v)}
              moneda={g.moneda}
            />
          {/each}
        </div>
        {#if monto && diferencia !== 0}
          <p class="ayuda alerta">
            {diferencia > 0
              ? tc.grupos.faltan(dinero(diferencia, g.moneda))
              : tc.grupos.sobran(dinero(-diferencia, g.moneda))}
          </p>
        {/if}
      {/if}
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{/if}

<style>
  .lista ul,
  .transferencias,
  .gastos {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  .item {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    inline-size: 100%;
    padding: var(--sc-espacio-3);
    border: none;
    border-radius: var(--sc-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: start;
    cursor: pointer;
  }
  .item:hover {
    background: var(--m3c-surface-container-high);
  }
  .item.activo {
    background: var(--sc-tinte);
    color: var(--m3c-on-surface);
  }
  .item small,
  .texto small {
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .detalle {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .detalle > :global(.panel) {
    margin-bottom: 0;
  }
  .encabezado {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
  }
  .transferencias li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-2) 0;
  }
  .gastos li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--sc-espacio-3);
  }
  .texto {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .tabla {
    inline-size: 100%;
    border-collapse: collapse;
  }
  .tabla th,
  .tabla td {
    padding: var(--sc-espacio-2);
    text-align: end;
    border-block-end: 1px solid var(--m3c-outline-variant);
  }
  .tabla th[scope='row'],
  .tabla thead th:first-child {
    text-align: start;
  }
  .positivo {
    color: var(--sc-ok);
  }
  .negativo,
  .alerta {
    color: var(--sc-alerta);
  }
  .agregar {
    display: flex;
    gap: var(--sc-espacio-2);
    margin-top: var(--sc-espacio-3);
  }
  .agregar input {
    flex: 1;
  }
  fieldset {
    border: none;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--sc-espacio-3);
  }
  legend {
    font-weight: 600;
    margin-bottom: var(--sc-espacio-2);
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .formulario {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-4);
  }
  .formulario label:not(.check) {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  .fin {
    justify-content: flex-end;
  }
  .juntos {
    display: inline-flex;
    align-items: center;
    gap: var(--sc-espacio-1);
  }
</style>

<!--
  @component
  Importar un extracto: elegir cuenta y archivo, revisar la vista previa
  (categoría sugerida, duplicados marcados) y confirmar las filas elegidas.
-->
<script lang="ts">
  import {
    aScError,
    importarConClave,
    importarConfirmar,
    importarDescartar,
    importarElegir
  } from '#lib/core/ipc/index.ts';
  import type { VistaPrevia } from '#lib/core/ipc/index.ts';
  import type { FilaImportada } from '#lib/bindings/FilaImportada.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { categorias, cuentas, fechaCorta } from '#lib/core/capital.svelte.ts';
  import { dinero } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import Selector from './Selector.svelte';

  let { onlisto }: { onlisto: () => void } = $props();
  const acciones = new Acciones();
  const activas = $derived((cuentas.datos ?? []).filter((c) => !c.archivada));
  const primeraCuenta = (): number => cuentas.datos?.find((c) => !c.archivada)?.id ?? 0;
  let cuenta = $state<number>(primeraCuenta());
  $effect(() => {
    if (!cuenta) cuenta = primeraCuenta();
  });
  let vista = $state<VistaPrevia | null>(null);
  let elegidas = $state<Record<number, boolean>>({});
  let categoriaDe = $state<Record<number, number | null>>({});
  let invertidas = $state<Record<number, boolean>>({});
  const moneda = $derived(
    cuentas.datos?.find((c) => c.id === (vista?.cuenta ?? cuenta))?.moneda ?? 'COP'
  );
  const cuantas = $derived(Object.values(elegidas).filter(Boolean).length);

  /** El extracto elegido está protegido: se pide su clave aquí mismo. */
  let pideClave = $state(false);
  let clave = $state('');
  let claveMal = $state(false);

  function leer(pedir: () => Promise<VistaPrevia | null>) {
    void acciones.hacer(async () => {
      let v: VistaPrevia | null;
      try {
        v = await pedir();
      } catch (causa) {
        const { code } = aScError(causa);
        if (code === 'PASSWORD_REQUIRED') {
          claveMal = pideClave;
          pideClave = true;
          return;
        }
        if (code !== 'INVALID_INPUT') throw causa;
        notificar.error(tc.importar.sinMovimientos);
        pideClave = false;
        return;
      } finally {
        clave = '';
      }
      if (!v) return;
      pideClave = false;
      vista = v;
      elegidas = Object.fromEntries(
        v.filas.map((f) => [f.indice, !f.duplicada && f.anotada === null])
      );
      categoriaDe = Object.fromEntries(v.filas.map((f) => [f.indice, f.categoria]));
      invertidas = {};
    }, false);
  }
  function elegir() {
    claveMal = false;
    pideClave = false;
    leer(() => importarElegir(tc.importar.dialogo, cuenta));
  }
  function invertirTodo() {
    invertidas = Object.fromEntries(
      (vista?.filas ?? []).map((f) => [f.indice, !invertidas[f.indice]])
    );
  }
  const montoDe = (f: FilaImportada) => (invertidas[f.indice] ? -f.montoMinor : f.montoMinor);
  /** La elegida, solo si corresponde al signo que tiene ahora la fila. */
  function categoriaDeFila(f: FilaImportada): number | null {
    const id = categoriaDe[f.indice] ?? null;
    return categoriasPara(montoDe(f)).some((c) => c.valor === id) ? id : null;
  }
  function confirmar() {
    if (!vista) return;
    const filas = vista.filas.filter((f) => elegidas[f.indice]);
    void acciones.hacer(async () => {
      const n = await importarConfirmar(
        filas.map((f) => ({
          indice: f.indice,
          categoria: categoriaDeFila(f),
          invertir: invertidas[f.indice] ?? false
        }))
      );
      notificar.exito(tc.importar.hecho(n));
      vista = null;
      onlisto();
    }, false);
  }
  function descartar() {
    void importarDescartar().catch(() => {});
    vista = null;
  }
  function categoriasPara(monto: number) {
    const tipo = monto > 0 ? 'income' : 'expense';
    return [
      { valor: null as number | null, etiqueta: tc.comun.sinCategoria },
      ...(categorias.datos ?? [])
        .filter((c) => !c.archivada && c.tipo === tipo)
        .map((c) => ({ valor: c.id as number | null, etiqueta: c.nombre }))
    ];
  }
</script>

{#if !vista}
  <p class="ayuda">{tc.importar.sub}</p>
  <div class="campos">
    <Selector
      etiqueta={tc.importar.cuenta}
      opciones={activas.map((c) => ({ valor: c.id, etiqueta: c.nombre }))}
      bind:valor={cuenta}
    />
  </div>
  <Boton
    variante="primario"
    icono="importar"
    ocupado={acciones.ocupado}
    deshabilitado={!cuenta}
    onclick={elegir}>{tc.importar.elegir}</Boton
  >
  {#if pideClave}
    <form
      class="clave"
      onsubmit={(e) => {
        e.preventDefault();
        const c = clave;
        if (c) leer(() => importarConClave(c));
      }}
    >
      <h3>{tc.importar.claveTitulo}</h3>
      <p class="ayuda">{tc.importar.claveTexto}</p>
      <label
        >{tc.importar.clave}<input
          type="password"
          autocomplete="off"
          bind:value={clave}
          aria-invalid={claveMal}
          {@attach (campo: HTMLInputElement) => campo.focus()}
        /></label
      >
      {#if claveMal}<p class="ayuda mal" role="alert">{tc.importar.claveMal}</p>{/if}
      <Boton type="submit" variante="primario" ocupado={acciones.ocupado} deshabilitado={!clave}
        >{tc.importar.abrir}</Boton
      >
    </form>
  {/if}
{:else}
  <p class="ayuda">{tc.importar.vista(vista.filas.length, vista.archivo)}</p>
  {#if vista.ignoradas}<p class="ayuda">{tc.importar.ignoradas(vista.ignoradas)}</p>{/if}
  <div class="acciones">
    <Boton
      variante="texto"
      onclick={() =>
        (elegidas = Object.fromEntries(vista!.filas.map((f) => [f.indice, !f.duplicada])))}
      >{tc.importar.todas}</Boton
    >
    <Boton variante="texto" onclick={() => (elegidas = {})}>{tc.importar.ninguna}</Boton>
    <Boton variante="texto" icono="transferir" onclick={invertirTodo}
      >{tc.importar.invertirTodo}</Boton
    >
  </div>
  <ul class="filas">
    {#each vista.filas as f (f.indice)}
      {@const monto = montoDe(f)}
      <li class:duplicada={f.duplicada}>
        <label class="marca">
          <input
            type="checkbox"
            disabled={f.duplicada}
            bind:checked={() => elegidas[f.indice] ?? false, (v) => (elegidas[f.indice] = v)}
          />
          <span class="texto">
            <strong>{f.descripcion}</strong>
            <small
              >{fechaCorta(f.fecha, localeActual())}{f.duplicada
                ? ` · ${tc.importar.yaEstaba}`
                : f.anotada
                  ? ` · ${tc.importar.anotada(f.anotada)}`
                  : ''}</small
            >
          </span>
        </label>
        <span class="cifra" class:ingreso={monto > 0}>{dinero(monto, moneda, { signo: true })}</span
        >
        <Selector
          etiqueta={tc.comun.categoria}
          sinRotulo
          opciones={categoriasPara(monto)}
          bind:valor={() => categoriaDeFila(f), (v) => (categoriaDe[f.indice] = v)}
        />
        <Boton
          variante="texto"
          icono="transferir"
          onclick={() => (invertidas[f.indice] = !invertidas[f.indice])}
          >{tc.importar.invertir}</Boton
        >
      </li>
    {/each}
  </ul>
  <div class="acciones fin">
    <Boton variante="texto" onclick={descartar}>{tc.importar.descartar}</Boton>
    <Boton
      variante="primario"
      ocupado={acciones.ocupado}
      deshabilitado={cuantas === 0}
      onclick={confirmar}>{tc.importar.confirmar(cuantas)}</Boton
    >
  </div>
{/if}

<style>
  .clave {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--sc-espacio-3);
    margin-top: var(--sc-espacio-5);
    padding: var(--sc-espacio-4);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container-high);
  }
  .clave label {
    width: 100%;
  }
  .clave h3,
  .clave p {
    margin: 0;
  }
  .mal {
    color: var(--sc-alerta);
  }
  .filas {
    list-style: none;
    padding: 0;
    margin: var(--sc-espacio-3) 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
  }
  .filas li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--sc-espacio-2) var(--sc-espacio-3);
    padding: var(--sc-espacio-3);
    border-radius: var(--sc-radio-md);
    background: var(--m3c-surface-container);
  }
  .duplicada {
    opacity: 0.6;
  }
  .marca {
    display: flex;
    /* La regla global de `label` va en columna: aquí la casilla va a la izquierda. */
    flex-direction: row;
    gap: var(--sc-espacio-3);
    align-items: flex-start;
    min-width: 0;
  }
  .texto {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .texto strong {
    overflow-wrap: anywhere;
  }
  .texto small {
    color: var(--m3c-on-surface-variant);
  }
  .cifra {
    justify-self: end;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .ingreso {
    color: var(--sc-ok);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

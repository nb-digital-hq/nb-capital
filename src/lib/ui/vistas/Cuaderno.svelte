<!--
  @component
  El Cuaderno: clientes, préstamos y ventas a cuotas, calendario, abonos y recibos
  (PDF, texto o imagen).
-->
<script lang="ts">
  import {
    cuadernoAbonar,
    cuadernoAbonoBorrar,
    cuadernoAcuerdoBorrar,
    cuadernoAcuerdoCrear,
    cuadernoAcuerdos,
    cuadernoClienteArchivar,
    cuadernoClienteCrear,
    cuadernoClienteEditar,
    cuadernoClientes,
    cuadernoReciboTexto
  } from '#lib/core/ipc/capital.ts';
  import { cuadernoReciboPdf } from '#lib/core/ipc/index.ts';
  import type { Acuerdo, Cliente, NuevoAcuerdo, NuevoCliente } from '#lib/core/ipc/index.ts';
  import { cambios } from '#lib/core/cambios.svelte.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { Acciones, Recurso } from '#lib/core/recurso.svelte.ts';
  import { resumen } from '#lib/core/resumen.svelte.ts';
  import { MONEDAS, fechaCorta, hoyClave, monedaBase } from '#lib/core/capital.svelte.ts';
  import { aBp, dinero } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { localeActual } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import BotonEliminar from '#lib/ui/BotonEliminar.svelte';
  import Cajon from '#lib/ui/Cajon.svelte';
  import EstadoCarga from '#lib/ui/EstadoCarga.svelte';
  import EstadoVacio from '#lib/ui/EstadoVacio.svelte';
  import Icon from '#lib/ui/Icon.svelte';
  import CampoDinero from '#lib/ui/capital/CampoDinero.svelte';
  import Progreso from '#lib/ui/capital/Progreso.svelte';
  import Selector from '#lib/ui/capital/Selector.svelte';
  import { reciboComoImagen } from '#lib/ui/capital/reciboImagen.ts';

  const acciones = new Acciones();
  const clientes = new Recurso<Cliente[]>();
  const acuerdos = new Recurso<Acuerdo[]>();
  let elegido = $state<number | null>(null);
  let archivados = $state(false);
  let cajon = $state<'cliente' | 'acuerdo' | 'abono' | null>(null);
  let editandoCliente = $state<Cliente | null>(null);

  $effect(() => {
    void cambios.version;
    void clientes.cargar(cuadernoClientes);
  });
  $effect(() => {
    void cambios.version;
    const id = elegido;
    if (id !== null) void acuerdos.cargar(() => cuadernoAcuerdos(id), String(id));
  });
  const visibles = $derived((clientes.datos ?? []).filter((c) => archivados || !c.archivado));
  const cliente = $derived(visibles.find((c) => c.id === elegido) ?? null);
  const sinTasa = $derived([...new Set((clientes.datos ?? []).flatMap((c) => c.sinTasa))]);
  const totalPorCobrar = $derived(
    (clientes.datos ?? []).reduce((a, c) => a + Math.max(0, c.saldoMinor), 0)
  );
  const hoy = hoyClave();

  // Con gente anotada, el espacio nunca abre vacío: primero quien tiene cuotas vencidas,
  // luego quien debe.
  $effect(() => {
    if (elegido !== null || !visibles.length) return;
    const urgente =
      visibles.find((c) => c.cuotasVencidas > 0) ??
      visibles.find((c) => c.saldoMinor > 0) ??
      visibles[0];
    elegido = urgente?.id ?? null;
  });

  // Cliente
  let nc = $state<NuevoCliente>({ nombre: '', telefono: null, notas: null });
  function abrirCliente(c: Cliente | null) {
    editandoCliente = c;
    nc = c
      ? { nombre: c.nombre, telefono: c.telefono, notas: c.notas }
      : { nombre: '', telefono: null, notas: null };
    cajon = 'cliente';
  }
  // Acuerdo
  let na = $state<NuevoAcuerdo>(nuevoAcuerdo(0));
  let valor = $state<number | null>(null);
  let interes = $state<number | null>(0);
  function nuevoAcuerdo(clienteId: number): NuevoAcuerdo {
    return {
      cliente: clienteId,
      tipo: 'loan',
      descripcion: '',
      totalMinor: 0,
      moneda: monedaBase(),
      interesBp: 0,
      cuotas: 1,
      cadaDias: 30,
      inicio: hoyClave()
    };
  }
  // Abono
  let abonando = $state<Acuerdo | null>(null);
  let abono = $state<number | null>(null);
  let fechaAbono = $state(hoyClave());
  let notaAbono = $state('');

  async function copiarImagen(a: Acuerdo) {
    try {
      const blob = await reciboComoImagen(a, resumen.datos?.perfil?.nombre ?? '', {
        titulo: tc.cuaderno.tipos[a.tipo as 'loan' | 'sale'] ?? '',
        de: tc.cuaderno.imagen.de,
        para: tc.cuaderno.imagen.para,
        total: tc.comun.total,
        pagado: tc.comun.pagado,
        saldo: tc.comun.saldo,
        generado: tc.cuaderno.imagen.generado,
        fecha: fechaCorta(hoyClave(), localeActual())
      });
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
      notificar.exito(tc.cuaderno.imagenCopiada);
    } catch {
      notificar.error(tc.cuaderno.imagenFallo);
    }
  }
</script>

<div class="cabecera-vista">
  <div>
    <h1>{tc.cuaderno.titulo}</h1>
    <p class="subtitulo">{tc.cuaderno.sub}</p>
  </div>
  <Boton variante="primario" icono="mas" onclick={() => abrirCliente(null)}
    >{tc.cuaderno.nuevoCliente}</Boton
  >
</div>

<EstadoCarga
  cargando={clientes.cargando && !clientes.datos}
  fallo={clientes.fallo}
  reintentar={() => void clientes.cargar(cuadernoClientes)}
/>
{#if clientes.datos?.length === 0}
  <EstadoVacio titulo={tc.cuaderno.vacio} icono="cuaderno" />
{:else if clientes.datos}
  <div class="maestro-detalle">
    <aside class="panel lista" aria-label={tc.cuaderno.clientes}>
      <p class="rotulo-dato">{tc.cuaderno.totalPorCobrar}</p>
      <p class="cifra grande">{dinero(totalPorCobrar, monedaBase())}</p>
      {#if sinTasa.length}<p class="ayuda">{tc.comun.sinTasa(sinTasa.join(', '))}</p>{/if}
      <label class="check"
        ><input type="checkbox" bind:checked={archivados} />{tc.cuaderno.archivados}</label
      >
      <ul>
        {#each visibles as c (c.id)}
          <li>
            <button
              type="button"
              class="cliente"
              class:activo={elegido === c.id}
              aria-pressed={elegido === c.id}
              onclick={() => (elegido = c.id)}
            >
              <span class="nombre">{c.nombre}</span>
              <span class="cifra">{dinero(c.saldoMinor, monedaBase())}</span>
              <small class:alerta={c.cuotasVencidas > 0}
                >{c.cuotasVencidas > 0
                  ? tc.cuaderno.vencidas(c.cuotasVencidas)
                  : c.saldoMinor > 0
                    ? tc.cuaderno.alDia
                    : tc.cuaderno.saldado}</small
              >
            </button>
          </li>
        {/each}
      </ul>
    </aside>

    <section>
      {#if !cliente}
        <EstadoVacio titulo={tc.cuaderno.elige} icono="cuaderno" />
      {:else}
        {@const c = cliente}
        <div class="panel encabezado">
          <div>
            <h2>{c.nombre}</h2>
            {#if c.telefono}<p class="ayuda">{tc.cuaderno.telefono}: {c.telefono}</p>{/if}
            {#if c.notas}<p class="ayuda">{c.notas}</p>{/if}
          </div>
          <div class="acciones">
            <Boton variante="texto" icono="editar" onclick={() => abrirCliente(c)}
              >{tc.comun.editar}</Boton
            >
            <Boton
              variante="texto"
              onclick={() => void acciones.hacer(() => cuadernoClienteArchivar(c.id, !c.archivado))}
              >{c.archivado ? tc.comun.desarchivar : tc.comun.archivar}</Boton
            >
            <Boton
              variante="primario"
              icono="mas"
              onclick={() => {
                na = nuevoAcuerdo(c.id);
                valor = null;
                interes = 0;
                cajon = 'acuerdo';
              }}>{tc.cuaderno.nuevoAcuerdo}</Boton
            >
          </div>
        </div>
        <EstadoCarga
          cargando={acuerdos.cargando && !acuerdos.datos}
          fallo={acuerdos.fallo}
          reintentar={() => void acuerdos.cargar(() => cuadernoAcuerdos(c.id))}
        />
        {#if acuerdos.datos?.length === 0}<p class="ayuda">{tc.cuaderno.sinAcuerdos}</p>{/if}
        {#each acuerdos.datos ?? [] as a (a.id)}
          {@const saldo = a.aCobrarMinor - a.pagadoMinor}
          <article class="panel acuerdo" class:cerrado={a.cerrado}>
            <header>
              <span class="icono-cat"
                ><Icon nombre={a.tipo === 'sale' ? 'etiqueta' : 'moneda'} tamano={20} /></span
              >
              <div class="titulo">
                <strong>{a.descripcion}</strong>
                <small
                  >{tc.cuaderno.tipos[a.tipo as 'loan' | 'sale'] ?? a.tipo} · {fechaCorta(
                    a.inicio,
                    localeActual()
                  )}</small
                >
              </div>
              <span class="cifra">{a.cerrado ? tc.cuaderno.saldado : dinero(saldo, a.moneda)}</span>
            </header>
            <Progreso
              valor={a.aCobrarMinor > 0 ? a.pagadoMinor / a.aCobrarMinor : 1}
              etiqueta={tc.comun.pagado}
              tono="ok"
            />
            <p class="ayuda">
              {tc.cuaderno.aCobrar}: {dinero(a.aCobrarMinor, a.moneda)} · {tc.comun.pagado}: {dinero(
                a.pagadoMinor,
                a.moneda
              )}
            </p>

            {#if a.calendario.length > 1}
              <details>
                <summary><Icon nombre="abajo" tamano={18} />{tc.cuaderno.calendario}</summary>
                <ol class="calendario">
                  {#each a.calendario as q (q.numero)}
                    {@const pagada = q.pagadoMinor >= q.montoMinor}
                    <li class:pagada class:vencida={!pagada && q.fecha < hoy}>
                      <span
                        >{tc.cuaderno.cuota(q.numero)} · {fechaCorta(q.fecha, localeActual())}</span
                      >
                      <span class="cifra">{dinero(q.montoMinor, a.moneda)}</span>
                      <small
                        >{pagada
                          ? tc.comun.pagado
                          : q.fecha < hoy
                            ? tc.cuaderno.vencida
                            : tc.comun.pendiente}</small
                      >
                    </li>
                  {/each}
                </ol>
              </details>
            {/if}

            {#if a.abonos.length}
              <details>
                <summary
                  ><Icon nombre="abajo" tamano={18} />{tc.cuaderno.abonos} ({a.abonos
                    .length})</summary
                >
                <ul class="abonos">
                  {#each a.abonos as ab (ab.id)}
                    <li>
                      <span
                        >{fechaCorta(ab.fecha, localeActual())}{ab.nota
                          ? ` · ${ab.nota}`
                          : ''}</span
                      >
                      <span class="cifra">{dinero(ab.montoMinor, a.moneda)}</span>
                      <Boton
                        variante="texto"
                        icono="borrar"
                        aria-label={tc.comun.eliminar}
                        onclick={() => void acciones.hacer(() => cuadernoAbonoBorrar(ab.id), false)}
                      />
                    </li>
                  {/each}
                </ul>
              </details>
            {/if}

            <div class="acciones">
              {#if !a.cerrado}
                <Boton
                  icono="moneda"
                  onclick={() => {
                    abonando = a;
                    abono = null;
                    fechaAbono = hoyClave();
                    notaAbono = '';
                    cajon = 'abono';
                  }}>{tc.cuaderno.abonar}</Boton
                >
              {/if}
              <Boton
                variante="texto"
                icono="documento"
                onclick={() =>
                  void acciones.hacer(async () => {
                    if (
                      await cuadernoReciboPdf(
                        a.id,
                        tc.cuaderno.reciboDialogo,
                        tc.cuaderno.reciboNombre(a.nombreCliente)
                      )
                    )
                      notificar.exito(tc.cuaderno.reciboGuardado);
                  }, false)}>{tc.cuaderno.reciboPdf}</Boton
              >
              <Boton variante="texto" icono="foto" onclick={() => void copiarImagen(a)}
                >{tc.cuaderno.reciboImagen}</Boton
              >
              <Boton
                variante="texto"
                icono="recibo"
                onclick={() =>
                  void acciones.hacer(async () => {
                    await navigator.clipboard.writeText(await cuadernoReciboTexto(a.id));
                    notificar.exito(tc.comun.copiado);
                  }, false)}>{tc.cuaderno.reciboTexto}</Boton
              >
              <BotonEliminar tamano="fila" eliminar={() => cuadernoAcuerdoBorrar(a.id)} />
            </div>
          </article>
        {/each}
      {/if}
    </section>
  </div>
{/if}

{#if cajon === 'cliente'}
  <Cajon
    titulo={editandoCliente ? tc.cuaderno.editarCliente : tc.cuaderno.nuevoCliente}
    icono="cuaderno"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        const datos = {
          nombre: nc.nombre.trim(),
          telefono: nc.telefono?.trim() || null,
          notas: nc.notas?.trim() || null
        };
        void acciones.hacer(async () => {
          if (editandoCliente) await cuadernoClienteEditar(editandoCliente.id, datos);
          else elegido = await cuadernoClienteCrear(datos);
          cajon = null;
        });
      }}
    >
      <label>{tc.comun.nombre}<input bind:value={nc.nombre} maxlength="80" required /></label>
      <label
        >{tc.cuaderno.telefono}<input
          type="tel"
          value={nc.telefono ?? ''}
          oninput={(e) => (nc.telefono = e.currentTarget.value)}
          maxlength="30"
        /></label
      >
      <label
        >{tc.comun.notas}<textarea
          rows="2"
          maxlength="500"
          value={nc.notas ?? ''}
          oninput={(e) => (nc.notas = e.currentTarget.value)}></textarea></label
      >
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'acuerdo'}
  <Cajon
    titulo={tc.cuaderno.nuevoAcuerdo}
    subtitulo={cliente?.nombre}
    icono="cuaderno"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!valor) return;
        void acciones.hacer(async () => {
          await cuadernoAcuerdoCrear({
            ...$state.snapshot(na),
            descripcion: na.descripcion.trim(),
            totalMinor: valor ?? 0,
            interesBp: aBp(interes)
          });
          cajon = null;
        });
      }}
    >
      <div class="campos">
        <Selector
          etiqueta={tc.movimientos.tipo}
          opciones={(['loan', 'sale'] as const).map((t) => ({
            valor: t as string,
            etiqueta: tc.cuaderno.tipos[t]
          }))}
          bind:valor={na.tipo}
        />
        <label
          >{tc.cuaderno.queFue}<input bind:value={na.descripcion} maxlength="120" required /></label
        >
        <Selector
          etiqueta={tc.comun.moneda}
          opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: m }))}
          bind:valor={na.moneda}
        />
        <CampoDinero etiqueta={tc.cuaderno.valor} bind:valor moneda={na.moneda} requerido />
        <label
          >{tc.cuaderno.interes}<input
            type="number"
            min="0"
            max="500"
            step="0.1"
            bind:value={interes}
          /></label
        >
        <label
          >{tc.cuaderno.cuotas}<input
            type="number"
            min="1"
            max="120"
            bind:value={na.cuotas}
            required
          /></label
        >
        <label
          >{tc.cuaderno.cadaDias}<input
            type="number"
            min="1"
            max="365"
            bind:value={na.cadaDias}
            required
          /></label
        >
        <label
          >{tc.cuaderno.primeraCuota}<input type="date" bind:value={na.inicio} required /></label
        >
      </div>
      {#if valor}
        <p class="resultado">
          {tc.cuaderno.aCobrar}: {dinero(Math.round(valor * (1 + (interes ?? 0) / 100)), na.moneda)}
        </p>
      {/if}
      <div class="acciones fin">
        <Boton type="submit" variante="primario" ocupado={acciones.ocupado}
          >{tc.comun.guardar}</Boton
        >
      </div>
    </form>
  </Cajon>
{:else if cajon === 'abono' && abonando}
  {@const a = abonando}
  <Cajon
    titulo={tc.cuaderno.abonar}
    subtitulo={a.descripcion}
    icono="moneda"
    oncerrar={() => (cajon = null)}
  >
    <form
      class="formulario"
      onsubmit={(e) => {
        e.preventDefault();
        if (!abono) return;
        void acciones.hacer(async () => {
          await cuadernoAbonar(a.id, abono ?? 0, fechaAbono, notaAbono.trim() || null);
          cajon = null;
        });
      }}
    >
      <p class="ayuda">{tc.comun.saldo}: {dinero(a.aCobrarMinor - a.pagadoMinor, a.moneda)}</p>
      <div class="campos">
        <CampoDinero etiqueta={tc.comun.monto} bind:valor={abono} moneda={a.moneda} requerido />
        <label>{tc.comun.fecha}<input type="date" bind:value={fechaAbono} required /></label>
        <label>{tc.comun.nota}<input bind:value={notaAbono} maxlength="200" /></label>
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
  .lista ul {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-1);
  }
  .grande {
    font-size: var(--sc-texto-xl);
    font-weight: 700;
    margin: 0 0 var(--sc-espacio-3);
  }
  .cliente {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 0 var(--sc-espacio-2);
    inline-size: 100%;
    padding: var(--sc-espacio-3);
    border: none;
    border-radius: var(--sc-radio-md);
    background: transparent;
    color: var(--m3c-on-surface);
    text-align: start;
    cursor: pointer;
  }
  .cliente:hover {
    background: var(--m3c-surface-container-high);
  }
  .cliente.activo {
    background: var(--sc-tinte);
    color: var(--m3c-on-surface);
  }
  .nombre {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cliente small {
    grid-column: 1 / -1;
    font-size: var(--sc-texto-xs);
    color: var(--m3c-on-surface-variant);
  }
  .cliente small.alerta,
  .vencida {
    color: var(--sc-alerta);
  }
  .encabezado {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--sc-espacio-3);
    margin-bottom: var(--sc-espacio-4);
  }
  .acuerdo {
    display: flex;
    flex-direction: column;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-3);
  }
  .acuerdo.cerrado {
    opacity: 0.7;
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
    background: var(--sc-tinte);
    color: var(--m3c-primary);
  }
  .calendario,
  .abonos {
    list-style: none;
    padding: 0;
    margin: var(--sc-espacio-2) 0;
  }
  .calendario li,
  .abonos li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--sc-espacio-3);
    padding: var(--sc-espacio-1) 0;
    font-size: var(--sc-texto-sm);
  }
  .pagada {
    color: var(--sc-ok);
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
    margin-bottom: var(--sc-espacio-2);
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

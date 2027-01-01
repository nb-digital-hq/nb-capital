<!--
  @component
  Crear o editar una cuenta. Las de tarjeta de crédito piden cupo, corte, pago,
  tasa y cuota de manejo.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { cuentaCrear, cuentaEditar } from '#lib/core/ipc/capital.ts';
  import type { Cuenta, NuevaCuenta } from '#lib/core/ipc/index.ts';
  import { Acciones } from '#lib/core/recurso.svelte.ts';
  import { MONEDAS, monedaBase } from '#lib/core/capital.svelte.ts';
  import { aBp } from '#lib/core/dinero.ts';
  import { tc } from '#lib/i18n/capital/index.ts';
  import { textos } from '#lib/i18n/index.ts';
  import Boton from '#lib/ui/Boton.svelte';
  import CampoDinero from './CampoDinero.svelte';
  import Selector from './Selector.svelte';

  let { cuenta = null, onlisto }: { cuenta?: Cuenta | null; onlisto: () => void } = $props();
  const acciones = new Acciones();
  const TIPOS = [
    'bank',
    'savings',
    'cash',
    'credit_card',
    'digital_wallet',
    'investment',
    'loan'
  ] as const;
  function crear(): NuevaCuenta {
    return cuenta
      ? {
          nombre: cuenta.nombre,
          tipo: cuenta.tipo,
          entidad: cuenta.entidad,
          moneda: cuenta.moneda,
          saldoInicialMinor: cuenta.saldoInicialMinor,
          cupoMinor: cuenta.cupoMinor,
          diaCorte: cuenta.diaCorte,
          diaPago: cuenta.diaPago,
          tasaEaBp: cuenta.tasaEaBp,
          cuotaManejoMinor: cuenta.cuotaManejoMinor,
          ultimosCuatro: cuenta.ultimosCuatro,
          enPatrimonio: cuenta.enPatrimonio
        }
      : {
          nombre: '',
          tipo: 'bank',
          entidad: null,
          moneda: monedaBase(),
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
  let c = $state<NuevaCuenta>(crear());
  let saldo = $state<number | null>(untrack(() => c.saldoInicialMinor));
  let tasa = $state<number | null>(untrack(() => (c.tasaEaBp === null ? null : c.tasaEaBp / 100)));
  const esTarjeta = $derived(c.tipo === 'credit_card');

  function guardar(e: SubmitEvent) {
    e.preventDefault();
    const datos: NuevaCuenta = {
      ...$state.snapshot(c),
      nombre: c.nombre.trim(),
      entidad: c.entidad?.trim() || null,
      saldoInicialMinor: saldo ?? 0,
      tasaEaBp: tasa === null ? null : aBp(tasa),
      ultimosCuatro: c.ultimosCuatro?.trim() || null,
      ...(esTarjeta
        ? {}
        : { cupoMinor: null, diaCorte: null, diaPago: null, cuotaManejoMinor: null })
    };
    void acciones.hacer(async () => {
      if (cuenta) await cuentaEditar(cuenta.id, datos);
      else await cuentaCrear(datos);
      onlisto();
    });
  }
  const dia = (v: number | null) => (v === null ? '' : String(v));
  const leerDia = (t: string) => {
    const n = Number(t);
    return t && n >= 1 && n <= 31 ? n : null;
  };
</script>

<form class="formulario" onsubmit={guardar}>
  <div class="campos">
    <label>{tc.comun.nombre}<input bind:value={c.nombre} maxlength="60" required /></label>
    <Selector
      etiqueta={tc.movimientos.tipo}
      opciones={TIPOS.map((t) => ({ valor: t as string, etiqueta: tc.cuentas.tipos[t] }))}
      bind:valor={c.tipo}
    />
    <Selector
      etiqueta={tc.comun.moneda}
      opciones={MONEDAS.map((m) => ({ valor: m as string, etiqueta: `${m} · ${tc.monedas[m]}` }))}
      bind:valor={c.moneda}
    />
    <label
      >{tc.cuentas.entidad}<input
        value={c.entidad ?? ''}
        oninput={(e) => (c.entidad = e.currentTarget.value)}
        maxlength="60"
      /></label
    >
    <CampoDinero
      etiqueta={tc.cuentas.saldoInicial}
      bind:valor={saldo}
      moneda={c.moneda}
      permitirNegativo
    />
    <label
      >{tc.cuentas.ultimosCuatro}<input
        value={c.ultimosCuatro ?? ''}
        oninput={(e) => (c.ultimosCuatro = e.currentTarget.value)}
        maxlength="4"
        inputmode="numeric"
        pattern="[0-9]{'{4}'}"
      /></label
    >
  </div>
  {#if esTarjeta || c.tipo === 'savings' || c.tipo === 'loan'}
    <div class="campos">
      <label
        >{tc.comun.tasaEa}<input
          type="number"
          min="0"
          max="200"
          step="0.01"
          bind:value={tasa}
        /></label
      >
      {#if esTarjeta}
        <CampoDinero etiqueta={tc.cuentas.cupo} bind:valor={c.cupoMinor} moneda={c.moneda} />
        <label
          >{tc.cuentas.diaCorte}<input
            type="number"
            min="1"
            max="31"
            value={dia(c.diaCorte)}
            oninput={(e) => (c.diaCorte = leerDia(e.currentTarget.value))}
          /></label
        >
        <label
          >{tc.cuentas.diaPago}<input
            type="number"
            min="1"
            max="31"
            value={dia(c.diaPago)}
            oninput={(e) => (c.diaPago = leerDia(e.currentTarget.value))}
          /></label
        >
        <CampoDinero
          etiqueta={tc.cuentas.cuotaManejo}
          bind:valor={c.cuotaManejoMinor}
          moneda={c.moneda}
        />
      {/if}
    </div>
  {/if}
  <label class="check"
    ><input type="checkbox" bind:checked={c.enPatrimonio} />{tc.cuentas.enPatrimonio}</label
  >
  <div class="acciones fin">
    <Boton type="submit" variante="primario" ocupado={acciones.ocupado}>{tc.comun.guardar}</Boton>
  </div>
</form>

<style>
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
  .check {
    display: flex;
    align-items: center;
    gap: var(--sc-espacio-2);
  }
  .fin {
    justify-content: flex-end;
  }
</style>

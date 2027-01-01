<!--
  @component
  Un monto en la moneda dada. Se escribe como la persona quiera (`1.250.000`,
  `1250000`, `45,5`) y se guarda en centésimas.
-->
<script lang="ts">
  import { aMinor, decimales, localeCifras } from '#lib/core/dinero.ts';

  let {
    etiqueta,
    valor = $bindable(),
    moneda,
    requerido = false,
    permitirNegativo = false,
    deshabilitado = false,
    grande = false
  }: {
    etiqueta: string;
    valor: number | null;
    moneda: string;
    requerido?: boolean;
    permitirNegativo?: boolean;
    deshabilitado?: boolean;
    /** El dato principal del formulario: cifra grande y el foco al abrir. */
    grande?: boolean;
  } = $props();

  function mostrar(minor: number | null): string {
    if (minor === null) return '';
    return new Intl.NumberFormat(localeCifras(), {
      minimumFractionDigits: 0,
      useGrouping: 'always',
      maximumFractionDigits: decimales(moneda)
    }).format(minor / 100);
  }
  let texto = $state(mostrar(valor));
  let escribiendo = false;
  $effect(() => {
    const v = valor;
    if (!escribiendo) texto = mostrar(v);
  });
</script>

<label class="campo-dinero" class:grande>
  {etiqueta}
  <input
    type="text"
    inputmode="decimal"
    autocomplete="off"
    placeholder={grande ? '0' : undefined}
    data-foco-inicial={grande ? '' : undefined}
    value={texto}
    required={requerido}
    disabled={deshabilitado}
    oninput={(e) => {
      escribiendo = true;
      texto = e.currentTarget.value;
      const m = aMinor(texto);
      valor = m === null ? null : permitirNegativo ? m : Math.abs(m);
      e.currentTarget.setCustomValidity(requerido && valor === null ? ' ' : '');
    }}
    onblur={() => {
      escribiendo = false;
      texto = mostrar(valor);
    }}
  />
</label>

<style>
  /* Misma separación que `label` en app.css: rótulos alineados con los demás campos. */
  .campo-dinero {
    gap: var(--sc-espacio-2);
  }
  .campo-dinero input {
    font-variant-numeric: tabular-nums;
  }
  .campo-dinero.grande input {
    inline-size: 100%;
    max-inline-size: none;
    padding-block: var(--sc-espacio-3);
    font-size: var(--sc-texto-3xl);
    font-weight: 700;
    text-align: center;
  }
</style>

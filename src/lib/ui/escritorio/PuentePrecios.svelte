<!--
  @component
  Ajustes → NB Hub: el puente de precios con NB SelfCare. Apagado de fábrica;
  al encenderlo NB Capital publica en este equipo el último precio por unidad de
  cada producto del comparador (contrato en docs/architecture/hub.md).
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import * as ipc from '#lib/core/ipc/capital.ts';
  import type { EstadoPuente } from '#lib/bindings/index.ts';
  import { notificar } from '#lib/core/notificaciones.svelte.ts';
  import { textosEscritorio as t } from '#lib/i18n/escritorio/index.ts';

  let estado = $state<EstadoPuente | null>(null);
  let ocupado = $state(false);

  onMount(() => {
    void ipc
      .puentePreciosEstado()
      .then((e) => (estado = e))
      .catch(() => {});
  });

  async function cambiar(activar: boolean) {
    if (ocupado) return;
    ocupado = true;
    try {
      estado = await ipc.puentePreciosFijar(activar);
    } catch {
      notificar.error(t.puente.fallo);
    } finally {
      ocupado = false;
    }
  }
</script>

<section aria-labelledby="titulo-puente">
  <label class="ajuste">
    <span class="rotulo">
      <span id="titulo-puente">{t.puente.titulo}</span>
      <small>
        {t.puente.explicacion}
        <span role="status"
          >{estado?.activo ? t.puente.activo(estado.productos) : t.puente.inactivo}</span
        >
      </small>
    </span>
    <input
      type="checkbox"
      role="switch"
      checked={estado?.activo ?? false}
      disabled={ocupado || estado === null}
      onchange={(ev) => {
        const control = ev.currentTarget;
        const activar = control.checked;
        control.checked = estado?.activo ?? false;
        void cambiar(activar);
      }}
    />
  </label>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-3);
    padding: var(--ns-espacio-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }
  .ajuste {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--ns-espacio-4);
  }
  .rotulo {
    display: flex;
    flex-direction: column;
    gap: var(--ns-espacio-1);
    font-size: var(--ns-texto-md);
    font-weight: 600;
  }
  .rotulo small {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--ns-texto-sm);
    font-weight: 400;
    line-height: 1.5;
  }
  .rotulo small span {
    display: block;
  }
  .ajuste input[type='checkbox'] {
    flex-shrink: 0;
  }
</style>

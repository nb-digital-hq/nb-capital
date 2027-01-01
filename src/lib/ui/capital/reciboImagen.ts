/**
 * Dibuja el recibo de un acuerdo de El Cuaderno como imagen PNG, con los colores
 * del tema vigente, para pegarlo en un chat.
 */

import { dinero } from '#lib/core/dinero.ts';
import type { Acuerdo } from '#lib/core/ipc/index.ts';

export type TextosRecibo = {
  titulo: string;
  de: string;
  para: string;
  total: string;
  pagado: string;
  saldo: string;
  generado: string;
  fecha: string;
};

export async function reciboComoImagen(
  a: Acuerdo,
  remitente: string,
  t: TextosRecibo
): Promise<Blob> {
  const estilo = getComputedStyle(document.documentElement);
  const color = (v: string) => estilo.getPropertyValue(v).trim();
  const escala = 2;
  const ancho = 520;
  const filas: [string, string][] = [
    [t.total, dinero(a.aCobrarMinor, a.moneda, { siempre: true })],
    [t.pagado, dinero(a.pagadoMinor, a.moneda, { siempre: true })],
    [t.saldo, dinero(a.aCobrarMinor - a.pagadoMinor, a.moneda, { siempre: true })]
  ];
  const ultimos = a.abonos.slice(0, 5);
  const alto = 260 + ultimos.length * 26;
  const lienzo = document.createElement('canvas');
  lienzo.width = ancho * escala;
  lienzo.height = alto * escala;
  const c = lienzo.getContext('2d');
  if (!c) throw new Error('canvas');
  c.scale(escala, escala);
  const fuente = estilo.fontFamily || 'sans-serif';
  c.fillStyle = color('--m3c-surface');
  c.fillRect(0, 0, ancho, alto);
  c.fillStyle = color('--m3c-primary');
  c.fillRect(0, 0, ancho, 8);
  c.fillStyle = color('--m3c-on-surface');
  c.font = `700 22px ${fuente}`;
  c.fillText(t.titulo, 28, 48);
  c.font = `400 14px ${fuente}`;
  c.fillStyle = color('--m3c-on-surface-variant');
  c.fillText(`${t.de}: ${remitente}   ·   ${t.para}: ${a.nombreCliente}`, 28, 74);
  c.fillText(`${a.descripcion}   ·   ${t.fecha}`, 28, 96);
  let y = 136;
  for (const [k, v] of filas) {
    c.fillStyle = color('--m3c-on-surface-variant');
    c.font = `400 15px ${fuente}`;
    c.fillText(k, 28, y);
    c.fillStyle = color('--m3c-on-surface');
    c.font = `700 15px ${fuente}`;
    const w = c.measureText(v).width;
    c.fillText(v, ancho - 28 - w, y);
    y += 26;
  }
  c.strokeStyle = color('--m3c-outline-variant');
  c.beginPath();
  c.moveTo(28, y - 10);
  c.lineTo(ancho - 28, y - 10);
  c.stroke();
  y += 12;
  c.font = `400 13px ${fuente}`;
  for (const ab of ultimos) {
    c.fillStyle = color('--m3c-on-surface-variant');
    c.fillText(ab.fecha, 28, y);
    const v = dinero(ab.montoMinor, a.moneda, { siempre: true });
    c.fillStyle = color('--m3c-on-surface');
    c.fillText(v, ancho - 28 - c.measureText(v).width, y);
    y += 26;
  }
  c.fillStyle = color('--m3c-on-surface-variant');
  c.font = `400 11px ${fuente}`;
  c.fillText(t.generado, 28, alto - 18);
  return await new Promise<Blob>((ok, mal) =>
    lienzo.toBlob((b) => (b ? ok(b) : mal(new Error('png'))), 'image/png')
  );
}

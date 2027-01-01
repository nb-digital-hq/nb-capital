/** El recibo de una venta: como texto para un chat o como imagen con el logo del negocio. */
import { dinero } from '#lib/core/dinero.ts';
import type { Negocio, Venta } from '#lib/core/ipc/index.ts';

export type TextosDeRecibo = {
  titulo: string;
  fecha: string;
  metodo: string;
  para: string | null;
  descuento: string;
  total: string;
  gracias: string;
  pie: string;
};

/** «2 × Pan», o solo «Pan». */
export const linea = (l: Venta['lineas'][number]) =>
  l.cantidad === 1 ? l.nombre : `${l.cantidad} × ${l.nombre}`;

export function reciboEnTexto(v: Venta, n: Negocio | null, t: TextosDeRecibo): string {
  return [
    n?.nombre ?? t.titulo,
    n?.contacto,
    t.fecha,
    t.para,
    '',
    ...v.lineas.map(
      (l) => `${linea(l)}: ${dinero(l.cantidad * l.precioMinor, v.moneda, { siempre: true })}`
    ),
    v.descuentoMinor > 0
      ? `${t.descuento}: ${dinero(-v.descuentoMinor, v.moneda, { siempre: true })}`
      : null,
    `${t.total}: ${dinero(v.totalMinor, v.moneda, { siempre: true })} (${t.metodo})`,
    '',
    t.gracias,
    t.pie
  ]
    .filter((x) => x !== null && x !== undefined)
    .join('\n');
}

function recortar(c: CanvasRenderingContext2D, texto: string, ancho: number): string {
  if (c.measureText(texto).width <= ancho) return texto;
  let corto = texto;
  while (corto && c.measureText(`${corto}…`).width > ancho) corto = corto.slice(0, -1);
  return `${corto}…`;
}

async function cargarLogo(datos: string | null | undefined): Promise<HTMLImageElement | null> {
  if (!datos) return null;
  const imagen = new Image();
  imagen.src = datos;
  return imagen.decode().then(
    () => imagen,
    () => null
  );
}

export async function reciboEnImagen(
  v: Venta,
  n: Negocio | null,
  t: TextosDeRecibo
): Promise<Blob> {
  const estilo = getComputedStyle(document.documentElement);
  const color = (x: string) => estilo.getPropertyValue(x).trim();
  const fuente = getComputedStyle(document.body).fontFamily || 'sans-serif';
  const logo = await cargarLogo(n?.logo);
  const [ancho, margen, paso] = [520, 32, 30];
  const filas: [string, string][] = v.lineas.map((l) => [
    linea(l),
    dinero(l.cantidad * l.precioMinor, v.moneda, { siempre: true })
  ]);
  if (v.descuentoMinor > 0)
    filas.push([t.descuento, dinero(-v.descuentoMinor, v.moneda, { siempre: true })]);
  const alto = 292 + filas.length * paso;
  const lienzo = document.createElement('canvas');
  lienzo.width = ancho * 2;
  lienzo.height = alto * 2;
  const c = lienzo.getContext('2d');
  if (!c) throw new Error('canvas');
  c.scale(2, 2);
  const suave = color('--m3c-on-surface-variant');
  const fuerte = color('--m3c-on-surface');
  const escribir = (
    texto: string,
    y: number,
    letra: string,
    tinta: string,
    lado: 'i' | 'd' = 'i',
    x = margen
  ) => {
    c.font = `${letra} ${fuente}`;
    c.fillStyle = tinta;
    c.textAlign = lado === 'd' ? 'right' : 'left';
    c.fillText(
      recortar(c, texto, lado === 'd' ? 180 : ancho - margen - x),
      lado === 'd' ? ancho - margen : x,
      y
    );
  };
  c.fillStyle = color('--m3c-surface');
  c.fillRect(0, 0, ancho, alto);
  c.fillStyle = color('--m3c-primary');
  c.fillRect(0, 0, ancho, 8);

  let x = margen;
  if (logo) {
    const lado = 64;
    const escala = Math.min(lado / logo.width, lado / logo.height);
    c.drawImage(logo, margen, 34, logo.width * escala, logo.height * escala);
    x += lado + 16;
  }
  escribir(n?.nombre ?? t.titulo, 58, '700 24px', fuerte, 'i', x);
  escribir(n?.contacto ?? '', 82, '400 14px', suave, 'i', x);
  escribir([t.fecha, t.para].filter(Boolean).join('   ·   '), 124, '400 14px', suave);

  let y = 164;
  for (const [que, cuanto] of filas) {
    c.font = `400 16px ${fuente}`;
    escribir(recortar(c, que, ancho - margen * 2 - 190), y, '400 16px', fuerte);
    escribir(cuanto, y, '600 16px', fuerte, 'd');
    y += paso;
  }
  c.strokeStyle = color('--m3c-outline-variant');
  c.beginPath();
  c.moveTo(margen, y - 10);
  c.lineTo(ancho - margen, y - 10);
  c.stroke();
  y += 24;
  escribir(`${t.total} · ${t.metodo}`, y, '600 17px', suave);
  escribir(
    dinero(v.totalMinor, v.moneda, { siempre: true }),
    y,
    '750 24px',
    color('--m3c-primary'),
    'd'
  );
  escribir(t.gracias, y + 44, '600 15px', fuerte);
  escribir(t.pie, y + 68, '400 12px', suave);
  return new Promise((ok, mal) =>
    lienzo.toBlob((b) => (b ? ok(b) : mal(new Error('png'))), 'image/png')
  );
}

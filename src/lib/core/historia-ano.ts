/**
 * «Tu año en dinero» como historia. Cada lámina se dibuja en un lienzo vertical: lo que se ve
 * es exactamente lo que se copia. Sin montos mientras no se pidan.
 */
import type { Wrapped } from './ipc/index.ts';

export const ANCHO = 1080;
export const ALTO = 1920;

export interface Barra {
  nombre: string;
  valor: string;
  /** De 0 a 1, respecto a la mayor. */
  parte: number;
}
export interface Lamina {
  rotulo: string;
  grande: string;
  detalle?: string;
  barras?: Barra[];
}
export interface TextosHistoria {
  inicio: string;
  anotaste: (n: number) => string;
  masPeso: string;
  deLoQueSalio: (pct: string) => string;
  lugar: string;
  veces: (n: number) => string;
  guardaste: string;
  sinGuardar: string;
  sinGuardarDetalle: string;
  mesTranquilo: string;
  dia: (d: string) => string;
  logros: string;
  metas: (n: number) => string;
  deudas: (n: number) => string;
  fin: string;
  guardado: string;
  entro: string;
  salio: string;
}
export interface FormatoHistoria {
  monto: (minor: number) => string;
  pct: (bp: number) => string;
  mes: (clave: string) => string;
  dia: (n: number) => string;
}

const parteBp = (parte: number, todo: number) =>
  todo > 0 ? Math.round((parte * 10_000) / todo) : 0;

function categorias(d: Wrapped, t: TextosHistoria, f: FormatoHistoria, montos: boolean): Lamina[] {
  const [primera] = d.topCategorias;
  if (!primera) return [];
  const cifra = (m: number) => (montos ? f.monto(m) : f.pct(parteBp(m, d.gastosMinor)));
  return [
    {
      rotulo: t.masPeso,
      grande: primera.nombre,
      detalle: montos
        ? f.monto(primera.montoMinor)
        : t.deLoQueSalio(f.pct(parteBp(primera.montoMinor, d.gastosMinor))),
      barras: d.topCategorias.slice(0, 5).map((c) => ({
        nombre: c.nombre,
        valor: cifra(c.montoMinor),
        parte: primera.montoMinor > 0 ? c.montoMinor / primera.montoMinor : 0
      }))
    }
  ];
}

function lugares(d: Wrapped, t: TextosHistoria): Lamina[] {
  const [primero] = d.topComercios;
  if (!primero) return [];
  return [
    {
      rotulo: t.lugar,
      grande: primero[0],
      detalle: t.veces(primero[1]),
      barras: d.topComercios.slice(0, 5).map(([nombre, n]) => ({
        nombre,
        valor: t.veces(n),
        parte: primero[1] > 0 ? n / primero[1] : 0
      }))
    }
  ];
}

function ahorro(d: Wrapped, t: TextosHistoria, f: FormatoHistoria, montos: boolean): Lamina {
  if (d.ahorroBp <= 0)
    return { rotulo: t.sinGuardar, grande: String(d.ano), detalle: t.sinGuardarDetalle };
  return {
    rotulo: t.guardaste,
    grande: f.pct(d.ahorroBp),
    detalle: montos ? f.monto(d.ingresosMinor - d.gastosMinor) : undefined
  };
}

function logros(d: Wrapped, t: TextosHistoria): Lamina[] {
  const partes = [
    d.metasLogradas ? t.metas(d.metasLogradas) : '',
    d.deudasLiquidadas ? t.deudas(d.deudasLiquidadas) : ''
  ].filter(Boolean);
  const [grande, detalle] = partes;
  return grande ? [{ rotulo: t.logros, grande, detalle }] : [];
}

function final(d: Wrapped, t: TextosHistoria, f: FormatoHistoria, montos: boolean): Lamina {
  const [cat] = d.topCategorias;
  const [lugar] = d.topComercios;
  const barras: Barra[] = [];
  if (montos)
    barras.push(
      { nombre: t.entro, valor: f.monto(d.ingresosMinor), parte: 0 },
      { nombre: t.salio, valor: f.monto(d.gastosMinor), parte: 0 }
    );
  if (d.ahorroBp > 0) barras.push({ nombre: t.guardado, valor: f.pct(d.ahorroBp), parte: 0 });
  if (cat) barras.push({ nombre: t.masPeso, valor: cat.nombre, parte: 0 });
  if (lugar) barras.push({ nombre: t.lugar, valor: lugar[0], parte: 0 });
  return { rotulo: t.fin, grande: String(d.ano), barras };
}

export function laminas(
  d: Wrapped,
  t: TextosHistoria,
  f: FormatoHistoria,
  montos: boolean
): Lamina[] {
  const mes: Lamina[] = d.mesMasAhorrador
    ? [
        {
          rotulo: t.mesTranquilo,
          grande: f.mes(d.mesMasAhorrador),
          detalle:
            d.diaFavoritoParaGastar === null ? undefined : t.dia(f.dia(d.diaFavoritoParaGastar))
        }
      ]
    : [];
  return [
    { rotulo: t.inicio, grande: String(d.ano), detalle: t.anotaste(d.movimientos) },
    ...categorias(d, t, f, montos),
    ...lugares(d, t),
    ahorro(d, t, f, montos),
    ...mes,
    ...logros(d, t),
    final(d, t, f, montos)
  ];
}

export interface Paleta {
  fondo: string;
  tinta: string;
  acento: string;
  suave: string;
  fuente: string;
}

/** Parte un texto en renglones que quepan, con tres como mucho. */
function renglones(c: CanvasRenderingContext2D, texto: string, ancho: number): string[] {
  const salida: string[] = [];
  let actual = '';
  for (const palabra of texto.split(' ')) {
    const junto = actual ? `${actual} ${palabra}` : palabra;
    if (actual && c.measureText(junto).width > ancho) {
      salida.push(actual);
      actual = palabra;
    } else actual = junto;
  }
  if (actual) salida.push(actual);
  return salida.slice(0, 3);
}

function recortado(c: CanvasRenderingContext2D, texto: string, ancho: number): string {
  let t = texto;
  while (t.length > 1 && c.measureText(t).width > ancho) t = `${t.slice(0, -2).trimEnd()}…`;
  return t;
}

const suavizar = (x: number) => 1 - (1 - Math.max(0, Math.min(1, x))) ** 3;

function fondo(c: CanvasRenderingContext2D, p: Paleta, n: number, a: number) {
  c.fillStyle = p.fondo;
  c.fillRect(0, 0, ANCHO, ALTO);
  c.fillStyle = p.suave;
  // Tres círculos que cambian de sitio con cada lámina.
  const lugares = [
    [
      [930, 300, 430],
      [90, 1640, 360],
      [860, 1500, 120]
    ],
    [
      [110, 240, 380],
      [1010, 1700, 460],
      [880, 330, 110]
    ],
    [
      [540, 1880, 620],
      [980, 180, 240],
      [120, 420, 130]
    ]
  ][n % 3] as [number, number, number][];
  for (const [x, y, r] of lugares) {
    c.beginPath();
    c.arc(x, y, r * (0.85 + 0.15 * a), 0, Math.PI * 2);
    c.fill();
  }
}

function barras(c: CanvasRenderingContext2D, lista: Barra[], p: Paleta, y0: number, a: number) {
  let y = y0;
  for (const [i, b] of lista.entries()) {
    const aparece = suavizar(a * 1.8 - 0.25 - i * 0.12);
    c.globalAlpha = aparece;
    c.fillStyle = p.tinta;
    c.font = `600 42px ${p.fuente}`;
    c.textAlign = 'right';
    const valor = recortado(c, b.valor, 460);
    const anchoValor = c.measureText(valor).width;
    c.fillText(valor, ANCHO - 96, y);
    c.textAlign = 'left';
    c.font = `500 42px ${p.fuente}`;
    c.fillText(recortado(c, b.nombre, ANCHO - 192 - anchoValor - 40), 96, y);
    if (b.parte > 0) {
      c.fillStyle = p.acento;
      c.beginPath();
      c.roundRect(96, y + 26, Math.max(18, (ANCHO - 192) * b.parte * aparece), 18, 9);
      c.fill();
    }
    y += b.parte > 0 ? 124 : 100;
  }
  c.globalAlpha = 1;
}

/** Dibuja una lámina; `avance` va de 0 a 1 mientras entra. */
export function dibujar(
  c: CanvasRenderingContext2D,
  l: Lamina,
  p: Paleta,
  n: number,
  avance: number,
  firma: string
): void {
  const a = suavizar(avance);
  fondo(c, p, n, a);
  c.textAlign = 'left';
  c.textBaseline = 'alphabetic';
  c.globalAlpha = a;
  const sube = (1 - a) * 60;
  let y = (l.barras ? 520 : 760) + sube;
  c.fillStyle = p.tinta;
  c.font = `600 52px ${p.fuente}`;
  for (const r of renglones(c, l.rotulo, ANCHO - 192)) {
    c.fillText(r, 96, y);
    y += 66;
  }
  let cuerpo = l.grande.length <= 6 ? 260 : 150;
  c.font = `800 ${cuerpo}px ${p.fuente}`;
  while (cuerpo > 84 && l.grande.split(' ').some((w) => c.measureText(w).width > ANCHO - 192)) {
    cuerpo -= 8;
    c.font = `800 ${cuerpo}px ${p.fuente}`;
  }
  c.fillStyle = p.acento;
  y += cuerpo * 0.86;
  for (const r of renglones(c, l.grande, ANCHO - 192)) {
    c.fillText(recortado(c, r, ANCHO - 192), 96, y);
    y += cuerpo * 1.04;
  }
  c.fillStyle = p.tinta;
  if (l.detalle) {
    c.font = `600 52px ${p.fuente}`;
    y -= cuerpo * 0.3;
    for (const r of renglones(c, l.detalle, ANCHO - 192)) {
      c.fillText(r, 96, y);
      y += 66;
    }
    y += cuerpo * 0.3;
  }
  c.globalAlpha = 1;
  if (l.barras) barras(c, l.barras, p, y + 40, avance);
  c.fillStyle = p.tinta;
  c.font = `600 36px ${p.fuente}`;
  c.fillText(firma, 96, ALTO - 110);
}

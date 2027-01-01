/**
 * Dinero en la interfaz. El runtime guarda todo monto en centésimas (`*_minor`) y
 * toda tasa en puntos básicos (`*_bp`); aquí se convierte para leer y escribir.
 */
import { localeActual } from '#lib/i18n/index.ts';
import { montos } from './privacidad.svelte.ts';
import { resumen } from './resumen.svelte';

const SIN_DECIMALES = new Set(['COP', 'CLP', 'PYG', 'JPY', 'KRW', 'VND', 'ISK', 'UGX']);

/**
 * Las cifras se escriben como en el país de la persona, no como en su idioma: en
 * Colombia «$ 1.250.000», en México «$1,250,000» y en España «1.250.000 $».
 */
export function localeCifras(): string {
  const idioma = localeActual();
  const pais = resumen.datos?.perfil?.pais ?? '';
  return /^[A-Z]{2}$/.test(pais) ? `${idioma.slice(0, 2)}-${pais}` : idioma;
}

/** Decimales que se muestran de una moneda. */
export function decimales(moneda: string): number {
  return SIN_DECIMALES.has(moneda) ? 0 : 2;
}

const cache = new Map<string, Intl.NumberFormat>();

/**
 * La moneda principal se escribe con su símbolo corto («$»); las demás, con el
 * completo («US$»), para que dólares y pesos nunca se confundan en la misma vista.
 */
function principal(): string {
  return resumen.datos?.perfil?.moneda ?? 'COP';
}
function formateador(moneda: string, compacto: boolean, locale: string): Intl.NumberFormat {
  const corto = moneda === principal();
  const clave = `${locale}|${moneda}|${compacto}|${corto}`;
  let f = cache.get(clave);
  if (!f) {
    f = new Intl.NumberFormat(locale, {
      style: 'currency',
      currency: moneda,
      currencyDisplay: corto ? 'narrowSymbol' : 'symbol',
      notation: compacto ? 'compact' : 'standard',
      // En español Intl no agrupa las cifras de cuatro dígitos («1400»); en una app
      // de dinero «1.400» junto a «39.350.000» se lee mejor y es lo habitual.
      useGrouping: 'always',
      minimumFractionDigits: compacto ? 0 : decimales(moneda),
      maximumFractionDigits: compacto ? 1 : decimales(moneda)
    });
    cache.set(clave, f);
  }
  return f;
}

/** Lo que se ve en lugar de una cifra cuando los montos están ocultos. */
export const OCULTO = '••••';

/** Una cifra estimada, sin céntimos: darlos sería fingir una precisión que no tiene. */
export const estimado = (minor: number): number => Math.round(minor / 100) * 100;

/** Una cifra lejana, con cuatro cifras significativas: «alrededor de 154.600.000». */
export function aproximado(minor: number): number {
  let paso = 100;
  while (Math.abs(minor) / paso >= 10_000) paso *= 10;
  return Math.round(minor / paso) * paso;
}

/**
 * `125000000` en COP → `$ 1.250.000`. Con los montos ocultos, `••••`, salvo con `siempre`:
 * un recibo o el precio de un artículo son para enseñarlos.
 */
export function dinero(
  minor: number | null | undefined,
  moneda: string,
  opciones: { compacto?: boolean; signo?: boolean; locale?: string; siempre?: boolean } = {}
): string {
  if (minor === null || minor === undefined || !Number.isFinite(minor)) return '—';
  if (montos.ocultos && !opciones.siempre) return OCULTO;
  const locale = opciones.locale ?? localeCifras();
  const compacto = opciones.compacto ?? false;
  let texto = formateador(moneda, compacto, locale).format(minor / 100);
  // Intl escribe «$ 572.000» y «$572 k» en el mismo país: la forma corta copia el espacio de la larga.
  if (compacto && /^\D*\s\d/.test(formateador(moneda, false, locale).format(1)))
    texto = texto.replace(/^([^\d\s]+)(?=\d)/, '$1\u00a0');
  return opciones.signo && minor > 0 ? `+${texto}` : texto;
}

/**
 * Dónde empieza la parte decimal, o -1. Con punto y coma a la vez manda el último;
 * con un solo separador, es decimal si aparece una vez y le siguen 1 o 2 cifras
 * (`45,5`), y de miles en otro caso (`1.250.000`).
 */
function posicionDecimal(limpio: string): number {
  const ultimoPunto = limpio.lastIndexOf('.');
  const ultimaComa = limpio.lastIndexOf(',');
  if (ultimoPunto >= 0 && ultimaComa >= 0) return Math.max(ultimoPunto, ultimaComa);
  const i = Math.max(ultimoPunto, ultimaComa);
  if (i < 0) return -1;
  const unaVez = limpio.split(limpio[i] ?? '').length === 2;
  return unaVez && limpio.length - i - 1 <= 2 ? i : -1;
}

/** Lo que la persona escribe (`1.250.000`, `1,250.50`, `45,5`) → centésimas, o `null`. */
export function aMinor(texto: string | number): number | null {
  if (typeof texto === 'number') return Number.isFinite(texto) ? Math.round(texto * 100) : null;
  const limpio = texto.replace(/[^\d.,-]/g, '');
  if (!/\d/.test(limpio)) return null;
  const decimal = posicionDecimal(limpio);
  const entero = (decimal >= 0 ? limpio.slice(0, decimal) : limpio).replace(/\D/g, '');
  const frac = (decimal >= 0 ? limpio.slice(decimal + 1).replace(/\D/g, '') : '')
    .slice(0, 2)
    .padEnd(2, '0');
  const n = Number(`${entero || '0'}${frac}`);
  if (!Number.isSafeInteger(n)) return null;
  return limpio.startsWith('-') ? -n : n;
}

/** Centésimas → número para un `<input type="number">`. */
export function deMinor(minor: number | null | undefined): number | null {
  return minor === null || minor === undefined ? null : minor / 100;
}

/**
 * Un precio por unidad en texto decimal exacto (`"0.0000098"`) → `US$ 0,0000098`.
 * Muestra los decimales que tenga, hasta ocho: una cripto vale fracciones de centavo
 * y redondearla a la moneda la dejaría en cero. El texto pasa tal cual a `Intl`,
 * que lo lee como decimal exacto. Un precio calculado (el costo promedio) trae los
 * ocho decimales de la división: con `calculado`, desde una unidad se redondea como
 * dinero y solo por debajo conserva las cifras que lo distinguen de cero.
 */
export function precioUnitario(
  texto: string | null | undefined,
  moneda: string,
  calculado = false
): string {
  if (texto === null || texto === undefined || texto === '') return '—';
  if (calculado && montos.ocultos) return OCULTO;
  const comoDinero = calculado && Math.abs(Number(texto)) >= 1;
  return new Intl.NumberFormat(localeCifras(), {
    style: 'currency',
    currency: moneda,
    currencyDisplay: moneda === principal() ? 'narrowSymbol' : 'symbol',
    useGrouping: 'always',
    minimumFractionDigits: decimales(moneda),
    maximumFractionDigits: comoDinero ? decimales(moneda) : 8
  }).format(texto as Intl.StringNumericLiteral);
}

/** Unidades en texto decimal exacto (`"1000000.5"`) → `1.000.000,5`. */
export function unidades(texto: string): string {
  if (montos.ocultos) return OCULTO;
  return new Intl.NumberFormat(localeCifras(), {
    useGrouping: 'always',
    maximumFractionDigits: 8
  }).format(texto as Intl.StringNumericLiteral);
}

/**
 * Lo que da un `<input type="number">` → texto decimal para el runtime, que lo
 * guarda en decimal fijo. La representación más corta de un `number` es la cifra
 * que se escribió, así que no se pierde nada; `''` si no hay número.
 */
export function aDecimal(n: number | null | undefined): string {
  return n === null || n === undefined || !Number.isFinite(n) ? '' : String(n);
}

/** Una cifra ya escrita con su signo: `18,5 %` en español; `18.5%` en inglés y portugués. */
export const enPorciento = (cifra: string | number, locale: string = localeActual()): string =>
  `${cifra}${locale.startsWith('es') ? '\u00a0' : ''}%`;

/** Puntos básicos → `18,5 %`, igual que en el móvil. */
export function porcentaje(
  bp: number | null | undefined,
  decimalesMax = 2,
  locale?: string
): string {
  if (bp === null || bp === undefined || !Number.isFinite(bp)) return '—';
  const cifra = new Intl.NumberFormat(locale ?? localeCifras(), {
    maximumFractionDigits: decimalesMax
  }).format(bp / 100);
  return enPorciento(cifra, locale);
}

/** `18.5` (por ciento) → `1850` puntos básicos. */
export function aBp(porCiento: number | null | undefined): number {
  return porCiento === null || porCiento === undefined || !Number.isFinite(porCiento)
    ? 0
    : Math.round(porCiento * 100);
}

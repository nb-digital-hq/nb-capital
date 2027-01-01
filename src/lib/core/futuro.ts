/**
 * El motor de «Tu futuro»: parte de lo que la persona tiene, gana, gasta y debe hoy, y
 * lleva la cuenta mes a mes con las decisiones que suelte encima.
 *
 * Es puro y solo trabaja con enteros en unidades menores. NB Capital Mobile tiene el mismo
 * motor en Dart, y los dos se comprueban con `futuro.vectores.json`: con los mismos
 * datos, el teléfono y el PC enseñan el mismo futuro.
 *
 * No adivina: todo va en dinero de hoy, sin inflación ni aumentos, salvo que la persona
 * cambie los supuestos. La franja sale de cuánto han variado sus propios meses.
 */
export interface DeudaFutura {
  readonly id: number;
  readonly nombre: string;
  readonly saldo: number;
  /** Tasa efectiva anual, en puntos básicos. */
  readonly tasaBp: number;
  readonly cuota: number;
}

/** El punto de partida. Los montos, en unidades menores de la moneda del perfil. */
export interface Partida {
  /** Dinero disponible menos lo que se debe en tarjetas. */
  readonly aMano: number;
  readonly ingreso: number;
  /** Lo que se gasta en un mes normal, sin las cuotas de las deudas. */
  readonly gasto: number;
  /** Cuánto se aparta un mes cualquiera del mes normal. */
  readonly variacion: number;
  readonly deudas: readonly DeudaFutura[];
  /** Lo que rinde al año el dinero que sobra, en puntos básicos. */
  readonly rendimientoBp: number;
}

interface Comun {
  readonly id: string;
  /** Mes en que ocurre: 1 es el que viene. */
  readonly mes: number;
}
export type Decision = Comun &
  (
    | {
        readonly tipo: 'compra';
        readonly precio: number;
        readonly inicial: number;
        readonly tasaBp: number;
        readonly plazo: number;
        /** Lo que cuesta mantenerlo cada mes: seguro, gasolina, administración. */
        readonly mensual: number;
      }
    | { readonly tipo: 'trabajo'; readonly ingreso: number }
    | { readonly tipo: 'pausa'; readonly meses: number; readonly parteBp: number }
    | {
        readonly tipo: 'gasto';
        readonly unico: number;
        readonly mensual: number;
        /** Cuántos meses dura; 0, para siempre. */
        readonly meses: number;
      }
    | { readonly tipo: 'recorte'; readonly mensual: number }
    | {
        readonly tipo: 'abono';
        readonly deuda: number;
        readonly unico: number;
        readonly mensual: number;
      }
  );
export type TipoDecision = Decision['tipo'];

export interface PuntoFuturo {
  readonly mes: number;
  readonly aMano: number;
  readonly deuda: number;
  readonly bajo: number;
  readonly alto: number;
  readonly entra: number;
  readonly sale: number;
}
export type Hito =
  | { readonly tipo: 'deudaPagada'; readonly mes: number; readonly nombre: string }
  | { readonly tipo: 'sinDeudas'; readonly mes: number }
  | { readonly tipo: 'faltaDinero'; readonly mes: number }
  | { readonly tipo: 'seRecupera'; readonly mes: number };

export interface Futuro {
  /** El primero, el mes 0, es hoy. */
  readonly puntos: readonly PuntoFuturo[];
  readonly hitos: readonly Hito[];
  /** El punto más bajo del recorrido. */
  readonly minimo: PuntoFuturo;
  /** Intereses que se pagan en todo el recorrido. */
  readonly intereses: number;
  /** Deudas cuya cuota no alcanza ni para el interés. */
  readonly noBajan: readonly string[];
}

export const MESES_MAXIMOS = 360;
/** Ocho de cada diez veces, si los meses varían como hasta ahora. */
const OCHO_DE_DIEZ = 1.2816;

/** La tasa de un mes equivalente a una efectiva anual en puntos básicos. */
export const tasaMensual = (bp: number): number => (1 + bp / 10_000) ** (1 / 12) - 1;

/** Redondeo al entero más cercano, con la mitad hacia fuera del cero: igual que en Dart. */
const entero = (x: number): number => Math.sign(x) * Math.round(Math.abs(x)) || 0;

/** La cuota fija que paga `monto` en `plazo` meses. */
export function cuotaFija(monto: number, tasaBp: number, plazo: number): number {
  if (monto <= 0 || plazo <= 0) return 0;
  const i = tasaMensual(tasaBp);
  if (i === 0) return Math.ceil(monto / plazo);
  return Math.ceil((monto * i) / (1 - (1 + i) ** -plazo));
}

interface Viva {
  readonly clave: string;
  readonly nombre: string;
  readonly tasa: number;
  readonly cuota: number;
  saldo: number;
}

/** Lo que se gana en el mes `k`, con cambios de trabajo y pausas. */
function ingresoDe(p: Partida, decisiones: readonly Decision[], k: number): number {
  let ingreso = p.ingreso;
  for (const d of decisiones) if (d.tipo === 'trabajo' && k >= d.mes) ingreso = d.ingreso;
  for (const d of decisiones)
    if (d.tipo === 'pausa' && k >= d.mes && k < d.mes + d.meses)
      ingreso = entero((ingreso * d.parteBp) / 10_000);
  return ingreso;
}

/** Lo que una decisión ya empezada suma al gasto de cada mes y lo que cuesta una sola vez. */
function pesoDe(d: Decision, k: number): { mensual: number; unico: number } {
  const estrena = k === d.mes;
  if (d.tipo === 'recorte') return { mensual: -d.mensual, unico: 0 };
  if (d.tipo === 'compra') return { mensual: d.mensual, unico: estrena ? d.inicial : 0 };
  if (d.tipo !== 'gasto') return { mensual: 0, unico: 0 };
  const sigue = d.meses === 0 || k < d.mes + d.meses;
  return { mensual: sigue ? d.mensual : 0, unico: estrena ? d.unico : 0 };
}

/** Lo que se gasta en el mes `k`, sin las cuotas de las deudas. */
function gastoDe(p: Partida, decisiones: readonly Decision[], k: number): number {
  const pesos = decisiones.filter((d) => k >= d.mes).map((d) => pesoDe(d, k));
  const mensual = pesos.reduce((s, x) => s + x.mensual, p.gasto);
  return Math.max(0, mensual) + pesos.reduce((s, x) => s + x.unico, 0);
}

/** Paga las deudas del mes. Devuelve lo que salió y cuánto fue interés. */
function pagar(vivas: Viva[], decisiones: readonly Decision[], k: number): [number, number] {
  let [salio, interes] = [0, 0];
  for (const v of vivas) {
    if (v.saldo <= 0) continue;
    const i = entero(v.saldo * v.tasa);
    let pago = v.cuota;
    for (const d of decisiones) {
      if (d.tipo !== 'abono' || `d${d.deuda}` !== v.clave || k < d.mes) continue;
      pago += d.mensual + (k === d.mes ? d.unico : 0);
    }
    pago = Math.min(pago, v.saldo + i);
    v.saldo += i - pago;
    salio += pago;
    interes += i;
  }
  return [salio, interes];
}

const debe = (vivas: readonly Viva[]): number => vivas.reduce((s, v) => s + v.saldo, 0);

/** Las deudas que nacen este mes, por lo que se compra a plazos. */
function nacen(decisiones: readonly Decision[], k: number): Viva[] {
  return decisiones.flatMap((d) => {
    if (d.tipo !== 'compra' || d.mes !== k || d.precio <= d.inicial) return [];
    const saldo = d.precio - d.inicial;
    const cuota = cuotaFija(saldo, d.tasaBp, d.plazo);
    return [{ clave: d.id, nombre: '', tasa: tasaMensual(d.tasaBp), cuota, saldo }];
  });
}

/** Lo que merece una marca en la línea al pasar del mes `k - 1` al `k`. */
function marcas(k: number, abiertas: readonly Viva[], antes: number, ahora: number): Hito[] {
  const pagadas = abiertas.filter((v) => v.saldo <= 0);
  const hitos: Hito[] = pagadas
    .filter((v) => v.nombre)
    .map((v) => ({ tipo: 'deudaPagada', mes: k, nombre: v.nombre }));
  if (abiertas.length > 0 && pagadas.length === abiertas.length)
    hitos.push({ tipo: 'sinDeudas', mes: k });
  if (antes >= 0 && ahora < 0) hitos.push({ tipo: 'faltaDinero', mes: k });
  if (antes < 0 && ahora >= 0) hitos.push({ tipo: 'seRecupera', mes: k });
  return hitos;
}

/** Lleva la cuenta de `meses` meses. Las decisiones pueden venir en cualquier orden. */
export function proyectar(p: Partida, sueltas: readonly Decision[], meses: number): Futuro {
  const n = Math.min(MESES_MAXIMOS, Math.max(1, Math.trunc(meses)));
  const decisiones = [...sueltas].sort((a, b) => a.mes - b.mes || (a.id < b.id ? -1 : 1));
  const vivas: Viva[] = p.deudas.map((d) => ({
    clave: `d${d.id}`,
    nombre: d.nombre,
    tasa: tasaMensual(d.tasaBp),
    cuota: d.cuota,
    saldo: d.saldo
  }));
  const noBajan = vivas
    .filter((v) => v.saldo > 0 && v.cuota <= entero(v.saldo * v.tasa))
    .map((v) => v.nombre);
  const rinde = tasaMensual(p.rendimientoBp);
  const hitos: Hito[] = [];
  const inicio: PuntoFuturo = {
    mes: 0,
    aMano: p.aMano,
    deuda: debe(vivas),
    bajo: p.aMano,
    alto: p.aMano,
    entra: 0,
    sale: 0
  };
  const puntos = [inicio];
  let [aMano, intereses, minimo] = [p.aMano, 0, inicio];

  for (let k = 1; k <= n; k++) {
    vivas.push(...nacen(decisiones, k));
    const [antes, abiertas] = [aMano, vivas.filter((v) => v.saldo > 0)];
    const [pagado, interes] = pagar(vivas, decisiones, k);
    const entra = ingresoDe(p, decisiones, k) + (aMano > 0 ? entero(aMano * rinde) : 0);
    const sale = gastoDe(p, decisiones, k) + pagado;
    aMano += entra - sale;
    intereses += interes;

    hitos.push(...marcas(k, abiertas, antes, aMano));

    const margen = entero(p.variacion * OCHO_DE_DIEZ * Math.sqrt(k));
    const punto = {
      mes: k,
      aMano,
      deuda: debe(vivas),
      bajo: aMano - margen,
      alto: aMano + margen,
      entra,
      sale
    };
    puntos.push(punto);
    if (aMano < minimo.aMano) minimo = punto;
  }
  return { puntos, hitos, minimo, intereses, noBajan };
}

/** Algo que entra o sale un día concreto. */
export interface EventoDia {
  /** `AAAA-MM-DD`. */
  readonly fecha: string;
  readonly nombre: string;
  readonly tipo: 'ingreso' | 'suscripcion' | 'deuda' | 'tarjeta' | 'cobro' | 'cdt';
  /** Positivo si entra. */
  readonly monto: number;
}
export interface DiaFuturo {
  readonly fecha: string;
  readonly saldo: number;
  readonly eventos: readonly EventoDia[];
}
export interface Cerca {
  readonly dias: readonly DiaFuturo[];
  /** El primer día en que no alcanza, y lo que más pesó desde el último ingreso. */
  readonly corto: { readonly dia: DiaFuturo; readonly causas: readonly EventoDia[] } | null;
  readonly minimo: DiaFuturo;
}

/** Lo de cada día, primero lo que entra. Lo atrasado sigue pendiente: cuenta hoy. */
function agrupar(eventos: readonly EventoDia[], hoy: string): Map<string, EventoDia[]> {
  const porDia = new Map<string, EventoDia[]>();
  for (const e of eventos.toSorted((a, b) => b.monto - a.monto || (a.nombre < b.nombre ? -1 : 1))) {
    const dia = e.fecha > hoy ? e.fecha : hoy;
    porDia.set(dia, [...(porDia.get(dia) ?? []), e]);
  }
  return porDia;
}

/**
 * Día a día desde `fechas[0]`, que es hoy. `diario` es lo que se va cada día en gastos
 * corrientes; hoy no se descuenta, porque lo de hoy ya está en el saldo.
 */
export function cerca(
  saldoHoy: number,
  diario: number,
  fechas: readonly string[],
  eventos: readonly EventoDia[]
): Cerca {
  const porDia = agrupar(eventos, fechas[0] ?? '');
  const dias: DiaFuturo[] = [];
  let saldo = saldoHoy;
  let corto: Cerca['corto'] = null;
  let desdeIngreso: EventoDia[] = [];
  for (const [i, fecha] of fechas.entries()) {
    const suyos = porDia.get(fecha) ?? [];
    if (i > 0) saldo -= diario;
    for (const e of suyos) {
      saldo += e.monto;
      desdeIngreso = e.monto > 0 ? [] : [...desdeIngreso, e];
    }
    const dia = { fecha, saldo, eventos: suyos };
    dias.push(dia);
    if (saldo < 0 && corto === null)
      corto = { dia, causas: desdeIngreso.toSorted((a, b) => a.monto - b.monto).slice(0, 3) };
  }
  const primero = dias[0] ?? { fecha: '', saldo: saldoHoy, eventos: [] };
  return { dias, corto, minimo: dias.reduce((m, d) => (d.saldo < m.saldo ? d : m), primero) };
}

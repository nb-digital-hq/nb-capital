/**
 * Etiquetas humanas y formato de los campos que aparecen en «Por revisar».
 *
 * Los nombres de columna del esquema compartido con NB Capital Mobile nunca se
 * enseñan tal cual: cada uno tiene su rótulo en español, inglés y portugués.
 * Los campos técnicos (identificadores, marcas de tiempo internas, JSON) no se
 * muestran: no ayudan a decidir qué versión conservar.
 */
import { enPorciento } from '#lib/core/dinero.ts';
import { tc } from './capital/index.ts';
import { textosExperiencias as x } from './experiencias/index.ts';
import { idioma } from './idioma.svelte';

type Rotulos = Record<string, readonly [es: string, en: string, pt: string]>;

/* check-i18n: diccionario trilingüe; cada fila lleva sus tres idiomas. */
const ROTULOS: Rotulos = {
  achieved_at: ['Lograda el', 'Achieved on', 'Conquistada em'],
  acquired_on: ['Adquirido el', 'Acquired on', 'Adquirido em'],
  amount_minor: ['Monto', 'Amount', 'Valor'],
  annual_rate_bp: ['Tasa efectiva anual', 'Annual effective rate', 'Taxa efetiva anual'],
  archived: ['Archivado', 'Archived', 'Arquivado'],
  as_of: ['Fecha de la tasa', 'Rate date', 'Data da taxa'],
  auto_renew: ['Renovación automática', 'Automatic renewal', 'Renovação automática'],
  balance_minor: ['Saldo', 'Balance', 'Saldo'],
  barcode: ['Código de barras', 'Barcode', 'Código de barras'],
  base: ['Moneda base', 'Base currency', 'Moeda base'],
  base_currency: ['Moneda principal', 'Main currency', 'Moeda principal'],
  bought_at: ['Comprado el', 'Bought on', 'Comprado em'],
  brand: ['Marca', 'Brand', 'Marca'],
  cadence: ['Ritmo de aportes', 'Contribution cadence', 'Ritmo de aportes'],
  cancelled_on: ['Cancelada el', 'Cancelled on', 'Cancelada em'],
  closed_at: ['Cerrado el', 'Closed on', 'Fechado em'],
  country_code: ['País', 'Country', 'País'],
  credit_limit_minor: ['Cupo', 'Credit limit', 'Limite'],
  currency: ['Moneda', 'Currency', 'Moeda'],
  cycle: ['Ciclo de cobro', 'Billing cycle', 'Ciclo de cobrança'],
  deadline_on: ['Fecha límite', 'Deadline', 'Prazo'],
  description: ['Descripción', 'Description', 'Descrição'],
  discarded_at: ['Descartado el', 'Discarded on', 'Descartado em'],
  discreet_notifications: ['Avisos discretos', 'Discreet notifications', 'Avisos discretos'],
  done_at: ['Hecho el', 'Done on', 'Feito em'],
  due_day: ['Día de pago', 'Payment day', 'Dia de vencimento'],
  due_on: ['Vence el', 'Due on', 'Vence em'],
  emergency_months_goal: [
    'Meses de fondo de emergencia',
    'Emergency fund months',
    'Meses de reserva de emergência'
  ],
  extra_minor: ['Abono extra a capital', 'Extra toward principal', 'Amortização extra'],
  fee_minor: ['Comisión', 'Fee', 'Taxa'],
  frequency_days: ['Cada cuántos días', 'Every how many days', 'A cada quantos dias'],
  handling_fee_minor: ['Cuota de manejo', 'Card fee', 'Anuidade'],
  icon: ['Icono', 'Icon', 'Ícone'],
  include_in_net_worth: ['En el patrimonio', 'In net worth', 'No patrimônio'],
  installments: ['Cuotas', 'Installments', 'Parcelas'],
  institution: ['Entidad', 'Institution', 'Instituição'],
  interest_bp: ['Interés', 'Interest', 'Juros'],
  interest_minor: ['Intereses', 'Interest', 'Juros'],
  is_me: ['Eres tú', 'It is you', 'É você'],
  kind: ['Tipo', 'Type', 'Tipo'],
  last_four: ['Últimos cuatro dígitos', 'Last four digits', 'Últimos quatro dígitos'],
  last_price_e8: ['Último precio', 'Last price', 'Último preço'],
  last_price_at: ['Precio del', 'Price as of', 'Preço de'],
  lender: ['Acreedor', 'Lender', 'Credor'],
  merchant: ['Comercio', 'Merchant', 'Estabelecimento'],
  min_payment_minor: ['Cuota mínima', 'Minimum payment', 'Parcela mínima'],
  mode: ['Modo', 'Mode', 'Modo'],
  monthly_target_minor: ['Asignación mensual', 'Monthly allocation', 'Valor mensal'],
  name: ['Nombre', 'Name', 'Nome'],
  need_level: ['Necesidad', 'Need', 'Necessidade'],
  next_charge_on: ['Próximo cobro', 'Next charge', 'Próxima cobrança'],
  note: ['Nota', 'Note', 'Nota'],
  notes: ['Notas', 'Notes', 'Notas'],
  observed_on: ['Fecha del precio', 'Price date', 'Data do preço'],
  occurred_on: ['Fecha', 'Date', 'Data'],
  opened_on: ['Apertura', 'Opened', 'Aplicação'],
  opening_balance_minor: ['Saldo inicial', 'Opening balance', 'Saldo inicial'],
  paid_on: ['Pagado el', 'Paid on', 'Pago em'],
  pending: ['Pendiente en el banco', 'Pending at the bank', 'Pendente no banco'],
  phone: ['Teléfono', 'Phone', 'Telefone'],
  price_e8: ['Precio', 'Price', 'Preço'],
  price_minor: ['Precio', 'Price', 'Preço'],
  principal_minor: ['Capital', 'Principal', 'Capital'],
  priority: ['Prioridad', 'Priority', 'Prioridade'],
  quantity_e8: ['Cantidad', 'Quantity', 'Quantidade'],
  quote_online: ['Precio en línea', 'Online price', 'Preço on-line'],
  rate: ['Tasa', 'Rate', 'Taxa'],
  reason: ['Motivo', 'Reason', 'Motivo'],
  remind_days_before: ['Avisar días antes', 'Notify days before', 'Avisar dias antes'],
  rented: ['En arriendo', 'Rented out', 'Alugado'],
  rollover: ['Acumula lo que sobra', 'Rolls over', 'Acumula o que sobra'],
  share_minor: ['Parte', 'Share', 'Parte'],
  side: ['Operación', 'Trade', 'Operação'],
  source: ['Origen', 'Source', 'Origem'],
  split_mode: ['Reparto', 'Split', 'Divisão'],
  start_on: ['Inicio', 'Start', 'Início'],
  started_on: ['Inicio', 'Start', 'Início'],
  statement_day: ['Día de corte', 'Statement day', 'Dia de fechamento'],
  store: ['Tienda', 'Store', 'Loja'],
  story: ['Por qué importa', 'Why it matters', 'Por que importa'],
  symbol: ['Símbolo', 'Symbol', 'Código'],
  target_minor: ['Objetivo', 'Target', 'Objetivo'],
  term_days: ['Plazo (días)', 'Term (days)', 'Prazo (dias)'],
  term_months: ['Plazo (meses)', 'Term (months)', 'Prazo (meses)'],
  title: ['Título', 'Title', 'Título'],
  total_minor: ['Total', 'Total', 'Total'],
  trial_ends_on: ['Fin de la prueba', 'Trial ends', 'Fim do teste'],
  unit: ['Unidad', 'Unit', 'Unidade'],
  value: ['Valor', 'Value', 'Valor'],
  value_minor: ['Valor', 'Value', 'Valor'],
  wanted_by: ['Para cuándo', 'By when', 'Para quando'],
  withholding_bp: ['Retención', 'Withholding', 'Imposto retido'],
  scene: ['Ilustración', 'Illustration', 'Ilustração'],
  photo: ['Foto', 'Photo', 'Foto'],
  logo: ['Logo', 'Logo', 'Logo'],
  quantity: ['Cantidad', 'Quantity', 'Quantidade'],
  plan: ['Plan', 'Plan', 'Plano'],
  template: ['Decisión', 'Decision', 'Decisão'],
  starts_on: ['Empieza', 'Starts', 'Começa'],
  down_minor: ['Cuota inicial', 'Down payment', 'Entrada'],
  monthly_minor: ['Cada mes', 'Each month', 'Por mês'],
  once_minor: ['Una sola vez', 'One time', 'Uma única vez'],
  income_minor: ['Ingresos', 'Income', 'Receitas'],
  share_bp: ['Parte', 'Share', 'Parte'],
  enabled: ['Encendida', 'On', 'Ligada'],
  expense_minor: ['Gastos', 'Expenses', 'Gastos'],
  variation_minor: ['Variación', 'Variation', 'Variação'],
  yield_bp: ['Rendimiento', 'Yield', 'Rendimento'],
  month: ['Mes', 'Month', 'Mês'],
  steps: ['Pasos vistos', 'Steps seen', 'Passos vistos'],
  reviewed_on: ['Revisado el', 'Reviewed on', 'Revisado em'],
  contact: ['Contacto', 'Contact', 'Contato'],
  cost_minor: ['Costo', 'Cost', 'Custo'],
  tracks_stock: ['Cuenta existencias', 'Counts stock', 'Conta estoque'],
  low_stock: ['Avisar cuando queden', 'Warn when left', 'Avisar quando restarem'],
  unit_cost_minor: ['Costo de cada uno', 'Cost of each', 'Custo de cada um'],
  sold_at: ['Vendido el', 'Sold on', 'Vendido em'],
  discount_minor: ['Descuento', 'Discount', 'Desconto'],
  method: ['Cómo pagó', 'How they paid', 'Como pagou'],
  voided_at: ['Anulada el', 'Voided on', 'Anulada em'],
  unit_price_minor: ['Precio de cada uno', 'Price of each', 'Preço de cada um'],
  opening_minor: ['Base de la caja', 'Starting cash', 'Caixa inicial'],
  expected_minor: ['Debía haber', 'Expected', 'Deveria haver'],
  counted_minor: ['Contado', 'Counted', 'Contado'],
  day: ['Día', 'Day', 'Dia']
};

const OTRO = ['Otro dato', 'Other detail', 'Outro dado'] as const;
const SI = ['Sí', 'Yes', 'Sim'] as const;
const NO = ['No', 'No', 'Não'] as const;

const posicion = () => (({ es: 0, en: 1, pt: 2 }) as const)[idioma()] ?? 0;

/** Campos internos que no ayudan a decidir: no se enseñan. */
export function esTecnico(campo: string): boolean {
  return (
    campo === 'id' ||
    campo.endsWith('_id') ||
    campo.endsWith('_json') ||
    campo.endsWith('_bitmask') ||
    campo.endsWith('_key') ||
    campo === 'created_at' ||
    campo === 'updated_at' ||
    campo === 'sort_order' ||
    campo === 'fingerprint' ||
    campo === 'transfer_group' ||
    campo === 'board_x' ||
    campo === 'board_y' ||
    campo === 'image_path' ||
    campo === 'avatar_path' ||
    campo === 'theme_mode'
  );
}

/** El rótulo traducido de un campo; nunca el nombre de la columna. */
export function rotuloCampo(campo: string): string {
  return (ROTULOS[campo] ?? OTRO)[posicion()];
}

const BOOLEANO =
  /^(is_me|archived|auto_renew|include_in_net_worth|discreet_notifications|pending|quote_online|rented|rollover|enabled|tracks_stock)$/;
const FECHA_ISO = /^\d{4}-\d{2}-\d{2}(T[\d:.]+(Z|[+-]\d{2}:?\d{2})?)?$/;

function fecha(campo: string, valor: string, numero: number): string | null {
  if (FECHA_ISO.test(valor)) {
    const f = new Date(valor);
    if (Number.isNaN(f.getTime())) return null;
    return new Intl.DateTimeFormat(idioma(), {
      dateStyle: 'medium',
      ...(valor.length > 10 ? { timeStyle: 'short' } : {})
    }).format(f);
  }
  const esFecha = campo.endsWith('_at') || campo.endsWith('_date');
  if (!esFecha || !Number.isFinite(numero) || numero <= 1e9) return null;
  const f = new Date(numero > 1e11 ? numero : numero * 1000);
  return new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' }).format(f);
}

function booleano(campo: string, valor: string): string | null {
  if (!BOOLEANO.test(campo)) return null;
  if (valor === '1' || valor === 'true') return SI[posicion()];
  if (valor === '0' || valor === 'false') return NO[posicion()];
  return null;
}

const numeroLocal = (n: number, decimales = 2) =>
  new Intl.NumberFormat(idioma(), {
    maximumFractionDigits: decimales,
    useGrouping: 'always'
  }).format(n);

/** Montos en centésimas y tasas en puntos básicos, como se leen. */
function cifra(campo: string, numero: number): string | null {
  if (!Number.isFinite(numero)) return null;
  if (campo.endsWith('_minor')) return numeroLocal(numero / 100);
  if (campo.endsWith('_e8')) return numeroLocal(numero / 1e8, 8);
  if (campo.endsWith('_bp')) return enPorciento(numeroLocal(numero / 100), idioma());
  return null;
}

/** Los códigos que guarda la base (`expense`, `monthly`…), con el nombre que se ve en la app. */
function codigo(campo: string, valor: string): string | null {
  const grupos: Record<string, readonly Record<string, string>[]> = {
    kind: [
      tc.movimientos.tipos,
      tc.cuentas.tipos,
      tc.bolsillos.tipos,
      tc.deudas.tipos,
      tc.inversiones.tipos,
      tc.activos.tipos,
      tc.cuaderno.tipos,
      tc.grupos.tipos
    ],
    mode: [tc.bolsillos.modos],
    cycle: [tc.suscripciones.ciclos],
    source: [tc.movimientos.origen, tc.laboratorio.origen],
    need_level: [tc.deseos.niveles],
    side: [tc.inversiones.lados],
    split_mode: [{ equal: tc.grupos.iguales, exact: tc.grupos.exactos }],
    country_code: [tc.paises],
    scene: [x.metas.escenas],
    method: [x.mostrador.metodos]
  };
  for (const g of grupos[campo] ?? []) if (Object.hasOwn(g, valor)) return g[valor] ?? null;
  return null;
}

/** Un valor tal como lo leería una persona: fechas, horas, sí/no y cifras locales. */
export function valorCampo(campo: string, valor: string | null): string {
  if (valor === null || valor === '') return '—';
  // Una foto viaja como texto: enseñarla letra a letra no ayuda a decidir.
  if (valor.startsWith('data:')) return SI[posicion()];
  const numero = valor.trim() === '' ? Number.NaN : Number(valor);
  const legible =
    codigo(campo, valor) ??
    booleano(campo, valor) ??
    cifra(campo, numero) ??
    fecha(campo, valor, numero);
  if (legible !== null) return legible;
  // Un entero sin unidad puede ser un teléfono o los últimos dígitos de una tarjeta.
  return /^-?\d+\.\d+$/.test(valor) ? numeroLocal(numero) : valor;
}

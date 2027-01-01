//! El punto de partida de «Tu futuro», sacado de lo que la persona ya tiene registrado.
//!
//! Aquí se lee la historia y se guardan las decisiones. Quien lleva la cuenta hacia delante es la interfaz
//! (`src/lib/core/futuro.ts`), para que la línea se mueva mientras se arrastra una
//! decisión; NB Capital Mobile hace lo mismo en Dart.

use std::collections::BTreeMap;

use chrono::{Datelike, Months, NaiveDate};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;
use crate::laboratorio::Cambio;

/// Los días que se miran de cerca.
const DIAS: i64 = 60;
/// Los meses completos que hacen un mes normal.
const MESES_NORMALES: u32 = 6;
/// Los meses de historia que se dibujan antes de hoy.
const MESES_DE_HISTORIA: u32 = 12;
/// Las cuentas de las que se puede gastar hoy. Una inversión o un préstamo no lo son.
const A_MANO: [&str; 4] = ["cash", "bank", "savings", "digital_wallet"];
/// Convierte la desviación media en desviación típica, si los meses varían de forma normal.
const MEDIA_A_TIPICA: f64 = 1.2533;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DeudaDePartida {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    #[ts(type = "number")]
    pub saldo_minor: i64,
    pub tasa_ea_bp: u32,
    #[ts(type = "number")]
    pub cuota_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct MesPasado {
    /// `AAAA-MM`.
    pub mes: String,
    /// Lo que había a mano al acabar el mes.
    #[ts(type = "number")]
    pub a_mano_minor: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoEvento {
    Ingreso,
    Suscripcion,
    Deuda,
    Tarjeta,
    Cobro,
    Cdt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EventoCercano {
    pub fecha: String,
    /// Vacío en el ingreso: su nombre lo pone la interfaz en el idioma de la persona.
    pub nombre: String,
    pub tipo: TipoEvento,
    /// Positivo si entra.
    #[ts(type = "number")]
    pub monto_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PartidaFuturo {
    pub moneda: String,
    pub hoy: String,
    /// Dinero disponible, sin descontar las tarjetas.
    #[ts(type = "number")]
    pub disponible_minor: i64,
    /// Lo disponible menos lo que se debe en tarjetas.
    #[ts(type = "number")]
    pub a_mano_minor: i64,
    #[ts(type = "number")]
    pub ingreso_minor: i64,
    /// Lo que se gasta en un mes normal, sin las cuotas de las deudas.
    #[ts(type = "number")]
    pub gasto_minor: i64,
    /// Cuánto se aparta un mes cualquiera del normal.
    #[ts(type = "number")]
    pub variacion_minor: i64,
    /// De cuántos meses completos salen los tres anteriores. Con menos de dos se avisa.
    pub meses_vistos: u32,
    /// Lo que se va cada día en gastos corrientes, sin suscripciones.
    #[ts(type = "number")]
    pub diario_minor: i64,
    pub deudas: Vec<DeudaDePartida>,
    /// Lo que la persona cambió a mano; manda sobre lo de su historia.
    pub supuestos: SupuestosFuturo,
    /// Del más antiguo al último mes completo.
    pub historia: Vec<MesPasado>,
    pub fechas: Vec<String>,
    pub eventos: Vec<EventoCercano>,
    /// Lo que está en estas monedas no se pudo sumar.
    pub monedas_sin_tasa: Vec<String>,
}

/// Una decisión sobre la línea. Qué campos usa cada tipo lo dice `validar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct DecisionFutura {
    /// `None` en una nueva.
    #[ts(type = "number | null")]
    pub id: Option<i64>,
    /// Cuál de los dos futuros que se comparan: 1 o 2.
    pub plan: u8,
    /// `purchase`, `job`, `pause`, `expense`, `cut` o `prepay`.
    pub tipo: String,
    /// De qué trata, para su icono y su nombre de fábrica: carro, casa, hijo…
    pub plantilla: String,
    pub titulo: Option<String>,
    /// El mes en que empieza, `AAAA-MM`.
    pub empieza: String,
    /// Cuánto dura, o el plazo si es una compra; 0, para siempre.
    pub meses: u16,
    #[ts(type = "number")]
    pub precio_minor: i64,
    #[ts(type = "number")]
    pub inicial_minor: i64,
    pub tasa_ea_bp: u32,
    #[ts(type = "number")]
    pub mensual_minor: i64,
    #[ts(type = "number")]
    pub unico_minor: i64,
    #[ts(type = "number")]
    pub ingreso_minor: i64,
    /// Qué parte del ingreso se sigue recibiendo en una pausa.
    pub parte_bp: u32,
    #[ts(type = "number | null")]
    pub deuda: Option<i64>,
    pub activa: bool,
}

/// Los supuestos que la persona cambió. `None` es «lo que dice mi historia».
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SupuestosFuturo {
    #[ts(type = "number | null")]
    pub ingreso_minor: Option<i64>,
    #[ts(type = "number | null")]
    pub gasto_minor: Option<i64>,
    #[ts(type = "number | null")]
    pub variacion_minor: Option<i64>,
    pub rendimiento_bp: u32,
}

const TIPOS: [&str; 6] = ["purchase", "job", "pause", "expense", "cut", "prepay"];
/// Más allá de treinta años la línea no dice nada.
const MESES_MAXIMOS: u16 = 360;
/// Cien por ciento al año: una tasa mayor es un error al escribir.
const TASA_MAXIMA: u32 = 10_000;
/// Un futuro con más decisiones deja de leerse.
const DECISIONES_POR_PLAN: i64 = 12;

fn mes_valido(mes: &str) -> bool {
    mes.len() == 7 && fechas::de_clave(&format!("{mes}-01")).is_some()
}

fn validar(d: &DecisionFutura) -> ScResult<()> {
    let montos = [
        d.precio_minor,
        d.inicial_minor,
        d.mensual_minor,
        d.unico_minor,
        d.ingreso_minor,
    ];
    let texto_ok = |t: &str, n: usize| t.chars().count() <= n && !t.chars().any(char::is_control);
    let comun = (1..=2).contains(&d.plan)
        && TIPOS.contains(&d.tipo.as_str())
        && texto_ok(&d.plantilla, 20)
        && d.titulo.as_deref().is_none_or(|t| texto_ok(t, 60))
        && mes_valido(&d.empieza)
        && d.meses <= MESES_MAXIMOS
        && d.tasa_ea_bp <= TASA_MAXIMA
        && d.parte_bp <= 10_000
        && montos
            .iter()
            .all(|m| (0..=crate::movimientos::MAX_MONTO).contains(m));
    let suyo = match d.tipo.as_str() {
        "purchase" => {
            d.precio_minor > 0
                && d.inicial_minor <= d.precio_minor
                && (d.meses > 0 || d.inicial_minor == d.precio_minor)
        }
        "pause" => d.meses > 0,
        "expense" => d.mensual_minor + d.unico_minor > 0,
        "cut" => d.mensual_minor > 0,
        "prepay" => d.deuda.is_some() && d.mensual_minor + d.unico_minor > 0,
        _ => true,
    };
    if comun && suyo {
        Ok(())
    } else {
        Err(ScError::InvalidInput)
    }
}

/// Las decisiones de los dos futuros, en la moneda del perfil y por orden de llegada.
///
/// # Errors
/// Si no hay perfil o falla la base.
pub fn decisiones(conn: &Connection) -> ScResult<Vec<DecisionFutura>> {
    let mut c = Cambio::nuevo(conn, crate::perfil::moneda(conn)?);
    let mut st = conn
        .prepare(
            "SELECT id, plan, kind, template, title, substr(starts_on, 1, 7), months, price_minor,
                down_minor, annual_rate_bp, monthly_minor, once_minor, income_minor, share_bp,
                debt_id, enabled, currency
             FROM future_decisions ORDER BY starts_on, id",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok((
                DecisionFutura {
                    id: f.get(0)?,
                    plan: f.get(1)?,
                    tipo: f.get(2)?,
                    plantilla: f.get(3)?,
                    titulo: f.get(4)?,
                    empieza: f.get(5)?,
                    meses: f.get(6)?,
                    precio_minor: f.get(7)?,
                    inicial_minor: f.get(8)?,
                    tasa_ea_bp: f.get(9)?,
                    mensual_minor: f.get(10)?,
                    unico_minor: f.get(11)?,
                    ingreso_minor: f.get(12)?,
                    parte_bp: f.get(13)?,
                    deuda: f.get(14)?,
                    activa: f.get(15)?,
                },
                f.get::<_, String>(16)?,
            ))
        })
        .map_err(fallo)?;
    let mut v = Vec::new();
    for fila in filas {
        let (mut d, moneda) = fila.map_err(fallo)?;
        for m in [
            &mut d.precio_minor,
            &mut d.inicial_minor,
            &mut d.mensual_minor,
            &mut d.unico_minor,
            &mut d.ingreso_minor,
        ] {
            *m = c.a_base(*m, &moneda)?;
        }
        v.push(d);
    }
    Ok(v)
}

/// Guarda una decisión nueva o cambiada. Devuelve su id.
///
/// # Errors
/// [`ScError::InvalidInput`] si le falta algo a su tipo o el futuro ya está lleno;
/// [`ScError::NotFound`] si la decisión o la deuda ya no existen.
pub fn guardar_decision(db: &BaseDeDatos, d: &DecisionFutura) -> ScResult<i64> {
    validar(d)?;
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let moneda = crate::perfil::moneda(&tx)?;
    if let Some(deuda) = d.deuda {
        tx.query_row("SELECT 1 FROM debts WHERE id = ?1", [deuda], |_| Ok(()))
            .map_err(|_| ScError::NotFound)?;
    }
    let titulo = d.titulo.as_deref().map(str::trim).filter(|t| !t.is_empty());
    let empieza = format!("{}-01", d.empieza);
    let id = if let Some(id) = d.id {
        let n = tx
            .execute(
                "UPDATE future_decisions SET plan = ?1, kind = ?2, template = ?3, title = ?4,
                    starts_on = ?5, months = ?6, price_minor = ?7, down_minor = ?8,
                    annual_rate_bp = ?9, monthly_minor = ?10, once_minor = ?11,
                    income_minor = ?12, share_bp = ?13, debt_id = ?14, enabled = ?15,
                    currency = ?16
                 WHERE id = ?17",
                params![
                    d.plan,
                    d.tipo,
                    d.plantilla,
                    titulo,
                    empieza,
                    d.meses,
                    d.precio_minor,
                    d.inicial_minor,
                    d.tasa_ea_bp,
                    d.mensual_minor,
                    d.unico_minor,
                    d.ingreso_minor,
                    d.parte_bp,
                    d.deuda,
                    d.activa,
                    moneda,
                    id
                ],
            )
            .map_err(fallo)?;
        if n == 0 {
            return Err(ScError::NotFound);
        }
        id
    } else {
        let cuantas: i64 = tx
            .query_row(
                "SELECT count(*) FROM future_decisions WHERE plan = ?1",
                [d.plan],
                |f| f.get(0),
            )
            .map_err(fallo)?;
        if cuantas >= DECISIONES_POR_PLAN {
            return Err(ScError::InvalidInput);
        }
        tx.execute(
            "INSERT INTO future_decisions (plan, kind, template, title, starts_on, months,
                price_minor, down_minor, annual_rate_bp, monthly_minor, once_minor,
                income_minor, share_bp, debt_id, enabled, currency)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                d.plan,
                d.tipo,
                d.plantilla,
                titulo,
                empieza,
                d.meses,
                d.precio_minor,
                d.inicial_minor,
                d.tasa_ea_bp,
                d.mensual_minor,
                d.unico_minor,
                d.ingreso_minor,
                d.parte_bp,
                d.deuda,
                d.activa,
                moneda
            ],
        )
        .map_err(fallo)?;
        tx.last_insert_rowid()
    };
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// # Errors
/// [`ScError::NotFound`] si ya no existe.
pub fn borrar_decision(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let n = db
        .conexion()?
        .execute("DELETE FROM future_decisions WHERE id = ?1", [id])
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

fn supuestos(conn: &Connection, c: &mut Cambio<'_>) -> ScResult<SupuestosFuturo> {
    use rusqlite::OptionalExtension;
    let fila = conn
        .query_row(
            "SELECT currency, income_minor, expense_minor, variation_minor, yield_bp
             FROM future_assumptions ORDER BY id LIMIT 1",
            [],
            |f| {
                Ok((
                    f.get::<_, String>(0)?,
                    SupuestosFuturo {
                        ingreso_minor: f.get(1)?,
                        gasto_minor: f.get(2)?,
                        variacion_minor: f.get(3)?,
                        rendimiento_bp: f.get(4)?,
                    },
                ))
            },
        )
        .optional()
        .map_err(fallo)?;
    let Some((moneda, mut s)) = fila else {
        return Ok(SupuestosFuturo::default());
    };
    for m in [
        &mut s.ingreso_minor,
        &mut s.gasto_minor,
        &mut s.variacion_minor,
    ] {
        if let Some(x) = *m {
            *m = Some(c.a_base(x, &moneda)?);
        }
    }
    Ok(s)
}

/// # Errors
/// [`ScError::InvalidInput`] si un monto es negativo o la tasa pasa del 100 %.
pub fn guardar_supuestos(db: &BaseDeDatos, s: &SupuestosFuturo) -> ScResult<()> {
    let montos_ok = [s.ingreso_minor, s.gasto_minor, s.variacion_minor]
        .iter()
        .flatten()
        .all(|m| (0..=crate::movimientos::MAX_MONTO).contains(m));
    if !montos_ok || s.rendimiento_bp > TASA_MAXIMA {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let moneda = crate::perfil::moneda(&tx)?;
    let valores = params![
        moneda,
        s.ingreso_minor,
        s.gasto_minor,
        s.variacion_minor,
        s.rendimiento_bp
    ];
    let n = tx
        .execute(
            "UPDATE future_assumptions SET currency = ?1, income_minor = ?2, expense_minor = ?3,
                variation_minor = ?4, yield_bp = ?5",
            valores,
        )
        .map_err(fallo)?;
    if n == 0 {
        tx.execute(
            "INSERT INTO future_assumptions (currency, income_minor, expense_minor,
                variation_minor, yield_bp) VALUES (?1, ?2, ?3, ?4, ?5)",
            valores,
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

fn mes_de(d: NaiveDate) -> String {
    fechas::clave(d)[..7].to_owned()
}

fn meses_antes(d: NaiveDate, n: u32) -> NaiveDate {
    d.with_day(1)
        .and_then(|d| d.checked_sub_months(Months::new(n)))
        .unwrap_or(d)
}

/// El valor del medio, o la media de los dos del medio. Pura.
fn mediana(valores: &[i64]) -> i64 {
    let mut v = valores.to_vec();
    v.sort_unstable();
    match (v.len(), v.len() / 2) {
        (0, _) => 0,
        (n, m) if n % 2 == 1 => v[m],
        (_, m) => (v[m - 1] + v[m]) / 2,
    }
}

/// Cuánto se aparta un mes cualquiera del normal, como desviación típica. Pura.
fn variacion(valores: &[i64]) -> i64 {
    if valores.len() < 2 {
        return 0;
    }
    let centro = mediana(valores);
    let suma: f64 = valores.iter().map(|v| (v - centro).abs() as f64).sum();
    (suma / valores.len() as f64 * MEDIA_A_TIPICA).round() as i64
}

/// Lo que entró y lo que se gastó en cada mes completo reciente, sin las cuotas de las
/// deudas. Un mes sin nada anterior al primer movimiento no cuenta; uno vacío en medio, sí.
fn meses_normales(
    conn: &Connection,
    hoy: NaiveDate,
    c: &mut Cambio<'_>,
) -> ScResult<Vec<(i64, i64)>> {
    let mut st = conn
        .prepare(
            "SELECT substr(occurred_on, 1, 7), currency,
                coalesce(sum(CASE kind WHEN 'income' THEN amount_minor END), 0),
                coalesce(sum(CASE kind WHEN 'expense' THEN amount_minor END), 0)
             FROM transactions
             WHERE pending = 0 AND occurred_on >= ?1 AND occurred_on < ?2
               AND id NOT IN (SELECT transaction_id FROM debt_payments
                              WHERE transaction_id IS NOT NULL)
             GROUP BY 1, 2",
        )
        .map_err(fallo)?;
    let desde = meses_antes(hoy, MESES_NORMALES);
    let filas = st
        .query_map(
            [fechas::clave(desde), fechas::clave(meses_antes(hoy, 0))],
            |f| {
                Ok((
                    f.get::<_, String>(0)?,
                    f.get::<_, String>(1)?,
                    f.get::<_, i64>(2)?,
                    f.get::<_, i64>(3)?,
                ))
            },
        )
        .map_err(fallo)?;
    let mut por_mes: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for fila in filas {
        let (mes, moneda, entra, sale) = fila.map_err(fallo)?;
        let m = por_mes.entry(mes).or_default();
        m.0 += c.a_base(entra, &moneda)?;
        m.1 += c.a_base(sale, &moneda)?;
    }
    let Some(primero) = por_mes.keys().next().cloned() else {
        return Ok(Vec::new());
    };
    Ok((1..=MESES_NORMALES)
        .map(|n| mes_de(meses_antes(hoy, n)))
        .filter(|m| *m >= primero)
        .map(|m| por_mes.get(&m).copied().unwrap_or_default())
        .collect())
}

/// Lo que había a mano al acabar cada uno de los últimos meses: el saldo de hoy, deshaciendo
/// lo que pasó después.
fn historia(
    conn: &Connection,
    hoy: NaiveDate,
    a_mano: i64,
    c: &mut Cambio<'_>,
) -> ScResult<Vec<MesPasado>> {
    let mut st = conn
        .prepare(
            "SELECT m.mes, a.currency, sum(m.monto) FROM (
                SELECT account_id AS cuenta, substr(occurred_on, 1, 7) AS mes,
                    CASE WHEN kind IN ('income', 'adjustment') THEN amount_minor
                         ELSE -amount_minor END AS monto
                FROM transactions WHERE pending = 0
                UNION ALL
                SELECT counter_account_id, substr(occurred_on, 1, 7), amount_minor
                FROM transactions
                WHERE pending = 0 AND kind = 'transfer' AND counter_account_id IS NOT NULL
             ) m JOIN accounts a ON a.id = m.cuenta
             WHERE a.archived = 0 AND a.include_in_net_worth = 1
               AND a.kind IN ('cash', 'bank', 'savings', 'digital_wallet', 'credit_card')
             GROUP BY 1, 2",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok((
                f.get::<_, String>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, i64>(2)?,
            ))
        })
        .map_err(fallo)?;
    let mut cambios: BTreeMap<String, i64> = BTreeMap::new();
    for fila in filas {
        let (mes, moneda, monto) = fila.map_err(fallo)?;
        *cambios.entry(mes).or_default() += c.a_base(monto, &moneda)?;
    }
    let Some(primero) = cambios.keys().next().cloned() else {
        return Ok(Vec::new());
    };
    let mut saldo = a_mano;
    // Lo de este mes, y lo que tenga fecha futura, todavía no había pasado.
    saldo -= cambios
        .range(mes_de(hoy)..)
        .map(|(_, monto)| monto)
        .sum::<i64>();
    let mut v = Vec::new();
    for n in 1..=MESES_DE_HISTORIA {
        let mes = mes_de(meses_antes(hoy, n));
        if mes < primero {
            break;
        }
        v.push(MesPasado {
            mes: mes.clone(),
            a_mano_minor: saldo,
        });
        saldo -= cambios.get(&mes).copied().unwrap_or(0);
    }
    v.reverse();
    Ok(v)
}

/// Las veces que cae el día `dia` del mes entre dos fechas, incluidas.
fn dias_del_mes(desde: NaiveDate, hasta: NaiveDate, dia: u32) -> Vec<NaiveDate> {
    let mut v = Vec::new();
    let mut d = crate::agenda::proximo_dia_del_mes(desde, dia);
    while d <= hasta {
        v.push(d);
        d = crate::agenda::proximo_dia_del_mes(fechas::mas_dias(d, 1), dia);
    }
    v
}

struct Agenda {
    hoy: NaiveDate,
    hasta: NaiveDate,
    eventos: Vec<EventoCercano>,
}

impl Agenda {
    fn anotar(&mut self, dia: NaiveDate, nombre: &str, tipo: TipoEvento, monto_minor: i64) {
        if dia <= self.hasta && monto_minor != 0 {
            self.eventos.push(EventoCercano {
                fecha: fechas::clave(dia),
                nombre: nombre.to_owned(),
                tipo,
                monto_minor,
            });
        }
    }

    /// El sueldo, a partes iguales entre los días de pago. Sin ninguno, el último del mes.
    fn ingresos(&mut self, ingreso: i64, dias_de_pago: &[u8]) {
        let dias: Vec<u32> = if dias_de_pago.is_empty() {
            vec![31]
        } else {
            dias_de_pago.iter().map(|d| u32::from(*d)).collect()
        };
        let parte = ingreso / dias.len() as i64;
        // Lo de hoy se da por recibido: el saldo ya lo tiene, o llegará con su movimiento.
        let desde = fechas::mas_dias(self.hoy, 1);
        for dia in dias {
            for d in dias_del_mes(desde, self.hasta, dia) {
                self.anotar(d, "", TipoEvento::Ingreso, parte);
            }
        }
    }
}

/// Todo lo que «Tu futuro» necesita para empezar.
///
/// # Errors
/// Si no hay perfil o falla la base.
pub fn partida(conn: &Connection) -> ScResult<PartidaFuturo> {
    partida_en(conn, fechas::hoy())
}

fn partida_en(conn: &Connection, hoy: NaiveDate) -> ScResult<PartidaFuturo> {
    let perfil = crate::perfil::exigir(conn)?;
    let mut c = Cambio::nuevo(conn, perfil.moneda.clone());
    let mut agenda = Agenda {
        hoy,
        hasta: fechas::mas_dias(hoy, DIAS),
        eventos: Vec::new(),
    };

    let cuentas = crate::cuentas::listar(conn, true)?;
    let tarjetas: Vec<i64> = cuentas
        .iter()
        .filter(|x| x.tipo == "credit_card")
        .map(|x| x.id)
        .collect();
    let (mut disponible, mut en_tarjetas) = (0i64, 0i64);
    for x in cuentas.iter().filter(|x| x.en_patrimonio && !x.archivada) {
        let saldo = c.a_base(x.saldo_minor, &x.moneda)?;
        if A_MANO.contains(&x.tipo.as_str()) {
            disponible += saldo;
        }
        if x.tipo != "credit_card" {
            continue;
        }
        en_tarjetas += saldo;
        if saldo < 0 {
            let dia = x.dia_pago.map_or(hoy, |d| {
                crate::agenda::proximo_dia_del_mes(hoy, u32::from(d))
            });
            agenda.anotar(dia, &x.nombre, TipoEvento::Tarjeta, saldo);
        }
    }
    let a_mano = disponible + en_tarjetas;

    let meses = meses_normales(conn, hoy, &mut c)?;
    let entradas: Vec<i64> = meses.iter().map(|m| m.0).collect();
    let salidas: Vec<i64> = meses.iter().map(|m| m.1).collect();
    let netos: Vec<i64> = meses.iter().map(|m| m.0 - m.1).collect();
    let (ingreso, gasto) = (mediana(&entradas), mediana(&salidas));
    agenda.ingresos(ingreso, &perfil.dias_de_pago);

    let mut en_suscripciones = 0i64;
    for s in crate::suscripciones::listar(conn)?
        .into_iter()
        .filter(|s| s.cancelada.is_none())
    {
        let monto = c.a_base(s.monto_minor, &s.moneda)?;
        en_suscripciones += monto * crate::suscripciones::cobros_al_ano(&s.ciclo) / 12;
        let Some(mut d) = fechas::de_clave(&s.proximo_cobro) else {
            continue;
        };
        let dia = d.day();
        while d <= agenda.hasta {
            agenda.anotar(d, &s.nombre, TipoEvento::Suscripcion, -monto);
            d = crate::suscripciones::siguiente(d, &s.ciclo, dia);
        }
    }

    let mut deudas = Vec::new();
    for d in crate::deudas::listar(conn)?
        .into_iter()
        .filter(|d| d.cerrada.is_none() && d.cuenta.is_none_or(|x| !tarjetas.contains(&x)))
    {
        let saldo = c.a_base(d.saldo_minor, &d.moneda)?;
        let cuota = c.a_base(d.cuota_minima_minor, &d.moneda)?;
        let mut resta = saldo;
        for dia in dias_del_mes(hoy, agenda.hasta, d.dia_pago.map_or(31, u32::from)) {
            let ya = dia == hoy && d.ultimo_pago.as_deref() == Some(fechas::clave(hoy).as_str());
            if !ya {
                agenda.anotar(dia, &d.nombre, TipoEvento::Deuda, -cuota.min(resta));
                resta = (resta - cuota).max(0);
            }
        }
        deudas.push(DeudaDePartida {
            id: d.id,
            nombre: d.nombre,
            saldo_minor: saldo,
            tasa_ea_bp: d.tasa_ea_bp,
            cuota_minor: cuota,
        });
    }

    // Un cobro atrasado no se cuenta: no se sabe cuándo llega.
    for a in crate::cuaderno::acuerdos(conn, None)?
        .into_iter()
        .filter(|a| a.cerrado.is_none())
    {
        for q in &a.calendario {
            if let Some(d) = fechas::de_clave(&q.fecha).filter(|d| *d >= hoy) {
                let falta = c.a_base(q.monto_minor - q.pagado_minor, &a.moneda)?;
                agenda.anotar(d, &a.nombre_cliente, TipoEvento::Cobro, falta.max(0));
            }
        }
    }
    for t in crate::productos::cdts(conn)?
        .into_iter()
        .filter(|t| t.cerrado.is_none() && !t.renovacion_automatica)
    {
        if let Some(d) = fechas::de_clave(&t.vencimiento).filter(|d| *d >= hoy) {
            let monto = c.a_base(t.capital_minor + t.rendimiento_neto_minor, &t.moneda)?;
            agenda.anotar(d, &t.entidad, TipoEvento::Cdt, monto);
        }
    }
    agenda
        .eventos
        .sort_by(|a, b| a.fecha.cmp(&b.fecha).then(a.nombre.cmp(&b.nombre)));

    Ok(PartidaFuturo {
        hoy: fechas::clave(hoy),
        disponible_minor: disponible,
        a_mano_minor: a_mano,
        ingreso_minor: ingreso,
        gasto_minor: gasto,
        variacion_minor: variacion(&netos),
        meses_vistos: u32::try_from(meses.len()).unwrap_or(0),
        diario_minor: (gasto - en_suscripciones).max(0) * 12 / 365,
        deudas,
        supuestos: supuestos(conn, &mut c)?,
        historia: historia(conn, hoy, a_mano, &mut c)?,
        fechas: (0..=DIAS)
            .map(|n| fechas::clave(fechas::mas_dias(hoy, n)))
            .collect(),
        eventos: agenda.eventos,
        moneda: perfil.moneda,
        monedas_sin_tasa: c.sin_tasa(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(t: &str) -> NaiveDate {
        fechas::de_clave(t).unwrap()
    }

    fn mover(db: &BaseDeDatos, tipo: &str, monto: i64, fecha: &str) -> i64 {
        let conn = db.conexion().unwrap();
        conn.execute(
            "INSERT INTO transactions (account_id, kind, amount_minor, currency, occurred_on, description)
             VALUES ((SELECT min(id) FROM accounts), ?1, ?2, 'COP', ?3, 'x')",
            rusqlite::params![tipo, monto, fecha],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn el_mes_normal_es_el_del_medio_y_no_cuenta_el_de_hoy_ni_las_cuotas() {
        let db = crate::perfil::pruebas::base_con_perfil();
        for (mes, gasto) in [("08", 100), ("09", 5_000), ("10", 300)] {
            mover(&db, "income", 1_000, &format!("2026-{mes}-05"));
            mover(&db, "expense", gasto, &format!("2026-{mes}-10"));
        }
        mover(&db, "expense", 99_999, "2026-11-10");
        let cuota = mover(&db, "expense", 7_000, "2026-10-12");
        let conn = db.conexion().unwrap();
        conn.execute_batch(&format!(
            "INSERT INTO debts (name, kind, principal_minor, balance_minor, currency, annual_rate_bp, min_payment_minor, due_day, started_on)
             VALUES ('Carro', 'vehicle', 90000, 50000, 'COP', 1200, 7000, 12, '2026-01-01');
             INSERT INTO debt_payments (debt_id, amount_minor, extra_minor, interest_minor, paid_on, transaction_id)
             VALUES (1, 7000, 0, 0, '2026-10-12', {cuota});"
        ))
        .unwrap();
        let p = partida_en(&conn, d("2026-11-20")).unwrap();
        assert_eq!(
            (p.ingreso_minor, p.gasto_minor, p.meses_vistos),
            (1_000, 300, 3)
        );
        assert!(p.variacion_minor > 0);
        assert_eq!(p.deudas.len(), 1);
        let cuotas: Vec<_> = p
            .eventos
            .iter()
            .filter(|e| e.tipo == TipoEvento::Deuda)
            .map(|e| (e.fecha.as_str(), e.monto_minor))
            .collect();
        assert_eq!(cuotas, [("2026-12-12", -7_000), ("2027-01-12", -7_000)]);
    }

    #[test]
    fn la_historia_deshace_lo_que_paso_despues() {
        let db = crate::perfil::pruebas::base_con_perfil();
        mover(&db, "income", 500, "2026-09-05");
        mover(&db, "expense", 200, "2026-10-10");
        mover(&db, "expense", 50, "2026-11-02");
        let p = partida_en(&db.conexion().unwrap(), d("2026-11-20")).unwrap();
        assert_eq!(p.a_mano_minor, 10_000_250);
        let h: Vec<_> = p
            .historia
            .iter()
            .map(|m| (m.mes.as_str(), m.a_mano_minor))
            .collect();
        assert_eq!(h, [("2026-09", 10_000_500), ("2026-10", 10_000_300)]);
    }

    #[test]
    fn los_sesenta_dias_llevan_sueldo_y_suscripciones() {
        let db = crate::perfil::pruebas::base_con_perfil();
        mover(&db, "income", 2_000, "2026-10-05");
        crate::perfil::pruebas::suscribir(&db, 1);
        let p = partida_en(&db.conexion().unwrap(), d("2026-11-20")).unwrap();
        let de = |t: TipoEvento| -> Vec<(&str, i64)> {
            p.eventos
                .iter()
                .filter(|e| e.tipo == t)
                .map(|e| (e.fecha.as_str(), e.monto_minor))
                .collect()
        };
        assert_eq!(
            de(TipoEvento::Ingreso),
            [
                ("2026-11-30", 1_000),
                ("2026-12-15", 1_000),
                ("2026-12-30", 1_000),
                ("2027-01-15", 1_000)
            ]
        );
        assert_eq!(
            de(TipoEvento::Suscripcion),
            [("2026-12-01", -1_690_000), ("2027-01-01", -1_690_000)]
        );
        assert_eq!((p.fechas.len(), p.fechas[0].as_str()), (61, "2026-11-20"));
    }

    #[test]
    fn sin_historia_no_inventa_nada() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let p = partida_en(&db.conexion().unwrap(), d("2026-11-20")).unwrap();
        assert_eq!((p.ingreso_minor, p.gasto_minor, p.meses_vistos), (0, 0, 0));
        assert!(p.historia.is_empty() && p.eventos.is_empty());
        assert_eq!(p.a_mano_minor, 10_000_000);
    }

    #[test]
    fn una_tarjeta_resta_y_se_paga_su_dia_y_una_inversion_no_esta_a_mano() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let conn = db.conexion().unwrap();
        conn.execute_batch(
            "INSERT INTO accounts (name, kind, currency, opening_balance_minor, due_day)
             VALUES ('Tarjeta', 'credit_card', 'COP', -400, 5), ('Bolsa', 'investment', 'COP', 900, NULL),
                    ('Viaje', 'cash', 'USD', 100, NULL);",
        )
        .unwrap();
        let p = partida_en(&conn, d("2026-11-20")).unwrap();
        assert_eq!(
            (p.disponible_minor, p.a_mano_minor),
            (10_000_000, 9_999_600)
        );
        assert_eq!(p.monedas_sin_tasa, ["USD"]);
        assert_eq!(p.eventos.len(), 1);
        assert_eq!(
            (p.eventos[0].fecha.as_str(), p.eventos[0].monto_minor),
            ("2026-12-05", -400)
        );
    }

    fn carro(plan: u8) -> DecisionFutura {
        DecisionFutura {
            id: None,
            plan,
            tipo: "purchase".into(),
            plantilla: "car".into(),
            titulo: Some("  ".into()),
            empieza: "2027-03".into(),
            meses: 48,
            precio_minor: 5_000_000,
            inicial_minor: 1_000_000,
            tasa_ea_bp: 1_900,
            mensual_minor: 30_000,
            unico_minor: 0,
            ingreso_minor: 0,
            parte_bp: 0,
            deuda: None,
            activa: true,
        }
    }

    #[test]
    fn una_decision_se_guarda_se_cambia_y_se_quita() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = guardar_decision(&db, &carro(1)).unwrap();
        let leer = || decisiones(&db.conexion().unwrap()).unwrap();
        assert_eq!(
            leer(),
            [DecisionFutura {
                id: Some(id),
                titulo: None,
                ..carro(1)
            }]
        );
        let movida = DecisionFutura {
            id: Some(id),
            titulo: None,
            empieza: "2027-08".into(),
            ..carro(2)
        };
        guardar_decision(&db, &movida).unwrap();
        assert_eq!(leer(), [movida]);
        borrar_decision(&db, id).unwrap();
        assert!(leer().is_empty());
        assert_eq!(borrar_decision(&db, id), Err(ScError::NotFound));
    }

    #[test]
    fn una_decision_a_la_que_le_falta_algo_no_entra() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let mal = |f: fn(&mut DecisionFutura)| {
            let mut d = carro(1);
            f(&mut d);
            guardar_decision(&db, &d)
        };
        assert_eq!(
            mal(|d| d.empieza = "2027-13".into()),
            Err(ScError::InvalidInput)
        );
        assert_eq!(
            mal(|d| d.inicial_minor = 6_000_000),
            Err(ScError::InvalidInput)
        );
        assert_eq!(mal(|d| d.meses = 0), Err(ScError::InvalidInput));
        assert_eq!(mal(|d| d.plan = 3), Err(ScError::InvalidInput));
        assert_eq!(
            mal(|d| d.tipo = "prepay".into()),
            Err(ScError::InvalidInput)
        );
        assert_eq!(mal(|d| d.deuda = Some(99)), Err(ScError::NotFound));
        for _ in 0..DECISIONES_POR_PLAN {
            guardar_decision(&db, &carro(1)).unwrap();
        }
        assert_eq!(guardar_decision(&db, &carro(1)), Err(ScError::InvalidInput));
        assert!(guardar_decision(&db, &carro(2)).is_ok());
    }

    #[test]
    fn los_supuestos_son_una_sola_fila_y_se_pueden_soltar() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let s = SupuestosFuturo {
            ingreso_minor: Some(900),
            rendimiento_bp: 800,
            ..SupuestosFuturo::default()
        };
        guardar_supuestos(&db, &s).unwrap();
        let leer = || partida(&db.conexion().unwrap()).unwrap().supuestos;
        assert_eq!(leer(), s);
        guardar_supuestos(&db, &SupuestosFuturo::default()).unwrap();
        assert_eq!(leer(), SupuestosFuturo::default());
        let n: i64 = db
            .conexion()
            .unwrap()
            .query_row("SELECT count(*) FROM future_assumptions", [], |f| f.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }
}

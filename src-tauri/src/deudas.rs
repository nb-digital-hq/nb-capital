//! El descompresor de deudas.
//!
//! Cada deuda se ve en bloques digeribles: saldo, cuota mínima, tasa y fecha. La
//! simulación compara bola de nieve (primero la de menor saldo) contra avalancha
//! (primero la de mayor tasa) con un presupuesto mensual, y calcula cuánto
//! interés se ahorra con cada abono extra. Es pura y mensual: tasa efectiva anual
//! convertida a mensual, abono al final de cada mes.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const TIPOS: [&str; 6] = [
    "credit_card",
    "loan",
    "personal",
    "mortgage",
    "vehicle",
    "student",
];
/// Más de 50 años es una deuda que no se paga con ese presupuesto.
const MAX_MESES: u32 = 600;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Deuda {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub acreedor: Option<String>,
    pub tipo: String,
    #[ts(type = "number")]
    pub capital_inicial_minor: i64,
    #[ts(type = "number")]
    pub saldo_minor: i64,
    pub moneda: String,
    pub tasa_ea_bp: u32,
    #[ts(type = "number")]
    pub cuota_minima_minor: i64,
    pub dia_pago: Option<u8>,
    pub plazo_meses: Option<u16>,
    pub inicio: String,
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
    pub cerrada: Option<String>,
    /// Porcentaje del capital ya liquidado (0..=100).
    pub avance_pct: u8,
    #[ts(type = "number")]
    pub intereses_pagados_minor: i64,
    /// La cuota mínima en la moneda principal; `None` si falta la tasa de cambio.
    #[ts(type = "number | null")]
    pub cuota_base_minor: Option<i64>,
    /// Fecha del último pago registrado, el que se puede deshacer.
    pub ultimo_pago: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaDeuda {
    pub nombre: String,
    pub acreedor: Option<String>,
    pub tipo: String,
    #[ts(type = "number")]
    pub capital_inicial_minor: i64,
    #[ts(type = "number")]
    pub saldo_minor: i64,
    pub moneda: String,
    pub tasa_ea_bp: u32,
    #[ts(type = "number")]
    pub cuota_minima_minor: i64,
    pub dia_pago: Option<u8>,
    pub plazo_meses: Option<u16>,
    pub inicio: String,
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
}

fn validar(d: &NuevaDeuda) -> ScResult<()> {
    let n = d.nombre.trim();
    let monto = |x: i64| (0..=crate::movimientos::MAX_MONTO).contains(&x);
    if n.is_empty()
        || n.chars().count() > 60
        || !TIPOS.contains(&d.tipo.as_str())
        || !monto(d.capital_inicial_minor)
        || !monto(d.saldo_minor)
        || !monto(d.cuota_minima_minor)
        || d.tasa_ea_bp > 50_000
        || !crate::perfil::moneda_valida(&d.moneda)
        || d.dia_pago.is_some_and(|x| !(1..=31).contains(&x))
        || fechas::de_clave(&d.inicio).is_none()
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

pub fn crear(db: &BaseDeDatos, d: &NuevaDeuda) -> ScResult<i64> {
    validar(d)?;
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO debts (name, lender, kind, principal_minor, balance_minor, currency,
            annual_rate_bp, min_payment_minor, due_day, term_months, started_on, account_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            d.nombre.trim(),
            d.acreedor,
            d.tipo,
            d.capital_inicial_minor,
            d.saldo_minor,
            d.moneda,
            d.tasa_ea_bp,
            d.cuota_minima_minor,
            d.dia_pago,
            d.plazo_meses,
            d.inicio,
            d.cuenta
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, d: &NuevaDeuda) -> ScResult<()> {
    validar(d)?;
    let conn = db.conexion()?;
    if conn
        .execute(
            "UPDATE debts SET name = ?2, lender = ?3, kind = ?4, principal_minor = ?5,
                balance_minor = ?6, currency = ?7, annual_rate_bp = ?8, min_payment_minor = ?9,
                due_day = ?10, term_months = ?11, started_on = ?12, account_id = ?13
             WHERE id = ?1",
            params![
                id,
                d.nombre.trim(),
                d.acreedor,
                d.tipo,
                d.capital_inicial_minor,
                d.saldo_minor,
                d.moneda,
                d.tasa_ea_bp,
                d.cuota_minima_minor,
                d.dia_pago,
                d.plazo_meses,
                d.inicio,
                d.cuenta
            ],
        )
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM debts WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

/// Registra un abono: separa interés del mes y capital, baja el saldo y cierra la
/// deuda si llega a cero. Si se indica una cuenta, crea también el gasto, convertido a la
/// moneda de esa cuenta.
///
/// El interés de un mes se cobra una sola vez, aunque se pague en varias partes, y nunca
/// sale del abono extra, que va entero a capital. Siempre se cumple `monto = interés +
/// capital`: lo que se pague de más sobre el saldo queda como interés y otros cargos.
pub fn abonar(
    db: &BaseDeDatos,
    deuda: i64,
    monto: i64,
    extra: i64,
    fecha: &str,
    cuenta: Option<i64>,
) -> ScResult<()> {
    if monto <= 0 || extra < 0 || extra > monto || fechas::de_clave(fecha).is_none() {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let (saldo, tasa, nombre, moneda): (i64, u32, String, String) = tx
        .query_row(
            "SELECT balance_minor, annual_rate_bp, name, currency FROM debts WHERE id = ?1",
            [deuda],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .map_err(|_| ScError::NotFound)?;
    let ya_cobrado: i64 = tx
        .query_row(
            "SELECT coalesce(sum(interest_minor), 0) FROM debt_payments
             WHERE debt_id = ?1 AND substr(paid_on, 1, 7) = substr(?2, 1, 7)",
            params![deuda, fecha],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    let del_mes = (interes_mensual(saldo, tasa) - ya_cobrado).clamp(0, monto - extra);
    let capital = (monto - del_mes).min(saldo);
    let interes = monto - capital;
    let mov = match cuenta {
        Some(c) => {
            let cat = crate::categorias::por_clave(&tx, "interest_paid")?;
            Some(crate::movimientos::insertar(
                &tx,
                &crate::movimientos::NuevoMovimiento {
                    cuenta: c,
                    tipo: "expense".into(),
                    monto_minor: crate::movimientos::en_moneda_de_cuenta(&tx, monto, &moneda, c)?,
                    fecha: fecha.to_owned(),
                    descripcion: nombre,
                    comercio: None,
                    categoria: cat,
                    bolsillo: None,
                    contrapartida: None,
                    cuotas: None,
                    notas: None,
                    pendiente: None,
                },
                "manual",
                None,
                None,
            )?)
        }
        None => None,
    };
    tx.execute(
        "INSERT INTO debt_payments (debt_id, amount_minor, extra_minor, interest_minor, paid_on, transaction_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![deuda, monto, extra, interes, fecha, mov],
    )
    .map_err(fallo)?;
    tx.execute(
        "UPDATE debts SET balance_minor = ?2,
            closed_at = CASE WHEN ?2 = 0 THEN ?3 ELSE NULL END WHERE id = ?1",
        params![deuda, saldo - capital, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// Deshace el último pago registrado: devuelve el capital al saldo, reabre la deuda y
/// borra el gasto que creó.
///
/// # Errors
///
/// [`ScError::NotFound`] si la deuda no tiene pagos.
pub fn deshacer_abono(db: &BaseDeDatos, deuda: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let (id, capital, mov): (i64, i64, Option<i64>) = tx
        .query_row(
            "SELECT id, amount_minor - interest_minor, transaction_id FROM debt_payments
             WHERE debt_id = ?1 ORDER BY id DESC LIMIT 1",
            [deuda],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .optional()
        .map_err(fallo)?
        .ok_or(ScError::NotFound)?;
    tx.execute("DELETE FROM debt_payments WHERE id = ?1", [id])
        .map_err(fallo)?;
    if let Some(m) = mov {
        crate::movimientos::borrar_en(&tx, &[m])?;
    }
    tx.execute(
        "UPDATE debts SET balance_minor = balance_minor + ?2, closed_at = NULL WHERE id = ?1",
        params![deuda, capital],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Deuda>> {
    let base = crate::perfil::moneda(conn)?;
    let mut st = conn
        .prepare(
            "SELECT d.id, d.name, d.lender, d.kind, d.principal_minor, d.balance_minor, d.currency,
                d.annual_rate_bp, d.min_payment_minor, d.due_day, d.term_months, d.started_on,
                d.account_id, d.closed_at,
                coalesce((SELECT sum(interest_minor) FROM debt_payments p WHERE p.debt_id = d.id), 0),
                (SELECT paid_on FROM debt_payments p WHERE p.debt_id = d.id ORDER BY p.id DESC LIMIT 1)
             FROM debts d ORDER BY d.closed_at IS NOT NULL, d.balance_minor DESC",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            let inicial: i64 = f.get(4)?;
            let saldo: i64 = f.get(5)?;
            Ok(Deuda {
                id: f.get(0)?,
                nombre: f.get(1)?,
                acreedor: f.get(2)?,
                tipo: f.get(3)?,
                capital_inicial_minor: inicial,
                saldo_minor: saldo,
                moneda: f.get(6)?,
                tasa_ea_bp: f.get(7)?,
                cuota_minima_minor: f.get(8)?,
                dia_pago: f.get(9)?,
                plazo_meses: f.get(10)?,
                inicio: f.get(11)?,
                cuenta: f.get(12)?,
                cerrada: f.get(13)?,
                avance_pct: if inicial > 0 {
                    u8::try_from(((inicial - saldo).max(0) * 100 / inicial).min(100)).unwrap_or(0)
                } else {
                    100
                },
                intereses_pagados_minor: f.get(14)?,
                cuota_base_minor: None,
                ultimo_pago: f.get(15)?,
            })
        })
        .map_err(fallo)?;
    let mut v: Vec<Deuda> = filas.collect::<Result<_, _>>().map_err(fallo)?;
    for d in &mut v {
        d.cuota_base_minor =
            crate::laboratorio::convertir(conn, d.cuota_minima_minor, &d.moneda, &base)?;
    }
    Ok(v)
}

/// Simula pagar todas las deudas abiertas en la moneda principal: el presupuesto es uno
/// solo, así que cada saldo y cada cuota se convierten antes de sumarlos. Las que no
/// tienen tasa quedan fuera y el plan dice cuáles.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si falla la base.
pub fn plan(conn: &Connection, presupuesto: i64, estrategia: Estrategia) -> ScResult<Plan> {
    let base = crate::perfil::moneda(conn)?;
    let mut deudas = Vec::new();
    let mut sin_tasa: Vec<String> = Vec::new();
    for mut d in listar(conn)?.into_iter().filter(|d| d.cerrada.is_none()) {
        let saldo = crate::laboratorio::convertir(conn, d.saldo_minor, &d.moneda, &base)?;
        match (saldo, d.cuota_base_minor) {
            (Some(saldo), Some(cuota)) => {
                d.saldo_minor = saldo;
                d.cuota_minima_minor = cuota;
                deudas.push(d);
            }
            _ if !sin_tasa.contains(&d.moneda) => sin_tasa.push(d.moneda),
            _ => {}
        }
    }
    let mut plan = simular(&deudas, presupuesto, estrategia);
    plan.sin_tasa = sin_tasa;
    Ok(plan)
}

// --- Matemática pura ---------------------------------------------------------

/// Tasa mensual equivalente a una efectiva anual en puntos básicos.
#[must_use]
pub fn tasa_mensual(ea_bp: u32) -> f64 {
    (1.0 + f64::from(ea_bp) / 10_000.0).powf(1.0 / 12.0) - 1.0
}

#[must_use]
pub fn interes_mensual(saldo: i64, ea_bp: u32) -> i64 {
    (saldo as f64 * tasa_mensual(ea_bp)).round() as i64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Estrategia {
    /// Primero la de menor saldo: victorias rápidas.
    BolaDeNieve,
    /// Primero la de mayor tasa: menos interés.
    Avalancha,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Liquidacion {
    #[ts(type = "number")]
    pub deuda: i64,
    pub nombre: String,
    /// Mes (1 = el próximo) en que queda liquidada.
    pub mes: u32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub estrategia: Estrategia,
    pub meses: u32,
    #[ts(type = "number")]
    pub intereses_minor: i64,
    pub orden: Vec<Liquidacion>,
    /// Saldo total al final de cada mes, para la gráfica.
    #[ts(type = "Array<number>")]
    pub saldos: Vec<i64>,
    /// `false` si el presupuesto no alcanza ni para los intereses.
    pub alcanza: bool,
    /// Monedas de las deudas que no entraron en la simulación por falta de tasa.
    pub sin_tasa: Vec<String>,
}

/// Simula pagar todas las deudas con `presupuesto` mensual. Las mínimas se pagan
/// siempre; lo que sobra va a la deuda prioritaria según la estrategia, y cuando
/// una se liquida su cuota se suma a la siguiente.
#[must_use]
pub fn simular(deudas: &[Deuda], presupuesto: i64, estrategia: Estrategia) -> Plan {
    let mut v: Vec<(i64, String, i64, u32, i64)> = deudas
        .iter()
        .filter(|d| d.cerrada.is_none() && d.saldo_minor > 0)
        .map(|d| {
            (
                d.id,
                d.nombre.clone(),
                d.saldo_minor,
                d.tasa_ea_bp,
                d.cuota_minima_minor,
            )
        })
        .collect();
    match estrategia {
        Estrategia::BolaDeNieve => v.sort_by_key(|x| (x.2, std::cmp::Reverse(x.3))),
        Estrategia::Avalancha => v.sort_by_key(|x| (std::cmp::Reverse(x.3), x.2)),
    }
    let mut plan = Plan {
        estrategia,
        meses: 0,
        intereses_minor: 0,
        orden: Vec::new(),
        saldos: Vec::new(),
        alcanza: true,
        sin_tasa: Vec::new(),
    };
    while v.iter().any(|x| x.2 > 0) {
        plan.meses += 1;
        if plan.meses > MAX_MESES {
            plan.alcanza = false;
            break;
        }
        let mut disponible = presupuesto;
        for x in &mut v {
            if x.2 > 0 {
                let i = interes_mensual(x.2, x.3);
                x.2 += i;
                plan.intereses_minor += i;
            }
        }
        for x in &mut v {
            if x.2 > 0 {
                let pago = x.4.min(x.2).min(disponible.max(0));
                x.2 -= pago;
                disponible -= pago;
            }
        }
        for x in &mut v {
            if x.2 > 0 && disponible > 0 {
                let pago = disponible.min(x.2);
                x.2 -= pago;
                disponible -= pago;
            }
        }
        for x in &v {
            if x.2 == 0 && !plan.orden.iter().any(|l| l.deuda == x.0) {
                plan.orden.push(Liquidacion {
                    deuda: x.0,
                    nombre: x.1.clone(),
                    mes: plan.meses,
                });
            }
        }
        plan.saldos.push(v.iter().map(|x| x.2).sum());
        if disponible == presupuesto && v.iter().any(|x| x.2 > 0) {
            plan.alcanza = false;
            break;
        }
    }
    plan
}

/// Cuánto interés y cuántos meses ahorra un abono extra mensual sobre una deuda.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ImpactoAbono {
    pub meses_sin: u32,
    pub meses_con: u32,
    #[ts(type = "number")]
    pub intereses_sin_minor: i64,
    #[ts(type = "number")]
    pub intereses_con_minor: i64,
}

#[must_use]
pub fn impacto_abono(d: &Deuda, extra_mensual: i64) -> ImpactoAbono {
    let base = d.cuota_minima_minor;
    let sin = simular(std::slice::from_ref(d), base, Estrategia::Avalancha);
    let con = simular(
        std::slice::from_ref(d),
        base + extra_mensual.max(0),
        Estrategia::Avalancha,
    );
    ImpactoAbono {
        meses_sin: sin.meses,
        meses_con: con.meses,
        intereses_sin_minor: sin.intereses_minor,
        intereses_con_minor: con.intereses_minor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(id: i64, saldo: i64, tasa: u32, minima: i64) -> Deuda {
        Deuda {
            id,
            nombre: format!("D{id}"),
            acreedor: None,
            tipo: "loan".into(),
            capital_inicial_minor: saldo,
            saldo_minor: saldo,
            moneda: "COP".into(),
            tasa_ea_bp: tasa,
            cuota_minima_minor: minima,
            dia_pago: None,
            plazo_meses: None,
            inicio: "2026-01-01".into(),
            cuenta: None,
            cerrada: None,
            avance_pct: 0,
            intereses_pagados_minor: 0,
            cuota_base_minor: Some(minima),
            ultimo_pago: None,
        }
    }

    #[test]
    fn la_tasa_mensual_de_un_12_ea_es_cercana_a_0_95() {
        assert!((tasa_mensual(1_200) - 0.009_488_8).abs() < 1e-6);
    }

    #[test]
    fn avalancha_paga_menos_interes_y_bola_de_nieve_liquida_antes_la_pequena() {
        let v = [
            d(1, 1_000_000, 1_000, 50_000),
            d(2, 5_000_000, 3_500, 150_000),
        ];
        let a = simular(&v, 500_000, Estrategia::Avalancha);
        let b = simular(&v, 500_000, Estrategia::BolaDeNieve);
        assert!(a.alcanza && b.alcanza);
        assert!(a.intereses_minor <= b.intereses_minor);
        assert_eq!(b.orden[0].deuda, 1);
        assert_eq!(a.orden[0].deuda, 2);
        assert_eq!(*a.saldos.last().unwrap(), 0);
    }

    #[test]
    fn un_presupuesto_que_no_cubre_intereses_no_alcanza() {
        let v = [d(1, 10_000_000, 4_000, 10_000)];
        assert!(!simular(&v, 10_000, Estrategia::Avalancha).alcanza);
    }

    #[test]
    fn un_abono_extra_ahorra_meses_e_interes() {
        let i = impacto_abono(&d(1, 3_000_000, 2_400, 150_000), 100_000);
        assert!(i.meses_con < i.meses_sin);
        assert!(i.intereses_con_minor < i.intereses_sin_minor);
    }

    fn nueva(moneda: &str, saldo: i64, tasa: u32) -> NuevaDeuda {
        NuevaDeuda {
            nombre: "Crédito".into(),
            acreedor: None,
            tipo: "loan".into(),
            capital_inicial_minor: saldo,
            saldo_minor: saldo,
            moneda: moneda.into(),
            tasa_ea_bp: tasa,
            cuota_minima_minor: saldo / 10,
            dia_pago: None,
            plazo_meses: None,
            inicio: "2026-01-01".into(),
            cuenta: None,
        }
    }

    fn unica(db: &BaseDeDatos) -> Deuda {
        listar(&db.conexion().unwrap()).unwrap().remove(0)
    }

    #[test]
    fn el_interes_de_un_mes_se_cobra_una_sola_vez_aunque_se_pague_en_partes() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(&db, &nueva("COP", 10_000_000, 2_400)).unwrap();
        let del_mes = interes_mensual(10_000_000, 2_400);
        // La primera parte no alcanza ni para el interés: falta el resto.
        abonar(&db, id, del_mes / 2, 0, "2026-11-05", None).unwrap();
        assert_eq!(unica(&db).saldo_minor, 10_000_000);
        abonar(&db, id, 1_000_000, 0, "2026-11-20", None).unwrap();
        assert_eq!(unica(&db).intereses_pagados_minor, del_mes);
        let saldo = unica(&db).saldo_minor;
        assert_eq!(saldo, 10_000_000 + del_mes - (del_mes / 2 + 1_000_000));
        // Un tercer pago del mismo mes va entero a capital; el del mes siguiente, no.
        abonar(&db, id, 500_000, 0, "2026-11-28", None).unwrap();
        assert_eq!(unica(&db).saldo_minor, saldo - 500_000);
        abonar(&db, id, 500_000, 0, "2026-12-05", None).unwrap();
        assert!(unica(&db).intereses_pagados_minor > del_mes);
    }

    #[test]
    fn el_abono_extra_va_entero_a_capital() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(&db, &nueva("COP", 10_000_000, 2_400)).unwrap();
        abonar(&db, id, 300_000, 300_000, "2026-11-05", None).unwrap();
        assert_eq!(unica(&db).saldo_minor, 9_700_000);
        assert_eq!(unica(&db).intereses_pagados_minor, 0);
    }

    #[test]
    fn deshacer_un_pago_deja_la_deuda_y_la_cuenta_como_estaban() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(&db, &nueva("COP", 1_000_000, 1_200)).unwrap();
        // Paga de más: cierra la deuda y el exceso queda como otros cargos.
        abonar(&db, id, 1_500_000, 0, "2026-11-05", Some(1)).unwrap();
        let d = unica(&db);
        assert_eq!(d.saldo_minor, 0);
        assert!(d.cerrada.is_some());
        assert_eq!(d.intereses_pagados_minor, 500_000);
        deshacer_abono(&db, id).unwrap();
        let d = unica(&db);
        assert_eq!(
            (d.saldo_minor, d.cerrada, d.ultimo_pago),
            (1_000_000, None, None)
        );
        let conn = db.conexion().unwrap();
        let cuentas = crate::cuentas::listar(&conn, false).unwrap();
        assert_eq!(cuentas[0].saldo_minor, 10_000_000);
        drop(conn);
        assert_eq!(deshacer_abono(&db, id), Err(ScError::NotFound));
    }

    #[test]
    fn pagar_una_deuda_en_dolares_desde_pesos_usa_la_tasa_o_la_pide() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(&db, &nueva("USD", 100_000, 0)).unwrap();
        assert_eq!(
            abonar(&db, id, 1_000, 0, "2026-11-05", Some(1)),
            Err(ScError::RateMissing)
        );
        assert_eq!(
            unica(&db).saldo_minor,
            100_000,
            "sin tasa no se guarda nada"
        );
        assert_eq!(unica(&db).cuota_base_minor, None);
        {
            let conn = db.conexion().unwrap();
            assert_eq!(
                plan(&conn, 1_000_000, Estrategia::Avalancha)
                    .unwrap()
                    .sin_tasa,
                vec!["USD"]
            );
            crate::laboratorio::fijar_tasa(&conn, "USD", "COP", 4_000.0, "manual").unwrap();
        }
        abonar(&db, id, 1_000, 0, "2026-11-05", Some(1)).unwrap();
        let conn = db.conexion().unwrap();
        let saldo = crate::cuentas::listar(&conn, false).unwrap()[0].saldo_minor;
        assert_eq!(saldo, 10_000_000 - 4_000_000, "10 dólares son 40.000 pesos");
        // 990 dólares a 10 dólares al mes de cuota: 99 meses en pesos con el mismo ritmo.
        let p = plan(&conn, 4_000_000, Estrategia::Avalancha).unwrap();
        assert_eq!((p.meses, p.sin_tasa.len()), (99, 0));
    }
}

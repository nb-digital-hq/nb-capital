//! Pronóstico de productos financieros: tarjetas de crédito, adelantos y CDT.
//!
//! Tarjetas: el día óptimo de compra (justo después del corte, para tener el
//! máximo de días antes de pagar), cuánto cuesta diferir a cuotas frente a pagar
//! de contado, el uso del cupo y la cuota de manejo anualizada. CDT: rendimiento
//! bruto, retención en la fuente y neto al vencimiento, con aviso de renovación.

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::fallo;
use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::fechas;

// --- Tarjetas -----------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Tarjeta {
    #[ts(type = "number")]
    pub cuenta: i64,
    pub nombre: String,
    pub moneda: String,
    #[ts(type = "number")]
    pub deuda_minor: i64,
    #[ts(type = "number | null")]
    pub cupo_minor: Option<i64>,
    /// Uso del cupo en porcentaje (0..=100+).
    pub uso_pct: Option<u16>,
    pub proximo_corte: Option<String>,
    pub proximo_pago: Option<String>,
    /// El mejor día para comprar: el siguiente al corte.
    pub dia_optimo: Option<String>,
    /// Días de financiación sin intereses si se compra hoy.
    pub dias_de_gracia_hoy: Option<i64>,
    #[ts(type = "number | null")]
    pub cuota_manejo_anual_minor: Option<i64>,
}

/// El mejor día para comprar: el siguiente a un corte. Si hoy es ese día, hoy.
#[must_use]
pub fn dia_optimo(hoy: NaiveDate, dia_corte: u32) -> NaiveDate {
    let ayer = hoy.pred_opt().unwrap_or(hoy);
    if crate::agenda::proximo_dia_del_mes(ayer, dia_corte) == ayer {
        return hoy;
    }
    let corte = crate::agenda::proximo_dia_del_mes(hoy, dia_corte);
    corte.succ_opt().unwrap_or(corte)
}

/// Días entre comprar `hoy` y el pago que cubre esa compra. Pura.
#[must_use]
pub fn dias_de_gracia(hoy: NaiveDate, dia_corte: u32, dia_pago: u32) -> i64 {
    let corte = crate::agenda::proximo_dia_del_mes(hoy, dia_corte);
    let pago = crate::agenda::proximo_dia_del_mes(corte.succ_opt().unwrap_or(corte), dia_pago);
    (pago - hoy).num_days()
}

pub fn tarjetas(conn: &Connection) -> ScResult<Vec<Tarjeta>> {
    let hoy = fechas::hoy();
    Ok(crate::cuentas::listar(conn, false)?
        .into_iter()
        .filter(|c| c.tipo == "credit_card")
        .map(|c| {
            let deuda = (-c.saldo_minor).max(0);
            let corte = c.dia_corte.map(u32::from);
            let pago = c.dia_pago.map(u32::from);
            Tarjeta {
                cuenta: c.id,
                nombre: c.nombre,
                moneda: c.moneda,
                deuda_minor: deuda,
                cupo_minor: c.cupo_minor,
                uso_pct: c
                    .cupo_minor
                    .filter(|x| *x > 0)
                    .map(|x| u16::try_from(deuda * 100 / x).unwrap_or(u16::MAX)),
                proximo_corte: corte
                    .map(|d| fechas::clave(crate::agenda::proximo_dia_del_mes(hoy, d))),
                proximo_pago: pago
                    .map(|d| fechas::clave(crate::agenda::proximo_dia_del_mes(hoy, d))),
                dia_optimo: corte.map(|d| fechas::clave(dia_optimo(hoy, d))),
                dias_de_gracia_hoy: corte.zip(pago).map(|(c, p)| dias_de_gracia(hoy, c, p)),
                cuota_manejo_anual_minor: c.cuota_manejo_minor.map(|x| x * 12),
            }
        })
        .collect())
}

/// Lo que cuesta diferir una compra a cuotas frente a pagarla de contado.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CostoCuotas {
    #[ts(type = "number")]
    pub cuota_minor: i64,
    #[ts(type = "number")]
    pub total_minor: i64,
    #[ts(type = "number")]
    pub intereses_minor: i64,
}

/// Cuota fija (sistema francés) de `monto` a `cuotas` meses con una tasa EA. Pura.
#[must_use]
pub fn costo_cuotas(monto: i64, cuotas: u16, ea_bp: u32) -> CostoCuotas {
    let n = f64::from(cuotas.max(1));
    let i = crate::deudas::tasa_mensual(ea_bp);
    let cuota = if i == 0.0 {
        monto as f64 / n
    } else {
        monto as f64 * i / (1.0 - (1.0 + i).powf(-n))
    };
    let cuota = cuota.round() as i64;
    let total = if cuotas <= 1 {
        monto
    } else {
        cuota * i64::from(cuotas)
    };
    CostoCuotas {
        cuota_minor: if cuotas <= 1 { monto } else { cuota },
        total_minor: total,
        intereses_minor: total - monto,
    }
}

// --- Adelantos (avances en efectivo) -----------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CostoAvance {
    #[ts(type = "number")]
    pub cuota_minor: i64,
    #[ts(type = "number")]
    pub comision_minor: i64,
    #[ts(type = "number")]
    pub intereses_minor: i64,
    /// Lo que sale del bolsillo en total: capital, intereses y comisión.
    #[ts(type = "number")]
    pub total_minor: i64,
    /// Cuánto más de lo recibido se paga, en puntos básicos.
    pub sobrecosto_bp: u32,
}

/// Costo de un adelanto de tarjeta o crédito rotativo: a diferencia de una
/// compra, causa intereses desde el primer día y suma una comisión fija por
/// retiro, así que se difiere a cuota fija y se añade la comisión. Pura.
#[must_use]
pub fn costo_avance(monto: i64, cuotas: u16, ea_bp: u32, comision_minor: i64) -> CostoAvance {
    let monto = monto.max(0);
    let comision = comision_minor.max(0);
    let cuotas = cuotas.max(1);
    // Con una sola cuota el adelanto igual causa un mes de intereses.
    let base = if cuotas == 1 {
        let i = crate::deudas::tasa_mensual(ea_bp);
        let intereses = (monto as f64 * i).round() as i64;
        CostoCuotas {
            cuota_minor: monto + intereses,
            total_minor: monto + intereses,
            intereses_minor: intereses,
        }
    } else {
        costo_cuotas(monto, cuotas, ea_bp)
    };
    let total = base.total_minor + comision;
    let sobrecosto = if monto == 0 {
        0
    } else {
        u32::try_from(((total - monto) as i128 * 10_000 / monto as i128).max(0)).unwrap_or(u32::MAX)
    };
    CostoAvance {
        cuota_minor: base.cuota_minor,
        comision_minor: comision,
        intereses_minor: base.intereses_minor,
        total_minor: total,
        sobrecosto_bp: sobrecosto,
    }
}

// --- CDT ----------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoCdt {
    pub entidad: String,
    #[ts(type = "number")]
    pub capital_minor: i64,
    pub moneda: String,
    pub tasa_ea_bp: u32,
    pub plazo_dias: u16,
    /// Retención en la fuente sobre los rendimientos, en puntos básicos.
    pub retencion_bp: u32,
    pub apertura: String,
    pub renovacion_automatica: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cdt {
    #[ts(type = "number")]
    pub id: i64,
    pub entidad: String,
    #[ts(type = "number")]
    pub capital_minor: i64,
    pub moneda: String,
    pub tasa_ea_bp: u32,
    pub plazo_dias: u16,
    pub retencion_bp: u32,
    pub apertura: String,
    pub vencimiento: String,
    pub dias_restantes: i64,
    pub renovacion_automatica: bool,
    #[ts(type = "number")]
    pub rendimiento_bruto_minor: i64,
    #[ts(type = "number")]
    pub retencion_minor: i64,
    #[ts(type = "number")]
    pub rendimiento_neto_minor: i64,
    pub cerrado: Option<String>,
}

/// Rendimiento bruto de un CDT: capitalización compuesta efectiva anual por
/// días (base 365). Pura.
#[must_use]
pub fn rendimiento_cdt(capital: i64, ea_bp: u32, dias: u16) -> i64 {
    let r = (1.0 + f64::from(ea_bp) / 10_000.0).powf(f64::from(dias) / 365.0) - 1.0;
    (capital as f64 * r).round() as i64
}

pub fn crear_cdt(db: &BaseDeDatos, c: &NuevoCdt) -> ScResult<i64> {
    if c.entidad.trim().is_empty()
        || c.entidad.chars().count() > 60
        || c.capital_minor <= 0
        || c.capital_minor > crate::movimientos::MAX_MONTO
        || !crate::perfil::moneda_valida(&c.moneda)
        || c.tasa_ea_bp > 10_000
        || !(1..=3650).contains(&c.plazo_dias)
        || c.retencion_bp > 10_000
        || fechas::de_clave(&c.apertura).is_none()
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO term_deposits (institution, principal_minor, currency, annual_rate_bp,
            term_days, withholding_bp, opened_on, auto_renew)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            c.entidad.trim(),
            c.capital_minor,
            c.moneda,
            c.tasa_ea_bp,
            c.plazo_dias,
            c.retencion_bp,
            c.apertura,
            c.renovacion_automatica
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn cerrar_cdt(db: &BaseDeDatos, id: i64, cerrar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE term_deposits SET closed_at = CASE WHEN ?2 THEN ?3 ELSE NULL END WHERE id = ?1",
        params![id, cerrar, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar_cdt(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM term_deposits WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn cdts(conn: &Connection) -> ScResult<Vec<Cdt>> {
    let hoy = fechas::hoy();
    let mut st = conn
        .prepare(
            "SELECT id, institution, principal_minor, currency, annual_rate_bp, term_days,
                withholding_bp, opened_on, auto_renew, closed_at
             FROM term_deposits ORDER BY closed_at IS NOT NULL, opened_on",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            let capital: i64 = f.get(2)?;
            let tasa: u32 = f.get(4)?;
            let plazo: u16 = f.get(5)?;
            let ret: u32 = f.get(6)?;
            let apertura: String = f.get(7)?;
            let vence = fechas::de_clave(&apertura)
                .map(|d| fechas::mas_dias(d, i64::from(plazo)))
                .unwrap_or(hoy);
            let bruto = rendimiento_cdt(capital, tasa, plazo);
            let retencion = (i128::from(bruto) * i128::from(ret) / 10_000) as i64;
            Ok(Cdt {
                id: f.get(0)?,
                entidad: f.get(1)?,
                capital_minor: capital,
                moneda: f.get(3)?,
                tasa_ea_bp: tasa,
                plazo_dias: plazo,
                retencion_bp: ret,
                apertura,
                vencimiento: fechas::clave(vence),
                dias_restantes: (vence - hoy).num_days(),
                renovacion_automatica: f.get(8)?,
                rendimiento_bruto_minor: bruto,
                retencion_minor: retencion,
                rendimiento_neto_minor: bruto - retencion,
                cerrado: f.get(9)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

#[cfg(test)]
mod tests {

    #[test]
    fn un_adelanto_cuesta_intereses_desde_el_primer_mes_mas_la_comision() {
        let a = super::costo_avance(10_000_000, 1, 3_000, 500_000);
        assert!(a.intereses_minor > 0, "una cuota también causa intereses");
        assert_eq!(a.comision_minor, 500_000);
        assert_eq!(a.total_minor, 10_000_000 + a.intereses_minor + 500_000);
        assert!(a.sobrecosto_bp > 500);
        let diferido = super::costo_avance(10_000_000, 12, 3_000, 500_000);
        assert!(diferido.intereses_minor > a.intereses_minor);
    }
    use super::*;

    fn d(t: &str) -> NaiveDate {
        fechas::de_clave(t).unwrap()
    }

    #[test]
    fn comprar_el_dia_despues_del_corte_da_la_mayor_gracia() {
        // Corte el 15, pago el 5 del mes siguiente.
        let despues = dias_de_gracia(d("2027-01-16"), 15, 5);
        let antes = dias_de_gracia(d("2027-01-14"), 15, 5);
        assert!(despues > antes);
        assert_eq!(antes, 22);
        assert_eq!(despues, 48);
        assert_eq!(dia_optimo(d("2027-01-16"), 15), d("2027-01-16"));
        assert_eq!(dia_optimo(d("2027-01-20"), 15), d("2027-02-16"));
    }

    #[test]
    fn diferir_a_cuotas_cuesta_intereses_y_de_contado_no() {
        let contado = costo_cuotas(1_200_000, 1, 2_800);
        assert_eq!(contado.intereses_minor, 0);
        let doce = costo_cuotas(1_200_000, 12, 2_800);
        assert!(doce.intereses_minor > 100_000 && doce.intereses_minor < 200_000);
    }

    #[test]
    fn un_cdt_a_un_ano_rinde_su_tasa() {
        assert_eq!(rendimiento_cdt(10_000_000, 1_000, 365), 1_000_000);
    }
}

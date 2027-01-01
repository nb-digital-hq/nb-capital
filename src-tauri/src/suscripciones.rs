//! Radar de suscripciones y pruebas gratis.
//!
//! Inventario de pagos recurrentes con su costo anualizado, el próximo cobro y el
//! fin de cada prueba gratis. Registrar el cobro crea el gasto y adelanta la
//! fecha al siguiente ciclo. La detección sugiere suscripciones a partir de
//! gastos que se repiten con el mismo comercio y monto parecido.

use std::collections::BTreeMap;

use chrono::{Datelike, Months, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const CICLOS: [&str; 5] = ["weekly", "monthly", "quarterly", "semiannual", "yearly"];

/// Preferencia local: el día del mes (29, 30 o 31) de cada suscripción que se cobra a fin
/// de mes, por id. `next_charge_on` solo guarda la fecha siguiente, y tras un febrero ya no
/// se sabría si era el 28 o el 31.
const PREF_DIAS: &str = "dias_de_cobro";

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaSuscripcion {
    pub nombre: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub moneda: String,
    pub ciclo: String,
    pub proximo_cobro: String,
    pub fin_prueba: Option<String>,
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    pub avisar_dias_antes: u8,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Suscripcion {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub moneda: String,
    pub ciclo: String,
    pub proximo_cobro: String,
    pub fin_prueba: Option<String>,
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    pub avisar_dias_antes: u8,
    pub cancelada: Option<String>,
    #[ts(type = "number")]
    pub anual_minor: i64,
    /// El costo anual en la moneda principal; `None` si falta la tasa de cambio.
    #[ts(type = "number | null")]
    pub anual_base_minor: Option<i64>,
}

/// Cuántas veces se cobra al año. Pura.
#[must_use]
pub fn cobros_al_ano(ciclo: &str) -> i64 {
    match ciclo {
        "weekly" => 52,
        "monthly" => 12,
        "quarterly" => 4,
        "semiannual" => 2,
        _ => 1,
    }
}

/// La fecha del cobro siguiente a `fecha`, en el día `dia` del mes o en el último si ese
/// mes es más corto: 31 de enero → 28 de febrero → 31 de marzo. Pura.
#[must_use]
pub fn siguiente(fecha: NaiveDate, ciclo: &str, dia: u32) -> NaiveDate {
    let meses = match ciclo {
        "weekly" => return fechas::mas_dias(fecha, 7),
        "monthly" => 1,
        "quarterly" => 3,
        "semiannual" => 6,
        _ => 12,
    };
    let d = fecha
        .checked_add_months(Months::new(meses))
        .unwrap_or(fecha);
    d.with_day(dia.clamp(1, crate::agenda::ultimo_dia(d.year(), d.month())))
        .unwrap_or(d)
}

/// El día del mes en que se cobra: el recordado si `fecha` cayó en el último día de un mes
/// más corto; si no, el de la propia fecha. Pura.
fn dia_de_cobro(fecha: NaiveDate, recordado: Option<u32>) -> u32 {
    let ultimo = crate::agenda::ultimo_dia(fecha.year(), fecha.month());
    match recordado {
        Some(d) if d > fecha.day() && fecha.day() == ultimo => d,
        _ => fecha.day(),
    }
}

fn dias_de_cobro(conn: &Connection) -> ScResult<BTreeMap<String, u32>> {
    Ok(crate::preferencias::leer(conn, PREF_DIAS)?
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default())
}

/// Recuerda el día de cobro si es 29, 30 o 31; los demás existen en todos los meses.
fn recordar_dia(conn: &Connection, id: i64, dia: u32) -> ScResult<()> {
    let mut dias = dias_de_cobro(conn)?;
    let clave = id.to_string();
    let antes = dias.get(&clave).copied();
    if dia > 28 {
        dias.insert(clave, dia);
    } else {
        dias.remove(&clave);
    }
    if antes == Some(dia).filter(|d| *d > 28) {
        return Ok(());
    }
    crate::preferencias::escribir(conn, PREF_DIAS, &serde_json::json!(dias))
}

fn validar(s: &NuevaSuscripcion) -> ScResult<()> {
    if s.nombre.trim().is_empty()
        || s.nombre.chars().count() > 60
        || s.monto_minor <= 0
        || s.monto_minor > crate::movimientos::MAX_MONTO
        || !crate::perfil::moneda_valida(&s.moneda)
        || !CICLOS.contains(&s.ciclo.as_str())
        || fechas::de_clave(&s.proximo_cobro).is_none()
        || s.fin_prueba
            .as_deref()
            .is_some_and(|f| fechas::de_clave(f).is_none())
        || s.avisar_dias_antes > 30
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

fn dia_de(clave: &str) -> u32 {
    fechas::de_clave(clave).map_or(1, |d| d.day())
}

pub fn crear(db: &BaseDeDatos, s: &NuevaSuscripcion) -> ScResult<i64> {
    validar(s)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO subscriptions (name, amount_minor, currency, cycle, next_charge_on,
            trial_ends_on, account_id, category_id, remind_days_before)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            s.nombre.trim(),
            s.monto_minor,
            s.moneda,
            s.ciclo,
            s.proximo_cobro,
            s.fin_prueba,
            s.cuenta,
            s.categoria,
            s.avisar_dias_antes
        ],
    )
    .map_err(fallo)?;
    let id = tx.last_insert_rowid();
    recordar_dia(&tx, id, dia_de(&s.proximo_cobro))?;
    tx.commit().map_err(fallo)?;
    Ok(id)
}

pub fn editar(db: &BaseDeDatos, id: i64, s: &NuevaSuscripcion) -> ScResult<()> {
    validar(s)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let antes: String = tx
        .query_row(
            "SELECT next_charge_on FROM subscriptions WHERE id = ?1",
            [id],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?
        .ok_or(ScError::NotFound)?;
    // Cambiar el nombre de una que hoy cae el 28 de febrero no le quita su día 31.
    if antes != s.proximo_cobro {
        recordar_dia(&tx, id, dia_de(&s.proximo_cobro))?;
    }
    if tx
        .execute(
            "UPDATE subscriptions SET name = ?2, amount_minor = ?3, currency = ?4, cycle = ?5,
                next_charge_on = ?6, trial_ends_on = ?7, account_id = ?8, category_id = ?9,
                remind_days_before = ?10 WHERE id = ?1",
            params![
                id,
                s.nombre.trim(),
                s.monto_minor,
                s.moneda,
                s.ciclo,
                s.proximo_cobro,
                s.fin_prueba,
                s.cuenta,
                s.categoria,
                s.avisar_dias_antes
            ],
        )
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    tx.commit().map_err(fallo)
}

pub fn cancelar(db: &BaseDeDatos, id: i64, cancelar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE subscriptions SET cancelled_on = CASE WHEN ?2 THEN ?3 ELSE NULL END WHERE id = ?1",
        params![id, cancelar, fechas::clave(fechas::hoy())],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM subscriptions WHERE id = ?1", [id])
        .map_err(fallo)?;
    recordar_dia(&conn, id, 0)
}

/// Registra el cobro: crea el gasto (si tiene cuenta, en la moneda de esa cuenta) y
/// adelanta la fecha.
pub fn cobrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let s = listar(&tx)?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or(ScError::NotFound)?;
    if let Some(cuenta) = s.cuenta {
        crate::movimientos::insertar(
            &tx,
            &crate::movimientos::NuevoMovimiento {
                cuenta,
                tipo: "expense".into(),
                monto_minor: crate::movimientos::en_moneda_de_cuenta(
                    &tx,
                    s.monto_minor,
                    &s.moneda,
                    cuenta,
                )?,
                fecha: s.proximo_cobro.clone(),
                descripcion: s.nombre.clone(),
                comercio: Some(s.nombre.clone()),
                categoria: s.categoria,
                bolsillo: None,
                contrapartida: None,
                cuotas: None,
                notas: None,
                pendiente: None,
            },
            "manual",
            None,
            None,
        )?;
    }
    let base = fechas::de_clave(&s.proximo_cobro).unwrap_or_else(fechas::hoy);
    let dia = dia_de_cobro(base, dias_de_cobro(&tx)?.get(&id.to_string()).copied());
    tx.execute(
        "UPDATE subscriptions SET next_charge_on = ?2, trial_ends_on = NULL WHERE id = ?1",
        params![id, fechas::clave(siguiente(base, &s.ciclo, dia))],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Suscripcion>> {
    let mut st = conn
        .prepare(
            "SELECT id, name, amount_minor, currency, cycle, next_charge_on, trial_ends_on,
                account_id, category_id, remind_days_before, cancelled_on
             FROM subscriptions ORDER BY cancelled_on IS NOT NULL, next_charge_on",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            let monto: i64 = f.get(2)?;
            let ciclo: String = f.get(4)?;
            Ok(Suscripcion {
                id: f.get(0)?,
                nombre: f.get(1)?,
                monto_minor: monto,
                moneda: f.get(3)?,
                anual_minor: monto * cobros_al_ano(&ciclo),
                ciclo,
                proximo_cobro: f.get(5)?,
                fin_prueba: f.get(6)?,
                cuenta: f.get(7)?,
                categoria: f.get(8)?,
                avisar_dias_antes: f.get(9)?,
                cancelada: f.get(10)?,
                anual_base_minor: None,
            })
        })
        .map_err(fallo)?;
    let mut v: Vec<Suscripcion> = filas.collect::<Result<_, _>>().map_err(fallo)?;
    let base = crate::perfil::moneda(conn)?;
    for s in &mut v {
        s.anual_base_minor = crate::laboratorio::convertir(conn, s.anual_minor, &s.moneda, &base)?;
    }
    Ok(v)
}

/// Una posible suscripción encontrada en los gastos.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Candidata {
    pub comercio: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub moneda: String,
    pub veces: u32,
    pub ultimo: String,
    /// El primer cobro mensual desde hoy, contando a partir del último.
    pub proximo: String,
    #[ts(type = "number")]
    pub cuenta: i64,
}

/// El primer cobro mensual posterior a `ultimo` que no queda antes de `hoy`. Pura.
fn primero_desde(ultimo: NaiveDate, hoy: NaiveDate) -> NaiveDate {
    let mut d = siguiente(ultimo, "monthly", ultimo.day());
    while d < hoy {
        d = siguiente(d, "monthly", ultimo.day());
    }
    d
}

/// Gastos del mismo comercio, en al menos tres meses distintos del último año,
/// con montos que no varían más de un 10 %, y que aún no están en el radar.
pub fn detectar(conn: &Connection) -> ScResult<Vec<Candidata>> {
    let desde = fechas::clave(fechas::mas_dias(fechas::hoy(), -400));
    let mut st = conn
        .prepare(
            "SELECT lower(trim(coalesce(merchant, description))) AS k,
                    max(coalesce(merchant, description)), avg(amount_minor), min(amount_minor),
                    max(amount_minor), currency, count(DISTINCT substr(occurred_on, 1, 7)),
                    max(occurred_on), max(account_id)
             FROM transactions
             WHERE kind = 'expense' AND occurred_on >= ?1 AND k <> ''
             GROUP BY k, currency
             HAVING count(DISTINCT substr(occurred_on, 1, 7)) >= 3
                AND max(amount_minor) * 10 <= min(amount_minor) * 11
                AND k NOT IN (SELECT lower(trim(name)) FROM subscriptions)
             ORDER BY count(*) DESC LIMIT 20",
        )
        .map_err(fallo)?;
    let hoy = fechas::hoy();
    let filas = st
        .query_map([desde], |f| {
            let ultimo: String = f.get(7)?;
            Ok(Candidata {
                comercio: f.get(1)?,
                monto_minor: f.get::<_, f64>(2)?.round() as i64,
                moneda: f.get(5)?,
                veces: f.get(6)?,
                proximo: fechas::clave(primero_desde(
                    fechas::de_clave(&ultimo).unwrap_or(hoy),
                    hoy,
                )),
                ultimo,
                cuenta: f.get(8)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(clave: &str) -> NaiveDate {
        fechas::de_clave(clave).unwrap()
    }

    #[test]
    fn el_mes_siguiente_de_un_31_cae_al_final_del_mes_y_vuelve_al_31() {
        let d = f("2027-01-31");
        assert_eq!(siguiente(d, "monthly", 31), f("2027-02-28"));
        assert_eq!(siguiente(f("2027-02-28"), "monthly", 31), f("2027-03-31"));
        assert_eq!(siguiente(f("2028-01-30"), "monthly", 30), f("2028-02-29"));
        assert_eq!(siguiente(f("2028-02-29"), "yearly", 29), f("2029-02-28"));
        assert_eq!(siguiente(d, "weekly", 31), f("2027-02-07"));
        assert_eq!(cobros_al_ano("quarterly"), 4);
        // Una detectada el 31 de enero, vista en marzo: el próximo es el 31 de marzo.
        assert_eq!(primero_desde(d, f("2027-03-10")), f("2027-03-31"));
        assert_eq!(primero_desde(d, f("2027-02-28")), f("2027-02-28"));
    }

    fn nueva(moneda: &str, proximo: &str) -> NuevaSuscripcion {
        NuevaSuscripcion {
            nombre: "Música".into(),
            monto_minor: 1_000,
            moneda: moneda.into(),
            ciclo: "monthly".into(),
            proximo_cobro: proximo.into(),
            fin_prueba: None,
            cuenta: Some(1),
            categoria: None,
            avisar_dias_antes: 3,
        }
    }

    #[test]
    fn un_cobro_del_31_sobrevive_a_febrero_y_a_cambiar_el_nombre() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(&db, &nueva("COP", "2027-01-31")).unwrap();
        let proximo = || {
            listar(&db.conexion().unwrap()).unwrap()[0]
                .proximo_cobro
                .clone()
        };
        cobrar(&db, id).unwrap();
        assert_eq!(proximo(), "2027-02-28");
        let mut s = nueva("COP", "2027-02-28");
        s.nombre = "Música familiar".into();
        editar(&db, id, &s).unwrap();
        for esperado in ["2027-03-31", "2027-04-30", "2027-05-31"] {
            cobrar(&db, id).unwrap();
            assert_eq!(proximo(), esperado);
        }
        // Si la persona cambia la fecha, manda la nueva.
        s.proximo_cobro = "2027-06-15".into();
        editar(&db, id, &s).unwrap();
        cobrar(&db, id).unwrap();
        assert_eq!(proximo(), "2027-07-15");
        borrar(&db, id).unwrap();
        assert!(dias_de_cobro(&db.conexion().unwrap()).unwrap().is_empty());
    }

    #[test]
    fn cobrar_en_dolares_desde_una_cuenta_en_pesos_usa_la_tasa_o_la_pide() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(&db, &nueva("USD", "2026-11-25")).unwrap();
        assert_eq!(cobrar(&db, id), Err(ScError::RateMissing));
        {
            let conn = db.conexion().unwrap();
            let s = &listar(&conn).unwrap()[0];
            assert_eq!(
                s.proximo_cobro, "2026-11-25",
                "sin tasa no se adelanta nada"
            );
            assert_eq!(s.anual_base_minor, None);
            crate::laboratorio::fijar_tasa(&conn, "USD", "COP", 4_000.0, "manual").unwrap();
        }
        cobrar(&db, id).unwrap();
        let conn = db.conexion().unwrap();
        // 10 dólares a 4.000 son 40.000 pesos.
        assert_eq!(
            crate::cuentas::listar(&conn, false).unwrap()[0].saldo_minor,
            10_000_000 - 4_000_000
        );
        assert_eq!(
            listar(&conn).unwrap()[0].anual_base_minor,
            Some(12 * 4_000_000)
        );
    }

    #[test]
    fn cobrar_crea_el_gasto_y_adelanta_la_fecha() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear(
            &db,
            &NuevaSuscripcion {
                nombre: "Música".into(),
                monto_minor: 1_690_000,
                moneda: "COP".into(),
                ciclo: "monthly".into(),
                proximo_cobro: "2026-11-25".into(),
                fin_prueba: None,
                cuenta: Some(1),
                categoria: None,
                avisar_dias_antes: 3,
            },
        )
        .unwrap();
        cobrar(&db, id).unwrap();
        let conn = db.conexion().unwrap();
        let s = &listar(&conn).unwrap()[0];
        assert_eq!(s.proximo_cobro, "2026-12-25");
        assert_eq!(s.anual_minor, 1_690_000 * 12);
        let gastos: i64 = conn
            .query_row("SELECT count(*) FROM transactions", [], |f| f.get(0))
            .unwrap();
        assert_eq!(gastos, 1);
    }
}

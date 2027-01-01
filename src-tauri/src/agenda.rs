//! La agenda financiera: lo que vence pronto, en una sola consulta.
//!
//! Alimenta los avisos del escritorio, el panel principal y la agenda que NB Hub
//! consolida de toda la suite. Es de solo lectura: calcula las fechas a partir de
//! lo registrado (día de corte y de pago de cada tarjeta, próximo cobro de cada
//! suscripción, cuota de cada deuda, cuotas del Cuaderno y vencimiento de CDT).

use chrono::{Datelike, NaiveDate};
use rusqlite::Connection;
use serde::Serialize;
use ts_rs::TS;

use crate::db::fallo;
use crate::error::ScResult;
use crate::fechas;

/// Qué clase de vencimiento es.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum TipoVencimiento {
    Suscripcion,
    PruebaGratis,
    CorteTarjeta,
    PagoTarjeta,
    CuotaDeuda,
    CobroCuaderno,
    VencimientoCdt,
}

/// Un vencimiento próximo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Vencimiento {
    pub tipo: TipoVencimiento,
    /// Id de la fila de origen (suscripción, cuenta, deuda, acuerdo o CDT).
    #[ts(type = "number")]
    pub origen: i64,
    pub nombre: String,
    /// Día en formato `AAAA-MM-DD`.
    pub fecha: String,
    #[ts(type = "number | null")]
    pub monto_minor: Option<i64>,
    pub moneda: Option<String>,
}

/// El próximo día `dia` del mes (1..=31) a partir de `desde`, incluido. Si el mes
/// no tiene ese día, cae en su último día.
#[must_use]
pub fn proximo_dia_del_mes(desde: NaiveDate, dia: u32) -> NaiveDate {
    let en_mes = |anio: i32, mes: u32| {
        let ultimo = ultimo_dia(anio, mes);
        NaiveDate::from_ymd_opt(anio, mes, dia.clamp(1, ultimo)).unwrap_or(desde)
    };
    let este = en_mes(desde.year(), desde.month());
    if este >= desde {
        return este;
    }
    let (a, m) = if desde.month() == 12 {
        (desde.year() + 1, 1)
    } else {
        (desde.year(), desde.month() + 1)
    };
    en_mes(a, m)
}

/// Último día del mes.
#[must_use]
pub fn ultimo_dia(anio: i32, mes: u32) -> u32 {
    let (a, m) = if mes == 12 {
        (anio + 1, 1)
    } else {
        (anio, mes + 1)
    };
    NaiveDate::from_ymd_opt(a, m, 1)
        .and_then(|d| d.pred_opt())
        .map_or(28, |d| d.day())
}

fn fecha(texto: &str) -> Option<NaiveDate> {
    fechas::de_clave(texto.get(..10)?)
}

/// Todo lo que vence entre `desde` y `desde + dias`, ordenado por fecha. Lo que sigue sin
/// resolver de antes (cobros de suscripción y cuotas del Cuaderno) también está, con su
/// fecha real.
pub fn proximos(conn: &Connection, desde: NaiveDate, dias: i64) -> ScResult<Vec<Vencimiento>> {
    let hasta = fechas::mas_dias(desde, dias);
    let dentro = |d: NaiveDate| d >= desde && d <= hasta;
    let mut v = Vec::new();

    let mut st = conn
        .prepare(
            "SELECT id, name, amount_minor, currency, next_charge_on, trial_ends_on
             FROM subscriptions WHERE cancelled_on IS NULL",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, i64>(2)?,
                f.get::<_, String>(3)?,
                f.get::<_, String>(4)?,
                f.get::<_, Option<String>>(5)?,
            ))
        })
        .map_err(fallo)?;
    for fila in filas {
        let (id, nombre, monto, moneda, cobro, prueba) = fila.map_err(fallo)?;
        let fin_de_prueba = prueba.as_deref().and_then(fecha).filter(|d| dentro(*d));
        if let Some(d) = fin_de_prueba {
            v.push(Vencimiento {
                tipo: TipoVencimiento::PruebaGratis,
                origen: id,
                nombre: nombre.clone(),
                fecha: fechas::clave(d),
                monto_minor: Some(monto),
                moneda: Some(moneda.clone()),
            });
        }
        // Un cobro sin registrar sigue pendiente aunque su fecha haya pasado. El que llega al
        // acabar la prueba es el mismo hecho que su aviso, y salía dos veces.
        let es_el_de_la_prueba =
            |d: NaiveDate| fin_de_prueba.is_some_and(|p| d >= p && d <= fechas::mas_dias(p, 1));
        if let Some(d) = fecha(&cobro).filter(|d| *d <= hasta && !es_el_de_la_prueba(*d)) {
            v.push(Vencimiento {
                tipo: TipoVencimiento::Suscripcion,
                origen: id,
                nombre,
                fecha: fechas::clave(d),
                monto_minor: Some(monto),
                moneda: Some(moneda),
            });
        }
    }

    let mut st = conn
        .prepare(
            "SELECT id, name, statement_day, due_day FROM accounts
             WHERE kind = 'credit_card' AND archived = 0",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, Option<i64>>(2)?,
                f.get::<_, Option<i64>>(3)?,
            ))
        })
        .map_err(fallo)?;
    for fila in filas {
        let (id, nombre, corte, pago) = fila.map_err(fallo)?;
        for (dia, tipo) in [
            (corte, TipoVencimiento::CorteTarjeta),
            (pago, TipoVencimiento::PagoTarjeta),
        ] {
            let Some(dia) = dia.and_then(|d| u32::try_from(d).ok()) else {
                continue;
            };
            let d = proximo_dia_del_mes(desde, dia);
            if dentro(d) {
                v.push(Vencimiento {
                    tipo,
                    origen: id,
                    nombre: nombre.clone(),
                    fecha: fechas::clave(d),
                    monto_minor: None,
                    moneda: None,
                });
            }
        }
    }

    let mut st = conn
        .prepare(
            "SELECT id, name, due_day, min_payment_minor, currency FROM debts
             WHERE closed_at IS NULL AND due_day IS NOT NULL",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, i64>(2)?,
                f.get::<_, i64>(3)?,
                f.get::<_, String>(4)?,
            ))
        })
        .map_err(fallo)?;
    for fila in filas {
        let (id, nombre, dia, cuota, moneda) = fila.map_err(fallo)?;
        let d = proximo_dia_del_mes(desde, u32::try_from(dia).unwrap_or(1));
        if dentro(d) {
            v.push(Vencimiento {
                tipo: TipoVencimiento::CuotaDeuda,
                origen: id,
                nombre,
                fecha: fechas::clave(d),
                monto_minor: Some(cuota),
                moneda: Some(moneda),
            });
        }
    }

    for c in crate::cuaderno::cuotas_pendientes(conn, hasta)? {
        if let Some(d) = fecha(&c.fecha).filter(|d| *d <= hasta) {
            v.push(Vencimiento {
                tipo: TipoVencimiento::CobroCuaderno,
                origen: c.acuerdo,
                nombre: c.cliente,
                // La fecha real: una cuota vencida se muestra «hace N días», no «hoy».
                fecha: fechas::clave(d),
                monto_minor: Some(c.monto_minor),
                moneda: Some(c.moneda),
            });
        }
    }

    let mut st = conn
        .prepare(
            "SELECT id, institution, date(opened_on, '+' || term_days || ' days'), principal_minor, currency
             FROM term_deposits WHERE closed_at IS NULL",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, Option<String>>(2)?,
                f.get::<_, i64>(3)?,
                f.get::<_, String>(4)?,
            ))
        })
        .map_err(fallo)?;
    for fila in filas {
        let (id, nombre, vence, monto, moneda) = fila.map_err(fallo)?;
        if let Some(d) = vence.as_deref().and_then(fecha).filter(|d| dentro(*d)) {
            v.push(Vencimiento {
                tipo: TipoVencimiento::VencimientoCdt,
                origen: id,
                nombre,
                fecha: fechas::clave(d),
                monto_minor: Some(monto),
                moneda: Some(moneda),
            });
        }
    }

    v.sort_by(|a, b| a.fecha.cmp(&b.fecha).then(a.nombre.cmp(&b.nombre)));
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(t: &str) -> NaiveDate {
        fechas::de_clave(t).unwrap()
    }

    #[test]
    fn el_dia_31_cae_en_el_ultimo_del_mes() {
        assert_eq!(proximo_dia_del_mes(d("2027-02-10"), 31), d("2027-02-28"));
        assert_eq!(proximo_dia_del_mes(d("2028-02-10"), 31), d("2028-02-29"));
    }

    #[test]
    fn si_ya_paso_salta_al_mes_siguiente() {
        assert_eq!(proximo_dia_del_mes(d("2026-12-20"), 5), d("2027-01-05"));
        assert_eq!(proximo_dia_del_mes(d("2026-12-05"), 5), d("2026-12-05"));
    }

    #[test]
    fn un_cobro_de_suscripcion_atrasado_no_desaparece() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::suscribir(&db, 1); // Próximo cobro: 2026-12-01.
        let conn = db.conexion().unwrap();
        for hoy in ["2026-11-25", "2026-12-01", "2026-12-20"] {
            let v = proximos(&conn, d(hoy), 14).unwrap();
            assert_eq!(v.len(), 1, "{hoy}");
            assert_eq!(v[0].fecha, "2026-12-01");
        }
    }

    #[test]
    fn una_cuota_vencida_conserva_su_fecha_real() {
        use crate::cuaderno::{crear_acuerdo, crear_cliente, NuevoAcuerdo, NuevoCliente};
        let db = crate::db::BaseDeDatos::en_memoria().unwrap();
        let cliente = crear_cliente(
            &db,
            &NuevoCliente {
                nombre: "Cliente QA".into(),
                telefono: None,
                notas: None,
            },
        )
        .unwrap();
        crear_acuerdo(
            &db,
            &NuevoAcuerdo {
                cliente,
                tipo: "loan".into(),
                descripcion: "Préstamo".into(),
                total_minor: 30_000,
                moneda: "COP".into(),
                interes_bp: 0,
                cuotas: 3,
                cada_dias: 30,
                inicio: "2026-10-01".into(),
            },
        )
        .unwrap();
        let conn = db.conexion().unwrap();
        let v = proximos(&conn, d("2026-12-19"), 45).unwrap();
        let cobros: Vec<_> = v
            .iter()
            .filter(|x| x.tipo == TipoVencimiento::CobroCuaderno)
            .collect();
        assert!(!cobros.is_empty());
        // Las cuotas ya pasadas siguen con su fecha: la interfaz las muestra vencidas.
        assert!(cobros.iter().all(|x| x.fecha.as_str() <= "2026-12-30"));
        assert!(cobros.iter().any(|x| x.fecha.as_str() < "2026-12-19"));
    }

    #[test]
    fn el_fin_de_la_prueba_gratis_no_se_repite_con_su_primer_cobro() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::suscribir(&db, 1); // Próximo cobro: 2026-12-01.
        let conn = db.conexion().unwrap();
        let tipos = |prueba: &str| -> Vec<TipoVencimiento> {
            conn.execute("UPDATE subscriptions SET trial_ends_on = ?1", [prueba])
                .unwrap();
            let v = proximos(&conn, d("2026-11-25"), 14).unwrap();
            v.iter().map(|x| x.tipo).collect()
        };
        assert_eq!(tipos("2026-12-01"), [TipoVencimiento::PruebaGratis]);
        assert_eq!(tipos("2026-11-30"), [TipoVencimiento::PruebaGratis]);
        // Un cobro que no es el del final de la prueba sigue siendo otro aviso.
        assert_eq!(tipos("2026-11-26").len(), 2);
    }
}

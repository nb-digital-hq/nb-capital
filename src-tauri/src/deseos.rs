//! El Semáforo de Deseos: qué comprar hoy, qué esperar y qué no.
//!
//! Cruza cada deseo con el dinero disponible sin tocar el colchón de emergencia,
//! el flujo proyectado hasta el próximo pago y los compromisos que vencen antes.
//! Verde: se puede hoy. Amarillo: se puede, pero deja poco margen o conviene
//! esperar al día óptimo de la tarjeta. Rojo: hoy no; dice en cuánto tiempo se
//! logra con el ahorro habitual. Prioriza necesidades sobre gustos y, entre
//! iguales, la prioridad que la persona fijó.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoDeseo {
    pub titulo: String,
    #[ts(type = "number")]
    pub precio_minor: i64,
    pub moneda: String,
    /// 1 (alta) a 3 (baja).
    pub prioridad: u8,
    /// `need` (necesidad) o `want` (gusto).
    pub nivel: String,
    #[ts(type = "number | null")]
    pub bolsillo: Option<i64>,
    pub para_cuando: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub enum Luz {
    Verde,
    Amarillo,
    Rojo,
    /// El precio está en otra moneda y no hay tasa: no se puede comparar con lo disponible.
    SinTasa,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Deseo {
    #[ts(type = "number")]
    pub id: i64,
    pub titulo: String,
    #[ts(type = "number")]
    pub precio_minor: i64,
    pub moneda: String,
    pub prioridad: u8,
    pub nivel: String,
    #[ts(type = "number | null")]
    pub bolsillo: Option<i64>,
    pub para_cuando: Option<String>,
    pub comprado: Option<String>,
    /// El precio en la moneda principal, que es con lo que se compara.
    #[ts(type = "number | null")]
    pub precio_base_minor: Option<i64>,
    pub luz: Luz,
    /// Meses estimados para poder comprarlo si hoy está en rojo.
    pub meses_para_lograrlo: Option<u32>,
}

/// El contexto financiero con el que se evalúa.
#[derive(Debug, Clone, Copy, Default)]
pub struct Contexto {
    /// Disponible hoy, ya descontado el colchón.
    pub libre: i64,
    /// Compromisos que vencen antes del próximo pago.
    pub compromisos: i64,
    /// Ahorro neto mensual promedio (ingresos − gastos de los últimos 3 meses).
    pub ahorro_mensual: i64,
}

/// Evalúa los deseos en orden de prioridad consumiendo el disponible. Pura.
pub fn semaforo(deseos: &mut [Deseo], c: Contexto) {
    deseos.sort_by_key(|d| {
        (
            d.comprado.is_some(),
            d.nivel != "need",
            d.prioridad,
            d.precio_base_minor.unwrap_or(i64::MAX),
        )
    });
    let mut libre = c.libre - c.compromisos;
    for d in deseos.iter_mut().filter(|d| d.comprado.is_none()) {
        d.meses_para_lograrlo = None;
        let Some(precio) = d.precio_base_minor else {
            d.luz = Luz::SinTasa;
            continue;
        };
        let margen = libre - precio;
        d.luz = if margen >= libre / 4 && margen >= 0 {
            Luz::Verde
        } else if margen >= 0 {
            Luz::Amarillo
        } else {
            Luz::Rojo
        };
        if d.luz == Luz::Rojo {
            let falta = precio - libre.max(0);
            d.meses_para_lograrlo = (c.ahorro_mensual > 0).then(|| {
                u32::try_from((falta + c.ahorro_mensual - 1) / c.ahorro_mensual).unwrap_or(u32::MAX)
            });
        } else {
            libre -= precio;
        }
    }
}

pub fn contexto(conn: &Connection) -> ScResult<Contexto> {
    let perfil = crate::perfil::exigir(conn)?;
    let hoy = fechas::hoy();
    let desde = fechas::clave(fechas::mas_dias(hoy, -90));
    let (ingresos, gastos): (i64, i64) = conn
        .query_row(
            "SELECT coalesce(sum(CASE kind WHEN 'income' THEN amount_minor END), 0),
                    coalesce(sum(CASE kind WHEN 'expense' THEN amount_minor END), 0)
             FROM transactions WHERE occurred_on >= ?1 AND currency = ?2",
            params![desde, perfil.moneda],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .map_err(fallo)?;
    let gasto_mensual = gastos / 3;
    let colchon = gasto_mensual * i64::from(perfil.meses_colchon);
    let liquido = crate::bolsillos::por_asignar(conn)?
        + conn
            .query_row(
                "SELECT coalesce(sum(balance_minor), 0) FROM pockets WHERE archived = 0 AND kind = 'spending'",
                [],
                |f| f.get::<_, i64>(0),
            )
            .map_err(fallo)?;
    let proximo_pago = perfil
        .dias_de_pago
        .iter()
        .map(|d| crate::agenda::proximo_dia_del_mes(hoy, u32::from(*d)))
        .min()
        .unwrap_or_else(|| fechas::mas_dias(hoy, 30));
    let dias = (proximo_pago - hoy).num_days().max(0);
    // Solo lo que va a salir: un cobro del Cuaderno o un CDT que vence es dinero que entra,
    // y el fin de una prueba gratis es el mismo cobro que ya trae su suscripción.
    let mut compromisos = 0;
    for v in crate::agenda::proximos(conn, hoy, dias)? {
        use crate::agenda::TipoVencimiento as T;
        if !matches!(v.tipo, T::Suscripcion | T::CuotaDeuda) {
            continue;
        }
        if let (Some(m), Some(moneda)) = (v.monto_minor, v.moneda.as_deref()) {
            compromisos +=
                crate::laboratorio::convertir(conn, m, moneda, &perfil.moneda)?.unwrap_or(0);
        }
    }
    // El colchón vive en los bolsillos de emergencia; si no alcanza, se reserva del libre.
    let en_emergencia: i64 = conn
        .query_row(
            "SELECT coalesce(sum(balance_minor), 0) FROM pockets WHERE archived = 0 AND kind = 'emergency'",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    let reserva = (colchon - en_emergencia).max(0);
    Ok(Contexto {
        libre: liquido - reserva,
        compromisos,
        ahorro_mensual: (ingresos - gastos) / 3,
    })
}

fn validar(d: &NuevoDeseo) -> ScResult<()> {
    if d.titulo.trim().is_empty()
        || d.titulo.chars().count() > 80
        || d.precio_minor <= 0
        || d.precio_minor > crate::movimientos::MAX_MONTO
        || !crate::perfil::moneda_valida(&d.moneda)
        || !(1..=3).contains(&d.prioridad)
        || !matches!(d.nivel.as_str(), "need" | "want")
        || d.para_cuando
            .as_deref()
            .is_some_and(|f| fechas::de_clave(f).is_none())
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

pub fn crear(db: &BaseDeDatos, d: &NuevoDeseo) -> ScResult<i64> {
    validar(d)?;
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO wishes (title, price_minor, currency, priority, need_level, pocket_id, wanted_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![d.titulo.trim(), d.precio_minor, d.moneda, d.prioridad, d.nivel, d.bolsillo, d.para_cuando],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, d: &NuevoDeseo) -> ScResult<()> {
    validar(d)?;
    let conn = db.conexion()?;
    if conn
        .execute(
            "UPDATE wishes SET title = ?2, price_minor = ?3, currency = ?4, priority = ?5,
                need_level = ?6, pocket_id = ?7, wanted_by = ?8 WHERE id = ?1",
            params![
                id,
                d.titulo.trim(),
                d.precio_minor,
                d.moneda,
                d.prioridad,
                d.nivel,
                d.bolsillo,
                d.para_cuando
            ],
        )
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    Ok(())
}

/// Marca un deseo como comprado o descartado (o lo reabre con `None`).
pub fn cerrar(db: &BaseDeDatos, id: i64, como: Option<&str>) -> ScResult<()> {
    let ahora = fechas::texto(fechas::ahora());
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE wishes SET bought_at = CASE WHEN ?2 = 'bought' THEN ?3 END,
            discarded_at = CASE WHEN ?2 = 'discarded' THEN ?3 END WHERE id = ?1",
        params![id, como, ahora],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM wishes WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Deseo>> {
    let mut st = conn
        .prepare(
            "SELECT id, title, price_minor, currency, priority, need_level, pocket_id, wanted_by, bought_at
             FROM wishes WHERE discarded_at IS NULL",
        )
        .map_err(fallo)?;
    let mut v: Vec<Deseo> = st
        .query_map([], |f| {
            Ok(Deseo {
                id: f.get(0)?,
                titulo: f.get(1)?,
                precio_minor: f.get(2)?,
                moneda: f.get(3)?,
                prioridad: f.get(4)?,
                nivel: f.get(5)?,
                bolsillo: f.get(6)?,
                para_cuando: f.get(7)?,
                comprado: f.get(8)?,
                precio_base_minor: None,
                luz: Luz::Rojo,
                meses_para_lograrlo: None,
            })
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let base = crate::perfil::moneda(conn)?;
    for d in &mut v {
        d.precio_base_minor =
            crate::laboratorio::convertir(conn, d.precio_minor, &d.moneda, &base)?;
    }
    semaforo(&mut v, contexto(conn)?);
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(id: i64, precio: i64, nivel: &str, prioridad: u8) -> Deseo {
        Deseo {
            id,
            titulo: format!("D{id}"),
            precio_minor: precio,
            moneda: "COP".into(),
            prioridad,
            nivel: nivel.into(),
            bolsillo: None,
            para_cuando: None,
            comprado: None,
            precio_base_minor: Some(precio),
            luz: Luz::Rojo,
            meses_para_lograrlo: None,
        }
    }

    #[test]
    fn un_deseo_en_dolares_se_compara_convertido_y_sin_tasa_no_se_juzga() {
        let db = crate::perfil::pruebas::base_con_perfil(); // 100.000 pesos libres.
        crear(
            &db,
            &NuevoDeseo {
                titulo: "Audífonos".into(),
                precio_minor: 10_000,
                moneda: "USD".into(),
                prioridad: 1,
                nivel: "want".into(),
                bolsillo: None,
                para_cuando: None,
            },
        )
        .unwrap();
        let conn = db.conexion().unwrap();
        assert_eq!(listar(&conn).unwrap()[0].luz, Luz::SinTasa);
        crate::laboratorio::fijar_tasa(&conn, "USD", "COP", 4_000.0, "manual").unwrap();
        let d = &listar(&conn).unwrap()[0];
        // 100 dólares son 400.000 pesos: hoy no.
        assert_eq!((d.luz, d.precio_base_minor), (Luz::Rojo, Some(40_000_000)));
    }

    #[test]
    fn lo_que_me_deben_no_cuenta_como_compromiso() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::prestar(&db); // Cuota por cobrar en quince días.
        crate::fechas::fijar(
            chrono::NaiveDateTime::parse_from_str("2026-12-01 09:00:00", "%Y-%m-%d %H:%M:%S")
                .unwrap(),
        );
        crate::perfil::pruebas::suscribir(&db, 1); // Se cobra el 1 de diciembre.
        let conn = db.conexion().unwrap();
        assert!(crate::agenda::proximos(&conn, fechas::hoy(), 14)
            .unwrap()
            .iter()
            .any(|v| v.tipo == crate::agenda::TipoVencimiento::CobroCuaderno));
        assert_eq!(contexto(&conn).unwrap().compromisos, 1_690_000);
    }

    #[test]
    fn las_necesidades_van_primero_y_consumen_el_disponible() {
        let mut v = vec![
            d(1, 600, "want", 1),
            d(2, 500, "need", 2),
            d(3, 450, "want", 3),
        ];
        semaforo(
            &mut v,
            Contexto {
                libre: 1_000,
                compromisos: 0,
                ahorro_mensual: 200,
            },
        );
        let por_id = |id| v.iter().find(|x| x.id == id).unwrap().luz;
        assert_eq!(por_id(2), Luz::Verde);
        assert_eq!(por_id(1), Luz::Rojo);
        assert_eq!(
            v.iter().find(|x| x.id == 1).unwrap().meses_para_lograrlo,
            Some(1)
        );
        assert_eq!(por_id(3), Luz::Amarillo);
    }

    #[test]
    fn los_compromisos_cuentan_antes_que_los_deseos() {
        let mut v = vec![d(1, 500, "want", 1)];
        semaforo(
            &mut v,
            Contexto {
                libre: 1_000,
                compromisos: 800,
                ahorro_mensual: 0,
            },
        );
        assert_eq!(v[0].luz, Luz::Rojo);
        assert_eq!(v[0].meses_para_lograrlo, None);
    }
}

//! Activos e ingresos adicionales: propiedades y vehículos en arriendo.
//!
//! Cada activo tiene un valor estimado y un registro de ingresos (canon,
//! alquiler) y egresos (mantenimiento, impuestos, seguro, administración). La
//! rentabilidad neta anual es (ingresos − egresos de los últimos 12 meses) sobre
//! el valor del activo.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const TIPOS: [&str; 4] = ["property", "vehicle", "equipment", "other"];
pub const REGISTROS: [&str; 6] = ["income", "maintenance", "tax", "insurance", "fee", "other"];

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoActivo {
    pub nombre: String,
    pub tipo: String,
    #[ts(type = "number")]
    pub valor_minor: i64,
    pub moneda: String,
    pub adquirido: Option<String>,
    pub notas: Option<String>,
    pub en_arriendo: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Registro {
    #[ts(type = "number")]
    pub id: i64,
    pub tipo: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub fecha: String,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Activo {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub tipo: String,
    #[ts(type = "number")]
    pub valor_minor: i64,
    pub moneda: String,
    pub adquirido: Option<String>,
    pub notas: Option<String>,
    pub en_arriendo: bool,
    #[ts(type = "number")]
    pub ingresos_12m_minor: i64,
    #[ts(type = "number")]
    pub egresos_12m_minor: i64,
    /// Rentabilidad neta anual en puntos básicos.
    pub rentabilidad_bp: Option<i32>,
    pub registros: Vec<Registro>,
}

/// Rentabilidad neta en puntos básicos. Pura.
#[must_use]
pub fn rentabilidad(ingresos: i64, egresos: i64, valor: i64) -> Option<i32> {
    (valor > 0).then(|| i32::try_from((ingresos - egresos) * 10_000 / valor).unwrap_or(i32::MAX))
}

fn validar(a: &NuevoActivo) -> ScResult<()> {
    if a.nombre.trim().is_empty()
        || a.nombre.chars().count() > 80
        || !TIPOS.contains(&a.tipo.as_str())
        || !(0..=crate::movimientos::MAX_MONTO).contains(&a.valor_minor)
        || !crate::perfil::moneda_valida(&a.moneda)
        || a.adquirido
            .as_deref()
            .is_some_and(|f| fechas::de_clave(f).is_none())
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

pub fn crear(db: &BaseDeDatos, a: &NuevoActivo) -> ScResult<i64> {
    validar(a)?;
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO assets (name, kind, value_minor, currency, acquired_on, notes, rented) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![a.nombre.trim(), a.tipo, a.valor_minor, a.moneda, a.adquirido, a.notas, a.en_arriendo],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, a: &NuevoActivo) -> ScResult<()> {
    validar(a)?;
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE assets SET name = ?2, kind = ?3, value_minor = ?4, currency = ?5, acquired_on = ?6, notes = ?7, rented = ?8 WHERE id = ?1",
        params![id, a.nombre.trim(), a.tipo, a.valor_minor, a.moneda, a.adquirido, a.notas, a.en_arriendo],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM assets WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn registrar(
    db: &BaseDeDatos,
    activo: i64,
    tipo: &str,
    monto: i64,
    fecha: &str,
    nota: Option<String>,
) -> ScResult<i64> {
    if !REGISTROS.contains(&tipo)
        || monto <= 0
        || monto > crate::movimientos::MAX_MONTO
        || fechas::de_clave(fecha).is_none()
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO asset_entries (asset_id, kind, amount_minor, occurred_on, note) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![activo, tipo, monto, fecha, nota],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn borrar_registro(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM asset_entries WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Activo>> {
    let desde = fechas::clave(fechas::mas_dias(fechas::hoy(), -365));
    let mut st = conn
        .prepare(
            "SELECT a.id, a.name, a.kind, a.value_minor, a.currency, a.acquired_on, a.notes, a.rented,
                coalesce((SELECT sum(amount_minor) FROM asset_entries e WHERE e.asset_id = a.id AND e.kind = 'income' AND e.occurred_on >= ?1), 0),
                coalesce((SELECT sum(amount_minor) FROM asset_entries e WHERE e.asset_id = a.id AND e.kind <> 'income' AND e.occurred_on >= ?1), 0)
             FROM assets a WHERE a.archived = 0 ORDER BY a.value_minor DESC",
        )
        .map_err(fallo)?;
    let v: Vec<Activo> = st
        .query_map([&desde], |f| {
            let valor: i64 = f.get(3)?;
            let ing: i64 = f.get(8)?;
            let egr: i64 = f.get(9)?;
            Ok(Activo {
                id: f.get(0)?,
                nombre: f.get(1)?,
                tipo: f.get(2)?,
                valor_minor: valor,
                moneda: f.get(4)?,
                adquirido: f.get(5)?,
                notas: f.get(6)?,
                en_arriendo: f.get(7)?,
                ingresos_12m_minor: ing,
                egresos_12m_minor: egr,
                rentabilidad_bp: rentabilidad(ing, egr, valor),
                registros: Vec::new(),
            })
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    v.into_iter()
        .map(|mut a| {
            let mut st = conn
                .prepare("SELECT id, kind, amount_minor, occurred_on, note FROM asset_entries WHERE asset_id = ?1 ORDER BY occurred_on DESC LIMIT 200")
                .map_err(fallo)?;
            a.registros = st
                .query_map([a.id], |f| {
                    Ok(Registro {
                        id: f.get(0)?,
                        tipo: f.get(1)?,
                        monto_minor: f.get(2)?,
                        fecha: f.get(3)?,
                        nota: f.get(4)?,
                    })
                })
                .map_err(fallo)?
                .collect::<Result<_, _>>()
                .map_err(fallo)?;
            Ok(a)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn rentabilidad_neta() {
        assert_eq!(
            super::rentabilidad(12_000_000, 2_000_000, 200_000_000),
            Some(500)
        );
        assert_eq!(super::rentabilidad(1, 0, 0), None);
    }
}

//! Comparador de supermercado e historial de precios.
//!
//! Cada producto tiene una unidad base (gramo, mililitro o unidad). Cada precio
//! observado guarda tienda, precio y cantidad, así que se compara por unidad
//! entre tiendas y se ve su historia. Es también el origen del puente de precios
//! con NB SelfCare: su lista de la compra pregunta aquí el último precio por
//! unidad de cada ingrediente (capacidad compartida vía NB Hub).

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const UNIDADES: [&str; 3] = ["g", "ml", "unit"];

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoPrecio {
    /// Producto existente o, si es `None`, se crea con `nombre`, `marca` y `unidad`.
    #[ts(type = "number | null")]
    pub producto: Option<i64>,
    pub nombre: Option<String>,
    pub marca: Option<String>,
    pub unidad: Option<String>,
    pub codigo: Option<String>,
    pub tienda: String,
    #[ts(type = "number")]
    pub precio_minor: i64,
    pub moneda: String,
    /// Cantidad en la unidad base (p. ej. 500 g).
    pub cantidad: f64,
    pub fecha: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Observacion {
    #[ts(type = "number")]
    pub id: i64,
    pub tienda: String,
    #[ts(type = "number")]
    pub precio_minor: i64,
    pub moneda: String,
    pub cantidad: f64,
    pub fecha: String,
    /// Precio por unidad base, en unidades menores.
    pub por_unidad: f64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Producto {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub marca: Option<String>,
    pub unidad: String,
    pub codigo: Option<String>,
    /// La tienda más barata por unidad en su último precio conocido.
    pub mejor_tienda: Option<String>,
    pub mejor_por_unidad: Option<f64>,
    /// Variación del precio por unidad entre la primera y la última observación (bp).
    pub variacion_bp: Option<i32>,
    pub historial: Vec<Observacion>,
}

/// Precio por unidad base. Pura.
#[must_use]
pub fn por_unidad(precio_minor: i64, cantidad: f64) -> f64 {
    if cantidad > 0.0 {
        precio_minor as f64 / cantidad
    } else {
        f64::INFINITY
    }
}

pub fn registrar(db: &BaseDeDatos, p: &NuevoPrecio) -> ScResult<i64> {
    if p.tienda.trim().is_empty()
        || p.tienda.chars().count() > 60
        || p.precio_minor <= 0
        || p.precio_minor > crate::movimientos::MAX_MONTO
        || !crate::perfil::moneda_valida(&p.moneda)
        || !p.cantidad.is_finite()
        || p.cantidad <= 0.0
        || fechas::de_clave(&p.fecha).is_none()
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let producto = match p.producto {
        Some(id) => id,
        None => {
            let nombre = p
                .nombre
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty() && n.chars().count() <= 80)
                .ok_or(ScError::InvalidInput)?;
            let unidad = p
                .unidad
                .as_deref()
                .filter(|u| UNIDADES.contains(u))
                .ok_or(ScError::InvalidInput)?;
            let marca = p.marca.as_deref().map(str::trim).filter(|m| !m.is_empty());
            let existente: Option<i64> = tx
                .query_row(
                    "SELECT id FROM products WHERE lower(name) = lower(?1) AND coalesce(lower(brand), '') = coalesce(lower(?2), '') AND unit = ?3",
                    params![nombre, marca, unidad],
                    |f| f.get(0),
                )
                .optional()
                .map_err(fallo)?;
            match existente {
                Some(id) => id,
                None => {
                    tx.execute(
                        "INSERT INTO products (name, brand, unit, barcode) VALUES (?1, ?2, ?3, ?4)",
                        params![nombre, marca, unidad, p.codigo],
                    )
                    .map_err(fallo)?;
                    tx.last_insert_rowid()
                }
            }
        }
    };
    tx.execute(
        "INSERT INTO price_observations (product_id, store, price_minor, currency, quantity, observed_on)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![producto, p.tienda.trim(), p.precio_minor, p.moneda, p.cantidad, p.fecha],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)?;
    Ok(producto)
}

pub fn borrar_precio(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM price_observations WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn borrar_producto(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM products WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

fn historial(conn: &Connection, producto: i64) -> ScResult<Vec<Observacion>> {
    let mut st = conn
        .prepare("SELECT id, store, price_minor, currency, quantity, observed_on FROM price_observations WHERE product_id = ?1 ORDER BY observed_on DESC, id DESC")
        .map_err(fallo)?;
    let filas = st
        .query_map([producto], |f| {
            let precio: i64 = f.get(2)?;
            let cantidad: f64 = f.get(4)?;
            Ok(Observacion {
                id: f.get(0)?,
                tienda: f.get(1)?,
                precio_minor: precio,
                moneda: f.get(3)?,
                cantidad,
                fecha: f.get(5)?,
                por_unidad: por_unidad(precio, cantidad),
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

/// Productos que coinciden con `texto` (o todos), con su comparación.
pub fn buscar(conn: &Connection, texto: Option<&str>) -> ScResult<Vec<Producto>> {
    let patron = format!("%{}%", texto.unwrap_or("").trim().replace(['%', '_'], ""));
    let mut st = conn
        .prepare("SELECT id, name, brand, unit, barcode FROM products WHERE name LIKE ?1 OR coalesce(brand, '') LIKE ?1 ORDER BY name COLLATE NOCASE LIMIT 300")
        .map_err(fallo)?;
    type Fila = (i64, String, Option<String>, String, Option<String>);
    let base: Vec<Fila> = st
        .query_map([patron], |f| {
            Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?, f.get(4)?))
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    base.into_iter()
        .map(|(id, nombre, marca, unidad, codigo)| {
            let h = historial(conn, id)?;
            // El último precio de cada tienda, solo en la moneda más reciente: sin convertir,
            // tres dólares parecerían más baratos que diez mil pesos.
            let moneda = h.first().map(|o| o.moneda.clone()).unwrap_or_default();
            let mismas: Vec<&Observacion> = h.iter().filter(|o| o.moneda == moneda).collect();
            let mut ultimos: Vec<&Observacion> = Vec::new();
            for &o in &mismas {
                if !ultimos
                    .iter()
                    .any(|u| u.tienda.eq_ignore_ascii_case(&o.tienda))
                {
                    ultimos.push(o);
                }
            }
            let mejor = ultimos
                .iter()
                .min_by(|a, b| a.por_unidad.total_cmp(&b.por_unidad));
            let variacion = match (mismas.last(), mismas.first()) {
                (Some(a), Some(b)) if mismas.len() > 1 && a.por_unidad > 0.0 => {
                    Some(((b.por_unidad - a.por_unidad) / a.por_unidad * 10_000.0).round() as i32)
                }
                _ => None,
            };
            Ok(Producto {
                id,
                nombre,
                marca,
                unidad,
                codigo,
                mejor_tienda: mejor.map(|m| m.tienda.clone()),
                mejor_por_unidad: mejor.map(|m| m.por_unidad),
                variacion_bp: variacion,
                historial: h,
            })
        })
        .collect()
}

/// Para el puente con NB SelfCare: el mejor precio por unidad conocido de un
/// producto por nombre, en la moneda dada. `None` si no hay.
pub fn precio_para(
    conn: &Connection,
    nombre: &str,
    moneda: &str,
) -> ScResult<Option<(f64, String)>> {
    conn.query_row(
        "SELECT o.price_minor * 1.0 / o.quantity, p.unit FROM price_observations o
         JOIN products p ON p.id = o.product_id
         WHERE lower(p.name) = lower(?1) AND o.currency = ?2
         ORDER BY o.observed_on DESC, o.price_minor * 1.0 / o.quantity LIMIT 1",
        params![nombre.trim(), moneda],
        |f| Ok((f.get(0)?, f.get(1)?)),
    )
    .optional()
    .map_err(fallo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(tienda: &str, precio: i64, cantidad: f64, fecha: &str) -> NuevoPrecio {
        NuevoPrecio {
            producto: None,
            nombre: Some("Arroz".into()),
            marca: None,
            unidad: Some("g".into()),
            codigo: None,
            tienda: tienda.into(),
            precio_minor: precio,
            moneda: "COP".into(),
            cantidad,
            fecha: fecha.into(),
        }
    }

    #[test]
    fn compara_por_unidad_entre_tiendas_y_mide_la_variacion() {
        let db = crate::perfil::pruebas::base_con_perfil();
        registrar(&db, &p("Tienda A", 500_000, 1000.0, "2026-10-01")).unwrap();
        registrar(&db, &p("Tienda B", 1_200_000, 2500.0, "2026-11-01")).unwrap();
        registrar(&db, &p("Tienda A", 550_000, 1000.0, "2026-11-10")).unwrap();
        let conn = db.conexion().unwrap();
        let v = buscar(&conn, Some("arr")).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].mejor_tienda.as_deref(), Some("Tienda B"));
        assert_eq!(v[0].variacion_bp, Some(1000));
        let (x, u) = precio_para(&conn, "arroz", "COP").unwrap().unwrap();
        assert_eq!(u, "g");
        assert!((x - 550.0).abs() < 1e-9);
    }

    #[test]
    fn no_compara_precios_de_monedas_distintas() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let dolares = NuevoPrecio {
            moneda: "USD".into(),
            ..p("Importadora", 300, 1000.0, "2026-10-01")
        };
        registrar(&db, &dolares).unwrap();
        registrar(&db, &p("Tienda A", 550_000, 1000.0, "2026-11-10")).unwrap();
        let v = buscar(&db.conexion().unwrap(), None).unwrap();
        assert_eq!(v[0].mejor_tienda.as_deref(), Some("Tienda A"));
        assert_eq!(v[0].variacion_bp, None);
    }
}

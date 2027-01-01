//! Puente de precios con NB SelfCare (contrato `nb.capital.precios` esquema 1).
//!
//! NB SelfCare estima el costo de su lista de la compra con un precio por kilo
//! (o litro, o unidad) por ingrediente. NB Capital ya conoce esos precios por el
//! comparador de supermercado. El puente publica, **solo si la persona lo activa**,
//! un índice de solo lectura con el último precio por unidad de cada producto:
//! nombre, unidad, precio, moneda y fecha. Nada más: ni cuentas, ni movimientos,
//! ni tiendas, ni saldos.
//!
//! El índice es un archivo JSON en la carpeta común de la suite
//! (`nb-digital/puentes/nb.capital/precios-v1.json`), escrito de forma atómica
//! (temporal + renombrado) cada vez que cambia un precio. Al desactivarlo se borra.
//! No pasa por la red ni por NB Hub, así que funciona igual sin NB Hub instalado.
//!
//! Punto de enganche con NB Mesh (v1.1): el mismo [`Indice`] se anunciará como
//! capacidad de solo lectura `market.unit-prices` del propietario `nb.capital`
//! (ver `docs/architecture/hub.md`); el archivo seguirá como respaldo local.

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::preferencias;

/// Clave de la preferencia (apagado de fábrica).
pub const PREFERENCIA: &str = "puente_precios";
/// Versión del contrato; un cambio incompatible crea `precios-v2.json`.
pub const ESQUEMA: u32 = 1;
const ARCHIVO: &str = "precios-v1.json";
const MAX_PRODUCTOS: usize = 5000;

/// Un producto del índice.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecioPublicado {
    pub nombre: String,
    /// Nombre en minúsculas, sin tildes ni espacios repetidos: la clave de cruce.
    pub clave: String,
    /// `kg`, `l` o `unidad`.
    pub unidad: &'static str,
    /// Precio por kilo, litro o unidad, en unidades mayores de la moneda.
    pub precio: f64,
    pub moneda: String,
    /// `AAAA-MM-DD` de la observación.
    pub observado: String,
}

/// El documento completo que lee NB SelfCare.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Indice {
    pub esquema: u32,
    pub propietario: &'static str,
    pub generado: String,
    pub productos: Vec<PrecioPublicado>,
}

/// Estado para Ajustes.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoPuente {
    pub activo: bool,
    /// Productos publicados ahora (0 si está apagado).
    pub productos: u32,
}

/// Minúsculas, sin tildes y con un solo espacio: «Arroz  Blanco» → «arroz blanco».
#[must_use]
pub fn clave(nombre: &str) -> String {
    let sin_tildes: String = nombre
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            otro => otro,
        })
        .collect::<String>()
        .to_lowercase();
    sin_tildes.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// ¿Lo activó la persona?
pub fn activo(conn: &Connection) -> ScResult<bool> {
    Ok(preferencias::leer(conn, PREFERENCIA)?
        .and_then(|v| v.as_bool())
        .unwrap_or(false))
}

/// Construye el índice: por producto y moneda, la observación más reciente
/// (y la más barata por unidad si hay varias ese día).
pub fn construir(conn: &Connection, ahora: &str) -> ScResult<Indice> {
    let mut sentencia = conn
        .prepare(
            "SELECT p.name, p.unit, o.currency, o.observed_on,
                    o.price_minor * 1.0 / o.quantity AS por_unidad
             FROM price_observations o JOIN products p ON p.id = o.product_id
             WHERE o.quantity > 0
             ORDER BY p.id, o.currency, o.observed_on DESC, por_unidad ASC",
        )
        .map_err(fallo)?;
    let filas = sentencia
        .query_map([], |f| {
            Ok((
                f.get::<_, String>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, String>(2)?,
                f.get::<_, String>(3)?,
                f.get::<_, f64>(4)?,
            ))
        })
        .map_err(fallo)?;
    let mut productos: Vec<PrecioPublicado> = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for fila in filas {
        let (nombre, unidad, moneda, observado, por_unidad) = fila.map_err(fallo)?;
        let c = clave(&nombre);
        if c.is_empty() || !vistos.insert((c.clone(), moneda.clone())) {
            continue;
        }
        // `price_minor` siempre en centésimas; g y ml se llevan a kilo y litro.
        let (unidad, factor) = match unidad.as_str() {
            "g" => ("kg", 1000.0),
            "ml" => ("l", 1000.0),
            _ => ("unidad", 1.0),
        };
        let mayor = por_unidad * factor / 100.0;
        let precio = (mayor * 100.0).round() / 100.0;
        if !precio.is_finite() || precio < 0.0 {
            continue;
        }
        productos.push(PrecioPublicado {
            nombre: nombre.trim().to_owned(),
            clave: c,
            unidad,
            precio,
            moneda,
            observado,
        });
        if productos.len() >= MAX_PRODUCTOS {
            break;
        }
    }
    productos.sort_by(|a, b| a.clave.cmp(&b.clave).then(a.moneda.cmp(&b.moneda)));
    Ok(Indice {
        esquema: ESQUEMA,
        propietario: "nb.capital",
        generado: ahora.to_owned(),
        productos,
    })
}

/// `nb-digital/puentes/nb.capital/` en la carpeta común de la suite.
#[must_use]
pub fn carpeta() -> Option<PathBuf> {
    crate::paths::carpeta_suite().map(|b| b.join("puentes").join("nb.capital"))
}

/// Escribe el índice de forma atómica en `dir`, o lo borra si `indice` es `None`.
pub fn escribir_en(dir: &Path, indice: Option<&Indice>) -> ScResult<()> {
    let destino = dir.join(ARCHIVO);
    let Some(indice) = indice else {
        return match std::fs::remove_file(&destino) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(ScError::StorageFailure),
        };
    };
    std::fs::create_dir_all(dir).map_err(|_| ScError::StorageFailure)?;
    let temporal = dir.join(format!("{ARCHIVO}.tmp"));
    let json = serde_json::to_vec_pretty(indice).map_err(|_| ScError::Internal)?;
    std::fs::write(&temporal, json).map_err(|_| ScError::StorageFailure)?;
    std::fs::rename(&temporal, &destino).map_err(|_| {
        let _ = std::fs::remove_file(&temporal);
        ScError::StorageFailure
    })
}

/// Recalcula y publica (o retira) el índice en `dir` según la preferencia.
pub fn sincronizar_en(db: &BaseDeDatos, dir: &Path) -> ScResult<EstadoPuente> {
    let conn = db.conexion()?;
    if !activo(&conn)? {
        escribir_en(dir, None)?;
        return Ok(EstadoPuente {
            activo: false,
            productos: 0,
        });
    }
    let ahora = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let indice = construir(&conn, &ahora)?;
    escribir_en(dir, Some(&indice))?;
    Ok(EstadoPuente {
        activo: true,
        productos: u32::try_from(indice.productos.len()).unwrap_or(u32::MAX),
    })
}

/// Lo mismo en la carpeta real de la suite. Sin carpeta resoluble no hace nada.
pub fn sincronizar(db: &BaseDeDatos) -> ScResult<EstadoPuente> {
    match carpeta() {
        Some(dir) => sincronizar_en(db, &dir),
        None => Ok(EstadoPuente {
            activo: activo(&*db.conexion()?)?,
            productos: 0,
        }),
    }
}

/// Tras cambiar un precio: publicar sin que un fallo del archivo deshaga el cambio.
pub fn tras_cambio(db: &BaseDeDatos) {
    if let Err(e) = sincronizar(db) {
        tracing::warn!(error = ?e, "no se pudo actualizar el puente de precios");
    }
}

/// Activa o desactiva el puente y publica o retira el índice en el acto.
pub fn fijar(db: &BaseDeDatos, activar: bool) -> ScResult<EstadoPuente> {
    {
        let conn = db.conexion()?;
        preferencias::escribir(&conn, PREFERENCIA, &serde_json::Value::Bool(activar))?;
    }
    sincronizar(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temporal(PathBuf);
    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    impl Temporal {
        fn path(&self) -> &Path {
            &self.0
        }
    }

    fn base() -> (Temporal, BaseDeDatos) {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("nb-capital-puente-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        (Temporal(dir), crate::perfil::pruebas::base_con_perfil())
    }

    fn precio(db: &BaseDeDatos, nombre: &str, unidad: &str, precio: i64, cant: f64, fecha: &str) {
        crate::mercado::registrar(
            db,
            &crate::mercado::NuevoPrecio {
                producto: None,
                nombre: Some(nombre.into()),
                marca: None,
                unidad: Some(unidad.into()),
                codigo: None,
                tienda: "Tienda".into(),
                precio_minor: precio,
                cantidad: cant,
                moneda: "COP".into(),
                fecha: fecha.into(),
            },
        )
        .unwrap();
    }

    #[test]
    fn la_clave_ignora_tildes_mayusculas_y_espacios() {
        assert_eq!(clave("  Azúcar   Morena "), "azucar morena");
        assert_eq!(clave("PIÑA"), "pina");
    }

    #[test]
    fn apagado_no_publica_y_borra_lo_anterior() {
        let (dir, db) = base();
        let salida = dir.path().join("puente");
        std::fs::create_dir_all(&salida).unwrap();
        std::fs::write(salida.join(ARCHIVO), "{}").unwrap();
        let e = sincronizar_en(&db, &salida).unwrap();
        assert!(!e.activo);
        assert!(!salida.join(ARCHIVO).exists());
    }

    #[test]
    fn publica_el_ultimo_precio_por_kilo_sin_datos_financieros() {
        let (dir, db) = base();
        precio(&db, "Arroz", "g", 500_000, 1000.0, "2026-01-01");
        precio(&db, "arroz", "g", 600_000, 1000.0, "2026-02-01");
        precio(&db, "Leche", "ml", 450_000, 1000.0, "2026-02-01");
        preferencias::escribir(
            &db.conexion().unwrap(),
            PREFERENCIA,
            &serde_json::Value::Bool(true),
        )
        .unwrap();
        let salida = dir.path().join("puente");
        let e = sincronizar_en(&db, &salida).unwrap();
        assert!(e.activo);
        let texto = std::fs::read_to_string(salida.join(ARCHIVO)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(v["esquema"], 1);
        assert_eq!(v["propietario"], "nb.capital");
        let arroz = v["productos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["clave"] == "arroz")
            .unwrap();
        assert_eq!(arroz["unidad"], "kg");
        assert_eq!(arroz["precio"], 6000.0);
        assert_eq!(arroz["observado"], "2026-02-01");
        for prohibido in ["tienda", "Tienda", "cuenta", "saldo"] {
            assert!(!texto.contains(prohibido), "{prohibido} no debe salir");
        }
    }
}

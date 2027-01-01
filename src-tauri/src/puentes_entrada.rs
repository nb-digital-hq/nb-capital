//! Lo que NB Capital consume de las otras apps de la suite, siempre opt-in y solo si la
//! otra app está instalada (carpeta `nb-digital/puentes/` de la suite).
//!
//! - **Compras de NB Books** (`puentes/nb.books/compras-v1.json`): cada libro comprado
//!   entra como gasto en la categoría «Libros» de la primera cuenta activa en esa moneda
//!   (o de la primera cuenta, convertido con las tasas guardadas). Sin duplicados: la
//!   huella `nb.books:<sha256(título|fecha|importe|moneda)>` va en el propio movimiento,
//!   así que sobrevive a copias y a la sincronización. El importe llega con los decimales
//!   que dice `decimales` (dos si falta) y se pasa a centésimas. Una compra que la persona
//!   borra no vuelve a entrar.
//! - **Compra de la semana de NB SelfCare** (`puentes/nb.selfcare/compra-v1.json`): el
//!   costo estimado de la lista de la compra se muestra en Ajustes → NB Hub frente al
//!   gasto del mes en Mercado. Solo lectura.
//!
//! NB Sound no publica nada que NB Capital deba consumir.
//!
//! Instalada = archivo de presencia válido `nb-digital/apps/<app>.json` (su `ejecutable`
//! existe), o su instantánea en el buzón del tablero, o su carpeta de puentes.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};

/// Preferencia: importar las compras de NB Books.
pub const PREF_LIBROS: &str = "puente_libros";
/// Preferencia: mostrar la compra estimada de NB SelfCare.
pub const PREF_COMPRA: &str = "puente_compra_selfcare";
const MAX_COMPRAS: usize = 500;
/// Preferencia local: huellas de compras importadas que la persona borró.
const PREF_BORRADAS: &str = "puente_libros_borrados";
/// Las que caben en el archivo de NB Books, con margen de sobra.
const MAX_BORRADAS: usize = 4 * MAX_COMPRAS;

/// ¿Está instalada `app` según la carpeta común de la suite `base`?
#[must_use]
pub fn instalada(base: &Path, app: &str) -> bool {
    let presencia = nb_suite::presencia::leer_en(base, app).is_some();
    presencia
        || base.join("tablero").join(format!("{app}.json")).is_file()
        || base.join("puentes").join(app).is_dir()
}

fn base() -> Option<PathBuf> {
    crate::paths::carpeta_suite()
}

fn pref(conn: &Connection, clave: &str) -> ScResult<bool> {
    Ok(crate::preferencias::leer(conn, clave)?
        .and_then(|v| v.as_bool())
        .unwrap_or(false))
}

/// Compra estimada de la semana publicada por NB SelfCare.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CompraSemana {
    pub semana: String,
    pub total: f64,
    pub moneda: String,
    pub sin_precio: u32,
    /// Lo gastado este mes en «Mercado», en la misma moneda si hay tasa (unidades mayores).
    pub mercado_mes: Option<f64>,
}

/// Estado de los puentes de entrada.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoEntrada {
    pub books_instalada: bool,
    pub libros: bool,
    pub libros_importados: u32,
    pub selfcare_instalada: bool,
    pub compra: bool,
    pub compra_semana: Option<CompraSemana>,
}

/// Decimales del importe de una compra (campo `decimales`, 0–4); si falta, 2.
fn decimales_de(c: &serde_json::Value) -> Option<u32> {
    match c.get("decimales") {
        None | Some(serde_json::Value::Null) => Some(2),
        Some(v) => v.as_u64().filter(|d| *d <= 4).map(|d| d as u32),
    }
}

fn huella(c: &serde_json::Value) -> Option<(String, String, i64, String, i64)> {
    let titulo = c["titulo"].as_str()?.trim();
    let importe = c["importe"].as_i64()?;
    let moneda = c["moneda"].as_str()?;
    let fecha = c["fecha"].as_i64()?;
    if titulo.is_empty()
        || titulo.chars().count() > 300
        || importe <= 0
        || moneda.len() != 3
        || !moneda.bytes().all(|b| b.is_ascii_uppercase())
        || fecha <= 0
    {
        return None;
    }
    let h = Sha256::digest(format!("{titulo}|{fecha}|{importe}|{moneda}").as_bytes());
    let hex: String = h.iter().map(|b| format!("{b:02x}")).collect();
    Some((
        format!("nb.books:{hex}"),
        titulo.to_owned(),
        importe,
        moneda.to_owned(),
        fecha,
    ))
}

fn categoria_libros(conn: &Connection) -> ScResult<i64> {
    let nombre = crate::idioma::t("Libros", "Books", "Livros");
    if let Some(id) = conn
        .query_row(
            "SELECT id FROM categories WHERE kind = 'expense' AND archived = 0
             AND lower(name) IN ('libros', 'books', 'livros') ORDER BY id LIMIT 1",
            [],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?
    {
        return Ok(id);
    }
    conn.execute(
        "INSERT INTO categories (name, kind, icon) VALUES (?1, 'expense', 'cuaderno')",
        [nombre],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

fn borradas(conn: &Connection) -> ScResult<Vec<String>> {
    Ok(crate::preferencias::leer(conn, PREF_BORRADAS)?
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default())
}

/// Apunta las compras importadas que hay entre los movimientos `ids`, justo antes de
/// borrarlos: su huella se va con ellos y, sin esto, la siguiente pasada (un minuto
/// después) las volvería a crear.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si falla la base.
pub fn recordar_borradas(conn: &Connection, ids: &[i64]) -> ScResult<()> {
    let mut nuevas = Vec::new();
    for id in ids {
        let huella: Option<String> = conn
            .query_row(
                "SELECT fingerprint FROM transactions
                 WHERE id = ?1 AND fingerprint LIKE 'nb.books:%'",
                [id],
                |f| f.get(0),
            )
            .optional()
            .map_err(fallo)?;
        nuevas.extend(huella);
    }
    if nuevas.is_empty() {
        return Ok(());
    }
    let mut todas = borradas(conn)?;
    todas.extend(nuevas);
    let sobran = todas.len().saturating_sub(MAX_BORRADAS);
    todas.drain(..sobran);
    crate::preferencias::escribir(conn, PREF_BORRADAS, &serde_json::json!(todas))
}

/// Elige la cuenta y el monto en sus centésimas; `None` si no hay cuenta o tasa.
fn destino(
    conn: &Connection,
    importe: i64,
    decimales: u32,
    moneda: &str,
) -> ScResult<Option<(i64, i64)>> {
    let cuentas = crate::cuentas::listar(conn, false)?;
    let monto = crate::dinero::a_centesimas(importe, decimales);
    if let Some(c) = cuentas.iter().find(|c| c.moneda == moneda) {
        return Ok(Some((c.id, monto)));
    }
    let Some(c) = cuentas.first() else {
        return Ok(None);
    };
    Ok(crate::laboratorio::convertir(conn, monto, moneda, &c.moneda)?.map(|m| (c.id, m)))
}

/// Importa en `db` las compras del archivo de NB Books. Devuelve cuántas entraron.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si falla la base.
pub fn importar_libros_desde(db: &BaseDeDatos, archivo: &Path) -> ScResult<u32> {
    let Some(v) = std::fs::read(archivo)
        .ok()
        .filter(|b| b.len() <= 1024 * 1024)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
    else {
        return Ok(0);
    };
    if v["version"].as_u64() != Some(1) || v["app"].as_str() != Some("nb.books") {
        return Ok(0);
    }
    let compras = v["compras"].as_array().cloned().unwrap_or_default();
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let borradas = borradas(&tx)?;
    let mut n = 0;
    let mut categoria = None;
    for c in compras.iter().take(MAX_COMPRAS) {
        let Some((h, titulo, importe, moneda, fecha)) = huella(c) else {
            continue;
        };
        let ya: bool = tx
            .query_row(
                "SELECT count(*) > 0 FROM transactions WHERE fingerprint = ?1",
                [&h],
                |f| f.get(0),
            )
            .map_err(fallo)?;
        if ya || borradas.contains(&h) {
            continue;
        }
        let Some(decimales) = decimales_de(c) else {
            continue;
        };
        let Some((cuenta, monto)) = destino(&tx, importe, decimales, &moneda)? else {
            continue;
        };
        if monto <= 0 {
            continue;
        }
        let cat = match categoria {
            Some(c) => c,
            None => *categoria.insert(categoria_libros(&tx)?),
        };
        let dia = chrono::DateTime::from_timestamp(fecha, 0)
            .map(|d| d.with_timezone(&chrono::Local).date_naive())
            .ok_or(ScError::InvalidInput)?;
        let m = crate::movimientos::NuevoMovimiento {
            cuenta,
            tipo: "expense".into(),
            monto_minor: monto,
            fecha: dia.format("%Y-%m-%d").to_string(),
            descripcion: titulo.chars().take(200).collect(),
            comercio: Some("NB Books".into()),
            categoria: Some(cat),
            bolsillo: None,
            contrapartida: None,
            cuotas: None,
            notas: None,
            pendiente: None,
        };
        crate::movimientos::insertar(&tx, &m, "hub", Some(&h), None)?;
        n += 1;
    }
    tx.commit().map_err(fallo)?;
    Ok(n)
}

fn leer_compra(archivo: &Path) -> Option<CompraSemana> {
    let b = std::fs::read(archivo)
        .ok()
        .filter(|b| b.len() <= 256 * 1024)?;
    let v: serde_json::Value = serde_json::from_slice(&b).ok()?;
    if v["esquema"].as_u64() != Some(1) || v["propietario"].as_str() != Some("nb.selfcare") {
        return None;
    }
    let total = v["total"].as_f64().filter(|t| t.is_finite() && *t >= 0.0)?;
    Some(CompraSemana {
        semana: v["semana"].as_str()?.chars().take(20).collect(),
        total,
        moneda: v["moneda"].as_str().filter(|m| m.len() == 3)?.to_owned(),
        sin_precio: u32::try_from(v["sinPrecio"].as_u64().unwrap_or(0)).unwrap_or(0),
        mercado_mes: None,
    })
}

/// Gasto del mes en curso en la categoría de fábrica «Mercado», en `moneda`.
fn mercado_mes(conn: &Connection, moneda: &str) -> ScResult<Option<f64>> {
    let desde = crate::fechas::hoy().format("%Y-%m-01").to_string();
    let mut st = conn
        .prepare(
            "SELECT t.amount_minor, t.currency FROM transactions t
             JOIN categories c ON c.id = t.category_id
             WHERE c.system_key = 'groceries' AND t.kind = 'expense' AND t.occurred_on >= ?1",
        )
        .map_err(fallo)?;
    let filas: Vec<(i64, String)> = st
        .query_map([&desde], |f| Ok((f.get(0)?, f.get(1)?)))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let mut total = 0i64;
    for (m, de) in filas {
        match crate::laboratorio::convertir(conn, m, &de, moneda)? {
            Some(x) => total += x,
            None => return Ok(None),
        }
    }
    Ok(Some(crate::dinero::en_unidades(total)))
}

/// Estado en la carpeta de la suite `base`.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si falla la base.
pub fn estado_en(db: &BaseDeDatos, base: Option<&Path>) -> ScResult<EstadoEntrada> {
    let conn = db.conexion()?;
    let books = base.is_some_and(|b| instalada(b, "nb.books"));
    let selfcare = base.is_some_and(|b| instalada(b, "nb.selfcare"));
    let importados: u32 = conn
        .query_row(
            "SELECT count(*) FROM transactions WHERE fingerprint LIKE 'nb.books:%'",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    let compra = selfcare && pref(&conn, PREF_COMPRA)?;
    Ok(EstadoEntrada {
        books_instalada: books,
        libros: books && pref(&conn, PREF_LIBROS)?,
        libros_importados: importados,
        selfcare_instalada: selfcare,
        compra,
        compra_semana: if compra {
            base.and_then(|b| leer_compra(&b.join("puentes/nb.selfcare/compra-v1.json")))
                .map(|mut c| {
                    c.mercado_mes = mercado_mes(&conn, &c.moneda).ok().flatten();
                    c
                })
        } else {
            None
        },
    })
}

/// # Errors
///
/// Los de [`estado_en`].
pub fn estado(db: &BaseDeDatos) -> ScResult<EstadoEntrada> {
    estado_en(db, base().as_deref())
}

/// Una pasada: importa lo nuevo de NB Books si está activo e instalado.
pub fn sincronizar(db: &BaseDeDatos) -> ScResult<u32> {
    let Some(b) = base() else { return Ok(0) };
    if !instalada(&b, "nb.books") || !pref(&*db.conexion()?, PREF_LIBROS)? {
        return Ok(0);
    }
    importar_libros_desde(db, &b.join("puentes/nb.books/compras-v1.json"))
}

/// Enciende o apaga un puente de entrada. No se enciende si la otra app no está.
///
/// # Errors
///
/// [`ScError::ComponentUnavailable`] si la app no está instalada; [`ScError::PathNotAllowed`]
/// si el puente no existe.
pub fn fijar(db: &BaseDeDatos, puente: &str, activo: bool) -> ScResult<EstadoEntrada> {
    let (clave, app) = match puente {
        "libros" => (PREF_LIBROS, "nb.books"),
        "compra" => (PREF_COMPRA, "nb.selfcare"),
        _ => return Err(ScError::PathNotAllowed),
    };
    if activo && !base().is_some_and(|b| instalada(&b, app)) {
        return Err(ScError::ComponentUnavailable);
    }
    crate::preferencias::escribir(&*db.conexion()?, clave, &serde_json::Value::Bool(activo))?;
    if activo && puente == "libros" {
        sincronizar(db)?;
    }
    estado(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporal(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nb-capital-entrada-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn instalada_exige_presencia_valida_o_rastro_propio() {
        let b = temporal("presencia");
        assert!(!instalada(&b, "nb.books"));
        std::fs::create_dir_all(b.join("apps")).unwrap();
        std::fs::write(
            b.join("apps/nb.books.json"),
            r#"{"esquema":1,"app":"nb.books","ejecutable":"/no/existe"}"#,
        )
        .unwrap();
        assert!(
            !instalada(&b, "nb.books"),
            "un ejecutable borrado no cuenta"
        );
        std::fs::create_dir_all(b.join("puentes/nb.books")).unwrap();
        assert!(instalada(&b, "nb.books"));
        let _ = std::fs::remove_dir_all(b);
    }

    #[test]
    fn las_compras_de_libros_entran_una_vez_en_libros() {
        let b = temporal("libros");
        let db = crate::perfil::pruebas::base_con_perfil();
        let moneda = crate::perfil::moneda(&db.conexion().unwrap()).unwrap();
        let archivo = b.join("compras-v1.json");
        let json = serde_json::json!({
            "version": 1, "app": "nb.books", "categoria": "libros",
            "compras": [
                {"titulo": "El nombre del viento", "importe": 4_500_000, "moneda": moneda, "fecha": 1_798_156_800},
                {"titulo": "Inválida", "importe": -1, "moneda": moneda, "fecha": 1},
            ]
        });
        std::fs::write(&archivo, json.to_string()).unwrap();
        assert_eq!(importar_libros_desde(&db, &archivo).unwrap(), 1);
        assert_eq!(
            importar_libros_desde(&db, &archivo).unwrap(),
            0,
            "sin duplicados"
        );
        let conn = db.conexion().unwrap();
        let (cat, monto): (String, i64) = conn
            .query_row(
                "SELECT c.name, t.amount_minor FROM transactions t JOIN categories c ON c.id = t.category_id
                 WHERE t.fingerprint LIKE 'nb.books:%'",
                [],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .unwrap();
        assert_eq!(cat, "Libros");
        assert_eq!(monto, 4_500_000, "45.000 pesos en centésimas");
        // Un archivo ajeno no importa nada.
        std::fs::write(&archivo, r#"{"version":1,"app":"otra","compras":[]}"#).unwrap();
        assert_eq!(importar_libros_desde(&db, &archivo).unwrap(), 0);
        let _ = std::fs::remove_dir_all(b);
    }

    #[test]
    fn un_libro_de_50000_cop_queda_exactamente_en_50000() {
        assert_eq!(decimales_de(&serde_json::json!({})), Some(2));
        assert_eq!(decimales_de(&serde_json::json!({"decimales": 0})), Some(0));
        assert_eq!(decimales_de(&serde_json::json!({"decimales": 9})), None);

        let b = temporal("cop");
        let db = crate::perfil::pruebas::base_con_perfil();
        let conn = db.conexion().unwrap();
        let cuenta: i64 = conn
            .query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |f| {
                f.get(0)
            })
            .unwrap();
        conn.execute(
            "UPDATE accounts SET currency = 'COP' WHERE id = ?1",
            [cuenta],
        )
        .unwrap();
        drop(conn);
        let archivo = b.join("compras-v1.json");
        let json = serde_json::json!({
            "version": 1, "app": "nb.books", "categoria": "libros",
            "compras": [
                {"titulo": "Con decimales", "importe": 50_000, "decimales": 0, "moneda": "COP", "fecha": 1_798_156_800},
                {"titulo": "Sin el campo", "importe": 5_000_000, "moneda": "COP", "fecha": 1_798_156_800},
            ]
        });
        std::fs::write(&archivo, json.to_string()).unwrap();
        assert_eq!(importar_libros_desde(&db, &archivo).unwrap(), 2);
        let montos: Vec<i64> = db
            .conexion()
            .unwrap()
            .prepare("SELECT amount_minor FROM transactions WHERE fingerprint LIKE 'nb.books:%'")
            .unwrap()
            .query_map([], |f| f.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        crate::idioma::fijar(crate::idioma::Idioma::Es);
        for m in montos {
            assert_eq!(crate::dinero::formatear(m, "COP"), "$ 50.000");
        }
        let _ = std::fs::remove_dir_all(b);
    }

    #[test]
    fn una_compra_borrada_no_vuelve_a_entrar() {
        let b = temporal("borrada");
        let db = crate::perfil::pruebas::base_con_perfil();
        let archivo = b.join("compras-v1.json");
        let json = serde_json::json!({
            "version": 1, "app": "nb.books",
            "compras": [
                {"titulo": "Uno", "importe": 5_000_000, "moneda": "COP", "fecha": 1_798_156_800},
                {"titulo": "Dos", "importe": 6_000_000, "moneda": "COP", "fecha": 1_798_156_800},
            ]
        });
        std::fs::write(&archivo, json.to_string()).unwrap();
        assert_eq!(importar_libros_desde(&db, &archivo).unwrap(), 2);
        let id: i64 = db
            .conexion()
            .unwrap()
            .query_row(
                "SELECT id FROM transactions WHERE description = 'Uno'",
                [],
                |f| f.get(0),
            )
            .unwrap();
        crate::movimientos::borrar(&db, &[id]).unwrap();
        assert_eq!(importar_libros_desde(&db, &archivo).unwrap(), 0);
        let _ = std::fs::remove_dir_all(b);
    }

    #[test]
    fn el_mercado_del_mes_va_en_unidades_de_la_moneda() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crate::perfil::pruebas::gastar(&db, 5_000_000);
        let conn = db.conexion().unwrap();
        conn.execute(
            "UPDATE transactions SET category_id =
                (SELECT id FROM categories WHERE system_key = 'groceries') WHERE id = ?1",
            [id],
        )
        .unwrap();
        assert_eq!(mercado_mes(&conn, "COP").unwrap(), Some(50_000.0));
    }

    #[test]
    fn la_compra_de_selfcare_se_lee_solo_si_es_suya() {
        let b = temporal("compra");
        let a = b.join("c.json");
        std::fs::write(&a, r#"{"esquema":1,"propietario":"nb.selfcare","semana":"2026-12-21","total":185000,"moneda":"COP","sinPrecio":2}"#).unwrap();
        assert_eq!(leer_compra(&a).unwrap().sin_precio, 2);
        std::fs::write(
            &a,
            r#"{"esquema":1,"propietario":"otra","semana":"x","total":1,"moneda":"COP"}"#,
        )
        .unwrap();
        assert!(leer_compra(&a).is_none());
        let _ = std::fs::remove_dir_all(b);
    }
}

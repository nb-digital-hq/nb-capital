//! Metas: el Vision Board vivo.
//!
//! Cada meta tiene un objetivo, una historia propia, una imagen local opcional y
//! una posición en el tablero. Se alimenta de un bolsillo (su saldo es lo
//! ahorrado). Los hitos se adaptan: con la fecha límite y lo que falta se calcula
//! cuánto ahorrar por semana o por mes; si una semana se queda corta, el plan se
//! recalcula hacia adelante sin mensajes de culpa.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaMeta {
    pub titulo: String,
    pub historia: Option<String>,
    #[ts(type = "number")]
    pub objetivo_minor: i64,
    pub moneda: String,
    pub fecha_limite: Option<String>,
    #[ts(type = "number | null")]
    pub bolsillo: Option<i64>,
    /// `weekly` o `monthly`.
    pub ritmo: String,
    /// `data:` de una imagen pequeña, que se sincroniza con la meta.
    #[serde(default)]
    pub foto: Option<String>,
    /// La ilustración que se pinta con el avance: una de [`ESCENAS`].
    #[serde(default)]
    pub escena: Option<String>,
}

/// Las ilustraciones que saben dibujar las dos aplicaciones.
pub const ESCENAS: [&str; 8] = [
    "travel", "home", "car", "study", "tech", "family", "rainy", "business",
];

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Hito {
    #[ts(type = "number")]
    pub id: i64,
    pub titulo: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub fecha: Option<String>,
    pub hecho: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    #[ts(type = "number")]
    pub id: i64,
    pub titulo: String,
    pub historia: Option<String>,
    pub tiene_imagen: bool,
    pub foto: Option<String>,
    pub escena: Option<String>,
    #[ts(type = "number")]
    pub objetivo_minor: i64,
    /// Lo ahorrado en su bolsillo, en la moneda de la meta.
    #[ts(type = "number")]
    pub ahorrado_minor: i64,
    /// La meta está en otra moneda que los bolsillos y no hay tasa: lo ahorrado no se sabe.
    pub sin_tasa: bool,
    pub moneda: String,
    pub fecha_limite: Option<String>,
    #[ts(type = "number | null")]
    pub bolsillo: Option<i64>,
    pub ritmo: String,
    pub x: f64,
    pub y: f64,
    pub lograda: Option<String>,
    /// Cuánto ahorrar por periodo (semana o mes) para llegar a tiempo.
    #[ts(type = "number | null")]
    pub aporte_sugerido_minor: Option<i64>,
    pub periodos_restantes: Option<u32>,
    pub hitos: Vec<Hito>,
}

/// Aporte por periodo para cubrir `falta` en `periodos`. Pura.
#[must_use]
pub fn aporte(falta: i64, periodos: u32) -> i64 {
    if falta <= 0 {
        return 0;
    }
    let p = i64::from(periodos.max(1));
    (falta + p - 1) / p
}

fn validar(m: &NuevaMeta) -> ScResult<()> {
    if m.titulo.trim().is_empty()
        || !crate::imagenes::pequena_ok(m.foto.as_deref())
        || m.escena.as_deref().is_some_and(|e| !ESCENAS.contains(&e))
        || m.titulo.chars().count() > 80
        || m.historia
            .as_deref()
            .is_some_and(|h| h.chars().count() > 4000)
        || m.objetivo_minor <= 0
        || m.objetivo_minor > crate::movimientos::MAX_MONTO
        || !crate::perfil::moneda_valida(&m.moneda)
        || m.fecha_limite
            .as_deref()
            .is_some_and(|f| fechas::de_clave(f).is_none())
        || !matches!(m.ritmo.as_str(), "weekly" | "monthly")
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

pub fn crear(db: &BaseDeDatos, m: &NuevaMeta) -> ScResult<i64> {
    validar(m)?;
    let conn = db.conexion()?;
    let n: i64 = conn
        .query_row("SELECT count(*) FROM goals", [], |f| f.get(0))
        .map_err(fallo)?;
    // Se colocan en rejilla por su centro (la tarjeta se dibuja centrada en su
    // punto), con margen para que ninguna quede cortada ni encima de otra; luego
    // la persona las arrastra.
    let (x, y) = (
        (n % 3) as f64 * 0.33 + 0.17,
        ((n / 3) % 2) as f64 * 0.5 + 0.24,
    );
    conn.execute(
        "INSERT INTO goals (title, story, target_minor, currency, deadline_on, pocket_id, cadence, board_x, board_y, photo, scene)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            m.titulo.trim(),
            m.historia,
            m.objetivo_minor,
            m.moneda,
            m.fecha_limite,
            m.bolsillo,
            m.ritmo,
            x,
            y,
            m.foto,
            m.escena
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, m: &NuevaMeta) -> ScResult<()> {
    validar(m)?;
    let conn = db.conexion()?;
    if conn
        .execute(
            "UPDATE goals SET title = ?2, story = ?3, target_minor = ?4, currency = ?5,
                deadline_on = ?6, pocket_id = ?7, cadence = ?8, photo = ?9, scene = ?10 WHERE id = ?1",
            params![
                id,
                m.titulo.trim(),
                m.historia,
                m.objetivo_minor,
                m.moneda,
                m.fecha_limite,
                m.bolsillo,
                m.ritmo,
                m.foto,
                m.escena
            ],
        )
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    Ok(())
}

pub fn mover(db: &BaseDeDatos, id: i64, x: f64, y: f64) -> ScResult<()> {
    if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE goals SET board_x = ?2, board_y = ?3 WHERE id = ?1",
        params![id, x, y],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn lograr(db: &BaseDeDatos, id: i64, lograda: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE goals SET achieved_at = CASE WHEN ?2 THEN ?3 ELSE NULL END WHERE id = ?1",
        params![id, lograda, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, rutas: &crate::paths::Rutas, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM goals WHERE id = ?1", [id])
        .map_err(fallo)?;
    let _ = std::fs::remove_file(ruta_imagen(rutas, id));
    Ok(())
}

pub fn crear_hito(
    db: &BaseDeDatos,
    meta: i64,
    titulo: &str,
    monto: i64,
    fecha: Option<&str>,
) -> ScResult<i64> {
    if titulo.trim().is_empty()
        || titulo.chars().count() > 80
        || monto < 0
        || fecha.is_some_and(|f| fechas::de_clave(f).is_none())
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO goal_milestones (goal_id, title, amount_minor, due_on) VALUES (?1, ?2, ?3, ?4)",
        params![meta, titulo.trim(), monto, fecha],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn marcar_hito(db: &BaseDeDatos, id: i64, hecho: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE goal_milestones SET done_at = CASE WHEN ?2 THEN ?3 ELSE NULL END WHERE id = ?1",
        params![id, hecho, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar_hito(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM goal_milestones WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

fn hitos(conn: &Connection, meta: i64) -> ScResult<Vec<Hito>> {
    let mut st = conn
        .prepare("SELECT id, title, amount_minor, due_on, done_at FROM goal_milestones WHERE goal_id = ?1 ORDER BY coalesce(due_on, '9999'), id")
        .map_err(fallo)?;
    let filas = st
        .query_map([meta], |f| {
            Ok(Hito {
                id: f.get(0)?,
                titulo: f.get(1)?,
                monto_minor: f.get(2)?,
                fecha: f.get(3)?,
                hecho: f.get(4)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

pub fn listar(conn: &Connection, rutas: &crate::paths::Rutas) -> ScResult<Vec<Meta>> {
    let hoy = fechas::hoy();
    let mut st = conn
        .prepare(
            "SELECT g.id, g.title, g.story, g.target_minor, coalesce(p.balance_minor, 0), g.currency,
                g.deadline_on, g.pocket_id, g.cadence, g.board_x, g.board_y, g.achieved_at,
                g.photo, g.scene
             FROM goals g LEFT JOIN pockets p ON p.id = g.pocket_id
             WHERE g.archived = 0 ORDER BY g.achieved_at IS NOT NULL, g.id",
        )
        .map_err(fallo)?;
    let filas: Vec<Meta> = st
        .query_map([], |f| {
            let objetivo: i64 = f.get(3)?;
            let ahorrado: i64 = f.get(4)?;
            let limite: Option<String> = f.get(6)?;
            let ritmo: String = f.get(8)?;
            let periodos = limite.as_deref().and_then(fechas::de_clave).map(|l| {
                let dias = (l - hoy).num_days().max(0);
                let largo = if ritmo == "weekly" { 7 } else { 30 };
                u32::try_from((dias + largo - 1) / largo)
                    .unwrap_or(0)
                    .max(1)
            });
            Ok(Meta {
                id: f.get(0)?,
                titulo: f.get(1)?,
                historia: f.get(2)?,
                tiene_imagen: false,
                foto: f.get(12)?,
                escena: f.get(13)?,
                objetivo_minor: objetivo,
                ahorrado_minor: ahorrado,
                sin_tasa: false,
                moneda: f.get(5)?,
                fecha_limite: limite,
                bolsillo: f.get(7)?,
                ritmo,
                x: f.get(9)?,
                y: f.get(10)?,
                lograda: f.get(11)?,
                aporte_sugerido_minor: None,
                periodos_restantes: periodos,
                hitos: Vec::new(),
            })
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let base = crate::perfil::moneda(conn)?;
    filas
        .into_iter()
        .map(|mut m| {
            // El saldo del bolsillo está en la moneda principal.
            let ahorrado = crate::laboratorio::convertir(conn, m.ahorrado_minor, &base, &m.moneda)?;
            m.sin_tasa = ahorrado.is_none() && m.bolsillo.is_some();
            m.ahorrado_minor = ahorrado.unwrap_or(0);
            m.aporte_sugerido_minor = m
                .periodos_restantes
                .filter(|_| !m.sin_tasa)
                .map(|p| aporte(m.objetivo_minor - m.ahorrado_minor, p));
            m.hitos = hitos(conn, m.id)?;
            m.tiene_imagen = ruta_imagen(rutas, m.id).is_file();
            Ok(m)
        })
        .collect()
}

// --- Imagen de la meta (local) -----------------------------------------------

fn ruta_imagen(rutas: &crate::paths::Rutas, id: i64) -> std::path::PathBuf {
    rutas.datos.join("metas").join(format!("{id}"))
}

/// Quita la imagen que solo vivía en este equipo: ahora la meta guarda la suya.
///
/// # Errors
/// [`ScError::StorageFailure`] si no se pudo borrar.
pub fn quitar_imagen(rutas: &crate::paths::Rutas, id: i64) -> ScResult<()> {
    match std::fs::remove_file(ruta_imagen(rutas, id)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(ScError::StorageFailure),
        _ => Ok(()),
    }
}

pub fn imagen(rutas: &crate::paths::Rutas, id: i64) -> ScResult<Option<String>> {
    crate::imagenes::como_data_url(&ruta_imagen(rutas, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_aporte_reparte_lo_que_falta_redondeando_hacia_arriba() {
        assert_eq!(aporte(1_000, 3), 334);
        assert_eq!(aporte(0, 3), 0);
        assert_eq!(aporte(-5, 3), 0);
    }
}

//! Señal de instalación de NB Capital y puente de metas de ahorro (ADR-017).
//!
//! **Presencia.** Al arrancar, NB Capital escribe `nb-digital/apps/nb.capital.json` en la
//! carpeta común de la suite: `{esquema, app, version, ejecutable, actualizado}`. Otra app
//! (NB SelfCare para el puente de precios) considera instalado NB Capital solo si el
//! archivo existe, es válido y `ejecutable` sigue existiendo en disco: desinstalar borra
//! el binario y la señal cae sola aunque el archivo quede huérfano. Si NB Hub administra
//! la instalación, su registro de distribución sigue siendo la fuente primaria.
//!
//! **Metas de ahorro.** Opt-in (`puente_metas`, apagado de fábrica): publica en
//! `puentes/nb.capital/metas-v1.json` el título, el porcentaje ahorrado y la fecha límite
//! de cada meta activa, para que NB SelfCare pueda ligarlas a sus metas personales. Sin
//! montos, cuentas ni movimientos.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::paths::Rutas;

/// Preferencia del puente de metas.
pub const PREF_METAS: &str = "puente_metas";
const ARCHIVO_METAS: &str = "metas-v1.json";

fn escribir_atomico(destino: &Path, bytes: &[u8]) -> ScResult<()> {
    let dir = destino.parent().ok_or(ScError::StorageFailure)?;
    std::fs::create_dir_all(dir).map_err(|_| ScError::StorageFailure)?;
    let tmp = destino.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|_| ScError::StorageFailure)?;
    std::fs::rename(&tmp, destino).map_err(|_| {
        let _ = std::fs::remove_file(&tmp);
        ScError::StorageFailure
    })
}

/// Escribe la señal de instalación en `base` (la carpeta común de la suite) con el
/// formato oficial de `nb_suite::presencia`.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede escribir.
pub fn anunciar_en(base: &Path, ejecutable: PathBuf) -> ScResult<()> {
    nb_suite::presencia::anunciar_en(
        base,
        crate::suite::APP,
        env!("CARGO_PKG_VERSION"),
        &ejecutable,
    )
    .map_err(|_| ScError::StorageFailure)
}

/// Anuncia la instalación en la carpeta real (no en perfiles de prueba aislados).
pub fn anunciar() {
    if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some() {
        return;
    }
    if let (Some(base), Ok(exe)) = (crate::paths::carpeta_suite(), std::env::current_exe()) {
        if let Err(e) = anunciar_en(&base, exe) {
            tracing::warn!(codigo = e.code(), "no se pudo anunciar la instalación");
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MetaPublicada {
    clave: String,
    titulo: String,
    porcentaje: u8,
    fecha_limite: Option<String>,
}

/// Publica (o retira, si está apagado) el puente de metas en `dir`.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si falla la base o el archivo.
pub fn metas_en(db: &BaseDeDatos, rutas: &Rutas, dir: &Path) -> ScResult<bool> {
    let conn = db.conexion()?;
    let activo = crate::preferencias::leer(&conn, PREF_METAS)?
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let destino = dir.join(ARCHIVO_METAS);
    if !activo {
        let _ = std::fs::remove_file(&destino);
        return Ok(false);
    }
    let metas: Vec<MetaPublicada> = crate::metas::listar(&conn, rutas)?
        .into_iter()
        .filter(|m| m.lograda.is_none())
        .map(|m| MetaPublicada {
            clave: format!("meta-{}", m.id),
            porcentaje: if m.objetivo_minor > 0 {
                (m.ahorrado_minor.max(0) * 100 / m.objetivo_minor).min(100) as u8
            } else {
                0
            },
            titulo: m.titulo,
            fecha_limite: m.fecha_limite,
        })
        .collect();
    let v = serde_json::json!({ "esquema": 1, "propietario": "nb.capital", "metas": metas });
    escribir_atomico(
        &destino,
        &serde_json::to_vec_pretty(&v).map_err(|_| ScError::Internal)?,
    )?;
    Ok(true)
}

/// Lo mismo en la carpeta real del puente.
pub fn metas(db: &BaseDeDatos, rutas: &Rutas) {
    if let Some(dir) = crate::puente_precios::carpeta() {
        if let Err(e) = metas_en(db, rutas, &dir) {
            tracing::warn!(codigo = e.code(), "no se pudo publicar el puente de metas");
        }
    }
}

/// Activa o desactiva el puente de metas y publica en el acto.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede guardar.
pub fn fijar_metas(db: &BaseDeDatos, rutas: &Rutas, activo: bool) -> ScResult<()> {
    crate::preferencias::escribir(
        &*db.conexion()?,
        PREF_METAS,
        &serde_json::Value::Bool(activo),
    )?;
    metas(db, rutas);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presencia_y_metas_sin_montos() {
        let d = std::env::temp_dir().join(format!("nb-capital-presencia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        // Una ruta completa en cualquier sistema: «/opt» no lo es en Windows.
        let ejecutable = d.join("nb-capital");
        anunciar_en(&d, ejecutable.clone()).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(d.join("apps/nb.capital.json")).unwrap())
                .unwrap();
        assert_eq!(v["app"], "nb.capital");
        assert_eq!(v["ejecutable"], serde_json::json!(ejecutable));

        let rutas = Rutas::bajo(&d).unwrap();
        let db = crate::perfil::pruebas::base_con_perfil();
        let puente = d.join("puente");
        assert!(!metas_en(&db, &rutas, &puente).unwrap());
        crate::preferencias::escribir(
            &db.conexion().unwrap(),
            PREF_METAS,
            &serde_json::Value::Bool(true),
        )
        .unwrap();
        assert!(metas_en(&db, &rutas, &puente).unwrap());
        let t = std::fs::read_to_string(puente.join(ARCHIVO_METAS)).unwrap();
        assert!(!t.contains("objetivo") && !t.contains("ahorrado"));
        let _ = std::fs::remove_dir_all(&d);
    }
}

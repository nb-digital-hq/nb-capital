//! Copias `.nbbackup` cifradas con la clave de NB Capital derivada de la Llave Soberana
//! (módulo removible `copias-nbbackup`, sobre `nb_suite::nb_backup`).
//!
//! La copia de siempre (`copia.rs`) es un `.sqlite` legible por NB Capital Mobile. Con
//! este módulo y una clave disponible, las copias **automáticas** pasan a ser contenedores
//! `.nbbackup` (XChaCha20-Poly1305, contrato `respaldos.md` de NB Hub) con nombre
//! `nb.capital-AAAAMMDDTHHMMSSZ.nbbackup` y rotación de 5. Restaurar acepta también un
//! `.nbbackup`: se descifra en la caché privada, se comprueba igual que un `.sqlite` y se
//! borra al terminar.
//!
//! **Clave de la app** (`backup_app_key`, contrato de integración 1.1). NB Capital nunca
//! guarda la frase BIP-39: usa la clave derivada para `nb.capital`
//! (`HKDF-SHA256(semilla, "NB Digital app key v1", "nb.capital")`), que no abre copias de
//! otras apps ni permite recuperar la frase. La clave vive en el llavero del sistema
//! (servicio `NB Backup App v1`, cuenta `nb.capital`) y llega de dos formas:
//!
//! 1. **NB Hub**: al vincular NB Capital, NB Hub deja en el llavero su acceso mínimo al host
//!    (`nb_suite::acceso`, servicio `NB Hub App Access v1`). Antes de cada copia automática
//!    NB Capital pide `backup_app_key` con `acceso::clave_app` y guarda la clave en su
//!    cuenta propia, así sigue cifrando aunque NB Hub esté cerrado. Si la persona no apagó
//!    el cifrado, se activa solo, sin pedir la frase.
//! 2. **Respaldo manual**: sin NB Hub, la persona escribe la frase una vez; NB Capital
//!    deriva la misma clave, la guarda y borra la frase de la memoria al instante.
//!
//! NB Hub, que tiene la frase, verifica y restaura cualquier copia de NB Capital. Sin
//! llavero falla de forma explícita: jamás se guarda nada en claro.

use rusqlite::Connection;
use serde::Serialize;
use ts_rs::TS;

use crate::error::ScResult;

/// Preferencia: cifrar las copias automáticas.
pub const PREF: &str = "copia_cifrada";
/// Cuenta de la custodia en el llavero.
#[cfg(feature = "copias-nbbackup")]
const CUENTA: &str = "nb.capital";
/// Copias automáticas que se conservan.
#[cfg(feature = "copias-nbbackup")]
const CONSERVAR: u16 = 5;

/// Estado de la llave y de las copias cifradas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoLlave {
    /// El módulo está compilado.
    pub disponible: bool,
    /// Las copias automáticas se cifran.
    pub activa: bool,
    /// Hay una clave de NB Capital en el llavero (entregada por NB Hub o derivada de la frase).
    pub clave: bool,
}

/// # Errors
///
/// [`crate::error::ScError::StorageFailure`] si la consulta falla.
pub fn estado(conn: &Connection) -> ScResult<EstadoLlave> {
    estado_con(conn, hay_clave())
}

/// [`estado`] con la presencia de la clave ya conocida (pruebas sin llavero).
///
/// Sin preferencia guardada, el cifrado sigue a la clave: si NB Hub la entregó, las copias
/// se cifran sin pedir nada. Apagarlo a mano se respeta aunque la clave siga ahí.
///
/// # Errors
///
/// [`crate::error::ScError::StorageFailure`] si la consulta falla.
pub fn estado_con(conn: &Connection, clave: bool) -> ScResult<EstadoLlave> {
    let disponible = nb_suite::modulos().copias;
    let preferida = crate::preferencias::leer(conn, PREF)?.and_then(|v| v.as_bool());
    Ok(EstadoLlave {
        disponible,
        activa: disponible && clave && preferida.unwrap_or(true),
        clave: disponible && clave,
    })
}

#[cfg(feature = "copias-nbbackup")]
fn hay_clave() -> bool {
    con_modulo::clave_app().is_ok()
}

#[cfg(not(feature = "copias-nbbackup"))]
fn hay_clave() -> bool {
    false
}

#[cfg(feature = "copias-nbbackup")]
mod con_modulo {
    use std::path::{Path, PathBuf};

    use nb_suite::nb_backup::{self, automatico, ClaveApp, SovereignKey};

    use super::{CONSERVAR, CUENTA, PREF};
    use crate::db::BaseDeDatos;
    use crate::error::{ScError, ScResult};
    use crate::paths::Rutas;

    fn error(e: &nb_backup::Error) -> ScError {
        match e {
            nb_backup::Error::Mnemonic => ScError::InvalidInput,
            nb_backup::Error::Authentication | nb_backup::Error::Format => ScError::BackupInvalid,
            nb_backup::Error::Keyring => ScError::ComponentUnavailable,
            nb_backup::Error::Cancelled => ScError::Cancelled,
            _ => ScError::StorageFailure,
        }
    }

    /// Clave de NB Capital guardada en el llavero; se rechaza una clave de otra app.
    pub(super) fn clave_app() -> ScResult<ClaveApp> {
        let c = ClaveApp::cargar(CUENTA).map_err(|_| ScError::ComponentUnavailable)?;
        if c.app() == crate::suite::APP {
            Ok(c)
        } else {
            Err(ScError::ComponentUnavailable)
        }
    }

    /// Respaldo manual: deriva de la frase la clave de NB Capital (la misma que entrega
    /// NB Hub), la guarda en el llavero y activa el cifrado. La frase no se guarda.
    ///
    /// # Errors
    ///
    /// [`ScError::InvalidInput`] si la frase no es BIP-39 válida;
    /// [`ScError::ComponentUnavailable`] si no hay llavero.
    pub fn poner(db: &BaseDeDatos, frase: &str) -> ScResult<()> {
        let clave = derivar(frase)?;
        ClaveApp::olvidar(CUENTA).map_err(|e| error(&e))?;
        clave.guardar(CUENTA).map_err(|e| error(&e))?;
        crate::preferencias::escribir(&*db.conexion()?, PREF, &serde_json::Value::Bool(true))
    }

    /// Clave de NB Capital derivada de una frase BIP-39.
    ///
    /// # Errors
    ///
    /// [`ScError::InvalidInput`] si la frase no es válida.
    pub fn derivar(frase: &str) -> ScResult<ClaveApp> {
        SovereignKey::parse(frase)
            .and_then(|k| k.derivar_app(crate::suite::APP))
            .map_err(|e| error(&e))
    }

    /// Olvida la clave y vuelve a las copias `.sqlite`. Si NB Hub vuelve a entregarla,
    /// el cifrado sigue apagado hasta que la persona lo encienda.
    ///
    /// # Errors
    ///
    /// [`ScError::ComponentUnavailable`] si no hay llavero.
    pub fn quitar(db: &BaseDeDatos) -> ScResult<()> {
        ClaveApp::olvidar(CUENTA).map_err(|e| error(&e))?;
        crate::preferencias::escribir(&*db.conexion()?, PREF, &serde_json::Value::Bool(false))
    }

    /// Enciende o apaga el cifrado sin tocar la clave (p. ej. la entregada por NB Hub).
    ///
    /// # Errors
    ///
    /// [`ScError::ComponentUnavailable`] si se pide encender sin clave.
    pub fn activar(db: &BaseDeDatos, activo: bool) -> ScResult<()> {
        if activo {
            clave_app()?;
        }
        crate::preferencias::escribir(&*db.conexion()?, PREF, &serde_json::Value::Bool(activo))
    }

    /// Pide a NB Hub la clave de copias de NB Capital y la guarda en el llavero. Sin vínculo,
    /// con el host apagado o la Llave Soberana bloqueada no hace nada: queda la guardada.
    pub fn recoger_de_hub() {
        if std::env::var_os(crate::paths::TEST_DIR_ENV).is_some() {
            return;
        }
        let r = tauri::async_runtime::block_on(nb_suite::acceso::clave_app(crate::suite::APP));
        match r {
            Ok(Some(hex)) => match ClaveApp::from_hex(crate::suite::APP, hex.as_str()) {
                Ok(c) => {
                    let igual = clave_app().is_ok_and(|g| g.to_hex() == c.to_hex());
                    if !igual && c.guardar(CUENTA).is_err() {
                        tracing::warn!("no se pudo guardar la clave de copias de NB Hub");
                    }
                }
                Err(_) => tracing::warn!("NB Hub entregó una clave de copias inválida"),
            },
            Ok(None) => tracing::debug!("NB Hub tiene la Llave Soberana bloqueada"),
            Err(e) => tracing::debug!(codigo = %e, "sin acceso a NB Hub para la clave de copias"),
        }
    }

    fn llave() -> ScResult<SovereignKey> {
        clave_app().map(|c| c.llave())
    }

    /// La marca de una copia sale de su nombre (`nb.capital-AAAAMMDDTHHMMSSZ.nbbackup`):
    /// así una carpeta copiada o restaurada conserva su orden.
    fn marca(ruta: &Path) -> Option<u64> {
        let n = ruta.file_name()?.to_str()?;
        let sello = n
            .strip_prefix(&format!("{}-", crate::suite::APP))?
            .strip_suffix(".nbbackup")?;
        let f = chrono::NaiveDateTime::parse_from_str(sello, "%Y%m%dT%H%M%SZ").ok()?;
        u64::try_from(f.and_utc().timestamp()).ok()
    }

    fn politica(dias: u32, destino: PathBuf) -> automatico::Politica {
        automatico::Politica {
            app: crate::suite::APP.to_owned(),
            frecuencia: match dias {
                0 => automatico::Frecuencia::Desactivada,
                1 => automatico::Frecuencia::Diaria,
                30 => automatico::Frecuencia::Mensual,
                _ => automatico::Frecuencia::Semanal,
            },
            destino,
            conservar: CONSERVAR,
        }
    }

    /// Copia automática cifrada con una llave dada (las pruebas no tocan el llavero).
    ///
    /// # Errors
    ///
    /// [`ScError::StorageFailure`] si no se puede exportar o cifrar.
    pub fn automatica_con(
        db: &BaseDeDatos,
        rutas: &Rutas,
        clave: &SovereignKey,
        dias: u32,
        ahora: u64,
    ) -> ScResult<Option<PathBuf>> {
        let destino = rutas.copias();
        let ultima = automatico::existentes(&destino, crate::suite::APP)
            .last()
            .and_then(|p| marca(p));
        let p = politica(dias, destino);
        if !automatico::toca(&p, ultima, ahora) {
            return Ok(None);
        }
        let temporal = Temporal::nueva(rutas)?;
        crate::copia::exportar(db, &temporal.archivo())?;
        let hecho = automatico::ejecutar(clave, &p, &temporal.archivo(), ahora, ultima)
            .map_err(|e| error(&e))?;
        Ok(hecho.map(|(ruta, _)| ruta))
    }

    /// La copia automática cifrada, si está activa y toca. `None` si no aplica.
    ///
    /// # Errors
    ///
    /// Los de [`automatica_con`]; sin llavero, [`ScError::ComponentUnavailable`].
    pub fn automatica_si_toca(db: &BaseDeDatos, rutas: &Rutas) -> ScResult<Option<bool>> {
        let conn = db.conexion()?;
        if !super::estado(&conn)?.activa {
            return Ok(None);
        }
        let dias = crate::copia::leer_frecuencia(&conn)?;
        let hay_perfil: bool = conn
            .query_row("SELECT count(*) > 0 FROM user_profiles", [], |f| f.get(0))
            .map_err(crate::db::fallo)?;
        drop(conn);
        if !hay_perfil {
            return Ok(Some(false));
        }
        let ahora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Ok(Some(
            automatica_con(db, rutas, &llave()?, dias, ahora)?.is_some(),
        ))
    }

    /// Descifra un `.nbbackup` en la caché privada y devuelve el `.sqlite` resultante.
    ///
    /// # Errors
    ///
    /// [`ScError::ComponentUnavailable`] sin llave; [`ScError::BackupInvalid`] si no
    /// autentica o no es de NB Capital.
    pub fn descifrar(rutas: &Rutas, origen: &Path) -> ScResult<PathBuf> {
        descifrar_con(rutas, origen, &llave()?)
    }

    /// Respaldo manual para restaurar sin clave guardada: se escribe la frase, se deriva la
    /// clave de NB Capital en memoria y se descifra. No se guarda nada.
    ///
    /// # Errors
    ///
    /// [`ScError::InvalidInput`] si la frase no es válida; los de [`descifrar`].
    pub fn descifrar_con_frase(rutas: &Rutas, origen: &Path, frase: &str) -> ScResult<PathBuf> {
        descifrar_con(rutas, origen, &derivar(frase)?.llave())
    }

    /// Igual que [`descifrar`] con una llave dada.
    ///
    /// # Errors
    ///
    /// Los de [`descifrar`].
    pub fn descifrar_con(rutas: &Rutas, origen: &Path, clave: &SovereignKey) -> ScResult<PathBuf> {
        let manifiesto = nb_backup::verify(clave, origen).map_err(|e| error(&e))?;
        if manifiesto.app != crate::suite::APP {
            return Err(ScError::BackupInvalid);
        }
        std::fs::create_dir_all(&rutas.cache).map_err(|_| ScError::StorageFailure)?;
        let id = crate::sincronizacion::contrato::Identificador::generar()
            .map_err(|_| ScError::StorageFailure)?;
        let salida = rutas
            .cache
            .join(format!("descifrada-{}.sqlite", id.exponer()));
        nb_backup::restore(clave, origen, &salida).map_err(|e| error(&e))?;
        Ok(salida)
    }

    /// Exportación temporal que se borra sola.
    struct Temporal(PathBuf);
    impl Temporal {
        fn nueva(rutas: &Rutas) -> ScResult<Self> {
            let id = crate::sincronizacion::contrato::Identificador::generar()
                .map_err(|_| ScError::StorageFailure)?;
            let d = rutas.cache.join(format!("nbbackup-{}", id.exponer()));
            std::fs::create_dir_all(&d).map_err(|_| ScError::StorageFailure)?;
            Ok(Self(d))
        }
        fn archivo(&self) -> PathBuf {
            self.0.join("nb-capital.sqlite")
        }
    }
    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::perfil::pruebas::{base_con_perfil, gastar};

        #[test]
        fn la_copia_cifrada_va_rota_y_vuelve() {
            let d =
                std::env::temp_dir().join(format!("nb-capital-nbbackup-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            let rutas = Rutas::bajo(&d).unwrap();
            let db = base_con_perfil();
            gastar(&db, 4_200);
            let clave = SovereignKey::generate(12).unwrap();
            let mut t = 1_798_156_800;
            let primera = automatica_con(&db, &rutas, &clave, 1, t).unwrap().unwrap();
            assert!(primera
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("nb.capital-"));
            assert_eq!(marca(&primera), Some(t));
            // Recién hecha no toca otra hasta que pase un día.
            assert!(automatica_con(&db, &rutas, &clave, 1, t + 3600)
                .unwrap()
                .is_none());
            for _ in 0..6 {
                t += 86_400 * 400;
                let _ = automatica_con(&db, &rutas, &clave, 1, t).unwrap();
            }
            assert_eq!(
                automatico::existentes(&rutas.copias(), "nb.capital").len(),
                5
            );
            let plano = descifrar_con(&rutas, &primera_existente(&rutas), &clave).unwrap();
            let i = crate::copia::inspeccionar(&plano).unwrap();
            assert_eq!(i.perfil.as_deref(), Some("Alex"));
            let otra = SovereignKey::generate(12).unwrap();
            assert_eq!(
                descifrar_con(&rutas, &primera_existente(&rutas), &otra),
                Err(ScError::BackupInvalid)
            );
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn la_clave_de_la_app_sale_de_la_frase_y_abre_sus_copias() {
            let d = std::env::temp_dir().join(format!("nb-capital-appkey-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            let rutas = Rutas::bajo(&d).unwrap();
            let db = base_con_perfil();
            gastar(&db, 1_000);
            let semilla = SovereignKey::generate(12).unwrap();
            let frase = semilla.reveal().to_string();
            // La que entregaría NB Hub y la derivada a mano son la misma clave.
            let de_hub = ClaveApp::from_hex(
                "nb.capital",
                semilla.derivar_app("nb.capital").unwrap().to_hex().as_str(),
            )
            .unwrap();
            let manual = derivar(&frase).unwrap();
            assert_eq!(de_hub.to_hex().as_str(), manual.to_hex().as_str());
            let copia = automatica_con(&db, &rutas, &de_hub.llave(), 1, 1_798_156_800)
                .unwrap()
                .unwrap();
            assert!(descifrar_con_frase(&rutas, &copia, &frase).is_ok());
            // La clave de otra app no abre la copia; la frase tampoco por sí sola.
            let ajena = semilla.derivar_app("nb.books").unwrap();
            assert_eq!(
                descifrar_con(&rutas, &copia, &ajena.llave()),
                Err(ScError::BackupInvalid)
            );
            assert!(matches!(
                derivar("no es una frase"),
                Err(ScError::InvalidInput)
            ));
            let _ = std::fs::remove_dir_all(&d);
        }

        fn primera_existente(rutas: &Rutas) -> PathBuf {
            automatico::existentes(&rutas.copias(), "nb.capital").remove(0)
        }
    }
}

#[cfg(feature = "copias-nbbackup")]
pub use con_modulo::{
    activar, automatica_si_toca, descifrar, descifrar_con_frase, poner, quitar, recoger_de_hub,
};

#[cfg(not(feature = "copias-nbbackup"))]
mod sin_modulo {
    use std::path::{Path, PathBuf};

    use crate::db::BaseDeDatos;
    use crate::error::{ScError, ScResult};
    use crate::paths::Rutas;

    /// # Errors
    ///
    /// Siempre [`ScError::ComponentUnavailable`]: el módulo no se compiló.
    pub fn poner(_: &BaseDeDatos, _: &str) -> ScResult<()> {
        Err(ScError::ComponentUnavailable)
    }
    /// # Errors
    ///
    /// Siempre [`ScError::ComponentUnavailable`].
    pub fn quitar(_: &BaseDeDatos) -> ScResult<()> {
        Err(ScError::ComponentUnavailable)
    }
    /// Sin módulo nunca aplica.
    ///
    /// # Errors
    ///
    /// Nunca.
    pub fn automatica_si_toca(_: &BaseDeDatos, _: &Rutas) -> ScResult<Option<bool>> {
        Ok(None)
    }
    /// # Errors
    ///
    /// Siempre [`ScError::ComponentUnavailable`].
    pub fn descifrar(_: &Rutas, _: &Path) -> ScResult<PathBuf> {
        Err(ScError::ComponentUnavailable)
    }
    /// # Errors
    ///
    /// Siempre [`ScError::ComponentUnavailable`].
    pub fn descifrar_con_frase(_: &Rutas, _: &Path, _: &str) -> ScResult<PathBuf> {
        Err(ScError::ComponentUnavailable)
    }
    /// # Errors
    ///
    /// Siempre [`ScError::ComponentUnavailable`].
    pub fn activar(_: &BaseDeDatos, _: bool) -> ScResult<()> {
        Err(ScError::ComponentUnavailable)
    }
    /// Sin módulo no hay clave que recoger.
    pub fn recoger_de_hub() {}
}

#[cfg(not(feature = "copias-nbbackup"))]
pub use sin_modulo::{
    activar, automatica_si_toca, descifrar, descifrar_con_frase, poner, quitar, recoger_de_hub,
};

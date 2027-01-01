//! Copias de seguridad: un archivo `.sqlite`, el mismo formato que NB Capital
//! Mobile (ADR-004).
//!
//! **Exportar** saca la base con `VACUUM INTO`, que da una copia coherente sin
//! bloquear la aplicación ni arrastrar el WAL. Como el esquema es el del
//! teléfono, el archivo se restaura tal cual en NB Capital Mobile.
//!
//! **Restaurar** acepta una copia del escritorio o del teléfono. Se comprueba
//! entera antes de tocar nada (integridad, tablas mínimas y versión de esquema
//! no más nueva que esta) y se copia tabla a tabla, columna a columna, dentro de
//! una sola transacción: o entra todo o no entra nada. Antes se guarda una copia
//! automática de lo que había, por si la persona se equivocó de archivo. Las
//! preferencias del escritorio se conservan si la copia no trae las suyas (una
//! copia del teléfono no las tiene).

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use crate::db::{fallo, migraciones, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;
use crate::paths::Rutas;

/// Tablas que tiene cualquier copia legítima, del teléfono o del escritorio.
const TABLAS_MINIMAS: [&str; 3] = ["user_profiles", "accounts", "transactions"];

/// Estado del enlace que pertenece a esta instalación y no viene de una copia.
const SYNC_LOCALES: [&str; 8] = [
    "sc_sync_diario",
    "sc_sync_control",
    "sc_sync_contexto",
    "sc_sync_pares",
    "sc_sync_recibos",
    "sc_sync_conflictos",
    "sc_sync_identidades",
    "sc_sync_revisiones",
];

/// Cuántas copias automáticas se guardan.
const COPIAS_AUTOMATICAS: usize = 5;

/// Instantánea privada del origen: incluye el WAL y evita adjuntar la propia base viva.
struct CopiaTemporal(PathBuf);
impl CopiaTemporal {
    fn desde(origen: &Path, rutas: &Rutas) -> ScResult<Self> {
        let id = crate::sincronizacion::contrato::Identificador::generar()
            .map_err(|_| ScError::StorageFailure)?;
        let carpeta = rutas.cache.join(format!("restauracion-{}", id.exponer()));
        #[cfg(unix)]
        let constructor = {
            use std::os::unix::fs::DirBuilderExt as _;
            let mut constructor = std::fs::DirBuilder::new();
            constructor.mode(0o700);
            constructor
        };
        #[cfg(not(unix))]
        let constructor = std::fs::DirBuilder::new();
        constructor
            .create(&carpeta)
            .map_err(|_| ScError::StorageFailure)?;
        let temporal = Self(carpeta);
        let conn = Connection::open_with_flags(origen, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| ScError::BackupInvalid)?;
        conn.execute("VACUUM INTO ?1", [temporal.archivo().to_string_lossy()])
            .map_err(|_| ScError::BackupInvalid)?;
        drop(conn);
        // Una copia de un esquema anterior se lleva al vigente aquí, sobre la copia
        // temporal: restaurar solo pasa las columnas comunes, y sin esto lo que una
        // migración convirtió (los precios de las inversiones, en la 3) se perdería.
        let mut copia = Connection::open(temporal.archivo()).map_err(|_| ScError::BackupInvalid)?;
        let esquema = migraciones::version_actual(&copia).map_err(|_| ScError::BackupInvalid)?;
        if (1..migraciones::version_esperada()).contains(&esquema) {
            migraciones::aplicar_pendientes(&mut copia, None)
                .map_err(|_| ScError::BackupInvalid)?;
        }
        Ok(temporal)
    }
    fn archivo(&self) -> PathBuf {
        self.0.join("origen.sqlite")
    }
}
impl Drop for CopiaTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Lo que se sabe de una copia antes de restaurarla.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Inspeccion {
    /// `desktop` o `mobile`.
    pub origen: String,
    pub esquema: u32,
    pub perfil: Option<String>,
    pub registros: i64,
}

/// El esquema que comparten el escritorio y el teléfono (ADR-014).
pub const ESQUEMA_COMPARTIDO: u32 = 4;

/// Las tablas propias del escritorio: una copia que no las trae (la del
/// teléfono) las deja como están en lugar de vaciarlas.
fn es_del_escritorio(tabla: &str) -> bool {
    tabla.starts_with("esc_")
}

/// Comprueba una copia sin modificarla.
///
/// # Errors
///
/// [`ScError::BackupInvalid`] si no es una copia de NB Capital válida o es de
/// un esquema más nuevo que esta versión.
pub fn inspeccionar(ruta: &Path) -> ScResult<Inspeccion> {
    let tam = std::fs::metadata(ruta)
        .map_err(|_| ScError::FileNotFound)?
        .len();
    if tam < 4096 {
        return Err(ScError::BackupInvalid);
    }
    let conn = Connection::open_with_flags(ruta, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|_| ScError::BackupInvalid)?;
    let integridad: String = conn
        .query_row("PRAGMA integrity_check", [], |f| f.get(0))
        .map_err(|_| ScError::BackupInvalid)?;
    if integridad != "ok" {
        return Err(ScError::BackupInvalid);
    }
    let hay = |t: &str| -> bool {
        conn.query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [t],
            |_| Ok(true),
        )
        .optional()
        .ok()
        .flatten()
        .unwrap_or(false)
    };
    if !TABLAS_MINIMAS.iter().all(|t| hay(t)) {
        return Err(ScError::BackupInvalid);
    }
    let esquema = migraciones::version_actual(&conn).map_err(|_| ScError::BackupInvalid)?;
    // El escritorio lee el esquema 1 en adelante; las copias del teléfono de
    // versiones previas a su 1.0 se abren antes en el teléfono, que las migra.
    if esquema < 1 || esquema > migraciones::version_esperada() {
        return Err(ScError::BackupInvalid);
    }
    let referencias_rotas: i64 = conn
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |f| {
            f.get(0)
        })
        .map_err(|_| ScError::BackupInvalid)?;
    if referencias_rotas != 0 {
        return Err(ScError::BackupInvalid);
    }
    let perfil: Option<String> = conn
        .query_row(
            "SELECT name FROM user_profiles ORDER BY id LIMIT 1",
            [],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| ScError::BackupInvalid)?;
    let registros: i64 = conn
        .query_row(
            "SELECT (SELECT count(*) FROM transactions) + (SELECT count(*) FROM notebook_deals)
                  + (SELECT count(*) FROM goals)",
            [],
            |f| f.get(0),
        )
        .unwrap_or(0);
    Ok(Inspeccion {
        origen: if hay("preferencias") {
            "desktop"
        } else {
            "mobile"
        }
        .into(),
        esquema,
        perfil,
        registros,
    })
}

/// Escribe una copia en `destino` (se crea al lado y se renombra al terminar:
/// una copia a medias nunca ocupa el lugar de una entera).
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede escribir.
pub fn exportar(db: &BaseDeDatos, destino: &Path) -> ScResult<()> {
    let mut parcial = destino.as_os_str().to_owned();
    parcial.push(".parcial");
    let parcial = PathBuf::from(parcial);
    let _ = std::fs::remove_file(&parcial);
    let conn = db.conexion()?;
    conn.execute("VACUUM INTO ?1", [parcial.to_string_lossy()])
        .map_err(|e| {
            let _ = std::fs::remove_file(&parcial);
            fallo(e)
        })?;
    // La copia declara el esquema compartido con el teléfono: las tablas `esc_`
    // del escritorio viajan dentro pero el teléfono no las lee, y así una copia
    // del escritorio se sigue abriendo allí.
    Connection::open(&parcial)
        .and_then(|c| c.pragma_update(None, "user_version", ESQUEMA_COMPARTIDO))
        .map_err(|e| {
            let _ = std::fs::remove_file(&parcial);
            fallo(e)
        })?;
    std::fs::rename(&parcial, destino).map_err(|_| {
        let _ = std::fs::remove_file(&parcial);
        ScError::StorageFailure
    })?;
    tracing::info!(copia = %crate::telemetry::redact_path(destino), "copia de seguridad escrita");
    Ok(())
}

/// El nombre de una copia, como el del teléfono.
#[must_use]
pub fn nombre_de_copia() -> String {
    format!(
        "nb_capital_backup_{}.sqlite",
        fechas::hoy().format("%Y%m%d")
    )
}

fn columnas(conn: &Connection, esquema: &str, tabla: &str) -> ScResult<Vec<String>> {
    let mut st = conn
        .prepare("SELECT name FROM pragma_table_info(?1, ?2)")
        .map_err(fallo)?;
    let v = st
        .query_map([tabla, esquema], |f| f.get(0))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    Ok(v)
}

/// Las tablas de datos de la base, sin las internas ni el índice de búsqueda.
fn tablas(conn: &Connection, esquema: &str) -> ScResult<Vec<String>> {
    let mut st = conn
        .prepare(&format!(
            "SELECT name FROM {esquema}.sqlite_master WHERE type = 'table'
             AND name NOT LIKE 'sqlite_%' ORDER BY name"
        ))
        .map_err(fallo)?;
    let v = st
        .query_map([], |f| f.get(0))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    Ok(v)
}

fn citar(nombre: &str) -> String {
    format!("\"{}\"", nombre.replace('"', "\"\""))
}

/// Restaura una copia ya comprobada sobre la base abierta, en una sola
/// transacción. Antes guarda una copia automática de lo que había.
///
/// # Errors
///
/// [`ScError::BackupInvalid`] si la copia no vale; [`ScError::StorageFailure`]
/// si la restauración falla (entonces nada cambió).
pub fn restaurar(db: &BaseDeDatos, rutas: &Rutas, origen: &Path) -> ScResult<Inspeccion> {
    let temporal = CopiaTemporal::desde(origen, rutas)?;
    let origen = temporal.archivo();
    let inspeccion = inspeccionar(&origen)?;
    std::fs::create_dir_all(rutas.copias()).map_err(|_| ScError::StorageFailure)?;
    let previa = rutas.copias().join(format!(
        "antes-de-restaurar-{}-{}.sqlite",
        fechas::ahora().format("%Y%m%d-%H%M%S"),
        crate::sincronizacion::contrato::Identificador::generar()
            .map_err(|_| ScError::StorageFailure)?
            .exponer()
    ));
    exportar(db, &previa)?;

    let mut conn = db.conexion()?;
    conn.pragma_update(None, "foreign_keys", "OFF")
        .map_err(fallo)?;
    let mut adjunta = false;
    let resultado = (|| -> ScResult<()> {
        conn.execute("ATTACH DATABASE ?1 AS copia", [origen.to_string_lossy()])
            .map_err(|_| ScError::BackupInvalid)?;
        adjunta = true;
        let propias = tablas(&conn, "main")?;
        let de_la_copia = tablas(&conn, "copia")?;
        if propias.iter().any(|t| {
            t != "instalacion"
                && t != "preferencias"
                && !t.starts_with("sc_sync_")
                && !es_del_escritorio(t)
                && !de_la_copia.contains(t)
        }) {
            return Err(ScError::BackupInvalid);
        }
        let con_identidades = de_la_copia.iter().any(|t| t == "sc_sync_identidades");
        let tx = crate::db::transaccion_de_escritura(&mut conn)?;
        // Los disparadores no marcan revisiones durante la restauración; las
        // identidades se toman de la copia o se reconstruyen al final.
        tx.execute(
            "UPDATE sc_sync_control SET aplicando = 1, origen = NULL, registro = NULL WHERE id = 1",
            [],
        )
        .map_err(fallo)?;
        tx.execute_batch("DELETE FROM sc_sync_conflictos; DELETE FROM sc_sync_recibos;")
            .map_err(fallo)?;
        for t in &propias {
            // La revisión de los recursos compartidos con NB Hub es de este
            // proceso: una copia nunca la hace retroceder.
            if t == "instalacion"
                || t == "esc_revision_de_recursos"
                || SYNC_LOCALES.contains(&t.as_str())
            {
                continue;
            }
            // Las preferencias del escritorio solo se cambian si la copia trae las suyas.
            if (t == "preferencias" || es_del_escritorio(t)) && !de_la_copia.contains(t) {
                continue;
            }
            tx.execute(&format!("DELETE FROM main.{}", citar(t)), [])
                .map_err(fallo)?;
            if !de_la_copia.contains(t) {
                continue;
            }
            let de_aqui = columnas(&tx, "main", t)?;
            let de_alla = columnas(&tx, "copia", t)?;
            let comunes: Vec<String> = de_aqui
                .into_iter()
                .filter(|c| de_alla.contains(c))
                .map(|c| citar(&c))
                .collect();
            if comunes.is_empty() {
                continue;
            }
            let lista = comunes.join(", ");
            tx.execute(
                &format!(
                    "INSERT INTO main.{t} ({lista}) SELECT {lista} FROM copia.{t}",
                    t = citar(t)
                ),
                [],
            )
            .map_err(fallo)?;
        }
        tx.execute_batch(
            "DELETE FROM sc_sync_diario; DELETE FROM sc_sync_revisiones; DELETE FROM sc_sync_identidades;",
        )
        .map_err(fallo)?;
        if con_identidades {
            tx.execute_batch(
                "INSERT INTO sc_sync_identidades (tabla, clave, registro, compartida, eliminado)
                     SELECT tabla, clave, registro, compartida, eliminado FROM copia.sc_sync_identidades;
                 INSERT INTO sc_sync_revisiones SELECT entidad, registro, revision FROM copia.sc_sync_revisiones;
                 INSERT INTO sc_sync_diario (seq, registro, origen)
                     SELECT seq, registro, NULL FROM copia.sc_sync_diario ORDER BY seq;",
            )
            .map_err(|_| ScError::BackupInvalid)?;
        } else {
            tx.execute_batch(include_str!("../sincronizacion/reconstruir-v1.sql"))
                .map_err(fallo)?;
        }
        // Época nueva: ningún par reutiliza un cursor anterior a la restauración.
        tx.execute_batch(
            "UPDATE sc_sync_control SET aplicando = 0, origen = NULL, registro = NULL WHERE id = 1;
             UPDATE sc_sync_contexto SET epoca = lower(hex(randomblob(16))) WHERE id = 1;
             UPDATE sc_sync_pares SET cursor = 0, epoca = NULL;",
        )
        .map_err(fallo)?;
        let rotas: i64 = tx
            .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |f| {
                f.get(0)
            })
            .map_err(fallo)?;
        if rotas > 0 {
            return Err(ScError::BackupInvalid);
        }
        tx.commit().map_err(fallo)
    })();
    let separacion = if adjunta {
        conn.execute("DETACH DATABASE copia", []).map(|_| ())
    } else {
        Ok(())
    };
    let reactivacion = conn
        .pragma_update(None, "foreign_keys", "ON")
        .and_then(|()| conn.query_row("PRAGMA foreign_keys", [], |f| f.get::<_, i64>(0)));
    if separacion.is_err() || !matches!(reactivacion, Ok(1)) {
        // El gestor del pool descarta una conexión con limpieza incompleta.
        return Err(ScError::StorageFailure);
    }
    resultado?;
    tracing::info!(origen = %inspeccion.origen, "copia restaurada");
    Ok(inspeccion)
}

/// Cada cuántos días se hace la copia automática; `0` la apaga. Es el recurso
/// que NB Hub puede leer y cambiar con permiso (`frecuencia_compartida`).
pub const FRECUENCIAS: [u32; 4] = [0, 1, 7, 30];

/// La de fábrica: semanal.
pub const FRECUENCIA_DE_FABRICA: u32 = 7;

/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn leer_frecuencia(conn: &Connection) -> ScResult<u32> {
    Ok(crate::preferencias::leer(conn, "copia_cada_dias")?
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| FRECUENCIAS.contains(v))
        .unwrap_or(FRECUENCIA_DE_FABRICA))
}

/// Escribe la frecuencia dentro de una transacción ya abierta.
///
/// # Errors
///
/// [`ScError::InvalidInput`] si no es una de [`FRECUENCIAS`].
pub fn fijar_frecuencia_en(conn: &Connection, dias: u32) -> ScResult<()> {
    if !FRECUENCIAS.contains(&dias) {
        return Err(ScError::InvalidInput);
    }
    conn.execute(
        "INSERT INTO preferencias (clave, valor) VALUES ('copia_cada_dias', ?1)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor",
        [dias.to_string()],
    )
    .map_err(fallo)?;
    Ok(())
}

/// Escribe la copia automática si toca según su frecuencia, y deja solo las últimas.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede escribir.
pub fn automatica_si_toca(db: &BaseDeDatos, rutas: &Rutas) -> ScResult<bool> {
    let carpeta = rutas.copias();
    std::fs::create_dir_all(&carpeta).map_err(|_| ScError::StorageFailure)?;
    let mut automaticas: Vec<PathBuf> = std::fs::read_dir(&carpeta)
        .map_err(|_| ScError::StorageFailure)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("automatica-") && n.ends_with(".sqlite"))
        })
        .collect();
    automaticas.sort();
    let cada = leer_frecuencia(&*db.conexion()?)?;
    if cada == 0 {
        return Ok(false);
    }
    let semana = fechas::mas_dias(fechas::hoy(), -i64::from(cada))
        .format("%Y%m%d")
        .to_string();
    let reciente = automaticas.last().and_then(|p| {
        p.file_name()?
            .to_str()?
            .strip_prefix("automatica-")?
            .get(..8)
            .map(str::to_owned)
    });
    if reciente.is_some_and(|r| r > semana) {
        return Ok(false);
    }
    let hay_perfil: bool = db
        .conexion()?
        .query_row("SELECT count(*) > 0 FROM user_profiles", [], |f| f.get(0))
        .map_err(fallo)?;
    if !hay_perfil {
        return Ok(false);
    }
    let destino = carpeta.join(format!(
        "automatica-{}.sqlite",
        fechas::hoy().format("%Y%m%d")
    ));
    exportar(db, &destino)?;
    automaticas.push(destino);
    automaticas.sort();
    let sobran = automaticas.len().saturating_sub(COPIAS_AUTOMATICAS);
    for p in automaticas.into_iter().take(sobran) {
        let _ = std::fs::remove_file(p);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::base_con_perfil;

    fn carpeta(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sc-copia-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn una_copia_va_y_vuelve_con_todo() {
        let dir = carpeta("idayvuelta");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        crate::perfil::pruebas::gastar(&db, 500);
        crate::preferencias::guardar(&db, "tema", &serde_json::json!("capital_oro_liquido"))
            .unwrap();
        let archivo = dir.join("copia.sqlite");
        exportar(&db, &archivo).unwrap();
        let i = inspeccionar(&archivo).unwrap();
        assert_eq!(
            (i.origen.as_str(), i.esquema, i.perfil.as_deref()),
            ("desktop", ESQUEMA_COMPARTIDO, Some("Alex"))
        );

        crate::perfil::pruebas::gastar(&db, 700);
        crate::preferencias::guardar(&db, "tema", &serde_json::json!("sound_glacial_azul"))
            .unwrap();
        restaurar(&db, &rutas, &archivo).unwrap();
        let conn = db.conexion().unwrap();
        let agua: i64 = conn
            .query_row("SELECT sum(amount_minor) FROM transactions", [], |f| {
                f.get(0)
            })
            .unwrap();
        assert_eq!(agua, 500);
        drop(conn);
        assert_eq!(
            crate::preferencias::apariencia(&db).unwrap().tema,
            "capital_oro_liquido"
        );
        assert!(
            std::fs::read_dir(rutas.copias()).unwrap().count() >= 1,
            "lo anterior quedó a salvo"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_copia_del_esquema_2_conserva_los_precios_de_sus_inversiones() {
        let dir = carpeta("esquema2");
        let rutas = Rutas::bajo(&dir).unwrap();
        let archivo = dir.join("vieja.sqlite");
        {
            // Una copia como la escribía la versión anterior: precios en coma flotante.
            let c = Connection::open(&archivo).unwrap();
            c.execute_batch(include_str!("../migrations/V1__inicial.sql"))
                .unwrap();
            c.execute_batch(include_str!("../migrations/V2__sincronizacion.sql"))
                .unwrap();
            c.execute_batch(
                "INSERT INTO user_profiles (name) VALUES ('Alex');
                 INSERT INTO investments (symbol, name, kind, currency, last_price)
                     VALUES ('PEPE', 'Pepe', 'crypto', 'USD', 0.0000098);
                 INSERT INTO investment_trades (investment_id, side, quantity, price, fee, occurred_on)
                     VALUES (1, 'buy', 1000000.5, 0.0000071, 1.25, '2026-11-01');
                 PRAGMA user_version = 2;",
            )
            .unwrap();
        }
        let db = base_con_perfil();
        restaurar(&db, &rutas, &archivo).unwrap();
        let conn = db.conexion().unwrap();
        let i = &crate::inversiones::listar(&conn).unwrap()[0];
        assert_eq!(i.ultimo_precio.as_deref(), Some("0.0000098"));
        assert_eq!(i.operaciones[0].cantidad, "1000000.5");
        assert_eq!(i.operaciones[0].precio, "0.0000071");
        assert_eq!(i.operaciones[0].comision_minor, 125);
        // 1.000.000,5 × 0,0000098 = 9,80 USD.
        assert_eq!(i.valor_actual_minor, Some(980));
        drop(conn);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_copia_de_la_1_0_0_entra_entera_y_con_las_experiencias_vacias() {
        let dir = carpeta("esquema3");
        let rutas = Rutas::bajo(&dir).unwrap();
        let archivo = dir.join("v100.sqlite");
        {
            let c = Connection::open(&archivo).unwrap();
            for sql in [
                include_str!("../migrations/V1__inicial.sql"),
                include_str!("../migrations/V2__sincronizacion.sql"),
                include_str!("../migrations/V3__inversiones_enteras.sql"),
            ] {
                c.execute_batch(sql).unwrap();
            }
            c.execute_batch(
                "INSERT INTO user_profiles (name) VALUES ('Alex');
                 INSERT INTO accounts (name, kind, currency) VALUES ('Banco', 'bank', 'COP');
                 INSERT INTO goals (title, target_minor, currency) VALUES ('Viaje', 100, 'COP');
                 PRAGMA user_version = 3;",
            )
            .unwrap();
        }
        let db = base_con_perfil();
        db.conexion()
            .unwrap()
            .execute_batch(
                "INSERT INTO shop_products (name, price_minor, currency) VALUES ('Pan', 1, 'COP')",
            )
            .unwrap();
        restaurar(&db, &rutas, &archivo).unwrap();
        let conn = db.conexion().unwrap();
        let cuenta = |sql: &str| conn.query_row(sql, [], |f| f.get::<_, i64>(0)).unwrap();
        assert_eq!(cuenta("SELECT count(*) FROM accounts"), 1);
        assert_eq!(
            cuenta("SELECT count(*) FROM goals WHERE title = 'Viaje' AND scene IS NULL"),
            1
        );
        // Lo de aquí no se mezcla con la copia: restaurar es volver a como estaba.
        assert_eq!(cuenta("SELECT count(*) FROM shop_products"), 0);
        // Y todo lo restaurado tiene identidad para poder sincronizarse.
        assert_eq!(
            cuenta("SELECT count(*) FROM sc_sync_identidades WHERE tabla IN ('accounts', 'goals')"),
            2
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_copia_del_telefono_conserva_las_preferencias_del_escritorio() {
        let dir = carpeta("telefono");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let archivo = dir.join("movil.sqlite");
        exportar(&db, &archivo).unwrap();
        {
            // Lo que no tiene una copia del teléfono.
            let c = Connection::open(&archivo).unwrap();
            c.execute_batch("DROP TABLE preferencias; DROP TABLE instalacion;")
                .unwrap();
            let esc: Vec<String> = c
                .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name LIKE 'esc\\_%' ESCAPE '\\'")
                .unwrap()
                .query_map([], |f| f.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            for t in esc {
                c.execute_batch(&format!("DROP TABLE \"{t}\";")).unwrap();
            }
        }
        assert_eq!(inspeccionar(&archivo).unwrap().origen, "mobile");
        crate::preferencias::guardar(&db, "tema", &serde_json::json!("sound_glacial_azul"))
            .unwrap();
        db.conexion()
            .unwrap()
            .execute("UPDATE esc_revision_de_recursos SET secuencia = 7", [])
            .unwrap();
        restaurar(&db, &rutas, &archivo).unwrap();
        assert_eq!(
            crate::preferencias::apariencia(&db).unwrap().tema,
            "sound_glacial_azul"
        );
        let preguntas: i64 = db
            .conexion()
            .unwrap()
            .query_row("SELECT secuencia FROM esc_revision_de_recursos", [], |f| {
                f.get(0)
            })
            .unwrap();
        assert_eq!(
            preguntas, 7,
            "lo propio del escritorio sigue tras una copia del teléfono"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lo_que_no_es_una_copia_se_rechaza_sin_tocar_nada() {
        let dir = carpeta("basura");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let archivo = dir.join("otra.sqlite");
        {
            let c = Connection::open(&archivo).unwrap();
            c.execute_batch("CREATE TABLE x (y); INSERT INTO x VALUES (randomblob(8000));")
                .unwrap();
        }
        assert_eq!(
            restaurar(&db, &rutas, &archivo),
            Err(ScError::BackupInvalid)
        );
        std::fs::write(dir.join("texto.sqlite"), vec![b'a'; 5000]).unwrap();
        assert_eq!(
            inspeccionar(&dir.join("texto.sqlite")),
            Err(ScError::BackupInvalid)
        );
        let n: i64 = db
            .conexion()
            .unwrap()
            .query_row("SELECT count(*) FROM user_profiles", [], |f| f.get(0))
            .unwrap();
        assert_eq!(n, 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn la_copia_automatica_es_semanal_y_guarda_cinco() {
        let dir = carpeta("automatica");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        assert!(automatica_si_toca(&db, &rutas).unwrap());
        assert!(!automatica_si_toca(&db, &rutas).unwrap());
        for d in ["20250101", "20250201", "20250301", "20250401", "20250501"] {
            std::fs::write(rutas.copias().join(format!("automatica-{d}.sqlite")), b"x").unwrap();
        }
        let n = std::fs::read_dir(rutas.copias()).unwrap().count();
        assert_eq!(n, 6);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn la_frecuencia_cero_apaga_la_copia_automatica() {
        let dir = carpeta("apagada");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        fijar_frecuencia_en(&db.conexion().unwrap(), 0).unwrap();
        assert!(!automatica_si_toca(&db, &rutas).unwrap());
        assert_eq!(
            fijar_frecuencia_en(&db.conexion().unwrap(), 3),
            Err(ScError::InvalidInput)
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_copia_incompleta_no_borra_tablas_ausentes_en_el_origen() {
        let dir = carpeta("incompleta");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let archivo = dir.join("copia.sqlite");
        exportar(&db, &archivo).unwrap();
        Connection::open(&archivo)
            .unwrap()
            .execute_batch("DROP TABLE transactions")
            .unwrap();
        crate::perfil::pruebas::gastar(&db, 321);
        assert_eq!(
            restaurar(&db, &rutas, &archivo),
            Err(ScError::BackupInvalid)
        );
        assert_eq!(
            db.conexion()
                .unwrap()
                .query_row("SELECT sum(amount_minor) FROM transactions", [], |f| f
                    .get::<_, i64>(0))
                .unwrap(),
            321
        );
        assert_eq!(std::fs::read_dir(&rutas.cache).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn restaurar_el_archivo_vivo_con_wal_no_lee_las_tablas_que_se_estan_borrando() {
        let dir = carpeta("origen-vivo");
        let rutas = Rutas::bajo(&dir).unwrap();
        exportar(&base_con_perfil(), &rutas.base_de_datos()).unwrap();
        let db = BaseDeDatos::abrir(&rutas.base_de_datos()).unwrap();
        crate::perfil::pruebas::gastar(&db, 321);
        restaurar(&db, &rutas, &rutas.base_de_datos()).unwrap();
        let conn = db.conexion().unwrap();
        assert_eq!(
            conn.query_row("SELECT sum(amount_minor) FROM transactions", [], |f| f
                .get::<_, i64>(0))
                .unwrap(),
            321
        );
        assert_eq!(
            conn.query_row("SELECT count(*) FROM user_profiles", [], |f| f
                .get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(std::fs::read_dir(&rutas.cache).unwrap().count(), 0);
        drop(conn);
        drop(db);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn una_copia_con_referencias_rotas_no_sustituye_los_datos_locales() {
        let dir = carpeta("referencias");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let archivo = dir.join("copia.sqlite");
        exportar(&db, &archivo).unwrap();
        let copia = Connection::open(&archivo).unwrap();
        copia.pragma_update(None, "foreign_keys", "OFF").unwrap();
        copia.execute(
            "INSERT INTO debt_payments (debt_id, amount_minor, paid_on) VALUES (999, 100, '2026-11-25')",
            [],
        ).unwrap();
        drop(copia);
        crate::perfil::pruebas::gastar(&db, 321);
        assert_eq!(
            restaurar(&db, &rutas, &archivo),
            Err(ScError::BackupInvalid)
        );
        let conn = db.conexion().unwrap();
        assert_eq!(
            conn.query_row("SELECT sum(amount_minor) FROM transactions", [], |f| f
                .get::<_, i64>(0))
                .unwrap(),
            321
        );
        assert_eq!(
            conn.query_row("PRAGMA foreign_keys", [], |f| f.get::<_, i64>(0))
                .unwrap(),
            1
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn restauraciones_en_el_mismo_instante_conservan_ambos_estados_previos() {
        let dir = carpeta("respaldos-distintos");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let archivo = dir.join("copia.sqlite");
        exportar(&db, &archivo).unwrap();
        fechas::fijar(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 25)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap(),
        );
        for volumen in [321, 456] {
            crate::perfil::pruebas::gastar(&db, volumen);
            restaurar(&db, &rutas, &archivo).unwrap();
        }
        let mut cantidades: Vec<i64> = std::fs::read_dir(rutas.copias())
            .unwrap()
            .map(|entrada| {
                let conn = Connection::open(entrada.unwrap().path()).unwrap();
                conn.query_row("SELECT sum(amount_minor) FROM transactions", [], |f| {
                    f.get(0)
                })
                .unwrap()
            })
            .collect();
        cantidades.sort_unstable();
        assert_eq!(cantidades, [321, 456]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn omitir_restricciones_en_la_copia_no_elude_las_del_destino() {
        let dir = carpeta("restricciones");
        let rutas = Rutas::bajo(&dir).unwrap();
        let db = base_con_perfil();
        let archivo = dir.join("copia.sqlite");
        exportar(&db, &archivo).unwrap();
        let copia = Connection::open(&archivo).unwrap();
        copia.execute_batch("DROP TABLE debt_payments;
            CREATE TABLE debt_payments (id INTEGER PRIMARY KEY, debt_id INTEGER, amount_minor INTEGER, paid_on TEXT);
            INSERT INTO debt_payments VALUES (1, 999, 100, '2026-11-25');").unwrap();
        drop(copia);
        assert!(inspeccionar(&archivo).is_ok());
        crate::perfil::pruebas::gastar(&db, 321);
        assert_eq!(
            restaurar(&db, &rutas, &archivo),
            Err(ScError::BackupInvalid)
        );
        let conn = db.conexion().unwrap();
        assert_eq!(
            conn.query_row("SELECT sum(amount_minor) FROM transactions", [], |f| f
                .get::<_, i64>(0))
                .unwrap(),
            321
        );
        assert_eq!(
            conn.query_row("PRAGMA foreign_keys", [], |f| f.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert!(conn.prepare("SELECT * FROM copia.user_profiles").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}

//! Los comandos del puente.
//!
//! Todos son `async` y devuelven [`ScResult`]: ni corren en el hilo de la ventana
//! ni devuelven cadenas como error. El trabajo con la base va a un hilo de
//! bloqueo con [`en_db`].

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::Estado;

/// Ejecuta un trabajo con la base fuera del hilo de la ventana.
pub(crate) async fn en_db<T: Send + 'static>(
    estado: &tauri::State<'_, Estado>,
    trabajo: impl FnOnce(&BaseDeDatos) -> ScResult<T> + Send + 'static,
) -> ScResult<T> {
    let db = estado.db.clone();
    tauri::async_runtime::spawn_blocking(move || trabajo(&db))
        .await
        .map_err(|_| ScError::Internal)?
}

/// Lo que responde el runtime cuando se le pregunta si está vivo.
#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct InformeDeSalud {
    pub version: String,
    pub gestionada_por_hub: bool,
}

#[tauri::command]
pub async fn salud() -> ScResult<InformeDeSalud> {
    Ok(InformeDeSalud {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        gestionada_por_hub: crate::hub::gestionada(),
    })
}

/// Si la aplicación se abrió al iniciar sesión: entonces la interfaz no muestra
/// la ventana al terminar de pintarse.
#[tauri::command]
pub async fn arranque_en_segundo_plano() -> ScResult<bool> {
    Ok(crate::ventana::en_segundo_plano())
}

/// La interfaz no pudo mostrar la ventana: queda en el registro.
#[tauri::command]
pub async fn registrar_ventana_no_visible() -> ScResult<()> {
    tracing::error!("la interfaz no pudo mostrar la ventana principal");
    Ok(())
}

// --- Preferencias ------------------------------------------------------------

#[tauri::command]
pub async fn apariencia(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::preferencias::Apariencia> {
    en_db(&estado, crate::preferencias::apariencia).await
}

#[tauri::command]
pub async fn guardar_preferencia(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    clave: String,
    valor: serde_json::Value,
) -> ScResult<()> {
    let es_idioma = clave == "idioma";
    en_db(&estado, move |db| {
        crate::preferencias::guardar(db, &clave, &valor)
    })
    .await?;
    if es_idioma {
        crate::bandeja::actualizar(&app);
    }
    Ok(())
}

#[tauri::command]
pub async fn avisos_ajustes(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::preferencias::AjustesAvisos> {
    en_db(&estado, crate::preferencias::avisos).await
}

#[tauri::command]
pub async fn guardar_avisos(
    estado: tauri::State<'_, Estado>,
    ajustes: crate::preferencias::AjustesAvisos,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::preferencias::guardar_avisos(db, &ajustes)
    })
    .await
}

#[tauri::command]
pub async fn avisos_posponer(estado: tauri::State<'_, Estado>, minutos: i64) -> ScResult<()> {
    estado.avisos.posponer(minutos);
    Ok(())
}

#[tauri::command]
pub async fn politica_red(estado: tauri::State<'_, Estado>) -> ScResult<crate::net::PoliticaDeRed> {
    Ok(estado.red.politica())
}

#[tauri::command]
pub async fn cambiar_politica_red(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    politica: crate::net::PoliticaDeRed,
) -> ScResult<()> {
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::preferencias::cambiar_politica(db, &red, politica)
    })
    .await?;
    // El enlace sigue a la política: se cierra al retirarla y se reabre al concederla.
    if estado
        .red
        .politica()
        .comprobar(crate::net::Servicio::Sincronizacion)
        .is_ok()
    {
        let _ = abrir_enlace(&app, &estado).await;
    } else {
        estado.enlace.cerrar().await;
    }
    Ok(())
}

/// Una copia administrada por NB Hub cambia de carpeta en cada versión: una entrada de
/// inicio apuntaría a un ejecutable retirado. Ahí solo se permite retirar la entrada.
fn autoinicio_permitido(gestionada: bool, activar: Option<bool>) -> bool {
    !(gestionada && activar == Some(true))
}

/// Si la aplicación se abre al iniciar sesión.
#[tauri::command]
pub async fn inicio_con_sistema(app: AppHandle, activar: Option<bool>) -> ScResult<bool> {
    use tauri_plugin_autostart::ManagerExt;
    if !autoinicio_permitido(crate::hub::gestionada(), activar) {
        return Err(ScError::ComponentUnavailable);
    }
    let gestor = app.autolaunch();
    if let Some(a) = activar {
        let r = if a { gestor.enable() } else { gestor.disable() };
        r.map_err(|_| ScError::ComponentUnavailable)?;
    }
    gestor
        .is_enabled()
        .map_err(|_| ScError::ComponentUnavailable)
}

/// La autorización se cambia exclusivamente desde la política explícita de red.
/// Consultar o instalar no vuelve a activar servicios revocados.
fn red_de_actualizaciones<R: tauri::Runtime>(
    app: &AppHandle<R>,
) -> std::sync::Arc<crate::net::Red> {
    std::sync::Arc::clone(&app.state::<Estado>().red)
}

#[tauri::command]
pub async fn actualizacion_buscar(app: AppHandle) -> ScResult<Option<crate::net::Actualizacion>> {
    let red = red_de_actualizaciones(&app);
    crate::net::buscar_actualizacion(&app, &red).await
}

/// Instala la versión más nueva y reinicia la aplicación con ella.
#[tauri::command]
pub async fn actualizacion_instalar(app: AppHandle) -> ScResult<()> {
    let red = red_de_actualizaciones(&app);
    if crate::net::instalar_actualizacion(&app, &red).await? {
        app.restart();
    }
    Ok(())
}

#[tauri::command]
pub async fn perfil_bienvenida(
    estado: tauri::State<'_, Estado>,
    respuestas: crate::perfil::Bienvenida,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::perfil::completar_bienvenida(db, &respuestas)
    })
    .await
}

#[tauri::command]
pub async fn perfil(estado: tauri::State<'_, Estado>) -> ScResult<Option<crate::perfil::Perfil>> {
    en_db(&estado, |db| {
        let conn = db.conexion()?;
        crate::perfil::leer(&conn)
    })
    .await
}

#[tauri::command]
pub async fn perfil_cambiar(
    estado: tauri::State<'_, Estado>,
    cambio: crate::perfil::CambioPerfil,
) -> ScResult<()> {
    en_db(&estado, move |db| crate::perfil::cambiar(db, &cambio)).await
}

// --- NB Hub -----------------------------------------------------------

#[tauri::command]
pub async fn hub_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::enlace_hub::EstadoEnlaceHub> {
    let servicio = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || servicio.estado())
        .await
        .map_err(|_| ScError::Internal)?
}

#[tauri::command]
pub async fn hub_responder(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: String,
    permitir: bool,
) -> ScResult<()> {
    estado.enlace_hub.responder(&id, permitir).await?;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

#[tauri::command]
pub async fn hub_revocar(app: AppHandle, estado: tauri::State<'_, Estado>) -> ScResult<()> {
    let servicio = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || servicio.revocar())
        .await
        .map_err(|_| ScError::Internal)??;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

#[tauri::command]
pub async fn hub_permitir_solicitudes(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
) -> ScResult<()> {
    let servicio = std::sync::Arc::clone(&estado.enlace_hub);
    tauri::async_runtime::spawn_blocking(move || servicio.permitir_solicitudes())
        .await
        .map_err(|_| ScError::Internal)??;
    crate::enlace_hub::notificar(&app);
    Ok(())
}

/// Cambia cada cuántos días se hace la copia automática, contra la revisión que
/// vio la interfaz: si NB Hub la cambió antes, responde con el conflicto.
#[tauri::command]
pub async fn copia_frecuencia(
    estado: tauri::State<'_, Estado>,
    dias: u32,
    revision: crate::frecuencia_compartida::RevisionCopia,
) -> ScResult<crate::frecuencia_compartida::CambioFrecuenciaCopia> {
    let recurso = estado
        .frecuencia_copia
        .clone()
        .ok_or(ScError::ComponentUnavailable)?;
    en_db(&estado, move |_| {
        crate::frecuencia_compartida::cambiar(&recurso, revision, dias)
    })
    .await
}

#[tauri::command]
pub async fn copia_frecuencia_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::frecuencia_compartida::FrecuenciaCopia> {
    let recurso = estado
        .frecuencia_copia
        .clone()
        .ok_or(ScError::ComponentUnavailable)?;
    en_db(&estado, move |_| {
        crate::frecuencia_compartida::consultar(&recurso)
    })
    .await
}

// --- Copias ----------------------------------------------------------------

/// Guarda una copia donde la persona elija. `false` si canceló.
#[tauri::command]
pub async fn copia_exportar(app: AppHandle) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let db = app.state::<Estado>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(destino) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Guardar una copia de seguridad",
                "Save a backup",
                "Salvar um backup",
            ))
            .add_filter("SQLite", &["sqlite"])
            .set_file_name(crate::copia::nombre_de_copia())
            .blocking_save_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        crate::copia::exportar(&db, &destino).map(|()| true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Elige una copia y la comprueba sin tocar nada. La ruta se queda en el
/// proceso: no cruza el puente.
#[tauri::command]
pub async fn copia_elegir(app: AppHandle) -> ScResult<Option<crate::copia::Inspeccion>> {
    use tauri_plugin_dialog::DialogExt;
    tauri::async_runtime::spawn_blocking(move || {
        let Some(origen) = app
            .dialog()
            .file()
            .set_title(crate::idioma::t(
                "Restaurar una copia de seguridad",
                "Restore a backup",
                "Restaurar um backup",
            ))
            .add_filter("NB Capital", &["sqlite", "db", "nbbackup"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(None);
        };
        // Un `.nbbackup` se descifra con la clave de NB Capital en la caché privada; lo que
        // se restaura es siempre un `.sqlite` comprobado. Sin clave guardada (o si no la
        // abre) la ruta queda pendiente para el respaldo manual con la frase.
        let origen = if origen.extension().is_some_and(|e| e == "nbbackup") {
            let estado = app.state::<Estado>();
            match crate::copia_cifrada::descifrar(&estado.rutas, &origen) {
                Ok(plano) => plano,
                Err(e @ (ScError::ComponentUnavailable | ScError::BackupInvalid)) => {
                    if let Ok(mut p) = estado.cifrada_pendiente.lock() {
                        *p = Some(origen);
                    }
                    return Err(e);
                }
                Err(e) => return Err(e),
            }
        } else {
            origen
        };
        let i = crate::copia::inspeccionar(&origen)?;
        if let Ok(mut elegida) = app.state::<Estado>().copia_elegida.lock() {
            *elegida = Some(origen);
        }
        Ok(Some(i))
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Respaldo manual: descifra con la frase la copia `.nbbackup` que no se pudo abrir con la
/// clave guardada. La frase solo vive en memoria durante la orden; no se guarda.
#[tauri::command]
pub async fn copia_descifrar_frase(
    app: AppHandle,
    frase: String,
) -> ScResult<crate::copia::Inspeccion> {
    let frase = Frase(frase);
    tauri::async_runtime::spawn_blocking(move || {
        let estado = app.state::<Estado>();
        let origen = estado
            .cifrada_pendiente
            .lock()
            .ok()
            .and_then(|p| p.clone())
            .ok_or(ScError::InvalidInput)?;
        let plano =
            crate::copia_cifrada::descifrar_con_frase(&estado.rutas, &origen, frase.as_str())?;
        let i = crate::copia::inspeccionar(&plano)?;
        if let Ok(mut p) = estado.cifrada_pendiente.lock() {
            *p = None;
        }
        if let Ok(mut elegida) = estado.copia_elegida.lock() {
            *elegida = Some(plano);
        }
        Ok(i)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Restaura la copia elegida. Avisa a la interfaz para que recargue todo.
#[tauri::command]
pub async fn copia_restaurar(app: AppHandle) -> ScResult<crate::copia::Inspeccion> {
    let (db, rutas, red, origen) = {
        let e = app.state::<Estado>();
        let origen = e.copia_elegida.lock().ok().and_then(|mut c| c.take());
        (
            e.db.clone(),
            e.rutas.clone(),
            std::sync::Arc::clone(&e.red),
            origen,
        )
    };
    let origen = origen.ok_or(ScError::NotFound)?;
    let i = tauri::async_runtime::spawn_blocking(move || {
        let i = crate::copia::restaurar(&db, &rutas, &origen);
        // Una copia descifrada vive solo lo que dura la restauración.
        if origen.starts_with(&rutas.cache) {
            let _ = std::fs::remove_file(&origen);
        }
        let i = i?;
        red.cambiar_politica(crate::preferencias::politica(&db));
        let _ = crate::preferencias::cargar_idioma(&db);
        Ok::<_, ScError>(i)
    })
    .await
    .map_err(|_| ScError::Internal)??;
    let _ = app.emit("datos:cambio", ());
    crate::bandeja::actualizar(&app);
    Ok(i)
}

/// Abre el enlace local si la política lo permite; no concede permisos por sí solo.
pub(crate) async fn abrir_enlace(app: &AppHandle, estado: &Estado) -> ScResult<()> {
    let avisar_app = app.clone();
    let avisar: crate::sincronizacion::enlace::Avisar = std::sync::Arc::new(move || {
        let _ = avisar_app.emit("datos:cambio", ());
    });
    estado
        .enlace
        .abrir(
            std::sync::Arc::clone(&estado.red),
            estado.db.clone(),
            avisar,
        )
        .await
}

/// Si el cortafuegos deja pasar al teléfono vinculado, sin pedir nada.
#[tauri::command]
pub async fn red_permisos() -> ScResult<crate::cortafuegos::PermisosRed> {
    tokio::task::spawn_blocking(crate::cortafuegos::comprobar)
        .await
        .map_err(|_| ScError::Internal)
}

/// Pide al sistema, con su ventana de administrador, que deje pasar al teléfono
/// vinculado, y devuelve cómo queda.
#[tauri::command]
pub async fn red_permitir() -> ScResult<crate::cortafuegos::PermisosRed> {
    tokio::task::spawn_blocking(|| {
        let _ = crate::cortafuegos::pedir();
        crate::cortafuegos::comprobar()
    })
    .await
    .map_err(|_| ScError::Internal)
}

/// Estado de la conexión con el teléfono.
#[tauri::command]
pub async fn enlace_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::sincronizacion::enlace::EstadoEnlace> {
    estado.enlace.estado(&estado.red, estado.db.clone()).await
}

/// Activar concede el consentimiento general y el del servicio de sincronización
/// (una acción explícita de la persona) y abre el enlace; desactivar lo retira.
#[tauri::command]
pub async fn enlace_activar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    activar: bool,
) -> ScResult<crate::sincronizacion::enlace::EstadoEnlace> {
    let mut politica = estado.red.politica();
    if activar {
        politica.general = true;
        politica
            .servicios
            .insert(crate::net::Servicio::Sincronizacion);
    } else {
        politica
            .servicios
            .remove(&crate::net::Servicio::Sincronizacion);
    }
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::preferencias::cambiar_politica(db, &red, politica)
    })
    .await?;
    if activar {
        abrir_enlace(&app, &estado).await?;
    } else {
        estado.enlace.cerrar().await;
    }
    estado.enlace.estado(&estado.red, estado.db.clone()).await
}

/// Invitación de un solo uso para emparejar un teléfono, válida cinco minutos.
#[tauri::command]
pub async fn enlace_invitar(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::sincronizacion::enlace::InvitacionEnlace> {
    estado.enlace.invitar().await
}

/// Retira la autorización de un teléfono. Sus datos ya sincronizados se conservan.
#[tauri::command]
pub async fn enlace_revocar(estado: tauri::State<'_, Estado>, nodo: String) -> ScResult<()> {
    estado.enlace.revocar(nodo).await
}

/// Cambios simultáneos pendientes de decidir.
/// Cota: los 100 más antiguos; al resolverlos aparecen los siguientes.
#[tauri::command]
pub async fn sincronizacion_conflictos(
    estado: tauri::State<'_, Estado>,
) -> ScResult<Vec<crate::sincronizacion::servicio::Conflicto>> {
    en_db(&estado, |db| {
        crate::sincronizacion::servicio::conflictos(&mut *db.conexion()?, 100)
    })
    .await
}

/// Conserva la versión de este equipo o la del teléfono.
#[tauri::command]
pub async fn sincronizacion_resolver(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    nodo: String,
    operacion: String,
    usar_telefono: bool,
) -> ScResult<()> {
    en_db(&estado, move |db| {
        crate::sincronizacion::servicio::resolver(
            &mut *db.conexion()?,
            &nodo,
            &operacion,
            usar_telefono,
        )
    })
    .await?;
    let _ = app.emit("datos:cambio", ());
    Ok(())
}

// --- Escritorio: guardar archivos generados ------------------------------------

/// Guarda unos bytes generados aquí (PDF, texto, JSON) donde elija la persona
/// con el selector nativo. `false` si canceló. La ruta nunca cruza el puente.
pub(crate) fn guardar_con_dialogo(
    app: &AppHandle,
    titulo: &str,
    filtro: (&str, &[&str]),
    nombre: &str,
    bytes: &[u8],
) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    let Some(destino) = app
        .dialog()
        .file()
        .set_title(titulo)
        .add_filter(filtro.0, filtro.1)
        .set_file_name(nombre)
        .blocking_save_file()
        .and_then(|f| f.into_path().ok())
    else {
        return Ok(false);
    };
    let mut parcial = destino.as_os_str().to_owned();
    parcial.push(".parcial");
    let parcial = std::path::PathBuf::from(parcial);
    std::fs::write(&parcial, bytes).map_err(|_| ScError::StorageFailure)?;
    std::fs::rename(&parcial, &destino).map_err(|_| {
        let _ = std::fs::remove_file(&parcial);
        ScError::StorageFailure
    })?;
    Ok(true)
}

/// Los textos de la lista exportada, en el idioma de la interfaz.
#[derive(Debug, Clone, serde::Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct TextosLista {
    pub titulo: String,
    pub dialogo: String,
    /// Nombre visible de cada categoría, por su clave.
    pub categorias: std::collections::BTreeMap<String, String>,
}

/// Elige la foto de perfil con el selector nativo. `false` si se canceló.
#[tauri::command]
pub async fn perfil_foto_poner(app: AppHandle, titulo: String) -> ScResult<bool> {
    use tauri_plugin_dialog::DialogExt;
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let Some(origen) = app
            .dialog()
            .file()
            .set_title(&titulo)
            .add_filter("JPEG, PNG, WebP", &["jpg", "jpeg", "png", "webp"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
        else {
            return Ok(false);
        };
        let e = app.state::<Estado>();
        crate::perfil::poner_foto(&e.rutas, &origen).map(|()| true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// La foto de perfil como `data:` URL; `None` si no hay ninguna.
#[tauri::command]
pub async fn perfil_foto(estado: tauri::State<'_, Estado>) -> ScResult<Option<String>> {
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || crate::perfil::foto(&rutas))
        .await
        .map_err(|_| ScError::Internal)?
}

#[cfg(test)]
mod contrato_de_consentimiento {
    use super::*;
    use crate::{
        avisos,
        net::{PoliticaDeRed, Red},
        paths::Rutas,
    };
    use std::sync::{Arc, Mutex};

    #[test]
    fn una_copia_administrada_no_crea_entradas_de_inicio_pero_puede_retirarlas() {
        assert!(!autoinicio_permitido(true, Some(true)));
        assert!(autoinicio_permitido(true, Some(false)));
        assert!(autoinicio_permitido(true, None));
        assert!(autoinicio_permitido(false, Some(true)));
    }

    #[test]
    fn pedir_la_red_del_actualizador_no_activa_ni_concede_servicios() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let red = Arc::new(Red::new(PoliticaDeRed::default()));
        let rutas = Rutas {
            datos: Default::default(),
            cache: Default::default(),
            registros: Default::default(),
        };
        let app = tauri::test::mock_builder()
            .manage(Estado {
                rutas,
                red: Arc::clone(&red),
                db: db.clone(),
                avisos: avisos::Servicio::default(),
                copia_elegida: Mutex::new(None),
                cifrada_pendiente: Mutex::new(None),
                extracto_pendiente: Mutex::new(None),
                importacion: Mutex::new(None),
                enlace: Arc::default(),
                enlace_hub: crate::enlace_hub::Servicio::nuevo(),
                frecuencia_copia: None,
                publicador: crate::suite::Publicador::default(),
            })
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let obtenida = red_de_actualizaciones(app.handle());
        assert!(Arc::ptr_eq(&red, &obtenida));
        assert_eq!(obtenida.politica(), PoliticaDeRed::default());
        assert_eq!(crate::preferencias::politica(&db), PoliticaDeRed::default());
    }
}

// --- Capital: lo que pasa por diálogos o por la red --------------------------

/// Pide un archivo con el selector nativo, fuera del hilo de la ventana.
async fn elegir_archivo(
    app: &AppHandle,
    titulo: String,
    filtro: (&'static str, &'static [&'static str]),
) -> ScResult<Option<std::path::PathBuf>> {
    use tauri_plugin_dialog::DialogExt;
    if titulo.len() > 200 {
        return Err(ScError::InvalidInput);
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(&titulo)
            .add_filter(filtro.0, filtro.1)
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
    })
    .await
    .map_err(|_| ScError::Internal)
}

/// Elige un extracto y lo analiza contra una cuenta. `None` si se canceló. La
/// ruta se queda en el proceso; solo cruza la vista previa.
#[tauri::command]
pub async fn importar_elegir(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    titulo: String,
    cuenta: i64,
) -> ScResult<Option<crate::importador::VistaPrevia>> {
    let Some(ruta) = elegir_archivo(
        &app,
        titulo,
        ("CSV, OFX, PDF", &["csv", "txt", "ofx", "qfx", "pdf"]),
    )
    .await?
    else {
        return Ok(None);
    };
    analizar_extracto(&estado, ruta, cuenta, None)
        .await
        .map(Some)
}

/// Analiza un extracto y lo deja a la espera de confirmación. Si pide clave, recuerda cuál
/// era para volver a intentarlo con [`importar_con_clave`].
async fn analizar_extracto(
    estado: &tauri::State<'_, Estado>,
    ruta: std::path::PathBuf,
    cuenta: i64,
    clave: Option<String>,
) -> ScResult<crate::importador::VistaPrevia> {
    let pendiente = (ruta.clone(), cuenta);
    let vista = en_db(estado, move |db| {
        crate::importador::analizar(db, &ruta, cuenta, clave.as_deref())
    })
    .await;
    if let Ok(mut p) = estado.extracto_pendiente.lock() {
        *p = matches!(vista, Err(ScError::PasswordRequired)).then_some(pendiente);
    }
    let vista = vista?;
    if let Ok(mut l) = estado.importacion.lock() {
        *l = Some(crate::importador::Lote {
            vista: vista.clone(),
        });
    }
    Ok(vista)
}

/// Abre con su clave el extracto que la pidió. La clave no se guarda.
#[tauri::command]
pub async fn importar_con_clave(
    estado: tauri::State<'_, Estado>,
    clave: String,
) -> ScResult<crate::importador::VistaPrevia> {
    let (ruta, cuenta) = estado
        .extracto_pendiente
        .lock()
        .map_err(|_| ScError::Internal)?
        .clone()
        .ok_or(ScError::NotFound)?;
    analizar_extracto(&estado, ruta, cuenta, Some(clave)).await
}

/// Guarda las filas elegidas del último extracto analizado.
#[tauri::command]
pub async fn importar_confirmar(
    estado: tauri::State<'_, Estado>,
    elegidas: Vec<crate::importador::Eleccion>,
) -> ScResult<u32> {
    let lote = estado
        .importacion
        .lock()
        .map_err(|_| ScError::Internal)?
        .take()
        .ok_or(ScError::NotFound)?;
    en_db(&estado, move |db| {
        crate::importador::confirmar(db, &lote, &elegidas)
    })
    .await
}

#[tauri::command]
pub async fn importar_descartar(estado: tauri::State<'_, Estado>) -> ScResult<()> {
    if let Ok(mut p) = estado.extracto_pendiente.lock() {
        *p = None;
    }
    if let Ok(mut l) = estado.importacion.lock() {
        *l = None;
    }
    Ok(())
}

/// Lee el QR de la foto de una factura electrónica. `None` si se canceló.
#[tauri::command]
pub async fn factura_qr_elegir(
    app: AppHandle,
    titulo: String,
) -> ScResult<Option<crate::importador::FacturaQr>> {
    let Some(ruta) = elegir_archivo(&app, titulo, ("JPEG, PNG", &["jpg", "jpeg", "png"])).await?
    else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || crate::importador::qr_de_imagen(&ruta).map(Some))
        .await
        .map_err(|_| ScError::Internal)?
}

/// El texto de un QR que la interfaz ya leyó (pegado o escaneado).
#[tauri::command]
pub async fn factura_qr_texto(texto: String) -> ScResult<Option<crate::importador::FacturaQr>> {
    if texto.len() > 8_192 {
        return Err(ScError::InvalidInput);
    }
    Ok(crate::importador::leer_qr_dian(&texto).or_else(|| crate::importador::leer_ticket(&texto)))
}

/// Un ticket de compra en PDF o texto plano. `None` si se canceló.
#[tauri::command]
pub async fn ticket_elegir(
    app: AppHandle,
    titulo: String,
) -> ScResult<Option<crate::importador::FacturaQr>> {
    let Some(ruta) = elegir_archivo(&app, titulo, ("PDF, TXT", &["pdf", "txt"])).await? else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || {
        crate::importador::ticket_de_archivo(&ruta).map(Some)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Pone la imagen de una meta del tablero. `false` si se canceló.
#[tauri::command]
pub async fn meta_imagen_poner(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    titulo: String,
    id: i64,
) -> ScResult<bool> {
    let Some(ruta) = elegir_archivo(
        &app,
        titulo,
        ("JPEG, PNG, WebP", &["jpg", "jpeg", "png", "webp"]),
    )
    .await?
    else {
        return Ok(false);
    };
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::metas::poner_imagen(&rutas, id, &ruta).map(|()| true)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

#[tauri::command]
pub async fn meta_imagen(estado: tauri::State<'_, Estado>, id: i64) -> ScResult<Option<String>> {
    let rutas = estado.rutas.clone();
    tauri::async_runtime::spawn_blocking(move || crate::metas::imagen(&rutas, id))
        .await
        .map_err(|_| ScError::Internal)?
}

/// Guarda el recibo en PDF de un acuerdo de El Cuaderno. `false` si se canceló.
#[tauri::command]
pub async fn cuaderno_recibo_pdf(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    id: i64,
    titulo: String,
    nombre: String,
) -> ScResult<bool> {
    if titulo.len() > 200 || nombre.len() > 120 || nombre.contains(['/', '\\']) {
        return Err(ScError::InvalidInput);
    }
    let bytes = en_db(&estado, move |db| {
        let conn = db.conexion()?;
        crate::recibos::pdf(&conn, id)
    })
    .await?;
    tauri::async_runtime::spawn_blocking(move || {
        guardar_con_dialogo(&app, &titulo, ("PDF", &["pdf"]), &nombre, &bytes)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Pide las cotizaciones públicas de las inversiones con símbolo (con permiso).
#[tauri::command]
pub async fn cotizaciones_actualizar(estado: tauri::State<'_, Estado>) -> ScResult<u32> {
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::inversiones::actualizar_cotizaciones(db, &red)
    })
    .await
}

/// Pide las tasas de cambio públicas del día (con permiso).
#[tauri::command]
pub async fn tasas_actualizar(estado: tauri::State<'_, Estado>) -> ScResult<u32> {
    let red = std::sync::Arc::clone(&estado.red);
    en_db(&estado, move |db| {
        crate::laboratorio::actualizar_tasas(db, &red)
    })
    .await
}

// --- NB Hub 1.1: tablero, Spotlight, agenda y copias cifradas -------------------------

#[tauri::command]
pub async fn suite_estado(app: AppHandle) -> ScResult<crate::suite::EstadoSuite> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = app.state::<Estado>();
        crate::suite::estado(&e.db, &e.publicador)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Publicar (o retirar) los saldos y la agenda en el tablero de NB Hub.
#[tauri::command]
pub async fn suite_fijar(app: AppHandle, publicar: bool, montos: bool) -> ScResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = app.state::<Estado>();
        crate::suite::fijar(&e.db, &e.rutas, &e.publicador, publicar, montos)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Puente de metas de ahorro para NB SelfCare (opt-in).
#[tauri::command]
pub async fn puente_metas_fijar(app: AppHandle, activo: bool) -> ScResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let e = app.state::<Estado>();
        crate::presencia::fijar_metas(&e.db, &e.rutas, activo)
    })
    .await
    .map_err(|_| ScError::Internal)?
}

/// Lo que NB Capital consume de NB Books y NB SelfCare.
#[tauri::command]
pub async fn puentes_entrada_estado(
    estado: tauri::State<'_, Estado>,
) -> ScResult<crate::puentes_entrada::EstadoEntrada> {
    en_db(&estado, crate::puentes_entrada::estado).await
}

/// Enciende o apaga un puente de entrada (`libros` o `compra`).
#[tauri::command]
pub async fn puente_entrada_fijar(
    app: AppHandle,
    estado: tauri::State<'_, Estado>,
    puente: String,
    activo: bool,
) -> ScResult<crate::puentes_entrada::EstadoEntrada> {
    let e = en_db(&estado, move |db| {
        crate::puentes_entrada::fijar(db, &puente, activo)
    })
    .await?;
    let _ = app.emit("datos:cambio", ());
    Ok(e)
}

/// Respaldo manual sin NB Hub: deriva de la frase la clave de NB Capital, la guarda en el
/// llavero (la frase no) y cifra las copias automáticas.
#[tauri::command]
pub async fn suite_llave_poner(estado: tauri::State<'_, Estado>, frase: String) -> ScResult<()> {
    let frase = Frase(frase);
    en_db(&estado, move |db| {
        crate::copia_cifrada::poner(db, frase.as_str())
    })
    .await
}

/// Olvida la clave de NB Capital: las copias automáticas vuelven a ser `.sqlite`.
#[tauri::command]
pub async fn suite_llave_quitar(estado: tauri::State<'_, Estado>) -> ScResult<()> {
    en_db(&estado, crate::copia_cifrada::quitar).await
}

/// Enciende o apaga el cifrado de las copias automáticas con la clave ya guardada.
#[tauri::command]
pub async fn suite_llave_activar(estado: tauri::State<'_, Estado>, activo: bool) -> ScResult<()> {
    en_db(&estado, move |db| crate::copia_cifrada::activar(db, activo)).await
}

/// La frase solo vive lo que dura la orden y se sobrescribe al soltarla.
struct Frase(String);
impl Frase {
    fn as_str(&self) -> &str {
        &self.0
    }
}
impl Drop for Frase {
    fn drop(&mut self) {
        // Sobrescribir los bytes de la cadena antes de liberarla.
        let mut bytes = std::mem::take(&mut self.0).into_bytes();
        bytes.fill(0);
        std::hint::black_box(&bytes);
    }
}

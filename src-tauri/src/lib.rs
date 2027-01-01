//! Runtime de NB Capital.
//!
//! Contratos: docs/adr/README.md. Cada dominio vive en su módulo, y los comandos
//! del puente están en [`comandos`]: ninguno es síncrono, porque en Tauri un
//! comando sin `async` corre en el hilo de la ventana y la congela mientras dura
//! (lo vigila `scripts/check-comandos.mjs`).

pub mod activos;
pub mod agenda;
pub mod autorizacion_hub;
pub mod avisos;
pub mod bandeja;
pub mod bolsillos;
pub mod capacidades_compartidas;
pub mod categorias;
pub mod cierre;
pub mod comandos;
pub mod copia;
pub mod copia_cifrada;
pub mod cortafuegos;
pub mod cuaderno;
pub mod cuentas;
pub mod db;
pub mod deseos;
pub mod deudas;
pub mod dinero;
pub mod enlace_hub;
pub mod error;
pub mod fechas;
pub mod frecuencia_compartida;
pub mod futuro;
pub mod geometria;
pub mod grupos;
pub mod hub;
pub mod idioma;
pub mod imagenes;
pub mod importador;
pub mod inversiones;
pub mod laboratorio;
pub mod mercado;
pub mod metas;
pub mod mostrador;
pub mod movimientos;
pub mod net;
pub mod ordenes;
pub mod panel;
pub mod paths;
pub mod pdf;
pub mod perfil;
pub mod preferencias;
pub mod presencia;
pub mod productos;
pub mod puente_precios;
pub mod puentes_entrada;
pub mod recibos;
pub mod rio;
pub mod sincronizacion;
pub mod suite;
pub mod suscripciones;
pub mod telemetry;
mod texto_pdf;
pub mod ventana;
pub mod vigia_hub;

use std::sync::{Arc, Mutex};

use crate::db::BaseDeDatos;
use crate::net::Red;
use crate::paths::Rutas;

/// Estado compartido del runtime.
pub struct Estado {
    pub rutas: Rutas,
    pub red: Arc<Red>,
    pub db: BaseDeDatos,
    pub avisos: avisos::Servicio,
    /// La copia elegida para restaurar: la ruta se queda en el proceso y no
    /// cruza el puente (ADR-004).
    pub copia_elegida: Mutex<Option<std::path::PathBuf>>,
    /// `.nbbackup` elegido que espera la frase (respaldo manual sin clave guardada).
    pub cifrada_pendiente: Mutex<Option<std::path::PathBuf>>,
    /// Un extracto en PDF que espera su clave, y la cuenta a la que va.
    pub extracto_pendiente: Mutex<Option<(std::path::PathBuf, i64)>>,
    pub importacion: Mutex<Option<importador::Lote>>,
    /// El lote leído por el importador, a la espera de confirmación. Como la
    /// copia elegida, la ruta del archivo nunca cruza el puente.
    /// Conexión local con Capital Mobile (ADR-014).
    pub enlace: Arc<sincronizacion::enlace::Enlace>,
    /// Enlace local con NB Hub y sus permisos (ADR-015). Sin Hub la
    /// aplicación funciona igual: solo deja de anunciarse.
    pub enlace_hub: Arc<enlace_hub::Servicio>,
    /// La frecuencia de la copia automática, el único recurso que se comparte.
    pub frecuencia_copia: Option<frecuencia_compartida::RecursoFrecuencia>,
    /// Lo que NB Capital publica en el buzón del tablero de NB Hub (contrato 1.1).
    pub publicador: suite::Publicador,
}

/// Muestra un aviso del sistema. Si el escritorio no tiene servicio de
/// notificaciones, queda en el registro sin contenido.
fn notificar(app: &tauri::AppHandle, titulo: &str, cuerpo: &str) {
    use tauri_plugin_notification::NotificationExt;
    if app
        .notification()
        .builder()
        .title(titulo)
        .body(cuerpo)
        .show()
        .is_err()
    {
        tracing::info!("el sistema no mostró el aviso");
    }
}

/// Arranca la aplicación. Si el sistema no ofrece una carpeta de datos donde escribir,
/// o la base no se abre, lo dice en un diálogo con el código del error y sale.
///
/// # Panics
///
/// Si la ventana principal no se puede crear.
pub fn run() {
    let contexto = tauri::generate_context!();
    let rutas = match Rutas::resolver() {
        Ok(rutas) => rutas,
        Err(error) => return avisar_de_que_no_se_pudo_abrir(contexto, error.code()),
    };
    let registro = telemetry::init(&rutas.registros);
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "arranca NB Capital");
    match BaseDeDatos::abrir(&rutas.base_de_datos()) {
        Ok(db) => arrancar(contexto, rutas, db, registro),
        Err(error) => {
            tracing::error!(codigo = error.code(), "no se pudo abrir la base de datos");
            avisar_de_que_no_se_pudo_abrir(contexto, error.code());
        }
    }
}

/// Solo el diálogo de error, sin interfaz: la ventana de la configuración nace
/// oculta y así se queda.
fn avisar_de_que_no_se_pudo_abrir(contexto: tauri::Context<tauri::Wry>, codigo: &'static str) {
    // Sin base no hay preferencia de idioma: vale la de la sesión.
    let (titulo, mensaje) = textos_del_fallo_de_arranque(idioma::de_la_sesion(), codigo);
    let resultado = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            use tauri_plugin_dialog::{DialogExt as _, MessageDialogKind};
            // El diálogo que espera respuesta no puede ir en el hilo principal: es el
            // del bucle de eventos, y sin él el diálogo nunca se pinta.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                handle
                    .dialog()
                    .message(mensaje)
                    .title(titulo)
                    .kind(MessageDialogKind::Error)
                    .blocking_show();
                handle.exit(1);
            });
            Ok(())
        })
        .run(contexto);
    if resultado.is_err() {
        // Ni siquiera hay ventana para el diálogo: queda la salida de error.
        eprintln!("NB Capital no pudo abrir sus datos: {codigo}");
    }
}

/// Título y cuerpo del diálogo de error de arranque en cada idioma.
fn textos_del_fallo_de_arranque(idioma: idioma::Idioma, codigo: &str) -> (&'static str, String) {
    match idioma {
        idioma::Idioma::Es => (
            "No se pudo abrir NB Capital",
            format!(
                "NB Capital no ha podido abrir tus datos.\n\nMotivo: {codigo}\n\n\
                 No se ha borrado nada: tus cuentas y movimientos siguen donde estaban. \
                 Si el problema continúa, guarda este código y escribe a soporte."
            ),
        ),
        idioma::Idioma::En => (
            "NB Capital could not open",
            format!(
                "NB Capital could not open your data.\n\nReason: {codigo}\n\n\
                 Nothing was deleted: your accounts and transactions are still where they \
                 were. If the problem continues, keep this code and contact support."
            ),
        ),
        idioma::Idioma::Pt => (
            "Não foi possível abrir o NB Capital",
            format!(
                "O NB Capital não conseguiu abrir seus dados.\n\nMotivo: {codigo}\n\n\
                 Nada foi apagado: suas contas e movimentações continuam onde estavam. Se o \
                 problema continuar, guarde este código e fale com o suporte."
            ),
        ),
    }
}

/// El arranque normal, con la carpeta de datos y la base ya abiertas.
#[allow(clippy::too_many_lines)]
fn arrancar(
    contexto: tauri::Context<tauri::Wry>,
    rutas: Rutas,
    db: BaseDeDatos,
    _registro: telemetry::TelemetryGuard,
) {
    // Antes de crear la bandeja o sembrar nada: lo que el runtime nombra sale ya
    // en el idioma de la interfaz.
    if let Err(error) = preferencias::cargar_idioma(&db) {
        tracing::warn!(
            codigo = error.code(),
            "no se pudo leer el idioma; queda el de fábrica"
        );
    }
    let frecuencia_copia = match frecuencia_compartida::nuevo(&db) {
        Ok(recurso) => Some(recurso),
        Err(error) => {
            tracing::warn!(
                codigo = error.code(),
                "la frecuencia compartida no está disponible"
            );
            None
        }
    };
    // El puente de precios con NB SelfCare se rehace al abrir: la sincronización
    // con el teléfono o una restauración pudieron cambiar los precios.
    {
        let db_puente = db.clone();
        let rutas_puente = rutas.clone();
        std::thread::spawn(move || {
            // Señal de instalación para las otras apps (ADR-017) y puente de metas.
            presencia::anunciar();
            puente_precios::tras_cambio(&db_puente);
            presencia::metas(&db_puente, &rutas_puente);
        });
    }
    let servicio_hub = enlace_hub::Servicio::nuevo();
    if let Some(recurso) = &frecuencia_copia {
        match servicio_hub
            .preparar(&rutas, recurso)
            .and_then(|()| servicio_hub.bloqueo_heredado())
        {
            Ok(bloqueo) => {
                frecuencia_compartida::iniciar_enlace_si_se_pidio(recurso.clone(), bloqueo);
            }
            Err(error) => tracing::warn!(
                codigo = error.code(),
                "la política local impide el enlace heredado"
            ),
        }
    }
    let frecuencia_para_ventana = frecuencia_copia.clone();
    let hub_setup = Arc::clone(&servicio_hub);
    let rutas_hub = rutas.clone();
    let rutas_geometria = rutas.datos.clone();
    let rutas_cierre = rutas.datos.clone();
    let red = Arc::new(Red::new(preferencias::politica(&db)));
    let servicio_avisos = avisos::Servicio::default();
    let estado = Estado {
        rutas: rutas.clone(),
        red,
        db: db.clone(),
        avisos: servicio_avisos.clone(),
        copia_elegida: Mutex::new(None),
        cifrada_pendiente: Mutex::new(None),
        extracto_pendiente: Mutex::new(None),
        importacion: Mutex::new(None),
        enlace: Arc::new(sincronizacion::enlace::Enlace::default()),
        enlace_hub: Arc::clone(&servicio_hub),
        frecuencia_copia,
        publicador: suite::Publicador::default(),
    };

    let constructor = tauri::Builder::default();
    // Primero: abrir la aplicación otra vez trae al frente la que ya está. Con un
    // perfil de prueba aislado (`NB_CAPITAL_TEST_DIR`) no se participa: la copia
    // de prueba no debe cederle el control a la sesión real del usuario.
    let constructor = if std::env::var_os(paths::TEST_DIR_ENV).is_some() {
        constructor
    } else {
        constructor.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            bandeja::mostrar(app)
        }))
    };
    let aplicacion = constructor
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--en-segundo-plano"]),
        ))
        .plugin(net::plugin_de_actualizaciones())
        .manage(estado)
        .setup(move |app| {
            vigia_hub::iniciar(paths::TEST_DIR_ENV);
            // Buzón del tablero de NB Hub: apagado de fábrica, solo actúa si la persona
            // eligió publicar.
            suite::iniciar(app.handle().clone());
            {
                use tauri::Manager;
                // La ventana vuelve como se dejó, encajada en los monitores de ahora.
                if let Some(principal) = app.get_webview_window("main") {
                    geometria::restaurar(&principal, &rutas_geometria);
                }
                app.manage(geometria::Ultima::default());
            }
            if let Some(recurso) = frecuencia_para_ventana {
                hub_setup.iniciar(app.handle().clone(), rutas_hub, recurso.clone());
                frecuencia_compartida::escuchar(app.handle().clone(), recurso);
            }
            crate::ventana::programar_red_de_seguridad(app.handle().clone());
            bandeja::poner(app.handle(), servicio_avisos.clone());
            // Abierta al iniciar sesión: se queda en la bandeja sin ventana.
            if std::env::args().any(|a| a == "--en-segundo-plano") {
                crate::ventana::no_mostrar_al_arrancar();
            }
            let app_avisos = app.handle().clone();
            servicio_avisos.arrancar(db.clone(), move |aviso, titulo, cuerpo| {
                use tauri::Emitter;
                notificar(&app_avisos, &titulo, &cuerpo);
                let _ = app_avisos.emit("avisos:aviso", aviso);
            });
            // El enlace con el teléfono se reabre solo si la persona ya lo permitió.
            {
                use tauri::Manager;
                let app_enlace = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let e = app_enlace.state::<Estado>();
                    let _ = comandos::abrir_enlace(&app_enlace, &e).await;
                });
            }
            let (d, r) = (db.clone(), rutas.clone());
            let _ = std::thread::Builder::new()
                .name("copia-automatica".into())
                .spawn(move || {
                    // Al abrir, la aplicación ya lee: la copia espera a que eso pase.
                    std::thread::sleep(std::time::Duration::from_secs(90));
                    loop {
                        // La clave de copias llega de NB Hub (`backup_app_key`) si vinculó la app.
                        copia_cifrada::recoger_de_hub();
                        // Con la clave de NB Capital, la automática es un `.nbbackup`.
                        let resultado = match copia_cifrada::automatica_si_toca(&d, &r) {
                            Ok(Some(_)) => Ok(true),
                            Ok(None) => copia::automatica_si_toca(&d, &r),
                            Err(error) => {
                                tracing::warn!(
                                    codigo = error.code(),
                                    "no se pudo hacer la copia cifrada; queda la normal"
                                );
                                copia::automatica_si_toca(&d, &r)
                            }
                        };
                        if let Err(error) = resultado {
                            tracing::warn!(
                                codigo = error.code(),
                                "no se pudo hacer la copia automática"
                            );
                        }
                        std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
                    }
                });
            Ok(())
        })
        // Con "Seguir en la bandeja", cerrar la ventana la esconde: los avisos
        // siguen llegando. Si no, cerrar es salir.
        .on_window_event(move |ventana, evento| {
            use tauri::Manager;
            if ventana.label() != "main" {
                return;
            }
            if matches!(
                evento,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_)
            ) {
                let app = ventana.app_handle();
                let (Some(principal), Some(ultima)) = (
                    app.get_webview_window("main"),
                    app.try_state::<geometria::Ultima>(),
                ) else {
                    return;
                };
                // Escondida o minimizada, lo que se lee no es su sitio de verdad.
                if !principal.is_visible().unwrap_or(false)
                    || principal.is_minimized().unwrap_or(false)
                {
                    return;
                }
                if let (Some(ahora), Ok(mut guardada)) =
                    (geometria::observar(&principal), ultima.0.lock())
                {
                    *guardada = Some(geometria::combinar(*guardada, ahora));
                }
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
                if let Some(g) = ventana
                    .app_handle()
                    .try_state::<geometria::Ultima>()
                    .and_then(|u| u.0.lock().ok().and_then(|g| *g))
                {
                    geometria::guardar(&rutas_cierre, &g);
                }
                let seguir = ventana
                    .app_handle()
                    .try_state::<Estado>()
                    .and_then(|e| preferencias::avisos(&e.db).ok())
                    .is_some_and(|a| a.seguir_en_bandeja);
                if seguir && ventana.app_handle().tray_by_id("nb-capital").is_some() {
                    api.prevent_close();
                    let _ = ventana.hide();
                } else {
                    ventana.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // ordenes: inicio (generado)
            ordenes::cuentas_listar,
            ordenes::cuenta_crear,
            ordenes::cuenta_editar,
            ordenes::cuenta_archivar,
            ordenes::cuenta_borrar,
            ordenes::cuentas_ordenar,
            ordenes::categorias_listar,
            ordenes::categoria_crear,
            ordenes::categoria_editar,
            ordenes::categoria_archivar,
            ordenes::movimientos_listar,
            ordenes::movimiento_crear,
            ordenes::movimiento_editar,
            ordenes::movimientos_borrar,
            ordenes::movimientos_recategorizar,
            ordenes::bolsillos_listar,
            ordenes::bolsillos_por_asignar,
            ordenes::bolsillo_crear,
            ordenes::bolsillo_editar,
            ordenes::bolsillo_archivar,
            ordenes::bolsillos_mover,
            ordenes::bolsillos_reglas,
            ordenes::bolsillos_guardar_reglas,
            ordenes::bolsillos_vista_reparto,
            ordenes::bolsillos_distribuir,
            ordenes::bolsillos_sugerencias,
            ordenes::metas_listar,
            ordenes::meta_crear,
            ordenes::meta_editar,
            ordenes::meta_mover,
            ordenes::meta_lograr,
            ordenes::meta_borrar,
            ordenes::hito_crear,
            ordenes::hito_marcar,
            ordenes::hito_borrar,
            ordenes::deseos_listar,
            ordenes::deseo_crear,
            ordenes::deseo_editar,
            ordenes::deseo_cerrar,
            ordenes::deseo_borrar,
            ordenes::deudas_listar,
            ordenes::deuda_crear,
            ordenes::deuda_editar,
            ordenes::deuda_borrar,
            ordenes::deuda_abonar,
            ordenes::deuda_deshacer_abono,
            ordenes::deudas_simular,
            ordenes::deuda_impacto_abono,
            ordenes::tarjetas_listar,
            ordenes::tarjeta_costo_avance,
            ordenes::tarjeta_costo_cuotas,
            ordenes::cdts_listar,
            ordenes::cdt_crear,
            ordenes::cdt_cerrar,
            ordenes::cdt_borrar,
            ordenes::inversiones_listar,
            ordenes::inversion_crear,
            ordenes::inversion_editar,
            ordenes::inversion_archivar,
            ordenes::inversion_borrar,
            ordenes::inversion_operar,
            ordenes::inversion_borrar_operacion,
            ordenes::inversion_fijar_precio,
            ordenes::activos_listar,
            ordenes::activo_crear,
            ordenes::activo_editar,
            ordenes::activo_borrar,
            ordenes::activo_registrar,
            ordenes::activo_borrar_registro,
            ordenes::cuaderno_clientes,
            ordenes::cuaderno_acuerdos,
            ordenes::cuaderno_cliente_crear,
            ordenes::cuaderno_cliente_editar,
            ordenes::cuaderno_cliente_archivar,
            ordenes::cuaderno_acuerdo_crear,
            ordenes::cuaderno_acuerdo_borrar,
            ordenes::cuaderno_abonar,
            ordenes::cuaderno_abono_borrar,
            ordenes::cuaderno_recibo_texto,
            ordenes::grupos_listar,
            ordenes::grupo_crear,
            ordenes::grupo_integrante,
            ordenes::grupo_cerrar,
            ordenes::grupo_borrar,
            ordenes::grupo_gastar,
            ordenes::grupo_borrar_gasto,
            ordenes::grupo_resumen,
            ordenes::suscripciones_listar,
            ordenes::suscripciones_detectar,
            ordenes::suscripcion_crear,
            ordenes::suscripcion_editar,
            ordenes::suscripcion_cancelar,
            ordenes::suscripcion_borrar,
            ordenes::suscripcion_cobrar,
            ordenes::mercado_buscar,
            ordenes::mercado_registrar,
            ordenes::mercado_borrar_precio,
            ordenes::puente_precios_estado,
            ordenes::puente_precios_fijar,
            ordenes::mercado_borrar_producto,
            ordenes::lab_amortizar,
            ordenes::lab_interes_compuesto,
            ordenes::lab_abono_capital,
            ordenes::lab_cdt,
            ordenes::tasas_listar,
            ordenes::tasa_fijar,
            ordenes::convertir,
            ordenes::futuro_partida,
            ordenes::futuro_decisiones,
            ordenes::futuro_guardar_decision,
            ordenes::futuro_borrar_decision,
            ordenes::futuro_guardar_supuestos,
            ordenes::rio,
            ordenes::rio_rama,
            ordenes::cierre_ver,
            ordenes::cierre_marcar_paso,
            ordenes::cierre_cerrar,
            ordenes::hallazgo_marcar_revisado,
            ordenes::mostrador_negocio,
            ordenes::mostrador_guardar_negocio,
            ordenes::mostrador_articulos,
            ordenes::mostrador_crear_articulo,
            ordenes::mostrador_editar_articulo,
            ordenes::mostrador_archivar_articulo,
            ordenes::mostrador_registrar_entrada,
            ordenes::mostrador_registrar_venta,
            ordenes::mostrador_marcar_anulada,
            ordenes::mostrador_ventas,
            ordenes::mostrador_resumen,
            ordenes::mostrador_caja,
            ordenes::mostrador_cerrar_caja,
            ordenes::panel,
            ordenes::panel_wrapped,
            ordenes::panel_por_categoria,
            ordenes::panel_inflacion,
            ordenes::agenda_proximos,
            // ordenes: fin
            comandos::importar_elegir,
            comandos::importar_con_clave,
            comandos::importar_confirmar,
            comandos::importar_descartar,
            comandos::factura_qr_elegir,
            comandos::factura_qr_texto,
            comandos::ticket_elegir,
            comandos::meta_imagen_quitar,
            comandos::meta_imagen,
            comandos::cuaderno_recibo_pdf,
            comandos::cotizaciones_actualizar,
            comandos::tasas_actualizar,
            comandos::salud,
            comandos::registrar_ventana_no_visible,
            comandos::arranque_en_segundo_plano,
            comandos::apariencia,
            comandos::guardar_preferencia,
            comandos::avisos_ajustes,
            comandos::guardar_avisos,
            comandos::avisos_posponer,
            comandos::politica_red,
            comandos::cambiar_politica_red,
            comandos::inicio_con_sistema,
            comandos::actualizacion_buscar,
            comandos::actualizacion_instalar,
            comandos::perfil_bienvenida,
            comandos::perfil,
            comandos::perfil_cambiar,
            comandos::hub_estado,
            comandos::hub_responder,
            comandos::hub_revocar,
            comandos::hub_permitir_solicitudes,
            comandos::copia_frecuencia,
            comandos::copia_frecuencia_estado,
            comandos::copia_exportar,
            comandos::copia_elegir,
            comandos::copia_restaurar,
            comandos::red_permisos,
            comandos::red_permitir,
            comandos::enlace_estado,
            comandos::enlace_activar,
            comandos::enlace_invitar,
            comandos::enlace_revocar,
            comandos::sincronizacion_conflictos,
            comandos::sincronizacion_resolver,
            comandos::perfil_foto_poner,
            comandos::perfil_foto,
            comandos::suite_estado,
            comandos::suite_fijar,
            comandos::suite_llave_poner,
            comandos::suite_llave_quitar,
            comandos::suite_llave_activar,
            comandos::copia_descifrar_frase,
            comandos::puente_metas_fijar,
            comandos::puentes_entrada_estado,
            comandos::puente_entrada_fijar,
        ])
        .build(contexto)
        .expect("no se pudo arrancar la ventana de NB Capital");

    aplicacion.run(|app, evento| {
        if let tauri::RunEvent::Exit = evento {
            use tauri::Manager;
            if let Some(e) = app.try_state::<Estado>() {
                e.enlace_hub.detener();
            }
        }
    });
    servicio_hub.unir();
}

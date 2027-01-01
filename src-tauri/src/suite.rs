//! Integración con NB Hub 1.1 (contrato `nb_suite::CONTRATO`).
//!
//! NB Capital no abre su base a nadie. Lo que comparte con el tablero de NB Hub lo
//! decide aquí, en un archivo propio del buzón local (`nb_suite::tablero`):
//!
//! - **Saldos** agregados para el widget del tablero: moneda principal, saldo total,
//!   nombre y saldo de cada cuenta y el gasto del mes frente a lo que entró. Nunca
//!   números de cuenta, entidades ni movimientos. Con «Ocultar montos» solo viajan los
//!   nombres y la proporción del mes; con el modo discreto de los avisos, igual.
//! - **Agenda de Vida**: los vencimientos de [`crate::agenda::proximos`] como eventos de
//!   día completo, con monto solo si los montos se publican.
//! - **NB Spotlight**: responde a las consultas de NB Hub buscando en cuentas, metas,
//!   deudas, suscripciones y descripciones de movimientos.
//! - **Órdenes** anunciadas: `abrir` (trae la ventana y, si llega una ruta propia, va a
//!   esa vista), `buscar` y `dictado` (un borrador de movimiento que siempre se
//!   confirma en NB Capital antes de guardarse).
//!
//! Todo es opcional y está apagado de fábrica: sin NB Hub o con el interruptor apagado
//! la carpeta del buzón ni se toca. NB Capital no consume modelos (ADR-002): el dictado
//! lo transcribe NB Hub con la ruta única de modelos y aquí solo llega texto.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nb_suite::agenda::Evento;
use nb_suite::spotlight::{Consulta, Resultado};
use nb_suite::tablero::{self, Instantanea, Orden};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use ts_rs::TS;

use crate::db::BaseDeDatos;
use crate::error::{ScError, ScResult};
use crate::paths::Rutas;

/// Identificador de la app en la suite.
pub const APP: &str = "nb.capital";
/// Órdenes que NB Capital acepta por el buzón.
pub const ACCIONES: [&str; 3] = ["abrir", "buscar", "dictado"];
/// Preferencia: publicar en el tablero de NB Hub (apagada de fábrica).
pub const PREF_PUBLICAR: &str = "suite_tablero";
/// Preferencia: incluir montos en lo publicado (encendida de fábrica).
pub const PREF_MONTOS: &str = "suite_tablero_montos";
/// Cuentas que viajan como máximo al widget.
const MAX_CUENTAS: usize = 8;
/// Días de vencimientos que se publican en la agenda.
const DIAS_AGENDA: i64 = 60;
/// Las rutas propias que entiende `abrir` (las vistas de la barra lateral).
const VISTAS: [&str; 13] = [
    "panel",
    "movimientos",
    "cuentas",
    "bolsillos",
    "metas",
    "deudas",
    "inversiones",
    "cuaderno",
    "grupos",
    "suscripciones",
    "laboratorio",
    "ajustes",
    "perfil",
];

fn segundos(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn ahora() -> u64 {
    segundos(SystemTime::now())
}

fn bool_pref(conn: &Connection, clave: &str, defecto: bool) -> ScResult<bool> {
    Ok(crate::preferencias::leer(conn, clave)?
        .and_then(|v| v.as_bool())
        .unwrap_or(defecto))
}

/// Lo que la persona eligió compartir con el tablero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eleccion {
    pub publicar: bool,
    pub montos: bool,
}

/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn eleccion(conn: &Connection) -> ScResult<Eleccion> {
    let discretos = crate::perfil::leer(conn)?.is_some_and(|p| p.avisos_discretos);
    Ok(Eleccion {
        publicar: bool_pref(conn, PREF_PUBLICAR, false)?,
        // El modo discreto manda: si los avisos no muestran cifras, el tablero tampoco.
        montos: bool_pref(conn, PREF_MONTOS, true)? && !discretos,
    })
}

/// Frecuencia de la copia automática con los nombres del contrato.
#[must_use]
pub fn frecuencia(dias: u32) -> &'static str {
    match dias {
        0 => "desactivada",
        1 => "diaria",
        7 => "semanal",
        30 => "mensual",
        _ => "personalizada",
    }
}

/// La copia automática más reciente (sqlite o `.nbbackup`), en segundos UNIX.
#[must_use]
pub fn ultima_copia(carpeta: &Path) -> Option<u64> {
    std::fs::read_dir(carpeta)
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            (n.starts_with("automatica-") && n.ends_with(".sqlite"))
                || (n.starts_with("nb.capital-") && n.ends_with(".nbbackup"))
        })
        .filter_map(|e| e.metadata().ok()?.modified().ok())
        .map(segundos)
        .max()
}

fn medianoche_utc(fecha: &str) -> Option<u64> {
    let d = chrono::NaiveDate::parse_from_str(fecha, "%Y-%m-%d").ok()?;
    u64::try_from(d.and_hms_opt(0, 0, 0)?.and_utc().timestamp()).ok()
}

fn nombre_vencimiento(tipo: crate::agenda::TipoVencimiento) -> &'static str {
    use crate::agenda::TipoVencimiento as T;
    use crate::idioma::t;
    match tipo {
        T::Suscripcion => t(
            "Cobro de suscripción",
            "Subscription charge",
            "Cobrança de assinatura",
        ),
        T::PruebaGratis => t(
            "Fin de prueba gratis",
            "Free trial ends",
            "Fim do teste grátis",
        ),
        T::CorteTarjeta => t("Corte de tarjeta", "Card statement", "Fechamento do cartão"),
        T::PagoTarjeta => t("Pago de tarjeta", "Card payment", "Pagamento do cartão"),
        T::CuotaDeuda => t("Cuota de deuda", "Debt installment", "Parcela de dívida"),
        T::CobroCuaderno => t("Cobro pendiente", "Pending collection", "Cobrança pendente"),
        T::VencimientoCdt => t("Vence el CDT", "Term deposit matures", "Vence o CDB"),
    }
}

/// Los vencimientos próximos como eventos de la Agenda de Vida.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn agenda(conn: &Connection, montos: bool) -> ScResult<Vec<Evento>> {
    let v = crate::agenda::proximos(conn, crate::fechas::hoy(), DIAS_AGENDA)?;
    Ok(v.into_iter()
        .filter_map(|x| {
            let inicio = medianoche_utc(&x.fecha)?;
            let descripcion = match (montos, x.monto_minor, x.moneda.as_deref()) {
                (true, Some(m), Some(moneda)) => crate::dinero::formatear(m, moneda),
                _ => String::new(),
            };
            let tipo = serde_json::to_value(x.tipo).ok()?;
            Some(Evento {
                uid: format!("{}-{}-{}", tipo.as_str()?, x.origen, x.fecha),
                app: APP.to_owned(),
                titulo: format!("{}: {}", nombre_vencimiento(x.tipo), x.nombre),
                descripcion,
                inicio,
                fin: None,
                dia_completo: true,
            })
        })
        .collect())
}

/// Los datos del widget «Saldos» según el contrato de integración 1.1. Los montos van en
/// unidades de la moneda (50 000 pesos son `50000`), no en centésimas.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si una consulta falla.
pub fn datos(conn: &Connection, rutas: &Rutas, montos: bool) -> ScResult<Value> {
    use crate::dinero::en_unidades;
    let base = crate::perfil::moneda(conn)?;
    let mut total: i64 = 0;
    let mut cuentas = Vec::new();
    for c in crate::cuentas::listar(conn, false)? {
        let en_base = crate::laboratorio::convertir(conn, c.saldo_minor, &c.moneda, &base)?;
        if c.en_patrimonio {
            total += en_base.unwrap_or(0);
        }
        if cuentas.len() < MAX_CUENTAS {
            cuentas.push(if montos {
                json!({ "nombre": c.nombre, "saldo": en_unidades(c.saldo_minor), "moneda": c.moneda })
            } else {
                json!({ "nombre": c.nombre })
            });
        }
    }
    let p = crate::panel::panel(conn)?;
    let mut d = json!({
        "moneda": base,
        "cuentas": cuentas,
        "montosOcultos": !montos,
        "copia": {
            "ultima": ultima_copia(&rutas.copias()),
            "frecuencia": frecuencia(crate::copia::leer_frecuencia(conn)?),
        },
        "agenda": agenda(conn, montos)?,
    });
    if montos {
        d["saldoTotal"] = json!(en_unidades(total));
    }
    if p.ingresos_mes_minor > 0 {
        d["presupuestoMes"] = if montos {
            json!({
                "gastado": en_unidades(p.gastos_mes_minor),
                "limite": en_unidades(p.ingresos_mes_minor),
            })
        } else {
            // Sin montos solo viaja la proporción del mes.
            let pct = (p.gastos_mes_minor as f64 / p.ingresos_mes_minor as f64 * 100.0).round();
            json!({ "gastado": pct, "limite": 100 })
        };
    }
    Ok(d)
}

/// Normaliza para buscar: minúsculas y sin tildes.
fn normal(s: &str) -> String {
    crate::puente_precios::clave(s)
}

fn puntuar(texto: &str, q: &str) -> Option<f32> {
    let t = normal(texto);
    if t == q {
        Some(1.0)
    } else if t.starts_with(q) {
        Some(0.9)
    } else if t.split_whitespace().any(|p| p.starts_with(q)) {
        Some(0.8)
    } else if t.contains(q) {
        Some(0.6)
    } else {
        None
    }
}

fn resultado(tipo: &str, titulo: String, detalle: String, accion: String, p: f32) -> Resultado {
    Resultado {
        app: APP.to_owned(),
        tipo: tipo.to_owned(),
        titulo: titulo.chars().take(200).collect(),
        detalle: detalle.chars().take(400).collect(),
        accion,
        puntuacion: p,
    }
}

/// Responde a NB Spotlight con resultados del dominio de NB Capital.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si una consulta falla.
pub fn buscar(
    conn: &Connection,
    rutas: &Rutas,
    consulta: &Consulta,
    montos: bool,
) -> ScResult<Vec<Resultado>> {
    use crate::idioma::t;
    let q = normal(&consulta.texto);
    if q.is_empty() {
        return Ok(vec![]);
    }
    let cifra = |m: i64, moneda: &str| {
        if montos {
            crate::dinero::formatear(m, moneda)
        } else {
            String::new()
        }
    };
    let mut v = Vec::new();
    for c in crate::cuentas::listar(conn, false)? {
        if let Some(p) = puntuar(&c.nombre, &q) {
            let detalle = cifra(c.saldo_minor, &c.moneda);
            v.push(resultado(
                "cuenta",
                c.nombre,
                format!("{} {detalle}", t("Cuenta", "Account", "Conta"))
                    .trim()
                    .to_owned(),
                format!("nb-capital://cuentas/{}", c.id),
                p,
            ));
        }
    }
    for m in crate::metas::listar(conn, rutas)? {
        if let Some(p) = puntuar(&m.titulo, &q) {
            v.push(resultado(
                "meta",
                m.titulo,
                t("Meta", "Goal", "Meta").to_owned(),
                format!("nb-capital://metas/{}", m.id),
                p,
            ));
        }
    }
    for d in crate::deudas::listar(conn)? {
        let texto = format!("{} {}", d.nombre, d.acreedor.as_deref().unwrap_or_default());
        if let Some(p) = puntuar(&texto, &q) {
            v.push(resultado(
                "deuda",
                d.nombre,
                t("Deuda", "Debt", "Dívida").to_owned(),
                format!("nb-capital://deudas/{}", d.id),
                p,
            ));
        }
    }
    for s in crate::suscripciones::listar(conn)? {
        if let Some(p) = puntuar(&s.nombre, &q) {
            let detalle = cifra(s.monto_minor, &s.moneda);
            v.push(resultado(
                "suscripcion",
                s.nombre,
                format!(
                    "{} {detalle}",
                    t("Suscripción", "Subscription", "Assinatura")
                )
                .trim()
                .to_owned(),
                format!("nb-capital://suscripciones/{}", s.id),
                p,
            ));
        }
    }
    let pagina = crate::movimientos::listar(
        conn,
        &crate::movimientos::Filtro {
            cuenta: None,
            categoria: None,
            tipo: None,
            desde: None,
            hasta: None,
            texto: Some(consulta.texto.clone()),
            limite: Some(10),
            desplazamiento: None,
        },
    )?;
    for m in pagina.filas {
        let detalle = if montos {
            format!(
                "{} · {}",
                m.fecha,
                crate::dinero::formatear(m.monto_minor, &m.moneda)
            )
        } else {
            m.fecha.clone()
        };
        let p = puntuar(&m.descripcion, &q).unwrap_or(0.5) * 0.8;
        v.push(resultado(
            "movimiento",
            m.descripcion,
            detalle,
            format!("nb-capital://movimientos/{}", m.id),
            p,
        ));
    }
    v.sort_by(|a, b| b.puntuacion.total_cmp(&a.puntuacion));
    v.truncate(usize::from(consulta.limite));
    Ok(v)
}

/// Borrador de movimiento a partir de un texto dictado. Nunca se guarda solo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Borrador {
    /// `expense` o `income`.
    pub tipo: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub descripcion: String,
}

/// Interpreta «gasté 25.000 en almuerzo», «ingreso 1.200 de salario», «spent 12.50 on
/// lunch»… El monto se toma en la moneda principal; lo demás queda como descripción.
#[must_use]
pub fn borrador(texto: &str) -> Borrador {
    const INGRESO: [&str; 12] = [
        "ingreso",
        "ingresé",
        "recibí",
        "cobré",
        "me pagaron",
        "salario",
        "income",
        "received",
        "earned",
        "recebi",
        "ganhei",
        "receita",
    ];
    let bajo = texto.to_lowercase();
    let tipo = if INGRESO.iter().any(|p| bajo.contains(p)) {
        "income"
    } else {
        "expense"
    };
    let mut monto_minor = 0;
    let mut resto = Vec::new();
    for palabra in texto.split_whitespace() {
        let limpia: String = palabra
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
            .collect();
        if monto_minor == 0 && limpia.chars().any(|c| c.is_ascii_digit()) {
            if let Some(m) = interpretar_monto(&limpia) {
                monto_minor = m;
                continue;
            }
        }
        resto.push(palabra);
    }
    const RELLENO: [&str; 22] = [
        "gasté", "gaste", "pagué", "pague", "ingreso", "ingresé", "recibí", "cobré", "en", "de",
        "por", "pesos", "dólares", "spent", "paid", "on", "for", "received", "gastei", "paguei",
        "em", "reais",
    ];
    let descripcion = resto
        .into_iter()
        .skip_while(|p| RELLENO.contains(&p.to_lowercase().as_str()))
        .collect::<Vec<_>>()
        .join(" ");
    Borrador {
        tipo: tipo.to_owned(),
        monto_minor,
        descripcion: descripcion.chars().take(120).collect(),
    }
}

/// `25.000` → 25000; `12,50` → 12.50; `1.234,5` → 1234.5. Devuelve centésimas, como todo
/// monto de NB Capital, también en monedas sin decimales.
fn interpretar_monto(s: &str) -> Option<i64> {
    let s = s.trim_matches(|c| c == '.' || c == ',');
    let ultimo = s.rfind(['.', ',']);
    let (entero, fraccion) = match ultimo {
        // Un separador seguido de 1 o 2 cifras es decimal; de 3, de miles.
        Some(i) if s.len() - i - 1 <= 2 => (&s[..i], &s[i + 1..]),
        _ => (s, ""),
    };
    let entero: String = entero.chars().filter(char::is_ascii_digit).collect();
    let e: i64 = if entero.is_empty() {
        0
    } else {
        entero.parse().ok()?
    };
    // La fracción tiene como mucho dos cifras: `5` son cincuenta centésimas.
    let f: i64 = format!("{fraccion:0<2}").parse().ok()?;
    let m = e.checked_mul(100)?.checked_add(f)?;
    (m > 0).then_some(m)
}

/// Lo que la interfaz necesita saber de la integración con NB Hub.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoSuite {
    /// Versión del contrato de integración (`1.1`).
    pub contrato: String,
    /// Módulo de copias `.nbbackup` compilado.
    pub copias_cifradas: bool,
    /// Ámbitos de NB Mesh que NB Capital pide al vincular con el QR único de NB Hub.
    pub ambitos: Vec<String>,
    pub publicar: bool,
    pub montos: bool,
    /// El modo discreto de los avisos impide publicar montos.
    pub discreto: bool,
    /// Hay carpeta de buzón en este sistema.
    pub buzon: bool,
    /// Última publicación, en segundos UNIX.
    #[ts(type = "number | null")]
    pub publicado: Option<u64>,
    pub llave: crate::copia_cifrada::EstadoLlave,
    /// Puente de metas de ahorro con NB SelfCare.
    pub metas: bool,
}

/// Publicación en curso: revisión y lo último escrito.
#[derive(Default)]
pub struct Publicador {
    estado: Mutex<(u64, Option<Value>, Option<u64>)>,
}

impl Publicador {
    #[must_use]
    pub fn publicado(&self) -> Option<u64> {
        self.estado.lock().ok().and_then(|e| e.2)
    }

    /// Publica si cambió algo (o si se pide). Devuelve si escribió.
    ///
    /// # Errors
    ///
    /// [`ScError::StorageFailure`] si no se puede escribir el buzón.
    pub fn publicar(&self, dir: &Path, datos: Value, forzar: bool) -> ScResult<bool> {
        let mut e = self.estado.lock().map_err(|_| ScError::Internal)?;
        if !forzar && e.1.as_ref() == Some(&datos) {
            return Ok(false);
        }
        let revision = e.0 + 1;
        let actualizado = ahora();
        let i = Instantanea {
            app: APP.to_owned(),
            revision,
            actualizado,
            datos: datos.clone(),
            acciones: ACCIONES.iter().map(|a| (*a).to_owned()).collect(),
        };
        tablero::publicar(dir, &i).map_err(|_| ScError::StorageFailure)?;
        *e = (revision, Some(datos), Some(actualizado));
        Ok(true)
    }

    /// Retira lo publicado (al apagar el interruptor).
    pub fn retirar(&self, dir: &Path) {
        let _ = std::fs::remove_file(dir.join(format!("{APP}.json")));
        let _ = std::fs::remove_file(dir.join(format!("{APP}.orden.json")));
        let _ = std::fs::remove_file(dir.join(format!("{APP}.consulta.json")));
        if let Ok(mut e) = self.estado.lock() {
            e.1 = None;
            e.2 = None;
        }
    }
}

/// Qué pide una orden del buzón, ya validada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Peticion {
    /// Traer la ventana; con ruta propia, ir a esa vista.
    Abrir(Option<String>),
    /// Abrir la búsqueda de movimientos con ese texto.
    Buscar(String),
    /// Abrir la entrada rápida con un borrador.
    Dictado(String),
}

/// Valida una orden. Las rutas solo pueden ser vistas propias con un id numérico.
#[must_use]
pub fn interpretar(o: &Orden) -> Option<Peticion> {
    let texto = |clave: &str| {
        o.argumento
            .as_ref()
            .and_then(|a| a.get(clave))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.chars().count() <= 500)
            .map(str::to_owned)
    };
    match o.accion.as_str() {
        "abrir" => Some(Peticion::Abrir(texto("ruta").and_then(|r| ruta_propia(&r)))),
        "buscar" => texto("texto").map(Peticion::Buscar),
        "dictado" => texto("texto").map(Peticion::Dictado),
        _ => None,
    }
}

/// `nb-capital://cuentas/3` o `cuentas/3` → `/cuentas`. Nada fuera de las vistas propias.
#[must_use]
pub fn ruta_propia(r: &str) -> Option<String> {
    let r = r.strip_prefix("nb-capital://").unwrap_or(r);
    let mut partes = r.split('/');
    let vista = partes.next()?;
    let resto_ok = partes.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    (VISTAS.contains(&vista) && resto_ok).then(|| {
        if vista == "panel" {
            "/".to_owned()
        } else {
            format!("/{vista}")
        }
    })
}

/// Una vuelta del servicio: atiende órdenes y consultas y publica si cambió algo.
/// Devuelve las peticiones que debe atender la ventana.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si falla la base o el buzón.
pub fn vuelta(
    db: &BaseDeDatos,
    rutas: &Rutas,
    dir: &Path,
    publicador: &Publicador,
    publicar_datos: bool,
) -> ScResult<Vec<Peticion>> {
    let conn = db.conexion()?;
    let e = eleccion(&conn)?;
    if !e.publicar {
        return Ok(vec![]);
    }
    let mut peticiones = Vec::new();
    while let Some(o) = tablero::tomar_orden(dir, APP) {
        match interpretar(&o) {
            Some(p) => peticiones.push(p),
            None => tracing::info!("orden del tablero descartada"),
        }
    }
    if let Some(c) = nb_suite::spotlight::tomar_consulta(dir, APP) {
        if let Some(c) = Consulta::nueva(&c.texto, c.limite) {
            let r = buscar(&conn, rutas, &c, e.montos)?;
            nb_suite::spotlight::responder(dir, APP, &r).map_err(|_| ScError::StorageFailure)?;
        }
    }
    if publicar_datos {
        publicador.publicar(dir, datos(&conn, rutas, e.montos)?, false)?;
    }
    Ok(peticiones)
}

/// La carpeta del buzón del tablero (`NB_TABLERO_DIR` la sustituye).
#[must_use]
pub fn carpeta() -> Option<PathBuf> {
    tablero::carpeta()
}

/// Cambia lo que se comparte y publica o retira en el acto.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede guardar o escribir.
pub fn fijar(
    db: &BaseDeDatos,
    rutas: &Rutas,
    publicador: &Publicador,
    publicar: bool,
    montos: bool,
) -> ScResult<()> {
    {
        let conn = db.conexion()?;
        crate::preferencias::escribir(&conn, PREF_PUBLICAR, &Value::Bool(publicar))?;
        crate::preferencias::escribir(&conn, PREF_MONTOS, &Value::Bool(montos))?;
    }
    let Some(dir) = carpeta() else {
        return Ok(());
    };
    let conn = db.conexion()?;
    let e = eleccion(&conn)?;
    if e.publicar {
        publicador.publicar(&dir, datos(&conn, rutas, e.montos)?, true)?;
    } else {
        publicador.retirar(&dir);
    }
    Ok(())
}

/// Estado para Ajustes → NB Hub.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn estado(db: &BaseDeDatos, publicador: &Publicador) -> ScResult<EstadoSuite> {
    let conn = db.conexion()?;
    let discreto = crate::perfil::leer(&conn)?.is_some_and(|p| p.avisos_discretos);
    Ok(EstadoSuite {
        contrato: nb_suite::CONTRATO.to_owned(),
        copias_cifradas: nb_suite::modulos().copias,
        ambitos: nb_suite::ambitos_de(APP)
            .iter()
            .map(|s| format!("{}/{}", s.app, s.capability))
            .collect(),
        publicar: bool_pref(&conn, PREF_PUBLICAR, false)?,
        montos: bool_pref(&conn, PREF_MONTOS, true)?,
        discreto,
        buzon: carpeta().is_some(),
        publicado: publicador.publicado(),
        llave: crate::copia_cifrada::estado(&conn)?,
        metas: bool_pref(&conn, crate::presencia::PREF_METAS, false)?,
    })
}

/// Arranca el servicio del buzón: sondeo de órdenes y consultas cada 500 ms y
/// publicación de los datos cada 2 s si cambiaron (el contrato pide como mucho una por
/// segundo).
pub fn iniciar(app: tauri::AppHandle) {
    use tauri::{Emitter, Manager};
    let _ = std::thread::Builder::new()
        .name("tablero-nb-hub".into())
        .spawn(move || {
            let mut ultimo = Instant::now() - Duration::from_secs(10);
            let mut ultimas_metas = Instant::now();
            loop {
                std::thread::sleep(Duration::from_millis(500));
                if ultimas_metas.elapsed() >= Duration::from_secs(60) {
                    ultimas_metas = Instant::now();
                    if let Some(e) = app.try_state::<crate::Estado>() {
                        crate::presencia::metas(&e.db, &e.rutas);
                        match crate::puentes_entrada::sincronizar(&e.db) {
                            Ok(0) => {}
                            Ok(_) => {
                                let _ = app.emit("datos:cambio", ());
                            }
                            Err(error) => tracing::warn!(
                                codigo = error.code(),
                                "no se pudieron importar las compras de NB Books"
                            ),
                        }
                    }
                }
                let Some(dir) = carpeta() else { continue };
                let Some(e) = app.try_state::<crate::Estado>() else {
                    continue;
                };
                let toca = ultimo.elapsed() >= Duration::from_secs(2);
                if toca {
                    ultimo = Instant::now();
                }
                match vuelta(&e.db, &e.rutas, &dir, &e.publicador, toca) {
                    Ok(peticiones) => {
                        for p in peticiones {
                            crate::bandeja::mostrar(&app);
                            let _ = match p {
                                Peticion::Abrir(ruta) => app.emit("suite:abrir", ruta),
                                Peticion::Buscar(texto) => app.emit("suite:buscar", texto),
                                Peticion::Dictado(texto) => {
                                    app.emit("suite:dictado", borrador(&texto))
                                }
                            };
                        }
                    }
                    Err(error) => {
                        tracing::warn!(codigo = error.code(), "el buzón del tablero falló");
                        std::thread::sleep(Duration::from_secs(5));
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::{base_con_perfil, gastar};

    struct Temporal(PathBuf);
    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn temporal(nombre: &str) -> Temporal {
        let d =
            std::env::temp_dir().join(format!("nb-capital-suite-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Temporal(d)
    }

    #[test]
    fn apagado_de_fabrica_y_el_modo_discreto_oculta_los_montos() {
        let db = base_con_perfil();
        let conn = db.conexion().unwrap();
        assert_eq!(
            eleccion(&conn).unwrap(),
            Eleccion {
                publicar: false,
                montos: true
            }
        );
        crate::preferencias::escribir(&conn, PREF_PUBLICAR, &Value::Bool(true)).unwrap();
        drop(conn);
        crate::perfil::cambiar(
            &db,
            &crate::perfil::CambioPerfil {
                nombre: None,
                moneda: None,
                pais: None,
                dias_de_pago: None,
                meses_colchon: None,
                avisos_discretos: Some(true),
            },
        )
        .unwrap();
        let conn = db.conexion().unwrap();
        assert_eq!(
            eleccion(&conn).unwrap(),
            Eleccion {
                publicar: true,
                montos: false
            }
        );
    }

    #[test]
    fn los_datos_siguen_el_esquema_y_sin_montos_no_llevan_cifras() {
        let t = temporal("datos");
        let rutas = Rutas::bajo(&t.0).unwrap();
        let db = base_con_perfil();
        gastar(&db, 12_345);
        let conn = db.conexion().unwrap();
        let con = datos(&conn, &rutas, true).unwrap();
        assert!(con["moneda"].is_string());
        assert!(con["saldoTotal"].is_number());
        assert!(con["cuentas"][0]["nombre"].is_string());
        // 100.000 pesos menos un gasto de 123,45: unidades de la moneda, no centésimas.
        assert_eq!(con["cuentas"][0]["saldo"], json!(99_876.55));
        assert_eq!(con["saldoTotal"], con["cuentas"][0]["saldo"]);
        assert_eq!(con["copia"]["frecuencia"], "semanal");
        let sin = datos(&conn, &rutas, false).unwrap();
        assert!(sin.get("saldoTotal").is_none());
        assert!(sin["cuentas"][0].get("saldo").is_none());
        assert_eq!(sin["montosOcultos"], true);
        let texto = sin.to_string();
        assert!(!texto.contains("123"), "{texto}");
        for prohibido in [
            "ultimos_cuatro",
            "ultimosCuatro",
            "entidad",
            "descripcion\":\"Almuerzo",
        ] {
            assert!(!con.to_string().contains(prohibido), "{prohibido}");
        }
    }

    #[test]
    fn publica_solo_si_cambia_y_retira_al_apagar() {
        let t = temporal("publicar");
        let p = Publicador::default();
        assert!(p.publicar(&t.0, json!({"moneda":"COP"}), false).unwrap());
        assert!(!p.publicar(&t.0, json!({"moneda":"COP"}), false).unwrap());
        assert!(p.publicar(&t.0, json!({"moneda":"USD"}), false).unwrap());
        let leidas = tablero::leer_todas(&t.0);
        assert_eq!(leidas.len(), 1);
        assert_eq!(leidas[0].revision, 2);
        assert_eq!(leidas[0].acciones, ACCIONES.map(str::to_owned).to_vec());
        p.retirar(&t.0);
        assert!(tablero::leer_todas(&t.0).is_empty());
        assert_eq!(p.publicado(), None);
    }

    #[test]
    fn el_buzon_entrega_ordenes_validas_y_responde_a_spotlight() {
        let t = temporal("buzon");
        let rutas = Rutas::bajo(&t.0).unwrap();
        let dir = t.0.join("tablero");
        let db = base_con_perfil();
        crate::preferencias::escribir(&db.conexion().unwrap(), PREF_PUBLICAR, &Value::Bool(true))
            .unwrap();
        let p = Publicador::default();
        assert!(vuelta(&db, &rutas, &dir, &p, true).unwrap().is_empty());
        // NB Hub deja una orden anunciada.
        let orden = Orden {
            id: "1".into(),
            accion: "abrir".into(),
            argumento: Some(json!({"ruta":"nb-capital://cuentas/1"})),
            creada: 1,
        };
        tablero::ordenar(&dir, APP, &orden).unwrap();
        // Y una no anunciada nunca llega a escribirse.
        let mala = Orden {
            accion: "borrar".into(),
            ..orden.clone()
        };
        assert!(tablero::ordenar(&dir, APP, &mala).is_err());
        let c = Consulta::nueva("Efectivo", 10).unwrap();
        std::fs::write(
            dir.join("nb.capital.consulta.json"),
            serde_json::to_vec(&c).unwrap(),
        )
        .unwrap();
        let peticiones = vuelta(&db, &rutas, &dir, &p, false).unwrap();
        assert_eq!(peticiones, vec![Peticion::Abrir(Some("/cuentas".into()))]);
        let r: Vec<Resultado> =
            serde_json::from_slice(&std::fs::read(dir.join("nb.capital.resultados.json")).unwrap())
                .unwrap();
        assert!(r
            .iter()
            .all(|x| x.app == APP && x.accion.starts_with("nb-capital://")));
    }

    #[test]
    fn las_rutas_solo_pueden_ser_vistas_propias() {
        assert_eq!(ruta_propia("nb-capital://metas/4"), Some("/metas".into()));
        assert_eq!(ruta_propia("panel"), Some("/".into()));
        assert_eq!(ruta_propia("https://ejemplo.org"), None);
        assert_eq!(ruta_propia("cuentas/../../etc"), None);
        assert_eq!(ruta_propia("ajenas/1"), None);
        let o = |accion: &str, arg: Value| Orden {
            id: "x".into(),
            accion: accion.into(),
            argumento: Some(arg),
            creada: 0,
        };
        assert_eq!(interpretar(&o("buscar", json!({"texto":""}))), None);
        assert_eq!(
            interpretar(&o("dictado", json!({"texto":"gasté 5"}))),
            Some(Peticion::Dictado("gasté 5".into()))
        );
        assert_eq!(interpretar(&o("borrar", json!({}))), None);
        assert_eq!(
            interpretar(&o("abrir", json!({"ruta":"/etc"}))),
            Some(Peticion::Abrir(None))
        );
    }

    #[test]
    fn el_dictado_saca_tipo_monto_y_descripcion_en_tres_idiomas() {
        assert_eq!(
            borrador("gasté 25.000 en almuerzo"),
            Borrador {
                tipo: "expense".into(),
                monto_minor: 2_500_000,
                descripcion: "almuerzo".into()
            }
        );
        assert_eq!(
            borrador("received 1,200.50 salary"),
            Borrador {
                tipo: "income".into(),
                monto_minor: 120_050,
                descripcion: "salary".into()
            }
        );
        assert_eq!(borrador("paguei 12,5 no mercado").monto_minor, 1250);
        assert_eq!(borrador("sin cifra").monto_minor, 0);
    }

    #[test]
    fn la_agenda_usa_dias_completos_de_la_app() {
        let db = base_con_perfil();
        crate::perfil::pruebas::prestar(&db);
        let conn = db.conexion().unwrap();
        for e in agenda(&conn, false).unwrap() {
            assert_eq!(e.app, APP);
            assert!(e.dia_completo);
            assert!(e.descripcion.is_empty());
        }
    }

    #[test]
    fn el_estado_anuncia_el_contrato_y_el_ambito_de_saldos() {
        let db = base_con_perfil();
        let e = estado(&db, &Publicador::default()).unwrap();
        assert_eq!(e.contrato, "1.1");
        assert!(e.ambitos.contains(&"nb.capital/balances.read".to_owned()));
        assert!(e.ambitos.contains(&"nb.hub/mesh.presence".to_owned()));
        assert!(!e.publicar);
    }
}

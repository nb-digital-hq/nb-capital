//! El perfil de la persona: cómo se llama, su moneda y país, y cuándo cobra.
//!
//! Nombre y foto viven solo aquí (nunca en Ajustes). La foto es local: no viaja
//! por la sincronización, cada equipo guarda la suya.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::paths::Rutas;

pub const MAX_NOMBRE: usize = 60;

/// Monedas que la interfaz ofrece de fábrica (ISO 4217). Se admite cualquier
/// código de tres letras mayúsculas.
pub const MONEDAS: [&str; 12] = [
    "COP", "USD", "EUR", "MXN", "BRL", "ARS", "CLP", "PEN", "UYU", "GTQ", "CRC", "DOP",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Perfil {
    pub nombre: String,
    pub moneda: String,
    pub pais: String,
    /// Días del mes en que entra la nómina (1..=31), de menor a mayor.
    pub dias_de_pago: Vec<u8>,
    /// Meses de gastos que debe cubrir el colchón de emergencia.
    pub meses_colchon: u8,
    pub avisos_discretos: bool,
    pub creado: String,
}

#[must_use]
pub fn moneda_valida(m: &str) -> bool {
    m.len() == 3 && m.bytes().all(|b| b.is_ascii_uppercase())
}

fn pais_valido(p: &str) -> bool {
    p.len() == 2 && p.bytes().all(|b| b.is_ascii_uppercase())
}

fn nombre_seguro(nombre: &str) -> ScResult<String> {
    let n = nombre.trim();
    if n.is_empty() || n.chars().count() > MAX_NOMBRE || n.chars().any(char::is_control) {
        return Err(ScError::InvalidInput);
    }
    Ok(n.to_owned())
}

fn dias_validos(d: &[u8]) -> ScResult<Vec<u8>> {
    if d.len() > 4 || d.iter().any(|x| !(1..=31).contains(x)) {
        return Err(ScError::InvalidInput);
    }
    let mut v = d.to_vec();
    v.sort_unstable();
    v.dedup();
    Ok(v)
}

pub fn leer(conn: &Connection) -> ScResult<Option<Perfil>> {
    let perfil = conn
        .query_row(
            "SELECT name, base_currency, country_code, payday_days_json, emergency_months_goal,
                discreet_notifications, created_at
         FROM user_profiles ORDER BY id LIMIT 1",
            [],
            |f| {
                let dias: String = f.get(3)?;
                Ok(Perfil {
                    nombre: f.get(0)?,
                    moneda: f.get(1)?,
                    pais: f.get(2)?,
                    dias_de_pago: serde_json::from_str(&dias).unwrap_or_default(),
                    meses_colchon: u8::try_from(f.get::<_, i64>(4)?).unwrap_or(3),
                    avisos_discretos: f.get(5)?,
                    creado: f.get(6)?,
                })
            },
        )
        .optional()
        .map_err(fallo)?;
    // El perfil también cambia al sincronizar o restaurar una copia: aquí se entera siempre.
    if let Some(p) = &perfil {
        crate::dinero::fijar_pais(&p.pais);
    }
    Ok(perfil)
}

pub fn exigir(conn: &Connection) -> ScResult<Perfil> {
    leer(conn)?.ok_or(ScError::NotFound)
}

/// La moneda principal; `COP` si aún no hay perfil.
pub fn moneda(conn: &Connection) -> ScResult<String> {
    Ok(leer(conn)?.map_or_else(|| "COP".to_owned(), |p| p.moneda))
}

/// Lo que se pregunta la primera vez.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Bienvenida {
    pub nombre: String,
    pub moneda: String,
    pub pais: String,
    pub dias_de_pago: Vec<u8>,
    /// Cuentas con las que empezar (al menos una).
    pub cuentas: Vec<crate::cuentas::NuevaCuenta>,
}

pub fn completar_bienvenida(db: &BaseDeDatos, b: &Bienvenida) -> ScResult<()> {
    let nombre = nombre_seguro(&b.nombre)?;
    if !moneda_valida(&b.moneda) || !pais_valido(&b.pais) || b.cuentas.is_empty() {
        return Err(ScError::InvalidInput);
    }
    let dias = dias_validos(&b.dias_de_pago)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    if leer(&tx)?.is_some() {
        return Err(ScError::InvalidInput);
    }
    tx.execute(
        "INSERT INTO user_profiles (name, base_currency, country_code, payday_days_json)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            nombre,
            b.moneda,
            b.pais,
            serde_json::to_string(&dias).unwrap_or_default()
        ],
    )
    .map_err(fallo)?;
    crate::categorias::sembrar(&tx)?;
    for c in &b.cuentas {
        crate::cuentas::insertar(&tx, c)?;
    }
    tx.commit().map_err(fallo)
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct CambioPerfil {
    pub nombre: Option<String>,
    pub moneda: Option<String>,
    pub pais: Option<String>,
    pub dias_de_pago: Option<Vec<u8>>,
    pub meses_colchon: Option<u8>,
    pub avisos_discretos: Option<bool>,
}

pub fn cambiar(db: &BaseDeDatos, c: &CambioPerfil) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    exigir(&tx)?;
    let set = |col: &str, v: &dyn rusqlite::ToSql| -> ScResult<()> {
        tx.execute(&format!("UPDATE user_profiles SET {col} = ?1"), [v])
            .map(|_| ())
            .map_err(fallo)
    };
    if let Some(n) = &c.nombre {
        set("name", &nombre_seguro(n)?)?;
    }
    if let Some(m) = &c.moneda {
        if !moneda_valida(m) {
            return Err(ScError::InvalidInput);
        }
        set("base_currency", m)?;
    }
    if let Some(p) = &c.pais {
        if !pais_valido(p) {
            return Err(ScError::InvalidInput);
        }
        set("country_code", p)?;
    }
    if let Some(d) = &c.dias_de_pago {
        set(
            "payday_days_json",
            &serde_json::to_string(&dias_validos(d)?).unwrap_or_default(),
        )?;
    }
    if let Some(m) = c.meses_colchon {
        if !(1..=24).contains(&m) {
            return Err(ScError::InvalidInput);
        }
        set("emergency_months_goal", &i64::from(m))?;
    }
    if let Some(d) = c.avisos_discretos {
        set("discreet_notifications", &d)?;
    }
    tx.commit().map_err(fallo)
}

// --- Foto de perfil -----------------------------------------------------------

fn ruta_foto(rutas: &Rutas) -> std::path::PathBuf {
    rutas.datos.join("perfil").join("foto")
}

/// Copia la imagen elegida como foto de perfil. Solo PNG, JPEG o WebP.
pub fn poner_foto(rutas: &Rutas, origen: &Path) -> ScResult<()> {
    let bytes = crate::imagenes::leer_imagen(origen)?;
    let destino = ruta_foto(rutas);
    if let Some(dir) = destino.parent() {
        std::fs::create_dir_all(dir).map_err(|_| ScError::StorageFailure)?;
    }
    std::fs::write(&destino, bytes).map_err(|_| ScError::StorageFailure)
}

/// La foto como `data:` URL.
pub fn foto(rutas: &Rutas) -> ScResult<Option<String>> {
    crate::imagenes::como_data_url(&ruta_foto(rutas))
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;
    use crate::cuentas::NuevaCuenta;

    pub fn bienvenida() -> Bienvenida {
        Bienvenida {
            nombre: "Alex".into(),
            moneda: "COP".into(),
            pais: "CO".into(),
            dias_de_pago: vec![30, 15],
            cuentas: vec![NuevaCuenta {
                nombre: "Efectivo".into(),
                tipo: "cash".into(),
                entidad: None,
                moneda: "COP".into(),
                saldo_inicial_minor: 10_000_000,
                cupo_minor: None,
                dia_corte: None,
                dia_pago: None,
                tasa_ea_bp: None,
                cuota_manejo_minor: None,
                ultimos_cuatro: None,
                en_patrimonio: true,
            }],
        }
    }

    pub fn base_con_perfil() -> BaseDeDatos {
        crate::fechas::fijar(
            chrono::NaiveDateTime::parse_from_str("2026-11-20 09:00:00", "%Y-%m-%d %H:%M:%S")
                .unwrap(),
        );
        let db = BaseDeDatos::en_memoria().unwrap();
        completar_bienvenida(&db, &bienvenida()).unwrap();
        db
    }

    /// Un gasto de prueba en la primera cuenta; devuelve su id.
    pub fn gastar(db: &BaseDeDatos, monto: i64) -> i64 {
        let cuenta: i64 = db
            .conexion()
            .unwrap()
            .query_row("SELECT min(id) FROM accounts", [], |f| f.get(0))
            .unwrap();
        crate::movimientos::crear(
            db,
            &crate::movimientos::NuevoMovimiento {
                cuenta,
                tipo: "expense".into(),
                monto_minor: monto,
                fecha: "2026-11-20".into(),
                descripcion: "Prueba".into(),
                comercio: None,
                categoria: None,
                bolsillo: None,
                contrapartida: None,
                cuotas: None,
                notas: None,
                pendiente: None,
            },
        )
        .unwrap()
    }

    /// Una suscripción de prueba con categoría.
    pub fn suscribir(db: &BaseDeDatos, categoria: i64) {
        db.conexion()
            .unwrap()
            .execute(
                "INSERT INTO subscriptions (name, amount_minor, currency, cycle, next_charge_on, category_id)
                 VALUES ('Música', 1690000, 'COP', 'monthly', '2026-12-01', ?1)",
                [categoria],
            )
            .unwrap();
    }

    /// Un préstamo del Cuaderno con un abono de 500 pesos.
    pub fn prestar(db: &BaseDeDatos) {
        let cliente = crate::cuaderno::crear_cliente(
            db,
            &crate::cuaderno::NuevoCliente {
                nombre: "Laura".into(),
                telefono: None,
                notas: None,
            },
        )
        .unwrap();
        let acuerdo = crate::cuaderno::crear_acuerdo(
            db,
            &crate::cuaderno::NuevoAcuerdo {
                cliente,
                tipo: "loan".into(),
                descripcion: "Préstamo".into(),
                total_minor: 100_000,
                moneda: "COP".into(),
                interes_bp: 0,
                cuotas: 2,
                cada_dias: 15,
                inicio: "2026-11-20".into(),
            },
        )
        .unwrap();
        crate::cuaderno::abonar(db, acuerdo, 50_000, "2026-11-20", None).unwrap();
    }

    #[test]
    fn la_bienvenida_deja_perfil_categorias_y_cuenta() {
        let db = base_con_perfil();
        let conn = db.conexion().unwrap();
        let p = exigir(&conn).unwrap();
        assert_eq!((p.nombre.as_str(), p.moneda.as_str()), ("Alex", "COP"));
        assert_eq!(p.dias_de_pago, vec![15, 30]);
        assert_eq!(crate::categorias::listar(&conn).unwrap().len(), 24);
        let c = crate::cuentas::listar(&conn, false).unwrap();
        assert_eq!(c[0].saldo_minor, 10_000_000);
    }

    #[test]
    fn el_saldo_resta_gastos() {
        let db = base_con_perfil();
        gastar(&db, 2_500_000);
        let conn = db.conexion().unwrap();
        assert_eq!(
            crate::cuentas::listar(&conn, false).unwrap()[0].saldo_minor,
            7_500_000
        );
    }
}

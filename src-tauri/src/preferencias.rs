//! Preferencias de la aplicación: apariencia, idioma, avisos y red.
//!
//! Viven en la tabla `preferencias` como JSON. La interfaz solo puede escribir
//! las claves de [`validar`], cada una con su tipo: una clave nueva se añade aquí
//! con su validación, no se acepta a ciegas lo que llegue del webview. La
//! política de red tiene su propio camino ([`cambiar_politica`]) porque además
//! de guardarse se aplica a la puerta en el acto.

use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::net::{PoliticaDeRed, Red};

/// Las tipografías que viajan con la aplicación (`src/fuentes.css`).
pub const TIPOGRAFIAS: [&str; 5] = [
    "Inter",
    "Fira Sans",
    "IBM Plex Sans",
    "Atkinson Hyperlegible",
    "Source Sans 3",
];

/// El tema de fábrica: el oscuro oficial de NB Capital en el catálogo de la suite.
pub const TEMA_DE_FABRICA: &str = "capital_boveda_esmeralda";

/// La tipografía de fábrica, la misma que en el resto de la suite de escritorio.
pub const TIPOGRAFIA_DE_FABRICA: &str = "Inter";

/// Las escalas que ofrece el control segmentado de Ajustes, en porcentaje.
pub const ESCALAS: [f64; 6] = [75.0, 90.0, 100.0, 110.0, 125.0, 150.0];

/// Los lenguajes de diseño de la suite; el primero es el de fábrica.
pub const LENGUAJES: [&str; 3] = ["material", "cupertino", "fluent"];

/// Los prefijos del catálogo de cien temas: un id con uno de ellos ya es actual.
const PREFIJOS_DE_TEMA: [&str; 8] = [
    "capital_",
    "hub_",
    "books_",
    "selfcare_",
    "sound_",
    "vault_",
    "memory_",
    "personal_",
];

pub fn migrar_tema(id: &str) -> String {
    if PREFIJOS_DE_TEMA.iter().any(|p| id.starts_with(p)) {
        return id.to_owned();
    }
    TEMA_DE_FABRICA.to_owned()
}

/// Lo que la interfaz necesita para pintarse como la dejó la persona.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Apariencia {
    /// El id de un tema.
    pub tema: String,
    pub tipografia: String,
    /// En porcentaje.
    pub escala: f64,
    /// `es`, `en` o `pt`; `None` la primera vez, cuando aún no se eligió ninguno.
    pub idioma: Option<String>,
    /// `material`, `cupertino` o `fluent`: la geometría, independiente del tema.
    pub lenguaje: String,
}

/// Cuándo y de qué avisa NB Capital.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct AjustesAvisos {
    /// Minuto del día a partir del cual llega el resumen de vencimientos.
    pub hora_resumen: u32,
    /// Con cuántos días de antelación se avisa.
    pub dias_antes: u8,
    pub suscripciones: bool,
    pub pruebas_gratis: bool,
    pub tarjetas: bool,
    pub deudas: bool,
    pub cuaderno: bool,
    pub cdts: bool,
    /// Cerrar la ventana deja la aplicación en la bandeja para que los avisos
    /// sigan llegando.
    pub seguir_en_bandeja: bool,
}

impl Default for AjustesAvisos {
    fn default() -> Self {
        Self {
            hora_resumen: 8 * 60,
            dias_antes: 3,
            suscripciones: true,
            pruebas_gratis: true,
            tarjetas: true,
            deudas: true,
            cuaderno: true,
            cdts: true,
            seguir_en_bandeja: true,
        }
    }
}

impl AjustesAvisos {
    fn valido(&self) -> bool {
        self.hora_resumen < 24 * 60 && self.dias_antes <= 30
    }
}

pub(crate) fn leer(conn: &Connection, clave: &str) -> ScResult<Option<Value>> {
    let v: Option<String> = conn
        .query_row(
            "SELECT valor FROM preferencias WHERE clave = ?1",
            [clave],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    Ok(v.and_then(|v| serde_json::from_str(&v).ok()))
}

pub(crate) fn escribir(conn: &Connection, clave: &str, valor: &Value) -> ScResult<()> {
    conn.execute(
        "INSERT INTO preferencias (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor",
        rusqlite::params![clave, valor.to_string()],
    )
    .map_err(fallo)?;
    Ok(())
}

/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn apariencia(db: &BaseDeDatos) -> ScResult<Apariencia> {
    let conn = db.conexion()?;
    let texto = |v: Option<Value>| v.and_then(|v| v.as_str().map(str::to_owned));
    Ok(Apariencia {
        tema: texto(leer(&conn, "tema")?)
            .map_or_else(|| TEMA_DE_FABRICA.to_owned(), |t| migrar_tema(&t)),
        tipografia: texto(leer(&conn, "tipografia")?)
            .filter(|t| TIPOGRAFIAS.contains(&t.as_str()))
            .unwrap_or_else(|| TIPOGRAFIA_DE_FABRICA.to_owned()),
        escala: leer(&conn, "escala")?
            .and_then(|v| v.as_f64())
            .filter(|e| (75.0..=150.0).contains(e))
            .unwrap_or(100.0),
        idioma: texto(leer(&conn, "idioma")?)
            .filter(|i| crate::idioma::Idioma::desde_codigo(i).is_some()),
        lenguaje: texto(leer(&conn, "lenguaje")?)
            .filter(|l| LENGUAJES.contains(&l.as_str()))
            .unwrap_or_else(|| LENGUAJES[0].to_owned()),
    })
}

/// Los ajustes de los avisos; los de fábrica si no hay o no se entienden.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn avisos(db: &BaseDeDatos) -> ScResult<AjustesAvisos> {
    let conn = db.conexion()?;
    Ok(leer(&conn, "avisos")?
        .and_then(|v| serde_json::from_value::<AjustesAvisos>(v).ok())
        .filter(AjustesAvisos::valido)
        .unwrap_or_default())
}

/// # Errors
///
/// [`ScError::InvalidInput`] si los valores no tienen sentido.
pub fn guardar_avisos(db: &BaseDeDatos, a: &AjustesAvisos) -> ScResult<()> {
    if !a.valido() {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    escribir(
        &conn,
        "avisos",
        &serde_json::to_value(a).map_err(|_| ScError::Internal)?,
    )
}

/// Comprueba que un valor vale para su clave. Las claves fuera de la lista se
/// rechazan.
fn validar(clave: &str, valor: &Value) -> ScResult<()> {
    let ok = match clave {
        "tema" => valor.as_str().is_some_and(|t| {
            !t.is_empty()
                && t.len() <= 64
                && t.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        }),
        "tipografia" => valor.as_str().is_some_and(|t| TIPOGRAFIAS.contains(&t)),
        "escala" => valor
            .as_f64()
            .is_some_and(|e| ESCALAS.iter().any(|v| (v - e).abs() < f64::EPSILON)),
        "lenguaje" => valor.as_str().is_some_and(|l| LENGUAJES.contains(&l)),
        "idioma" => valor
            .as_str()
            .is_some_and(|i| crate::idioma::Idioma::desde_codigo(i).is_some()),
        _ => return Err(ScError::PathNotAllowed),
    };
    if ok {
        Ok(())
    } else {
        Err(ScError::InvalidInput)
    }
}

/// # Errors
///
/// - [`ScError::PathNotAllowed`] si la clave no es una de las que la interfaz
///   puede cambiar.
/// - [`ScError::InvalidInput`] si el valor no vale para esa clave.
pub fn guardar(db: &BaseDeDatos, clave: &str, valor: &Value) -> ScResult<()> {
    validar(clave, valor)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    escribir(&tx, clave, valor)?;
    // El tema también en el perfil: el teléfono usa el mismo catálogo de la suite,
    // así que una copia o la sincronización abren con el mismo tema.
    if clave == "tema" {
        tx.execute("UPDATE user_profiles SET theme_mode = ?1", [valor.as_str()])
            .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)?;
    if clave == "idioma" {
        if let Some(i) = valor.as_str().and_then(crate::idioma::Idioma::desde_codigo) {
            crate::idioma::fijar(i);
            // Las categorías de fábrica siguen al idioma de la interfaz.
            crate::categorias::retraducir(db)?;
        }
    }
    Ok(())
}

/// Fija el idioma del runtime con el que está guardado. Se llama al arrancar.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si la consulta falla.
pub fn cargar_idioma(db: &BaseDeDatos) -> ScResult<()> {
    let conn = db.conexion()?;
    if let Some(i) = leer(&conn, "idioma")?
        .as_ref()
        .and_then(Value::as_str)
        .and_then(crate::idioma::Idioma::desde_codigo)
    {
        crate::idioma::fijar(i);
    }
    Ok(())
}

/// La política de red guardada; la de fábrica, que no deja salir nada, si no hay
/// ninguna o no se puede leer.
#[must_use]
pub fn politica(db: &BaseDeDatos) -> PoliticaDeRed {
    db.conexion()
        .ok()
        .and_then(|c| leer(&c, "politica_de_red").ok().flatten())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Guarda la política y la aplica a la puerta. Si no se puede guardar, la puerta
/// sigue como estaba, para que lo que se ve y lo que se cumple no se separen.
///
/// # Errors
///
/// [`ScError::StorageFailure`] si no se puede guardar.
pub fn cambiar_politica(db: &BaseDeDatos, red: &Red, nueva: PoliticaDeRed) -> ScResult<()> {
    let conn = db.conexion()?;
    escribir(
        &conn,
        "politica_de_red",
        &serde_json::to_value(&nueva).map_err(|_| ScError::Internal)?,
    )?;
    red.cambiar_politica(nueva);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sin_preferencias_la_apariencia_es_la_de_fabrica() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let a = apariencia(&db).unwrap();
        assert_eq!(
            (a.tema.as_str(), a.tipografia.as_str(), a.escala),
            (TEMA_DE_FABRICA, TIPOGRAFIA_DE_FABRICA, 100.0)
        );
        assert_eq!(a.idioma, None);
        assert_eq!(a.lenguaje, "material");
    }

    #[test]
    fn la_escala_solo_admite_los_pasos_del_control_y_el_lenguaje_los_tres() {
        let db = BaseDeDatos::en_memoria().unwrap();
        guardar(&db, "escala", &json!(125)).unwrap();
        assert_eq!(
            guardar(&db, "escala", &json!(117)),
            Err(ScError::InvalidInput)
        );
        guardar(&db, "lenguaje", &json!("fluent")).unwrap();
        assert_eq!(apariencia(&db).unwrap().lenguaje, "fluent");
        assert_eq!(
            guardar(&db, "lenguaje", &json!("otro")),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn solo_se_guardan_las_claves_de_la_lista_con_su_tipo() {
        let db = BaseDeDatos::en_memoria().unwrap();
        guardar(&db, "tema", &json!("capital_bosque_boreal")).unwrap();
        assert_eq!(apariencia(&db).unwrap().tema, "capital_bosque_boreal");
        assert_eq!(
            guardar(&db, "politica_de_red", &json!({})),
            Err(ScError::PathNotAllowed)
        );
        assert_eq!(
            guardar(&db, "escala", &json!(400)),
            Err(ScError::InvalidInput)
        );
        assert_eq!(
            guardar(&db, "tema", &json!("<script>")),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn los_avisos_sin_sentido_se_rechazan_y_los_de_fabrica_avisan_tres_dias_antes() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let a = avisos(&db).unwrap();
        assert_eq!((a.hora_resumen, a.dias_antes), (8 * 60, 3));
        let mut malo = a;
        malo.hora_resumen = 24 * 60;
        assert_eq!(guardar_avisos(&db, &malo), Err(ScError::InvalidInput));
        let mut bueno = a;
        bueno.dias_antes = 7;
        guardar_avisos(&db, &bueno).unwrap();
        assert_eq!(avisos(&db).unwrap().dias_antes, 7);
    }

    #[test]
    fn la_politica_guardada_se_aplica_a_la_puerta() {
        let db = BaseDeDatos::en_memoria().unwrap();
        let red = Red::new(politica(&db));
        let nueva = PoliticaDeRed {
            general: true,
            servicios: [crate::net::Servicio::Cotizaciones].into_iter().collect(),
        };
        cambiar_politica(&db, &red, nueva.clone()).unwrap();
        assert_eq!(red.politica(), nueva);
        assert_eq!(politica(&db), nueva);
    }
}

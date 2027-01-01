//! Categorías de ingresos y gastos.
//!
//! Las de fábrica llevan una `system_key` estable: su nombre se vuelve a traducir
//! al cambiar el idioma mientras la persona no lo haya cambiado a mano. Las propias
//! se crean, renombran y archivan libremente.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::idioma::t;

/// `(clave, tipo, icono, es, en, pt)`.
const FABRICA: [(&str, &str, &str, &str, &str, &str); 24] = [
    ("salary", "income", "nomina", "Salario", "Salary", "Salário"),
    (
        "freelance",
        "income",
        "maletin",
        "Trabajos independientes",
        "Freelance",
        "Trabalhos autônomos",
    ),
    ("sales", "income", "etiqueta", "Ventas", "Sales", "Vendas"),
    (
        "interest",
        "income",
        "porcentaje",
        "Intereses y rendimientos",
        "Interest and returns",
        "Juros e rendimentos",
    ),
    (
        "gifts_in",
        "income",
        "regalo",
        "Regalos recibidos",
        "Gifts received",
        "Presentes recebidos",
    ),
    (
        "other_in",
        "income",
        "otros",
        "Otros ingresos",
        "Other income",
        "Outras receitas",
    ),
    (
        "groceries",
        "expense",
        "carrito",
        "Mercado",
        "Groceries",
        "Mercado",
    ),
    (
        "restaurants",
        "expense",
        "cubiertos",
        "Restaurantes y domicilios",
        "Restaurants and delivery",
        "Restaurantes e delivery",
    ),
    (
        "housing", "expense", "casa", "Vivienda", "Housing", "Moradia",
    ),
    (
        "utilities",
        "expense",
        "bombilla",
        "Servicios públicos",
        "Utilities",
        "Contas de consumo",
    ),
    (
        "internet",
        "expense",
        "senal",
        "Internet y telefonía",
        "Internet and phone",
        "Internet e telefone",
    ),
    (
        "transport",
        "expense",
        "bus",
        "Transporte",
        "Transport",
        "Transporte",
    ),
    (
        "vehicle",
        "expense",
        "carro",
        "Vehículo y combustible",
        "Vehicle and fuel",
        "Veículo e combustível",
    ),
    ("health", "expense", "corazon", "Salud", "Health", "Saúde"),
    (
        "education",
        "expense",
        "birrete",
        "Educación",
        "Education",
        "Educação",
    ),
    (
        "subscriptions",
        "expense",
        "repetir",
        "Suscripciones",
        "Subscriptions",
        "Assinaturas",
    ),
    (
        "clothing",
        "expense",
        "camisa",
        "Ropa y cuidado personal",
        "Clothing and personal care",
        "Roupas e cuidado pessoal",
    ),
    (
        "leisure",
        "expense",
        "boleto",
        "Ocio y salidas",
        "Leisure",
        "Lazer",
    ),
    (
        "pets",
        "expense",
        "huella",
        "Mascotas",
        "Pets",
        "Animais de estimação",
    ),
    (
        "gifts_out",
        "expense",
        "regalo",
        "Regalos y donaciones",
        "Gifts and donations",
        "Presentes e doações",
    ),
    (
        "fees",
        "expense",
        "banco",
        "Comisiones y cuotas de manejo",
        "Bank fees",
        "Tarifas bancárias",
    ),
    (
        "interest_paid",
        "expense",
        "porcentaje",
        "Intereses pagados",
        "Interest paid",
        "Juros pagos",
    ),
    (
        "taxes",
        "expense",
        "documento",
        "Impuestos",
        "Taxes",
        "Impostos",
    ),
    (
        "other_out",
        "expense",
        "otros",
        "Otros gastos",
        "Other expenses",
        "Outras despesas",
    ),
];

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Categoria {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub tipo: String,
    pub icono: String,
    pub clave: Option<String>,
    pub archivada: bool,
    /// Movimientos de los últimos cuatro meses: al anotar, las más usadas van primero.
    #[ts(type = "number")]
    pub usos: i64,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaCategoria {
    pub nombre: String,
    pub tipo: String,
    pub icono: String,
}

/// Siembra las de fábrica que falten.
pub fn sembrar(conn: &Connection) -> ScResult<()> {
    for (clave, tipo, icono, es, en, pt) in FABRICA {
        conn.execute(
            "INSERT INTO categories (name, kind, icon, system_key)
             SELECT ?1, ?2, ?3, ?4 WHERE NOT EXISTS (SELECT 1 FROM categories WHERE system_key = ?4)",
            params![t(es, en, pt), tipo, icono, clave],
        )
        .map_err(fallo)?;
    }
    Ok(())
}

/// Vuelve a traducir las de fábrica cuyo nombre sigue siendo uno de fábrica.
pub fn retraducir(db: &BaseDeDatos) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for (clave, _, _, es, en, pt) in FABRICA {
        tx.execute(
            "UPDATE categories SET name = ?1 WHERE system_key = ?2 AND name IN (?3, ?4, ?5)",
            params![t(es, en, pt), clave, es, en, pt],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Categoria>> {
    let mut st = conn
        .prepare(
            "SELECT id, name, kind, icon, system_key, archived,
                    (SELECT count(*) FROM transactions t WHERE t.category_id = categories.id
                       AND t.occurred_on >= date('now', 'localtime', '-120 days'))
             FROM categories
             ORDER BY archived, kind DESC, system_key IS NULL, name COLLATE NOCASE",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok(Categoria {
                id: f.get(0)?,
                nombre: f.get(1)?,
                tipo: f.get(2)?,
                icono: f.get(3)?,
                clave: f.get(4)?,
                archivada: f.get(5)?,
                usos: f.get(6)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

fn validar(c: &NuevaCategoria) -> ScResult<()> {
    let n = c.nombre.trim();
    if n.is_empty()
        || n.chars().count() > 40
        || !matches!(c.tipo.as_str(), "income" | "expense")
        || c.icono.is_empty()
        || c.icono.len() > 24
        || !c.icono.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

pub fn crear(db: &BaseDeDatos, c: &NuevaCategoria) -> ScResult<i64> {
    validar(c)?;
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO categories (name, kind, icon) VALUES (?1, ?2, ?3)",
        params![c.nombre.trim(), c.tipo, c.icono],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, c: &NuevaCategoria) -> ScResult<()> {
    validar(c)?;
    let conn = db.conexion()?;
    let n = conn
        .execute(
            "UPDATE categories SET name = ?2, kind = ?3, icon = ?4 WHERE id = ?1",
            params![id, c.nombre.trim(), c.tipo, c.icono],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

pub fn archivar(db: &BaseDeDatos, id: i64, archivar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    let n = conn
        .execute(
            "UPDATE categories SET archived = ?2 WHERE id = ?1",
            params![id, archivar],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

/// Id de una categoría de fábrica por su clave.
pub fn por_clave(conn: &Connection, clave: &str) -> ScResult<Option<i64>> {
    use rusqlite::OptionalExtension;
    conn.query_row(
        "SELECT id FROM categories WHERE system_key = ?1",
        [clave],
        |f| f.get(0),
    )
    .optional()
    .map_err(fallo)
}

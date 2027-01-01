//! El río del dinero: lo que entra y cómo se reparte, mes a mes durante un año.

use std::collections::BTreeMap;

use rusqlite::{params, Connection};
use serde::Serialize;
use ts_rs::TS;

use crate::db::fallo;
use crate::error::{ScError, ScResult};
use crate::laboratorio::Cambio;

/// La rama de las cuotas y abonos de deudas, que no son una categoría de gasto.
const DEUDAS: &str = "deudas";
/// Lugares que se enseñan al entrar en una rama.
const LUGARES: usize = 12;

/// Una fuente que entra o una rama por la que sale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Corriente {
    /// `deudas` o el número de la categoría; `0` es «sin categoría».
    pub clave: String,
    /// Vacío en `deudas` y en `0`: su nombre lo pone la interfaz.
    pub nombre: String,
    pub icono: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct MesDeRio {
    /// `AAAA-MM`.
    pub mes: String,
    pub entradas: Vec<Corriente>,
    pub ramas: Vec<Corriente>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Rio {
    pub moneda: String,
    /// Solo los meses con movimientos, en orden.
    pub meses: Vec<MesDeRio>,
    /// Los años que tienen algo, del más nuevo al más viejo.
    pub anos: Vec<i32>,
    pub monedas_sin_tasa: Vec<String>,
}

/// Un lugar dentro de una rama.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LugarDeRama {
    pub nombre: String,
    pub veces: u32,
    #[ts(type = "number")]
    pub monto_minor: i64,
}

type Corrientes = BTreeMap<String, Corriente>;

fn sumar(en: &mut Corrientes, clave: String, nombre: String, icono: String, monto: i64) {
    en.entry(clave.clone())
        .or_insert(Corriente {
            clave,
            nombre,
            icono,
            monto_minor: 0,
        })
        .monto_minor += monto;
}

fn ordenar(c: Corrientes) -> Vec<Corriente> {
    let mut v: Vec<Corriente> = c.into_values().filter(|c| c.monto_minor > 0).collect();
    v.sort_by(|a, b| {
        b.monto_minor
            .cmp(&a.monto_minor)
            .then(a.clave.cmp(&b.clave))
    });
    v
}

/// Lo que entró y lo que salió en cada mes de un año.
///
/// # Errors
/// Si no hay perfil o falla la base.
pub fn rio(conn: &Connection, ano: i32) -> ScResult<Rio> {
    let moneda = crate::perfil::moneda(conn)?;
    let mut c = Cambio::nuevo(conn, moneda.clone());
    let mut st = conn
        .prepare(
            "SELECT substr(t.occurred_on, 1, 7), t.kind, t.currency, coalesce(t.category_id, 0),
                coalesce(c.name, ''), coalesce(c.icon, 'otros'),
                t.id IN (SELECT transaction_id FROM debt_payments WHERE transaction_id IS NOT NULL),
                sum(t.amount_minor)
             FROM transactions t LEFT JOIN categories c ON c.id = t.category_id
             WHERE t.pending = 0 AND t.kind IN ('income', 'expense')
               AND t.occurred_on BETWEEN ?1 AND ?2
             GROUP BY 1, 2, 3, 4, 7 ORDER BY 1",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map(
            [format!("{ano:04}-01-01"), format!("{ano:04}-12-31")],
            |f| {
                Ok((
                    f.get::<_, String>(0)?,
                    f.get::<_, String>(1)?,
                    f.get::<_, String>(2)?,
                    f.get::<_, i64>(3)?,
                    f.get::<_, String>(4)?,
                    f.get::<_, String>(5)?,
                    f.get::<_, bool>(6)?,
                    f.get::<_, i64>(7)?,
                ))
            },
        )
        .map_err(fallo)?;
    let mut meses: BTreeMap<String, (Corrientes, Corrientes)> = BTreeMap::new();
    for fila in filas {
        let (mes, tipo, m, categoria, nombre, icono, de_deuda, suma) = fila.map_err(fallo)?;
        let monto = c.a_base(suma, &m)?;
        let (entradas, ramas) = meses.entry(mes).or_default();
        if tipo == "income" {
            sumar(entradas, categoria.to_string(), nombre, icono, monto);
        } else if de_deuda {
            sumar(ramas, DEUDAS.into(), String::new(), "deuda".into(), monto);
        } else {
            sumar(ramas, categoria.to_string(), nombre, icono, monto);
        }
    }
    let mut st = conn
        .prepare(
            "SELECT DISTINCT CAST(substr(occurred_on, 1, 4) AS INTEGER) FROM transactions
             WHERE pending = 0 AND kind IN ('income', 'expense') ORDER BY 1 DESC LIMIT 60",
        )
        .map_err(fallo)?;
    let anos = st
        .query_map([], |f| f.get(0))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    Ok(Rio {
        moneda,
        meses: meses
            .into_iter()
            .map(|(mes, (e, r))| MesDeRio {
                mes,
                entradas: ordenar(e),
                ramas: ordenar(r),
            })
            .collect(),
        anos,
        monedas_sin_tasa: c.sin_tasa(),
    })
}

/// En qué se fue una rama entre dos fechas: los lugares, o lo escrito si no hay lugar.
///
/// # Errors
/// [`ScError::InvalidInput`] si la clave no es de una rama; si falla la base.
pub fn rama(
    conn: &Connection,
    clave: &str,
    desde: &str,
    hasta: &str,
) -> ScResult<Vec<LugarDeRama>> {
    let de_deudas = clave == DEUDAS;
    let categoria: i64 = if de_deudas {
        0
    } else {
        clave.parse().map_err(|_| ScError::InvalidInput)?
    };
    let mut c = Cambio::nuevo(conn, crate::perfil::moneda(conn)?);
    let mut st = conn
        .prepare(
            "SELECT coalesce(nullif(trim(merchant), ''), trim(description)), currency,
                count(*), sum(amount_minor)
             FROM transactions
             WHERE pending = 0 AND kind IN ('income', 'expense')
               AND occurred_on BETWEEN ?1 AND ?2
               AND CASE WHEN ?3 THEN kind = 'expense' ELSE coalesce(category_id, 0) = ?4 END
               AND (kind = 'income' OR ?3 = (id IN (SELECT transaction_id FROM debt_payments
                                                    WHERE transaction_id IS NOT NULL)))
             GROUP BY 1 COLLATE NOCASE, 2",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map(params![desde, hasta, de_deudas, categoria], |f| {
            Ok((
                f.get::<_, String>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, u32>(2)?,
                f.get::<_, i64>(3)?,
            ))
        })
        .map_err(fallo)?;
    let mut lugares: BTreeMap<String, LugarDeRama> = BTreeMap::new();
    for fila in filas {
        let (nombre, moneda, veces, suma) = fila.map_err(fallo)?;
        let l = lugares.entry(nombre.to_lowercase()).or_insert(LugarDeRama {
            nombre,
            veces: 0,
            monto_minor: 0,
        });
        l.veces += veces;
        l.monto_minor += c.a_base(suma, &moneda)?;
    }
    let mut v: Vec<LugarDeRama> = lugares.into_values().collect();
    v.sort_by(|a, b| {
        b.monto_minor
            .cmp(&a.monto_minor)
            .then_with(|| a.nombre.cmp(&b.nombre))
    });
    v.truncate(LUGARES);
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::BaseDeDatos;

    fn mover(
        db: &BaseDeDatos,
        tipo: &str,
        monto: i64,
        fecha: &str,
        lugar: &str,
        cat: Option<i64>,
    ) -> i64 {
        let conn = db.conexion().unwrap();
        conn.execute(
            "INSERT INTO transactions (account_id, kind, amount_minor, currency, occurred_on,
                description, merchant, category_id)
             VALUES ((SELECT min(id) FROM accounts), ?1, ?2, 'COP', ?3, 'algo', ?4, ?5)",
            params![tipo, monto, fecha, lugar, cat],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn sembrar() -> BaseDeDatos {
        let db = crate::perfil::pruebas::base_con_perfil();
        mover(&db, "income", 1_000, "2026-09-01", "", Some(1));
        mover(&db, "expense", 200, "2026-09-02", "Tienda", Some(9));
        mover(&db, "expense", 100, "2026-09-03", "TIENDA", Some(9));
        mover(&db, "expense", 50, "2026-09-04", "", None);
        let cuota = mover(&db, "expense", 300, "2026-10-04", "Carro", Some(9));
        mover(&db, "expense", 70, "2025-01-04", "Viejo", Some(9));
        db.conexion()
            .unwrap()
            .execute_batch(&format!(
                "INSERT INTO debts (name, kind, principal_minor, balance_minor, currency, started_on)
                 VALUES ('Carro', 'vehicle', 900, 500, 'COP', '2026-01-01');
                 INSERT INTO debt_payments (debt_id, amount_minor, extra_minor, interest_minor, paid_on, transaction_id)
                 VALUES (1, 300, 0, 0, '2026-10-04', {cuota});"
            ))
            .unwrap();
        db
    }

    #[test]
    fn cada_mes_lleva_sus_entradas_y_sus_ramas_y_las_deudas_van_aparte() {
        let db = sembrar();
        let r = rio(&db.conexion().unwrap(), 2026).unwrap();
        assert_eq!(r.anos, [2026, 2025]);
        assert_eq!(r.meses.len(), 2);
        let ver = |v: &[Corriente]| -> Vec<(String, i64)> {
            v.iter().map(|c| (c.clave.clone(), c.monto_minor)).collect()
        };
        assert_eq!(ver(&r.meses[0].entradas), [("1".into(), 1_000)]);
        assert_eq!(
            ver(&r.meses[0].ramas),
            [("9".into(), 300), ("0".into(), 50)]
        );
        assert_eq!(ver(&r.meses[1].ramas), [("deudas".into(), 300)]);
    }

    #[test]
    fn al_entrar_en_una_rama_se_juntan_los_lugares() {
        let db = sembrar();
        let conn = db.conexion().unwrap();
        let ver = |clave: &str| -> Vec<(String, u32, i64)> {
            rama(&conn, clave, "2026-01-01", "2026-12-31")
                .unwrap()
                .into_iter()
                .map(|l| (l.nombre.to_lowercase(), l.veces, l.monto_minor))
                .collect()
        };
        assert_eq!(ver("9"), [("tienda".into(), 2, 300)]);
        assert_eq!(ver("0"), [("algo".into(), 1, 50)]);
        assert_eq!(ver("deudas"), [("carro".into(), 1, 300)]);
        assert_eq!(
            rama(&conn, "x", "2026-01-01", "2026-12-31"),
            Err(ScError::InvalidInput)
        );
    }
}

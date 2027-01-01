//! Cuentas: efectivo, bancos, tarjetas, billeteras digitales, ahorro e inversión.
//!
//! El saldo nunca se guarda: es el saldo inicial más la suma de los movimientos.
//! Así no hay dos verdades que puedan divergir.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};

pub const TIPOS: [&str; 7] = [
    "cash",
    "bank",
    "savings",
    "credit_card",
    "digital_wallet",
    "investment",
    "loan",
];

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaCuenta {
    pub nombre: String,
    pub tipo: String,
    pub entidad: Option<String>,
    pub moneda: String,
    #[ts(type = "number")]
    pub saldo_inicial_minor: i64,
    #[ts(type = "number | null")]
    pub cupo_minor: Option<i64>,
    pub dia_corte: Option<u8>,
    pub dia_pago: Option<u8>,
    /// Tasa efectiva anual en puntos básicos (1 % = 100).
    pub tasa_ea_bp: Option<u32>,
    #[ts(type = "number | null")]
    pub cuota_manejo_minor: Option<i64>,
    pub ultimos_cuatro: Option<String>,
    pub en_patrimonio: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cuenta {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub tipo: String,
    pub entidad: Option<String>,
    pub moneda: String,
    #[ts(type = "number")]
    pub saldo_inicial_minor: i64,
    /// Saldo actual: inicial + ingresos − gastos ± transferencias.
    #[ts(type = "number")]
    pub saldo_minor: i64,
    #[ts(type = "number | null")]
    pub cupo_minor: Option<i64>,
    pub dia_corte: Option<u8>,
    pub dia_pago: Option<u8>,
    pub tasa_ea_bp: Option<u32>,
    #[ts(type = "number | null")]
    pub cuota_manejo_minor: Option<i64>,
    pub ultimos_cuatro: Option<String>,
    pub en_patrimonio: bool,
    pub archivada: bool,
}

fn validar(c: &NuevaCuenta) -> ScResult<()> {
    let n = c.nombre.trim();
    let dia_ok = |d: Option<u8>| d.is_none_or(|d| (1..=31).contains(&d));
    if n.is_empty()
        || n.chars().count() > 60
        || !TIPOS.contains(&c.tipo.as_str())
        || !crate::perfil::moneda_valida(&c.moneda)
        || !dia_ok(c.dia_corte)
        || !dia_ok(c.dia_pago)
        || c.cupo_minor.is_some_and(|x| x < 0)
        || c.ultimos_cuatro
            .as_deref()
            .is_some_and(|u| u.len() != 4 || !u.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

pub fn insertar(conn: &Connection, c: &NuevaCuenta) -> ScResult<i64> {
    validar(c)?;
    let orden: i64 = conn
        .query_row(
            "SELECT coalesce(max(sort_order), 0) + 1 FROM accounts",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    conn.execute(
        "INSERT INTO accounts (name, kind, institution, currency, opening_balance_minor,
            credit_limit_minor, statement_day, due_day, annual_rate_bp, handling_fee_minor,
            last_four, include_in_net_worth, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            c.nombre.trim(),
            c.tipo,
            c.entidad
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
            c.moneda,
            c.saldo_inicial_minor,
            c.cupo_minor,
            c.dia_corte,
            c.dia_pago,
            c.tasa_ea_bp,
            c.cuota_manejo_minor,
            c.ultimos_cuatro,
            c.en_patrimonio,
            orden
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn crear(db: &BaseDeDatos, c: &NuevaCuenta) -> ScResult<i64> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let id = insertar(&tx, c)?;
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// ¿Hay algún movimiento que salga de la cuenta o llegue a ella?
fn con_movimientos(conn: &Connection, id: i64) -> ScResult<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM transactions WHERE account_id = ?1 OR counter_account_id = ?1)",
        [id],
        |f| f.get(0),
    )
    .map_err(fallo)
}

/// # Errors
///
/// [`ScError::AccountInUse`] si se cambia la moneda de una cuenta con movimientos: sus
/// montos están en la moneda anterior y el saldo los sumaría como si fueran de la nueva.
pub fn editar(db: &BaseDeDatos, id: i64, c: &NuevaCuenta) -> ScResult<()> {
    validar(c)?;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    if moneda_de(&tx, id)? != c.moneda && con_movimientos(&tx, id)? {
        return Err(ScError::AccountInUse);
    }
    let n = tx
        .execute(
            "UPDATE accounts SET name = ?2, kind = ?3, institution = ?4, currency = ?5,
                opening_balance_minor = ?6, credit_limit_minor = ?7, statement_day = ?8,
                due_day = ?9, annual_rate_bp = ?10, handling_fee_minor = ?11, last_four = ?12,
                include_in_net_worth = ?13
             WHERE id = ?1",
            params![
                id,
                c.nombre.trim(),
                c.tipo,
                c.entidad
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty()),
                c.moneda,
                c.saldo_inicial_minor,
                c.cupo_minor,
                c.dia_corte,
                c.dia_pago,
                c.tasa_ea_bp,
                c.cuota_manejo_minor,
                c.ultimos_cuatro,
                c.en_patrimonio
            ],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    tx.commit().map_err(fallo)
}

pub fn archivar(db: &BaseDeDatos, id: i64, archivar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    let n = conn
        .execute(
            "UPDATE accounts SET archived = ?2 WHERE id = ?1",
            params![id, archivar],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

/// Borra una cuenta **sin movimientos**. Con ellos se archiva: el borrado en cascada se
/// llevaría su historial y las transferencias que otras cuentas hicieron con ella.
///
/// # Errors
///
/// [`ScError::AccountInUse`] si tiene movimientos; [`ScError::NotFound`] si no existe.
pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    if con_movimientos(&tx, id)? {
        return Err(ScError::AccountInUse);
    }
    if tx
        .execute("DELETE FROM accounts WHERE id = ?1", [id])
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    tx.commit().map_err(fallo)
}

/// Lo que cada movimiento aporta al saldo de su cuenta, en SQL. Los gastos y las
/// transferencias salientes restan; ingresos y entrantes suman. Una transferencia
/// es una sola fila: resta en `account_id` y suma en `counter_account_id`.
pub const SALDO_SQL: &str = "a.opening_balance_minor
    + coalesce((SELECT sum(CASE t.kind WHEN 'income' THEN t.amount_minor
                                       WHEN 'adjustment' THEN t.amount_minor
                                       ELSE -t.amount_minor END)
                FROM transactions t WHERE t.account_id = a.id AND t.pending = 0), 0)
    + coalesce((SELECT sum(t.amount_minor) FROM transactions t
                WHERE t.counter_account_id = a.id AND t.kind = 'transfer' AND t.pending = 0), 0)";

pub fn listar(conn: &Connection, con_archivadas: bool) -> ScResult<Vec<Cuenta>> {
    let sql = format!(
        "SELECT a.id, a.name, a.kind, a.institution, a.currency, a.opening_balance_minor, {SALDO_SQL},
                a.credit_limit_minor, a.statement_day, a.due_day, a.annual_rate_bp,
                a.handling_fee_minor, a.last_four, a.include_in_net_worth, a.archived
         FROM accounts a WHERE (?1 OR a.archived = 0) ORDER BY a.archived, a.sort_order, a.id"
    );
    let mut st = conn.prepare(&sql).map_err(fallo)?;
    let filas = st
        .query_map([con_archivadas], |f| {
            Ok(Cuenta {
                id: f.get(0)?,
                nombre: f.get(1)?,
                tipo: f.get(2)?,
                entidad: f.get(3)?,
                moneda: f.get(4)?,
                saldo_inicial_minor: f.get(5)?,
                saldo_minor: f.get(6)?,
                cupo_minor: f.get(7)?,
                dia_corte: f.get(8)?,
                dia_pago: f.get(9)?,
                tasa_ea_bp: f.get(10)?,
                cuota_manejo_minor: f.get(11)?,
                ultimos_cuatro: f.get(12)?,
                en_patrimonio: f.get(13)?,
                archivada: f.get(14)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

pub fn moneda_de(conn: &Connection, id: i64) -> ScResult<String> {
    conn.query_row("SELECT currency FROM accounts WHERE id = ?1", [id], |f| {
        f.get(0)
    })
    .optional()
    .map_err(fallo)?
    .ok_or(ScError::NotFound)
}

/// Reordena las cuentas según la lista de ids.
pub fn ordenar(db: &BaseDeDatos, ids: &[i64]) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for (i, id) in ids.iter().enumerate() {
        tx.execute(
            "UPDATE accounts SET sort_order = ?2 WHERE id = ?1",
            params![id, i64::try_from(i).unwrap_or(0)],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perfil::pruebas::{base_con_perfil, bienvenida, gastar};

    fn cuenta(nombre: &str, moneda: &str) -> NuevaCuenta {
        NuevaCuenta {
            nombre: nombre.into(),
            moneda: moneda.into(),
            saldo_inicial_minor: 0,
            ..bienvenida().cuentas.remove(0)
        }
    }

    #[test]
    fn una_cuenta_con_movimientos_no_se_borra_ni_cambia_de_moneda() {
        let db = base_con_perfil();
        gastar(&db, 5_000);
        assert_eq!(borrar(&db, 1), Err(ScError::AccountInUse));
        assert_eq!(
            editar(&db, 1, &cuenta("Efectivo", "USD")),
            Err(ScError::AccountInUse)
        );
        // Lo demás sí se puede cambiar, y el movimiento sigue ahí.
        editar(&db, 1, &cuenta("Billetera", "COP")).unwrap();
        let n: i64 = db
            .conexion()
            .unwrap()
            .query_row("SELECT count(*) FROM transactions", [], |f| f.get(0))
            .unwrap();
        assert_eq!(n, 1);
    }

    #[test]
    fn la_cuenta_que_solo_recibio_una_transferencia_tampoco_se_borra() {
        let db = base_con_perfil();
        let ahorro = crear(&db, &cuenta("Ahorro", "COP")).unwrap();
        crate::movimientos::crear(
            &db,
            &crate::movimientos::NuevoMovimiento {
                cuenta: 1,
                tipo: "transfer".into(),
                monto_minor: 2_000,
                fecha: "2026-11-20".into(),
                descripcion: "Al ahorro".into(),
                comercio: None,
                categoria: None,
                bolsillo: None,
                contrapartida: Some(ahorro),
                cuotas: None,
                notas: None,
                pendiente: None,
            },
        )
        .unwrap();
        assert_eq!(borrar(&db, ahorro), Err(ScError::AccountInUse));
        let vacia = crear(&db, &cuenta("Vacía", "USD")).unwrap();
        editar(&db, vacia, &cuenta("Vacía", "EUR")).unwrap();
        borrar(&db, vacia).unwrap();
        assert_eq!(borrar(&db, vacia), Err(ScError::NotFound));
    }
}

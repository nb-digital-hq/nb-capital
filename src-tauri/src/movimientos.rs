//! Movimientos: ingresos, gastos, transferencias y ajustes de saldo.
//!
//! El dinero va siempre en unidades menores enteras (centavos) y en positivo: el
//! tipo dice si suma o resta. Un gasto con bolsillo descuenta también del
//! bolsillo (una fila en `pocket_movements` ligada al movimiento), y editarlo o
//! borrarlo mantiene ese descuento coherente en la misma transacción.

use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const TIPOS: [&str; 4] = ["income", "expense", "transfer", "adjustment"];
pub const ORIGENES: [&str; 6] = ["manual", "import", "receipt", "qr_dian", "voice", "hub"];
pub const MAX_MONTO: i64 = 100_000_000_000_000;

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoMovimiento {
    #[ts(type = "number")]
    pub cuenta: i64,
    pub tipo: String,
    /// Positivo, salvo en un ajuste (que puede restar).
    #[ts(type = "number")]
    pub monto_minor: i64,
    /// `AAAA-MM-DD`.
    pub fecha: String,
    pub descripcion: String,
    pub comercio: Option<String>,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    #[ts(type = "number | null")]
    pub bolsillo: Option<i64>,
    /// Cuenta destino de una transferencia.
    #[ts(type = "number | null")]
    pub contrapartida: Option<i64>,
    /// Cuotas de una compra con tarjeta (1 = de contado).
    pub cuotas: Option<u16>,
    pub notas: Option<String>,
    pub pendiente: Option<bool>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Movimiento {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub cuenta: i64,
    pub tipo: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub moneda: String,
    pub fecha: String,
    pub descripcion: String,
    pub comercio: Option<String>,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    #[ts(type = "number | null")]
    pub bolsillo: Option<i64>,
    #[ts(type = "number | null")]
    pub contrapartida: Option<i64>,
    pub cuotas: u16,
    pub origen: String,
    pub notas: Option<String>,
    pub pendiente: bool,
}

fn validar(conn: &Connection, m: &NuevoMovimiento) -> ScResult<()> {
    let positivo = m.tipo != "adjustment";
    if !TIPOS.contains(&m.tipo.as_str())
        || m.monto_minor.abs() > MAX_MONTO
        || (positivo && m.monto_minor <= 0)
        || m.monto_minor == 0
        || fechas::de_clave(&m.fecha).is_none()
        || m.descripcion.chars().count() > 200
        || m.notas.as_deref().is_some_and(|n| n.chars().count() > 2000)
        || m.cuotas.is_some_and(|c| !(1..=120).contains(&c))
        || (m.tipo == "transfer") != m.contrapartida.is_some()
        || m.contrapartida == Some(m.cuenta)
    {
        return Err(ScError::InvalidInput);
    }
    let origen = crate::cuentas::moneda_de(conn, m.cuenta)?;
    if let Some(c) = m.contrapartida {
        // Con un solo monto por fila, 100 dólares llegarían como 100 pesos.
        if crate::cuentas::moneda_de(conn, c)? != origen {
            return Err(ScError::CurrencyMismatch);
        }
    }
    Ok(())
}

/// `monto_minor` de `moneda` en la moneda de la cuenta que lo paga, con la tasa guardada.
///
/// # Errors
///
/// [`ScError::RateMissing`] si las monedas son distintas y no hay tasa: es mejor pedirla
/// que registrar otra cantidad.
pub fn en_moneda_de_cuenta(
    conn: &Connection,
    monto_minor: i64,
    moneda: &str,
    cuenta: i64,
) -> ScResult<i64> {
    let destino = crate::cuentas::moneda_de(conn, cuenta)?;
    crate::laboratorio::convertir(conn, monto_minor, moneda, &destino)?.ok_or(ScError::RateMissing)
}

fn limpiar(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|s| !s.is_empty())
}

/// Ajusta el bolsillo de un movimiento: borra su descuento y lo vuelve a poner si
/// es un gasto con bolsillo. Los bolsillos viven en la moneda principal, así que un
/// gasto en otra se descuenta convertido con la tasa guardada.
fn sincronizar_bolsillo(conn: &Connection, id: i64) -> ScResult<()> {
    conn.execute(
        "DELETE FROM pocket_movements WHERE transaction_id = ?1",
        [id],
    )
    .map_err(fallo)?;
    let gasto: Option<(i64, i64, String, String)> = conn
        .query_row(
            "SELECT pocket_id, amount_minor, currency, occurred_on FROM transactions
             WHERE id = ?1 AND kind = 'expense' AND pocket_id IS NOT NULL",
            [id],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .optional()
        .map_err(fallo)?;
    if let Some((bolsillo, monto, moneda, fecha)) = gasto {
        let base = crate::perfil::moneda(conn)?;
        let en_base = crate::laboratorio::convertir(conn, monto, &moneda, &base)?
            .ok_or(ScError::RateMissing)?;
        conn.execute(
            "INSERT INTO pocket_movements (pocket_id, amount_minor, occurred_on, reason, transaction_id)
             VALUES (?1, ?2, ?3, 'spend', ?4)",
            params![bolsillo, -en_base, fecha, id],
        )
        .map_err(fallo)?;
    }
    crate::bolsillos::recalcular(conn)
}

/// Inserta un movimiento ya validado contra la conexión dada.
pub fn insertar(
    conn: &Connection,
    m: &NuevoMovimiento,
    origen: &str,
    huella: Option<&str>,
    lote: Option<i64>,
) -> ScResult<i64> {
    validar(conn, m)?;
    if !ORIGENES.contains(&origen) {
        return Err(ScError::InvalidInput);
    }
    let moneda = crate::cuentas::moneda_de(conn, m.cuenta)?;
    conn.execute(
        "INSERT INTO transactions (account_id, kind, amount_minor, currency, occurred_on,
            description, merchant, category_id, pocket_id, counter_account_id, installments,
            source, fingerprint, import_batch_id, notes, pending)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            m.cuenta,
            m.tipo,
            m.monto_minor,
            moneda,
            m.fecha,
            m.descripcion.trim(),
            limpiar(m.comercio.as_deref()),
            m.categoria,
            m.bolsillo,
            m.contrapartida,
            m.cuotas.unwrap_or(1),
            origen,
            huella,
            lote,
            limpiar(m.notas.as_deref()),
            m.pendiente.unwrap_or(false)
        ],
    )
    .map_err(fallo)?;
    let id = conn.last_insert_rowid();
    sincronizar_bolsillo(conn, id)?;
    Ok(id)
}

pub fn crear(db: &BaseDeDatos, m: &NuevoMovimiento) -> ScResult<i64> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let id = insertar(&tx, m, "manual", None, None)?;
    tx.commit().map_err(fallo)?;
    Ok(id)
}

pub fn editar(db: &BaseDeDatos, id: i64, m: &NuevoMovimiento) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    validar(&tx, m)?;
    let moneda = crate::cuentas::moneda_de(&tx, m.cuenta)?;
    let n = tx
        .execute(
            "UPDATE transactions SET account_id = ?2, kind = ?3, amount_minor = ?4, currency = ?5,
                occurred_on = ?6, description = ?7, merchant = ?8, category_id = ?9,
                pocket_id = ?10, counter_account_id = ?11, installments = ?12, notes = ?13,
                pending = ?14
             WHERE id = ?1",
            params![
                id,
                m.cuenta,
                m.tipo,
                m.monto_minor,
                moneda,
                m.fecha,
                m.descripcion.trim(),
                limpiar(m.comercio.as_deref()),
                m.categoria,
                m.bolsillo,
                m.contrapartida,
                m.cuotas.unwrap_or(1),
                limpiar(m.notas.as_deref()),
                m.pendiente.unwrap_or(false)
            ],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    sincronizar_bolsillo(&tx, id)?;
    tx.commit().map_err(fallo)
}

pub fn borrar(db: &BaseDeDatos, ids: &[i64]) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    borrar_en(&tx, ids)?;
    tx.commit().map_err(fallo)
}

/// Borra movimientos dentro de una transacción ya abierta, con su descuento del bolsillo.
pub fn borrar_en(conn: &Connection, ids: &[i64]) -> ScResult<()> {
    crate::puentes_entrada::recordar_borradas(conn, ids)?;
    for id in ids {
        conn.execute(
            "DELETE FROM pocket_movements WHERE transaction_id = ?1",
            [id],
        )
        .map_err(fallo)?;
        conn.execute("DELETE FROM transactions WHERE id = ?1", [id])
            .map_err(fallo)?;
    }
    crate::bolsillos::recalcular(conn)
}

/// Cambia la categoría de varios movimientos a la vez. Una de gasto no llega a los ingresos
/// que hubiera en la selección, ni al revés.
pub fn recategorizar(db: &BaseDeDatos, ids: &[i64], categoria: Option<i64>) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    for id in ids {
        tx.execute(
            "UPDATE transactions SET category_id = ?2 WHERE id = ?1
               AND (?2 IS NULL OR kind = (SELECT kind FROM categories WHERE id = ?2))",
            params![id, categoria],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Filtro {
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    pub tipo: Option<String>,
    pub desde: Option<String>,
    pub hasta: Option<String>,
    pub texto: Option<String>,
    pub limite: Option<u32>,
    pub desplazamiento: Option<u32>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Pagina {
    pub filas: Vec<Movimiento>,
    pub total: u32,
}

pub fn listar(conn: &Connection, f: &Filtro) -> ScResult<Pagina> {
    let mut donde = vec!["1 = 1".to_owned()];
    let mut args: Vec<rusqlite::types::Value> = Vec::new();
    let mut arg = |v: rusqlite::types::Value| {
        args.push(v);
        format!("?{}", args.len())
    };
    if let Some(c) = f.cuenta {
        let a = arg(c.into());
        donde.push(format!("(account_id = {a} OR counter_account_id = {a})"));
    }
    if let Some(c) = f.categoria {
        donde.push(format!("category_id = {}", arg(c.into())));
    }
    if let Some(t) = f.tipo.as_deref().filter(|t| TIPOS.contains(t)) {
        donde.push(format!("kind = {}", arg(t.to_owned().into())));
    }
    if let Some(d) = f.desde.as_deref().filter(|d| fechas::de_clave(d).is_some()) {
        donde.push(format!("occurred_on >= {}", arg(d.to_owned().into())));
    }
    if let Some(h) = f.hasta.as_deref().filter(|d| fechas::de_clave(d).is_some()) {
        donde.push(format!("occurred_on <= {}", arg(h.to_owned().into())));
    }
    if let Some(t) = f.texto.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let patron = format!("%{}%", t.replace(['%', '_'], ""));
        let a = arg(patron.into());
        donde.push(format!(
            "(description LIKE {a} OR coalesce(merchant, '') LIKE {a} OR coalesce(notes, '') LIKE {a})"
        ));
    }
    let donde = donde.join(" AND ");
    let total: u32 = conn
        .query_row(
            &format!("SELECT count(*) FROM transactions WHERE {donde}"),
            params_from_iter(args.iter()),
            |r| r.get(0),
        )
        .map_err(fallo)?;
    let limite = f.limite.unwrap_or(100).clamp(1, 500);
    let sql = format!(
        "SELECT id, account_id, kind, amount_minor, currency, occurred_on, description, merchant,
                category_id, pocket_id, counter_account_id, installments, source, notes, pending
         FROM transactions WHERE {donde}
         ORDER BY occurred_on DESC, id DESC LIMIT {limite} OFFSET {}",
        f.desplazamiento.unwrap_or(0)
    );
    let mut st = conn.prepare(&sql).map_err(fallo)?;
    let filas = st
        .query_map(params_from_iter(args.iter()), de_fila)
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    Ok(Pagina { filas, total })
}

pub fn de_fila(r: &rusqlite::Row<'_>) -> rusqlite::Result<Movimiento> {
    Ok(Movimiento {
        id: r.get(0)?,
        cuenta: r.get(1)?,
        tipo: r.get(2)?,
        monto_minor: r.get(3)?,
        moneda: r.get(4)?,
        fecha: r.get(5)?,
        descripcion: r.get(6)?,
        comercio: r.get(7)?,
        categoria: r.get(8)?,
        bolsillo: r.get(9)?,
        contrapartida: r.get(10)?,
        cuotas: r.get(11)?,
        origen: r.get(12)?,
        notas: r.get(13)?,
        pendiente: r.get(14)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_transferencia_entre_monedas_se_rechaza_en_vez_de_inventar_dinero() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let mut c = crate::perfil::pruebas::bienvenida().cuentas.remove(0);
        c.nombre = "Dólares".into();
        c.moneda = "USD".into();
        let dolares = crate::cuentas::crear(&db, &c).unwrap();
        let m = NuevoMovimiento {
            cuenta: 1,
            tipo: "transfer".into(),
            monto_minor: 40_000,
            fecha: "2026-11-20".into(),
            descripcion: "Cambio".into(),
            comercio: None,
            categoria: None,
            bolsillo: None,
            contrapartida: Some(dolares),
            cuotas: None,
            notas: None,
            pendiente: None,
        };
        assert_eq!(crear(&db, &m), Err(ScError::CurrencyMismatch));
        let conn = db.conexion().unwrap();
        for c in crate::cuentas::listar(&conn, false).unwrap() {
            assert_eq!(c.saldo_minor, c.saldo_inicial_minor, "{}", c.nombre);
        }
    }
}

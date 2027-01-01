//! Divisor de gastos grupales: viajes, salidas y convivencia.
//!
//! Cada gasto lo paga un integrante y se reparte en partes iguales o en montos
//! exactos. El saldo de cada uno es lo pagado menos lo que le toca. La
//! simplificación reduce las deudas al mínimo de transferencias emparejando al
//! que más debe con al que más le deben.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Integrante {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub soy_yo: bool,
    #[ts(type = "number")]
    pub pagado_minor: i64,
    #[ts(type = "number")]
    pub le_toca_minor: i64,
    /// Positivo: le deben. Negativo: debe.
    #[ts(type = "number")]
    pub saldo_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct GastoGrupal {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub pagador: i64,
    pub descripcion: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub fecha: String,
    pub modo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Transferencia {
    #[ts(type = "number")]
    pub de: i64,
    #[ts(type = "number")]
    pub para: i64,
    #[ts(type = "number")]
    pub monto_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Grupo {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub moneda: String,
    pub tipo: String,
    pub cerrado: Option<String>,
    #[ts(type = "number")]
    pub total_minor: i64,
    pub integrantes: Vec<Integrante>,
    pub gastos: Vec<GastoGrupal>,
    pub transferencias: Vec<Transferencia>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoGrupo {
    pub nombre: String,
    pub moneda: String,
    /// `trip`, `outing` o `home`.
    pub tipo: String,
    /// Nombres de los demás; «yo» se añade solo.
    pub integrantes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoGastoGrupal {
    #[ts(type = "number")]
    pub grupo: i64,
    #[ts(type = "number")]
    pub pagador: i64,
    pub descripcion: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub fecha: String,
    /// Vacío: partes iguales entre todos. Si no, `(integrante, monto)` exactos.
    #[ts(type = "Array<[number, number]>")]
    pub partes: Vec<(i64, i64)>,
    /// Integrantes entre quienes se reparte en partes iguales (vacío = todos).
    #[ts(type = "Array<number>")]
    pub entre: Vec<i64>,
}

/// Reparte `monto` en `n` partes iguales; las primeras absorben el residuo. Pura.
#[must_use]
pub fn partes_iguales(monto: i64, n: usize) -> Vec<i64> {
    let n = i64::try_from(n.max(1)).unwrap_or(1);
    let base = monto / n;
    let resto = monto - base * n;
    (0..n).map(|i| base + i64::from(i < resto)).collect()
}

/// El mínimo de transferencias para saldar `(integrante, saldo)`. Pura.
#[must_use]
pub fn simplificar(saldos: &[(i64, i64)]) -> Vec<Transferencia> {
    let mut deben: Vec<(i64, i64)> = saldos
        .iter()
        .filter(|s| s.1 < 0)
        .map(|s| (s.0, -s.1))
        .collect();
    let mut les_deben: Vec<(i64, i64)> = saldos.iter().filter(|s| s.1 > 0).copied().collect();
    let mut v = Vec::new();
    loop {
        deben.sort_by_key(|x| std::cmp::Reverse(x.1));
        les_deben.sort_by_key(|x| std::cmp::Reverse(x.1));
        let (Some(d), Some(a)) = (deben.first_mut(), les_deben.first_mut()) else {
            break;
        };
        let x = d.1.min(a.1);
        if x <= 0 {
            break;
        }
        v.push(Transferencia {
            de: d.0,
            para: a.0,
            monto_minor: x,
        });
        d.1 -= x;
        a.1 -= x;
        deben.retain(|x| x.1 > 0);
        les_deben.retain(|x| x.1 > 0);
    }
    v
}

pub fn crear(db: &BaseDeDatos, g: &NuevoGrupo, yo: &str) -> ScResult<i64> {
    if g.nombre.trim().is_empty()
        || g.nombre.chars().count() > 60
        || !crate::perfil::moneda_valida(&g.moneda)
        || !matches!(g.tipo.as_str(), "trip" | "outing" | "home")
        || g.integrantes.is_empty()
        || g.integrantes.len() > 50
        || g.integrantes
            .iter()
            .any(|n| n.trim().is_empty() || n.chars().count() > 40)
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO split_groups (name, currency, kind) VALUES (?1, ?2, ?3)",
        params![g.nombre.trim(), g.moneda, g.tipo],
    )
    .map_err(fallo)?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO split_members (group_id, name, is_me) VALUES (?1, ?2, 1)",
        params![id, yo],
    )
    .map_err(fallo)?;
    for n in &g.integrantes {
        tx.execute(
            "INSERT INTO split_members (group_id, name) VALUES (?1, ?2)",
            params![id, n.trim()],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)?;
    Ok(id)
}

pub fn agregar_integrante(db: &BaseDeDatos, grupo: i64, nombre: &str) -> ScResult<i64> {
    if nombre.trim().is_empty() || nombre.chars().count() > 40 {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO split_members (group_id, name) VALUES (?1, ?2)",
        params![grupo, nombre.trim()],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn cerrar(db: &BaseDeDatos, id: i64, cerrar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE split_groups SET closed_at = CASE WHEN ?2 THEN ?3 ELSE NULL END WHERE id = ?1",
        params![id, cerrar, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM split_groups WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn gastar(db: &BaseDeDatos, g: &NuevoGastoGrupal) -> ScResult<i64> {
    if g.descripcion.trim().is_empty()
        || g.descripcion.chars().count() > 120
        || g.monto_minor <= 0
        || g.monto_minor > crate::movimientos::MAX_MONTO
        || fechas::de_clave(&g.fecha).is_none()
        || (!g.partes.is_empty() && g.partes.iter().map(|p| p.1).sum::<i64>() != g.monto_minor)
        || g.partes.iter().any(|p| p.1 < 0)
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let miembros: Vec<i64> = {
        let mut st = tx
            .prepare("SELECT id FROM split_members WHERE group_id = ?1 ORDER BY id")
            .map_err(fallo)?;
        let v = st
            .query_map([g.grupo], |f| f.get(0))
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
        v
    };
    let es_de = |m: &i64| miembros.contains(m);
    if !es_de(&g.pagador)
        || g.partes.iter().any(|p| !es_de(&p.0))
        || g.entre.iter().any(|m| !es_de(m))
    {
        return Err(ScError::InvalidInput);
    }
    tx.execute(
        "INSERT INTO split_expenses (group_id, payer_id, description, amount_minor, occurred_on, split_mode)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            g.grupo,
            g.pagador,
            g.descripcion.trim(),
            g.monto_minor,
            g.fecha,
            if g.partes.is_empty() { "equal" } else { "exact" }
        ],
    )
    .map_err(fallo)?;
    let gasto = tx.last_insert_rowid();
    let partes: Vec<(i64, i64)> = if g.partes.is_empty() {
        let entre = if g.entre.is_empty() {
            miembros.clone()
        } else {
            g.entre.clone()
        };
        entre
            .iter()
            .copied()
            .zip(partes_iguales(g.monto_minor, entre.len()))
            .collect()
    } else {
        g.partes.clone()
    };
    for (m, x) in partes {
        tx.execute(
            "INSERT INTO split_shares (expense_id, member_id, share_minor) VALUES (?1, ?2, ?3)",
            params![gasto, m, x],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)?;
    Ok(gasto)
}

pub fn borrar_gasto(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM split_expenses WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Grupo>> {
    let mut st = conn
        .prepare("SELECT id, name, currency, kind, closed_at FROM split_groups ORDER BY closed_at IS NOT NULL, id DESC")
        .map_err(fallo)?;
    let grupos: Vec<(i64, String, String, String, Option<String>)> = st
        .query_map([], |f| {
            Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?, f.get(4)?))
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    grupos
        .into_iter()
        .map(|(id, nombre, moneda, tipo, cerrado)| {
            let mut st = conn
                .prepare(
                    "SELECT m.id, m.name, m.is_me,
                        coalesce((SELECT sum(amount_minor) FROM split_expenses e WHERE e.payer_id = m.id), 0),
                        coalesce((SELECT sum(share_minor) FROM split_shares s WHERE s.member_id = m.id), 0)
                     FROM split_members m WHERE m.group_id = ?1 ORDER BY m.is_me DESC, m.id",
                )
                .map_err(fallo)?;
            let integrantes: Vec<Integrante> = st
                .query_map([id], |f| {
                    let pagado: i64 = f.get(3)?;
                    let toca: i64 = f.get(4)?;
                    Ok(Integrante {
                        id: f.get(0)?,
                        nombre: f.get(1)?,
                        soy_yo: f.get(2)?,
                        pagado_minor: pagado,
                        le_toca_minor: toca,
                        saldo_minor: pagado - toca,
                    })
                })
                .map_err(fallo)?
                .collect::<Result<_, _>>()
                .map_err(fallo)?;
            let mut st = conn
                .prepare("SELECT id, payer_id, description, amount_minor, occurred_on, split_mode FROM split_expenses WHERE group_id = ?1 ORDER BY occurred_on DESC, id DESC")
                .map_err(fallo)?;
            let gastos: Vec<GastoGrupal> = st
                .query_map([id], |f| {
                    Ok(GastoGrupal {
                        id: f.get(0)?,
                        pagador: f.get(1)?,
                        descripcion: f.get(2)?,
                        monto_minor: f.get(3)?,
                        fecha: f.get(4)?,
                        modo: f.get(5)?,
                    })
                })
                .map_err(fallo)?
                .collect::<Result<_, _>>()
                .map_err(fallo)?;
            let saldos: Vec<(i64, i64)> = integrantes.iter().map(|i| (i.id, i.saldo_minor)).collect();
            Ok(Grupo {
                id,
                nombre,
                moneda,
                tipo,
                cerrado,
                total_minor: gastos.iter().map(|g| g.monto_minor).sum(),
                transferencias: simplificar(&saldos),
                integrantes,
                gastos,
            })
        })
        .collect()
}

/// Resumen en texto plano para compartir.
#[must_use]
pub fn resumen(g: &Grupo) -> String {
    use crate::idioma::t;
    let nombre = |id: i64| {
        g.integrantes
            .iter()
            .find(|i| i.id == id)
            .map_or("?", |i| i.nombre.as_str())
    };
    let mut s = format!(
        "{} · {} {}\n",
        g.nombre,
        crate::dinero::formatear(g.total_minor, &g.moneda),
        t("en total", "in total", "no total")
    );
    for i in &g.integrantes {
        s.push_str(&format!(
            "- {}: {} {}, {} {}\n",
            i.nombre,
            t("pagó", "paid", "pagou"),
            crate::dinero::formatear(i.pagado_minor, &g.moneda),
            t("le toca", "share", "cabe"),
            crate::dinero::formatear(i.le_toca_minor, &g.moneda)
        ));
    }
    if !g.transferencias.is_empty() {
        s.push_str(t(
            "Para quedar a paz y salvo:\n",
            "To settle up:\n",
            "Para acertar as contas:\n",
        ));
        for x in &g.transferencias {
            s.push_str(&format!(
                "- {} → {}: {}\n",
                nombre(x.de),
                nombre(x.para),
                crate::dinero::formatear(x.monto_minor, &g.moneda)
            ));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partes_iguales_reparte_el_residuo() {
        assert_eq!(partes_iguales(100, 3), vec![34, 33, 33]);
    }

    #[test]
    fn simplificar_usa_el_minimo_de_transferencias() {
        // A pagó 300 de 300 entre tres: B y C le deben 100 cada uno.
        let t = simplificar(&[(1, 200), (2, -100), (3, -100)]);
        assert_eq!(t.len(), 2);
        assert!(t.iter().all(|x| x.para == 1 && x.monto_minor == 100));
        let t = simplificar(&[(1, 50), (2, -50), (3, 0)]);
        assert_eq!(
            t,
            vec![Transferencia {
                de: 2,
                para: 1,
                monto_minor: 50
            }]
        );
    }
}

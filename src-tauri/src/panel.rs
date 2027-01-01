//! El panel ejecutivo, el análisis forense y el Wrapped.
//!
//! Panel: patrimonio neto, flujo del mes, gasto por categoría, bolsillos y lo que
//! vence. Forense: fugas invisibles (gastos pequeños y frecuentes que suman
//! mucho), cobros duplicados (mismo monto y comercio en pocos días) e inflación
//! personal (cuánto subió lo que de verdad compras, por categoría y por precio
//! por unidad del supermercado). Wrapped: el resumen de un año, siempre
//! disponible, no solo en diciembre.

use std::collections::BTreeMap;

use rusqlite::{params, Connection};
use serde::Serialize;
use ts_rs::TS;

use crate::db::fallo;
use crate::error::ScResult;
use crate::fechas;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PorCategoria {
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    pub nombre: String,
    pub icono: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Mes {
    /// `AAAA-MM`.
    pub mes: String,
    #[ts(type = "number")]
    pub ingresos_minor: i64,
    #[ts(type = "number")]
    pub gastos_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    pub moneda: String,
    #[ts(type = "number")]
    pub activos_minor: i64,
    #[ts(type = "number")]
    pub pasivos_minor: i64,
    #[ts(type = "number")]
    pub patrimonio_minor: i64,
    /// Montos en otras monedas que no se pudieron convertir por falta de tasa.
    pub monedas_sin_tasa: Vec<String>,
    #[ts(type = "number")]
    pub ingresos_mes_minor: i64,
    #[ts(type = "number")]
    pub gastos_mes_minor: i64,
    #[ts(type = "number")]
    pub por_asignar_minor: i64,
    /// Meses de gastos que cubre el colchón de emergencia.
    pub meses_de_colchon: f64,
    pub por_categoria: Vec<PorCategoria>,
    pub ultimos_meses: Vec<Mes>,
    pub vencimientos: Vec<crate::agenda::Vencimiento>,
    pub hallazgos: Vec<Hallazgo>,
}

/// Suma un monto en la moneda principal; si no hay tasa, apunta la moneda.
fn en_base(
    conn: &Connection,
    monto: i64,
    moneda: &str,
    base: &str,
    sin_tasa: &mut Vec<String>,
) -> ScResult<i64> {
    Ok(
        match crate::laboratorio::convertir(conn, monto, moneda, base)? {
            Some(x) => x,
            None => {
                if !sin_tasa.iter().any(|m| m == moneda) {
                    sin_tasa.push(moneda.to_owned());
                }
                0
            }
        },
    )
}

pub fn panel(conn: &Connection) -> ScResult<Panel> {
    let perfil = crate::perfil::exigir(conn)?;
    let base = perfil.moneda.clone();
    let hoy = fechas::hoy();
    let mes = fechas::clave(hoy)[..7].to_owned();
    let mut sin_tasa = Vec::new();
    let (mut activos, mut pasivos) = (0i64, 0i64);
    for c in crate::cuentas::listar(conn, false)?
        .into_iter()
        .filter(|c| c.en_patrimonio)
    {
        let x = en_base(conn, c.saldo_minor, &c.moneda, &base, &mut sin_tasa)?;
        if x >= 0 {
            activos += x;
        } else {
            pasivos -= x;
        }
    }
    // Una deuda solo se salta si ya la cuenta el saldo de su tarjeta. Ligada a cualquier
    // otra cuenta (la de nómina, desde la que se paga) sigue siendo dinero que se debe.
    let tarjetas: Vec<i64> = crate::cuentas::listar(conn, true)?
        .into_iter()
        .filter(|c| c.tipo == "credit_card")
        .map(|c| c.id)
        .collect();
    for d in crate::deudas::listar(conn)?
        .into_iter()
        .filter(|d| d.cerrada.is_none() && d.cuenta.is_none_or(|c| !tarjetas.contains(&c)))
    {
        pasivos += en_base(conn, d.saldo_minor, &d.moneda, &base, &mut sin_tasa)?;
    }
    for c in crate::productos::cdts(conn)?
        .into_iter()
        .filter(|c| c.cerrado.is_none())
    {
        activos += en_base(conn, c.capital_minor, &c.moneda, &base, &mut sin_tasa)?;
    }
    for a in crate::activos::listar(conn)? {
        activos += en_base(conn, a.valor_minor, &a.moneda, &base, &mut sin_tasa)?;
    }
    for i in crate::inversiones::listar(conn)? {
        let v = i.valor_actual_minor.unwrap_or(i.posicion.costo_total_minor);
        activos += en_base(conn, v, &i.moneda, &base, &mut sin_tasa)?;
    }
    for a in crate::cuaderno::acuerdos(conn, None)?
        .into_iter()
        .filter(|a| a.cerrado.is_none())
    {
        activos += en_base(
            conn,
            a.a_cobrar_minor - a.pagado_minor,
            &a.moneda,
            &base,
            &mut sin_tasa,
        )?;
    }

    let meses = ultimos_meses(conn, &base, 12)?;
    let (ingresos_mes, gastos_mes) = meses
        .iter()
        .find(|m| m.mes == mes)
        .map_or((0, 0), |m| (m.ingresos_minor, m.gastos_minor));
    let gasto_medio = {
        let previos: Vec<&Mes> = meses
            .iter()
            .filter(|m| m.mes != mes)
            .rev()
            .take(3)
            .collect();
        if previos.is_empty() {
            0
        } else {
            previos.iter().map(|m| m.gastos_minor).sum::<i64>() / previos.len() as i64
        }
    };
    let emergencia: i64 = conn
        .query_row("SELECT coalesce(sum(balance_minor), 0) FROM pockets WHERE archived = 0 AND kind = 'emergency'", [], |f| f.get(0))
        .map_err(fallo)?;

    Ok(Panel {
        activos_minor: activos,
        pasivos_minor: pasivos,
        patrimonio_minor: activos - pasivos,
        monedas_sin_tasa: sin_tasa,
        ingresos_mes_minor: ingresos_mes,
        gastos_mes_minor: gastos_mes,
        por_asignar_minor: crate::bolsillos::por_asignar(conn)?,
        meses_de_colchon: if gasto_medio > 0 {
            emergencia as f64 / gasto_medio as f64
        } else {
            0.0
        },
        por_categoria: por_categoria(conn, &base, &format!("{mes}-01"), &format!("{mes}-31"))?,
        ultimos_meses: meses,
        vencimientos: crate::agenda::proximos(conn, hoy, 14)?,
        hallazgos: hallazgos(conn)?,
        moneda: base,
    })
}

/// El gasto de un periodo por categoría. Sin lo pendiente, como el saldo de las cuentas y
/// el total del mes: las partes tienen que sumar el todo.
pub fn por_categoria(
    conn: &Connection,
    moneda: &str,
    desde: &str,
    hasta: &str,
) -> ScResult<Vec<PorCategoria>> {
    let mut st = conn
        .prepare(
            "SELECT t.category_id, coalesce(c.name, ''), coalesce(c.icon, 'otros'), sum(t.amount_minor)
             FROM transactions t LEFT JOIN categories c ON c.id = t.category_id
             WHERE t.kind = 'expense' AND t.currency = ?1 AND t.occurred_on BETWEEN ?2 AND ?3
               AND t.pending = 0
             GROUP BY t.category_id ORDER BY 4 DESC",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map(params![moneda, desde, hasta], |f| {
            Ok(PorCategoria {
                categoria: f.get(0)?,
                nombre: f.get(1)?,
                icono: f.get(2)?,
                monto_minor: f.get(3)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

/// Los últimos `n` meses completos, contando el actual. Lo fechado en un mes que aún no
/// llega no cuenta: un cobro adelantado no es de este mes.
pub fn ultimos_meses(conn: &Connection, moneda: &str, n: u32) -> ScResult<Vec<Mes>> {
    let hoy = fechas::hoy();
    let desde = hoy
        .checked_sub_months(chrono::Months::new(n.saturating_sub(1)))
        .unwrap_or(hoy);
    por_mes(
        conn,
        moneda,
        &format!("{}-01", &fechas::clave(desde)[..7]),
        &format!("{}-31", &fechas::clave(hoy)[..7]),
    )
}

fn por_mes(conn: &Connection, moneda: &str, desde: &str, hasta: &str) -> ScResult<Vec<Mes>> {
    let mut st = conn
        .prepare(
            "SELECT substr(occurred_on, 1, 7),
                coalesce(sum(CASE kind WHEN 'income' THEN amount_minor END), 0),
                coalesce(sum(CASE kind WHEN 'expense' THEN amount_minor END), 0)
             FROM transactions
             WHERE currency = ?1 AND occurred_on BETWEEN ?2 AND ?3 AND pending = 0
             GROUP BY 1 ORDER BY 1",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map(params![moneda, desde, hasta], |f| {
            Ok(Mes {
                mes: f.get(0)?,
                ingresos_minor: f.get(1)?,
                gastos_minor: f.get(2)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

// --- Forense ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "tipo"
)]
pub enum Hallazgo {
    /// Gastos pequeños y frecuentes del mismo comercio que suman mucho al año.
    Fuga {
        comercio: String,
        veces: u32,
        #[ts(type = "number")]
        anual_minor: i64,
        moneda: String,
    },
    /// Dos cargos iguales del mismo comercio en pocos días.
    Duplicado {
        #[ts(type = "Array<number>")]
        movimientos: Vec<i64>,
        comercio: String,
        #[ts(type = "number")]
        monto_minor: i64,
        moneda: String,
        fecha: String,
    },
    /// Una categoría cuyo gasto mensual medio subió frente al año anterior.
    Inflacion {
        categoria: String,
        variacion_bp: i32,
    },
}

pub fn hallazgos(conn: &Connection) -> ScResult<Vec<Hallazgo>> {
    let hoy = fechas::hoy();
    let hace90 = fechas::clave(fechas::mas_dias(hoy, -90));
    let mut v = Vec::new();

    // Fugas: ≥ 6 veces en 90 días, cada una por debajo de 1/50 del gasto medio mensual en
    // esa misma moneda (150 = 3 meses × 50).
    let mut st = conn
        .prepare(
            "WITH total AS (SELECT currency, max(sum(amount_minor) / 150, 1) AS umbral
                 FROM transactions WHERE kind = 'expense' AND occurred_on >= ?1 GROUP BY currency)
             SELECT max(coalesce(t.merchant, t.description)), count(*), sum(t.amount_minor), t.currency
             FROM transactions t JOIN total ON total.currency = t.currency
             WHERE t.kind = 'expense' AND t.occurred_on >= ?1 AND t.amount_minor <= total.umbral
               AND lower(trim(coalesce(t.merchant, t.description))) <> ''
             GROUP BY lower(trim(coalesce(t.merchant, t.description))), t.currency
             HAVING count(*) >= 6 ORDER BY 3 DESC LIMIT 5",
        )
        .map_err(fallo)?;
    let fugas = st
        .query_map(params![hace90], |f| {
            let suma: i64 = f.get(2)?;
            Ok(Hallazgo::Fuga {
                comercio: f.get(0)?,
                veces: f.get(1)?,
                anual_minor: suma * 365 / 90,
                moneda: f.get(3)?,
            })
        })
        .map_err(fallo)?;
    for x in fugas {
        v.push(x.map_err(fallo)?);
    }

    // Duplicados: mismo monto, comercio y cuenta en ≤ 3 días.
    let mut st = conn
        .prepare(
            "SELECT a.id, b.id, coalesce(a.merchant, a.description), a.amount_minor, a.currency, b.occurred_on,
                a.occurred_on, coalesce(b.merchant, b.description)
             FROM transactions a JOIN transactions b
               ON b.id > a.id AND b.account_id = a.account_id AND b.amount_minor = a.amount_minor
              AND b.kind = 'expense' AND a.kind = 'expense'
              AND lower(coalesce(b.merchant, b.description)) = lower(coalesce(a.merchant, a.description))
              AND julianday(b.occurred_on) - julianday(a.occurred_on) BETWEEN 0 AND 3
             WHERE a.occurred_on >= ?1 ORDER BY b.occurred_on DESC LIMIT 200",
        )
        .map_err(fallo)?;
    let dups = st
        .query_map([&hace90], |f| {
            let (monto_minor, moneda, fecha): (i64, String, String) =
                (f.get(3)?, f.get(4)?, f.get(5)?);
            let huella = crate::cierre::huella_repetido(
                &f.get::<_, String>(7)?,
                monto_minor,
                &moneda,
                &f.get::<_, String>(6)?,
                &fecha,
            );
            let hallazgo = Hallazgo::Duplicado {
                movimientos: vec![f.get(0)?, f.get(1)?],
                comercio: f.get(2)?,
                monto_minor,
                moneda,
                fecha,
            };
            Ok((huella, hallazgo))
        })
        .map_err(fallo)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(fallo)?;
    // Los que la persona ya dio por buenos en el cierre del mes no vuelven a salir.
    let vistos = crate::cierre::revisados(conn)?;
    v.extend(
        dups.into_iter()
            .filter(|(huella, _)| !vistos.contains(huella))
            .map(|(_, h)| h)
            .take(10),
    );

    for (categoria, bp) in inflacion_por_categoria(conn)? {
        if bp >= 1_000 {
            v.push(Hallazgo::Inflacion {
                categoria,
                variacion_bp: bp,
            });
        }
    }
    Ok(v)
}

/// Variación del gasto mensual medio por categoría: últimos 3 meses frente a los
/// mismos 3 meses del año anterior (bp), en la moneda principal. Solo si entonces ya se
/// llevaba la cuenta: contra un periodo a medio registrar, cualquier gasto parece dispararse.
pub fn inflacion_por_categoria(conn: &Connection) -> ScResult<Vec<(String, i32)>> {
    let hoy = fechas::hoy();
    let r = |dias: i64| fechas::clave(fechas::mas_dias(hoy, dias));
    let primero: Option<String> = conn
        .query_row("SELECT min(occurred_on) FROM transactions", [], |f| {
            f.get(0)
        })
        .map_err(fallo)?;
    if primero.is_none_or(|p| p > r(-440)) {
        return Ok(Vec::new());
    }
    let mut st = conn
        .prepare(
            "SELECT c.name,
                coalesce(sum(CASE WHEN t.occurred_on >= ?1 THEN t.amount_minor END), 0),
                coalesce(sum(CASE WHEN t.occurred_on BETWEEN ?2 AND ?3 THEN t.amount_minor END), 0)
             FROM transactions t JOIN categories c ON c.id = t.category_id
             WHERE t.kind = 'expense' AND t.occurred_on >= ?2 AND t.currency = ?4
             GROUP BY c.id",
        )
        .map_err(fallo)?;
    let moneda = crate::perfil::moneda(conn)?;
    let filas = st
        .query_map(params![r(-90), r(-455), r(-365), moneda], |f| {
            Ok((
                f.get::<_, String>(0)?,
                f.get::<_, i64>(1)?,
                f.get::<_, i64>(2)?,
            ))
        })
        .map_err(fallo)?;
    let mut v = Vec::new();
    for x in filas {
        let (n, ahora, antes) = x.map_err(fallo)?;
        if antes > 0 && ahora > 0 {
            v.push((
                n,
                i32::try_from((ahora - antes) * 10_000 / antes).unwrap_or(i32::MAX),
            ));
        }
    }
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    Ok(v)
}

// --- Wrapped ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Wrapped {
    pub ano: i32,
    pub moneda: String,
    #[ts(type = "number")]
    pub ingresos_minor: i64,
    #[ts(type = "number")]
    pub gastos_minor: i64,
    /// Tasa de ahorro (bp).
    pub ahorro_bp: i32,
    pub movimientos: u32,
    pub top_categorias: Vec<PorCategoria>,
    pub top_comercios: Vec<(String, u32)>,
    pub mes_mas_caro: Option<String>,
    pub mes_mas_ahorrador: Option<String>,
    pub metas_logradas: u32,
    pub deudas_liquidadas: u32,
    #[ts(type = "number")]
    pub intereses_pagados_minor: i64,
    #[ts(type = "number")]
    pub suscripciones_anuales_minor: i64,
    pub dia_favorito_para_gastar: Option<u8>,
}

pub fn wrapped(conn: &Connection, ano: i32) -> ScResult<Wrapped> {
    let moneda = crate::perfil::moneda(conn)?;
    let (desde, hasta) = (format!("{ano}-01-01"), format!("{ano}-12-31"));
    let (ingresos, gastos, n): (i64, i64, u32) = conn
        .query_row(
            "SELECT coalesce(sum(CASE kind WHEN 'income' THEN amount_minor END), 0),
                    coalesce(sum(CASE kind WHEN 'expense' THEN amount_minor END), 0), count(*)
             FROM transactions
             WHERE currency = ?1 AND occurred_on BETWEEN ?2 AND ?3 AND pending = 0",
            params![moneda, desde, hasta],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .map_err(fallo)?;
    let meses: BTreeMap<String, (i64, i64)> = por_mes(conn, &moneda, &desde, &hasta)?
        .into_iter()
        .map(|m| (m.mes, (m.ingresos_minor, m.gastos_minor)))
        .collect();
    let mut top = por_categoria(conn, &moneda, &desde, &hasta)?;
    top.truncate(5);
    let mut st = conn
        .prepare(
            "SELECT max(merchant), count(*) FROM transactions
             WHERE kind = 'expense' AND merchant IS NOT NULL AND occurred_on BETWEEN ?1 AND ?2
             GROUP BY lower(merchant) ORDER BY 2 DESC LIMIT 5",
        )
        .map_err(fallo)?;
    let comercios = st
        .query_map(params![desde, hasta], |f| Ok((f.get(0)?, f.get(1)?)))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let contar = |sql: &str| -> ScResult<u32> {
        conn.query_row(sql, params![desde, hasta], |f| f.get(0))
            .map_err(fallo)
    };
    let dia: Option<u8> = conn
        .query_row(
            "SELECT CAST(strftime('%w', occurred_on) AS INTEGER) FROM transactions
             WHERE kind = 'expense' AND occurred_on BETWEEN ?1 AND ?2 AND currency = ?3
             GROUP BY 1 ORDER BY sum(amount_minor) DESC LIMIT 1",
            params![desde, hasta, moneda],
            |f| f.get(0),
        )
        .ok();
    Ok(Wrapped {
        ano,
        ingresos_minor: ingresos,
        gastos_minor: gastos,
        ahorro_bp: if ingresos > 0 {
            i32::try_from((ingresos - gastos) * 10_000 / ingresos).unwrap_or(0)
        } else {
            0
        },
        movimientos: n,
        top_categorias: top,
        top_comercios: comercios,
        mes_mas_caro: meses
            .iter()
            .max_by_key(|(_, v)| v.1)
            .map(|(k, _)| k.clone()),
        mes_mas_ahorrador: meses
            .iter()
            .max_by_key(|(_, v)| v.0 - v.1)
            .map(|(k, _)| k.clone()),
        metas_logradas: contar(
            "SELECT count(*) FROM goals WHERE substr(achieved_at, 1, 10) BETWEEN ?1 AND ?2",
        )?,
        deudas_liquidadas: contar(
            "SELECT count(*) FROM debts WHERE substr(closed_at, 1, 10) BETWEEN ?1 AND ?2",
        )?,
        intereses_pagados_minor: conn
            .query_row(
                "SELECT coalesce(sum(p.interest_minor), 0) FROM debt_payments p
                 JOIN debts d ON d.id = p.debt_id
                 WHERE p.paid_on BETWEEN ?1 AND ?2 AND d.currency = ?3",
                params![desde, hasta, moneda],
                |f| f.get(0),
            )
            .map_err(fallo)?,
        suscripciones_anuales_minor: crate::suscripciones::listar(conn)?
            .iter()
            .filter(|s| s.cancelada.is_none())
            .filter_map(|s| s.anual_base_minor)
            .sum(),
        dia_favorito_para_gastar: dia,
        moneda,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_panel_suma_patrimonio_y_detecta_un_duplicado() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::gastar(&db, 30_000);
        crate::perfil::pruebas::gastar(&db, 30_000);
        let conn = db.conexion().unwrap();
        let p = panel(&conn).unwrap();
        assert_eq!(p.patrimonio_minor, 10_000_000 - 60_000);
        assert!(p
            .hallazgos
            .iter()
            .any(|h| matches!(h, Hallazgo::Duplicado { .. })));
        let w = wrapped(&conn, 2026).unwrap();
        assert_eq!(w.gastos_minor, 60_000);
        assert_eq!(w.movimientos, 2);
    }

    #[test]
    fn una_deuda_ligada_a_la_cuenta_desde_la_que_se_paga_sigue_restando() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let conn = db.conexion().unwrap();
        let cuenta: i64 = conn
            .query_row("SELECT min(id) FROM accounts", [], |f| f.get(0))
            .unwrap();
        let antes = panel(&conn).unwrap();
        conn.execute(
            "INSERT INTO debts (name, kind, principal_minor, balance_minor, currency,
                annual_rate_bp, min_payment_minor, started_on, account_id)
             VALUES ('Carro', 'personal', 900000, 800000, 'COP', 1200, 10000, '2026-01-01', ?1)",
            [cuenta],
        )
        .unwrap();
        let con = panel(&conn).unwrap();
        assert_eq!(con.pasivos_minor, antes.pasivos_minor + 800_000);
        // Si la cuenta es la propia tarjeta, su saldo ya la cuenta: no se resta dos veces.
        conn.execute(
            "UPDATE accounts SET kind = 'credit_card' WHERE id = ?1",
            [cuenta],
        )
        .unwrap();
        assert_eq!(panel(&conn).unwrap().pasivos_minor, antes.pasivos_minor);
    }

    #[test]
    fn un_gasto_fechado_el_mes_que_viene_no_borra_el_mes_actual() {
        let db = crate::perfil::pruebas::base_con_perfil(); // Hoy es 2026-11-20.
        let id = crate::perfil::pruebas::gastar(&db, 30_000);
        let adelantado = crate::perfil::pruebas::gastar(&db, 50_000);
        let pendiente = crate::perfil::pruebas::gastar(&db, 7_000);
        let viejo = crate::perfil::pruebas::gastar(&db, 9_000);
        let conn = db.conexion().unwrap();
        let fijar = |id: i64, fecha: &str, pendiente: bool| {
            conn.execute(
                "UPDATE transactions SET occurred_on = ?2, pending = ?3 WHERE id = ?1",
                params![id, fecha, pendiente],
            )
            .unwrap();
        };
        fijar(id, "2026-11-28", false); // Más tarde este mismo mes.
        fijar(adelantado, "2026-12-05", false);
        fijar(pendiente, "2026-11-10", true);
        fijar(viejo, "2025-11-25", false); // Fuera de los doce meses.
        let p = panel(&conn).unwrap();
        assert_eq!(p.gastos_mes_minor, 30_000);
        assert_eq!(
            p.ultimos_meses
                .iter()
                .map(|m| m.mes.as_str())
                .collect::<Vec<_>>(),
            vec!["2026-11"]
        );
        // Las categorías suman lo mismo que el mes.
        assert_eq!(
            p.por_categoria.iter().map(|c| c.monto_minor).sum::<i64>(),
            p.gastos_mes_minor
        );
        // Un resumen de un año viejo también encuentra su mes.
        assert_eq!(
            wrapped(&conn, 2025).unwrap().mes_mas_caro.as_deref(),
            Some("2025-11")
        );
    }

    #[test]
    fn la_inflacion_personal_compara_con_el_mismo_periodo_del_ano_anterior() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let conn = db.conexion().unwrap();
        let cuenta: i64 = conn
            .query_row("SELECT min(id) FROM accounts", [], |f| f.get(0))
            .unwrap();
        let mercado: i64 = conn
            .query_row(
                "SELECT id FROM categories WHERE system_key = 'groceries'",
                [],
                |f| f.get(0),
            )
            .unwrap();
        drop(conn);
        let hoy = fechas::hoy();
        let anotar = |hace: i64, monto: i64| {
            crate::movimientos::crear(
                &db,
                &crate::movimientos::NuevoMovimiento {
                    cuenta,
                    tipo: "expense".into(),
                    monto_minor: monto,
                    fecha: fechas::clave(fechas::mas_dias(hoy, -hace)),
                    descripcion: "Mercado".into(),
                    comercio: None,
                    categoria: Some(mercado),
                    bolsillo: None,
                    contrapartida: None,
                    cuotas: None,
                    notas: None,
                    pendiente: None,
                },
            )
            .unwrap();
        };
        anotar(400, 100_000);
        anotar(30, 112_000);
        // Con la cuenta empezada a mitad de aquel periodo no hay con qué comparar.
        assert!(inflacion_por_categoria(&db.conexion().unwrap())
            .unwrap()
            .is_empty());
        anotar(500, 1_000);
        let conn = db.conexion().unwrap();
        let v = inflacion_por_categoria(&conn).unwrap();
        // 100.000 → 112.000 es un 12 % más (1.200 bp).
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].1, 1_200);
    }
}

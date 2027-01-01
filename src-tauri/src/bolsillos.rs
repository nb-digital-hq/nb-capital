//! Bolsillos: presupuesto por sobres.
//!
//! Cada peso disponible se asigna a un bolsillo. Los gastos con bolsillo lo
//! descuentan; la nómina se reparte en un clic según reglas (montos fijos primero,
//! luego porcentajes, y el resto al bolsillo marcado como «resto»). La analítica
//! compara lo gastado de verdad en los últimos meses con la meta mensual de cada
//! bolsillo y sugiere reasignaciones.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const TIPOS: [&str; 4] = ["spending", "savings", "emergency", "goal"];

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Bolsillo {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub tipo: String,
    #[ts(type = "number")]
    pub meta_mensual_minor: i64,
    #[ts(type = "number")]
    pub saldo_minor: i64,
    /// Gastado este mes desde el bolsillo.
    #[ts(type = "number")]
    pub gastado_mes_minor: i64,
    /// Promedio mensual gastado en los tres meses anteriores.
    #[ts(type = "number")]
    pub promedio_3m_minor: i64,
    pub icono: String,
    pub acumula: bool,
    pub archivado: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoBolsillo {
    pub nombre: String,
    pub tipo: String,
    #[ts(type = "number")]
    pub meta_mensual_minor: i64,
    pub icono: String,
    pub acumula: bool,
}

fn validar(b: &NuevoBolsillo) -> ScResult<()> {
    let n = b.nombre.trim();
    if n.is_empty()
        || n.chars().count() > 40
        || !TIPOS.contains(&b.tipo.as_str())
        || !(0..=crate::movimientos::MAX_MONTO).contains(&b.meta_mensual_minor)
        || b.icono.is_empty()
        || b.icono.len() > 24
    {
        return Err(ScError::InvalidInput);
    }
    Ok(())
}

/// Pone en `pockets.balance_minor` la suma de sus movimientos.
pub fn recalcular(conn: &Connection) -> ScResult<()> {
    conn.execute(
        "UPDATE pockets SET balance_minor = coalesce(
            (SELECT sum(amount_minor) FROM pocket_movements m WHERE m.pocket_id = pockets.id), 0)
         WHERE balance_minor IS NOT coalesce(
            (SELECT sum(amount_minor) FROM pocket_movements m WHERE m.pocket_id = pockets.id), 0)",
        [],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn crear(db: &BaseDeDatos, b: &NuevoBolsillo) -> ScResult<i64> {
    validar(b)?;
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO pockets (name, kind, monthly_target_minor, icon, rollover, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, (SELECT coalesce(max(sort_order), 0) + 1 FROM pockets))",
        params![
            b.nombre.trim(),
            b.tipo,
            b.meta_mensual_minor,
            b.icono,
            b.acumula
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, b: &NuevoBolsillo) -> ScResult<()> {
    validar(b)?;
    let conn = db.conexion()?;
    let n = conn
        .execute(
            "UPDATE pockets SET name = ?2, kind = ?3, monthly_target_minor = ?4, icon = ?5,
                rollover = ?6 WHERE id = ?1",
            params![
                id,
                b.nombre.trim(),
                b.tipo,
                b.meta_mensual_minor,
                b.icono,
                b.acumula
            ],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

pub fn archivar(db: &BaseDeDatos, id: i64, archivar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    if conn
        .execute(
            "UPDATE pockets SET archived = ?2 WHERE id = ?1",
            params![id, archivar],
        )
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    Ok(())
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Bolsillo>> {
    let hoy = fechas::hoy();
    let mes = &fechas::clave(hoy)[..7];
    let hace3 = fechas::clave(
        chrono::Datelike::with_day(&hoy, 1)
            .and_then(|d| d.checked_sub_months(chrono::Months::new(3)))
            .unwrap_or(hoy),
    );
    let mut st = conn
        .prepare(
            "SELECT p.id, p.name, p.kind, p.monthly_target_minor, p.balance_minor,
                coalesce((SELECT -sum(amount_minor) FROM pocket_movements m
                          WHERE m.pocket_id = p.id AND m.reason = 'spend'
                          AND substr(m.occurred_on, 1, 7) = ?1), 0),
                coalesce((SELECT -sum(amount_minor) FROM pocket_movements m
                          WHERE m.pocket_id = p.id AND m.reason = 'spend'
                          AND m.occurred_on >= ?2 AND substr(m.occurred_on, 1, 7) < ?1), 0) / 3,
                p.icon, p.rollover, p.archived
             FROM pockets p ORDER BY p.archived, p.sort_order, p.id",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map(params![mes, hace3], |f| {
            Ok(Bolsillo {
                id: f.get(0)?,
                nombre: f.get(1)?,
                tipo: f.get(2)?,
                meta_mensual_minor: f.get(3)?,
                saldo_minor: f.get(4)?,
                gastado_mes_minor: f.get(5)?,
                promedio_3m_minor: f.get(6)?,
                icono: f.get(7)?,
                acumula: f.get(8)?,
                archivado: f.get(9)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

/// Lo que ya se gastó de los bolsillos y todavía no salió de las cuentas líquidas: los
/// gastos pendientes y las compras con tarjeta que aún se deben. El bolsillo baja en el
/// momento de gastar; sin esta reserva, esa misma plata aparecería como libre para
/// asignarla otra vez hasta pagar la tarjeta.
fn en_camino(conn: &Connection, base: &str) -> ScResult<i64> {
    let pendientes: i64 = conn
        .query_row(
            "SELECT coalesce(-sum(m.amount_minor), 0) FROM pocket_movements m
             JOIN transactions t ON t.id = m.transaction_id WHERE t.pending = 1",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    let mut st = conn
        .prepare(&format!(
            "SELECT a.currency, {}, coalesce((SELECT -sum(m.amount_minor) FROM pocket_movements m
                 JOIN transactions t ON t.id = m.transaction_id
                 WHERE t.account_id = a.id AND t.pending = 0), 0)
             FROM accounts a WHERE a.kind = 'credit_card' AND a.archived = 0",
            crate::cuentas::SALDO_SQL
        ))
        .map_err(fallo)?;
    let tarjetas: Vec<(String, i64, i64)> = st
        .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let mut total = pendientes;
    for (moneda, saldo, de_bolsillos) in tarjetas {
        // Nunca más de lo que se debe: al pagar la tarjeta la reserva desaparece, y una
        // deuda anterior a los bolsillos no cuenta.
        let deuda =
            crate::laboratorio::convertir(conn, (-saldo).max(0), &moneda, base)?.unwrap_or(0);
        total += deuda.min(de_bolsillos.max(0));
    }
    Ok(total)
}

/// Dinero en cuentas líquidas (efectivo, banco, ahorro, billetera) en la moneda
/// principal que aún no está asignado a ningún bolsillo ni comprometido por lo que ya se
/// gastó de ellos ([`en_camino`]).
pub fn por_asignar(conn: &Connection) -> ScResult<i64> {
    let moneda = crate::perfil::moneda(conn)?;
    let liquido: i64 = conn
        .query_row(
            &format!(
                "SELECT coalesce(sum({}), 0) FROM accounts a
                 WHERE a.archived = 0 AND a.currency = ?1
                 AND a.kind IN ('cash', 'bank', 'savings', 'digital_wallet')",
                crate::cuentas::SALDO_SQL
            ),
            [&moneda],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    let asignado: i64 = conn
        .query_row(
            "SELECT coalesce(sum(balance_minor), 0) FROM pockets WHERE archived = 0",
            [],
            |f| f.get(0),
        )
        .map_err(fallo)?;
    Ok(liquido - asignado - en_camino(conn, &moneda)?)
}

/// Mueve dinero: de «por asignar» a un bolsillo (`desde = None`), entre bolsillos,
/// o de vuelta (`hacia = None`).
pub fn mover(
    db: &BaseDeDatos,
    desde: Option<i64>,
    hacia: Option<i64>,
    monto_minor: i64,
    nota: Option<String>,
) -> ScResult<()> {
    if monto_minor <= 0 || monto_minor > crate::movimientos::MAX_MONTO || desde == hacia {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let dia = fechas::clave(fechas::hoy());
    let razon = match (desde, hacia) {
        (None, Some(_)) => "assign",
        (Some(_), None) => "unassign",
        _ => "move",
    };
    if let Some(d) = desde {
        tx.execute(
            "INSERT INTO pocket_movements (pocket_id, amount_minor, occurred_on, reason, note)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![d, -monto_minor, dia, razon, nota],
        )
        .map_err(fallo)?;
    }
    if let Some(h) = hacia {
        tx.execute(
            "INSERT INTO pocket_movements (pocket_id, amount_minor, occurred_on, reason, note)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![h, monto_minor, dia, razon, nota],
        )
        .map_err(fallo)?;
    }
    recalcular(&tx)?;
    tx.commit().map_err(fallo)
}

// --- Reparto de la nómina -----------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Regla {
    #[ts(type = "number")]
    pub bolsillo: i64,
    /// `fixed` (monto), `percent` (puntos básicos del total) o `remainder`.
    pub modo: String,
    #[ts(type = "number")]
    pub valor: i64,
}

pub fn reglas(conn: &Connection) -> ScResult<Vec<Regla>> {
    let mut st = conn
        .prepare("SELECT pocket_id, mode, value FROM payroll_rules ORDER BY sort_order, id")
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok(Regla {
                bolsillo: f.get(0)?,
                modo: f.get(1)?,
                valor: f.get(2)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

pub fn guardar_reglas(db: &BaseDeDatos, r: &[Regla]) -> ScResult<()> {
    let restos = r.iter().filter(|x| x.modo == "remainder").count();
    let pct: i64 = r
        .iter()
        .filter(|x| x.modo == "percent")
        .map(|x| x.valor)
        .sum();
    if restos > 1
        || pct > 10_000
        || r.iter().any(|x| {
            !matches!(x.modo.as_str(), "fixed" | "percent" | "remainder")
                || x.valor < 0
                || (x.modo == "percent" && x.valor > 10_000)
        })
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute("DELETE FROM payroll_rules", []).map_err(fallo)?;
    for (i, x) in r.iter().enumerate() {
        tx.execute(
            "INSERT INTO payroll_rules (pocket_id, mode, value, sort_order) VALUES (?1, ?2, ?3, ?4)",
            params![x.bolsillo, x.modo, x.valor, i64::try_from(i).unwrap_or(0)],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

/// Cuánto le toca a cada bolsillo de un ingreso `total`. Pura: se prueba sola.
/// Fijos primero (hasta agotar), luego porcentajes sobre el total, y lo que sobre
/// al bolsillo «resto». Si no hay «resto», lo sobrante queda por asignar.
#[must_use]
pub fn repartir(total: i64, reglas: &[Regla]) -> Vec<(i64, i64)> {
    let mut queda = total.max(0);
    let mut v = Vec::new();
    for r in reglas.iter().filter(|r| r.modo == "fixed") {
        let x = r.valor.min(queda);
        queda -= x;
        v.push((r.bolsillo, x));
    }
    let base = queda;
    for r in reglas.iter().filter(|r| r.modo == "percent") {
        let x = (i128::from(base) * i128::from(r.valor) / 10_000) as i64;
        let x = x.min(queda);
        queda -= x;
        v.push((r.bolsillo, x));
    }
    if let Some(r) = reglas.iter().find(|r| r.modo == "remainder") {
        v.push((r.bolsillo, queda));
    }
    v.retain(|(_, x)| *x > 0);
    v
}

/// Reparte un ingreso según las reglas guardadas.
pub fn distribuir(db: &BaseDeDatos, total: i64) -> ScResult<Vec<(i64, i64)>> {
    if total <= 0 || total > crate::movimientos::MAX_MONTO {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let reparto = repartir(total, &reglas(&tx)?);
    let dia = fechas::clave(fechas::hoy());
    for (b, x) in &reparto {
        tx.execute(
            "INSERT INTO pocket_movements (pocket_id, amount_minor, occurred_on, reason)
             VALUES (?1, ?2, ?3, 'payroll')",
            params![b, x, dia],
        )
        .map_err(fallo)?;
    }
    recalcular(&tx)?;
    tx.commit().map_err(fallo)?;
    Ok(reparto)
}

/// Una sugerencia de reasignación basada en el historial.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Sugerencia {
    #[ts(type = "number")]
    pub bolsillo: i64,
    pub nombre: String,
    #[ts(type = "number")]
    pub meta_actual_minor: i64,
    #[ts(type = "number")]
    pub meta_sugerida_minor: i64,
}

/// Bolsillos de gasto cuya meta se aleja más de un 15 % del promedio real.
pub fn sugerencias(conn: &Connection) -> ScResult<Vec<Sugerencia>> {
    // Cifras redondas en la moneda de la persona: de a cien pesos, de a un dólar.
    let paso = if crate::dinero::decimales(&crate::perfil::moneda(conn)?) == 0 {
        10_000
    } else {
        100
    };
    Ok(listar(conn)?
        .into_iter()
        .filter(|b| !b.archivado && b.tipo == "spending" && b.promedio_3m_minor > 0)
        .filter(|b| {
            let d = (b.promedio_3m_minor - b.meta_mensual_minor).abs();
            d * 100 > b.meta_mensual_minor.max(1) * 15
        })
        .map(|b| Sugerencia {
            bolsillo: b.id,
            nombre: b.nombre,
            meta_actual_minor: b.meta_mensual_minor,
            meta_sugerida_minor: ((b.promedio_3m_minor + paso / 2) / paso * paso).max(paso),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(b: i64, modo: &str, valor: i64) -> Regla {
        Regla {
            bolsillo: b,
            modo: modo.into(),
            valor,
        }
    }

    #[test]
    fn fijos_luego_porcentajes_luego_resto() {
        let reglas = [
            r(1, "fixed", 300),
            r(2, "percent", 5_000),
            r(3, "remainder", 0),
        ];
        assert_eq!(repartir(1_000, &reglas), vec![(1, 300), (2, 350), (3, 350)]);
    }

    #[test]
    fn los_fijos_no_pasan_del_total() {
        let reglas = [r(1, "fixed", 800), r(2, "fixed", 800)];
        assert_eq!(repartir(1_000, &reglas), vec![(1, 800), (2, 200)]);
    }

    fn gasto(cuenta: i64, bolsillo: i64, monto: i64) -> crate::movimientos::NuevoMovimiento {
        crate::movimientos::NuevoMovimiento {
            cuenta,
            tipo: "expense".into(),
            monto_minor: monto,
            fecha: "2026-11-20".into(),
            descripcion: "Compra".into(),
            comercio: None,
            categoria: None,
            bolsillo: Some(bolsillo),
            contrapartida: None,
            cuotas: None,
            notas: None,
            pendiente: None,
        }
    }

    fn con_bolsillo(db: &BaseDeDatos, monto: i64) -> i64 {
        let b = crear(
            db,
            &NuevoBolsillo {
                nombre: "Mercado".into(),
                tipo: "spending".into(),
                meta_mensual_minor: 0,
                icono: "sobre".into(),
                acumula: true,
            },
        )
        .unwrap();
        mover(db, None, Some(b), monto, None).unwrap();
        b
    }

    fn cuenta_nueva(db: &BaseDeDatos, tipo: &str, moneda: &str) -> i64 {
        let mut c = crate::perfil::pruebas::bienvenida().cuentas.remove(0);
        c.nombre = tipo.into();
        c.tipo = tipo.into();
        c.moneda = moneda.into();
        c.saldo_inicial_minor = 0;
        crate::cuentas::crear(db, &c).unwrap()
    }

    #[test]
    fn gastar_de_un_bolsillo_con_tarjeta_no_crea_dinero_por_asignar() {
        let db = crate::perfil::pruebas::base_con_perfil(); // 100.000 en efectivo.
        let b = con_bolsillo(&db, 5_000_000);
        let tarjeta = cuenta_nueva(&db, "credit_card", "COP");
        let libre = || por_asignar(&db.conexion().unwrap()).unwrap();
        assert_eq!(libre(), 5_000_000);
        crate::movimientos::crear(&db, &gasto(tarjeta, b, 2_000_000)).unwrap();
        assert_eq!(
            libre(),
            5_000_000,
            "la compra ya salió del bolsillo, se debe"
        );
        let mut pago = gasto(1, b, 2_000_000);
        pago.tipo = "transfer".into();
        pago.bolsillo = None;
        pago.contrapartida = Some(tarjeta);
        crate::movimientos::crear(&db, &pago).unwrap();
        assert_eq!(
            libre(),
            5_000_000,
            "pagar la tarjeta tampoco cambia lo libre"
        );
    }

    #[test]
    fn un_gasto_pendiente_con_bolsillo_no_crea_dinero_por_asignar() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let b = con_bolsillo(&db, 5_000_000);
        let mut m = gasto(1, b, 1_000_000);
        m.pendiente = Some(true);
        let id = crate::movimientos::crear(&db, &m).unwrap();
        let libre = || por_asignar(&db.conexion().unwrap()).unwrap();
        assert_eq!(libre(), 5_000_000);
        m.pendiente = Some(false);
        crate::movimientos::editar(&db, id, &m).unwrap();
        assert_eq!(libre(), 5_000_000);
    }

    #[test]
    fn un_gasto_en_otra_moneda_baja_el_bolsillo_convertido_o_avisa_que_falta_la_tasa() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let b = con_bolsillo(&db, 5_000_000);
        let dolares = cuenta_nueva(&db, "bank", "USD");
        let m = gasto(dolares, b, 1_000); // 10 dólares.
        assert_eq!(
            crate::movimientos::crear(&db, &m),
            Err(ScError::RateMissing)
        );
        {
            let conn = db.conexion().unwrap();
            crate::laboratorio::fijar_tasa(&conn, "USD", "COP", 4_000.0, "manual").unwrap();
        }
        crate::movimientos::crear(&db, &m).unwrap();
        let conn = db.conexion().unwrap();
        let v = listar(&conn).unwrap();
        // 50.000 − 10 × 4.000 = 10.000 pesos.
        assert_eq!(v.iter().find(|x| x.id == b).unwrap().saldo_minor, 1_000_000);
    }

    #[test]
    fn sin_resto_lo_sobrante_queda_libre() {
        let reglas = [r(1, "percent", 1_000)];
        assert_eq!(repartir(1_000, &reglas), vec![(1, 100)]);
    }
}

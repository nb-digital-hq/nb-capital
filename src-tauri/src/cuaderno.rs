//! El Cuaderno: dinero prestado a terceros y micro-ventas a cuotas.
//!
//! Va aparte del gasto personal: un préstamo no es un gasto ni un cobro es un
//! ingreso hasta que se registra como tal. Cada acuerdo tiene un total (más un
//! interés simple opcional), un número de cuotas y una frecuencia; el calendario
//! se calcula, no se guarda, y los abonos se aplican a las cuotas en orden.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cliente {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub telefono: Option<String>,
    pub notas: Option<String>,
    /// Lo que debe en sus acuerdos abiertos, en la moneda principal.
    #[ts(type = "number")]
    pub saldo_minor: i64,
    /// Monedas de acuerdos que no se pudieron sumar por falta de tasa.
    pub sin_tasa: Vec<String>,
    /// Cuotas vencidas sin pagar.
    pub cuotas_vencidas: u32,
    pub archivado: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoCliente {
    pub nombre: String,
    pub telefono: Option<String>,
    pub notas: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoAcuerdo {
    #[ts(type = "number")]
    pub cliente: i64,
    /// `loan` o `sale`.
    pub tipo: String,
    pub descripcion: String,
    #[ts(type = "number")]
    pub total_minor: i64,
    pub moneda: String,
    /// Interés simple sobre el total, en puntos básicos.
    pub interes_bp: u32,
    pub cuotas: u16,
    pub cada_dias: u16,
    pub inicio: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cuota {
    pub numero: u16,
    pub fecha: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    #[ts(type = "number")]
    pub pagado_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Abono {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub fecha: String,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Acuerdo {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub cliente: i64,
    pub nombre_cliente: String,
    pub tipo: String,
    pub descripcion: String,
    #[ts(type = "number")]
    pub total_minor: i64,
    /// Total con interés.
    #[ts(type = "number")]
    pub a_cobrar_minor: i64,
    #[ts(type = "number")]
    pub pagado_minor: i64,
    pub moneda: String,
    pub interes_bp: u32,
    pub cuotas: u16,
    pub cada_dias: u16,
    pub inicio: String,
    pub cerrado: Option<String>,
    pub calendario: Vec<Cuota>,
    pub abonos: Vec<Abono>,
}

/// El calendario de un acuerdo con lo pagado aplicado en orden. Pura.
#[must_use]
pub fn calendario(
    a_cobrar: i64,
    cuotas: u16,
    cada_dias: u16,
    inicio: chrono::NaiveDate,
    pagado: i64,
) -> Vec<Cuota> {
    let n = i64::from(cuotas.max(1));
    let base = a_cobrar / n;
    let mut queda = pagado;
    (0..n)
        .map(|i| {
            // La última absorbe el redondeo.
            let monto = if i == n - 1 {
                a_cobrar - base * (n - 1)
            } else {
                base
            };
            let pagado = queda.clamp(0, monto);
            queda -= pagado;
            Cuota {
                numero: u16::try_from(i + 1).unwrap_or(u16::MAX),
                fecha: fechas::clave(fechas::mas_dias(inicio, i * i64::from(cada_dias))),
                monto_minor: monto,
                pagado_minor: pagado,
            }
        })
        .collect()
}

#[must_use]
pub fn con_interes(total: i64, interes_bp: u32) -> i64 {
    total + (i128::from(total) * i128::from(interes_bp) / 10_000) as i64
}

fn telefono_valido(t: &str) -> bool {
    t.len() <= 24 && t.chars().all(|c| c.is_ascii_digit() || " +-()".contains(c))
}

pub fn crear_cliente(db: &BaseDeDatos, c: &NuevoCliente) -> ScResult<i64> {
    let n = c.nombre.trim();
    if n.is_empty()
        || n.chars().count() > 60
        || c.telefono.as_deref().is_some_and(|t| !telefono_valido(t))
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO notebook_clients (name, phone, notes) VALUES (?1, ?2, ?3)",
        params![
            n,
            c.telefono
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
            c.notas
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar_cliente(db: &BaseDeDatos, id: i64, c: &NuevoCliente) -> ScResult<()> {
    let n = c.nombre.trim();
    if n.is_empty()
        || n.chars().count() > 60
        || c.telefono.as_deref().is_some_and(|t| !telefono_valido(t))
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    if conn
        .execute(
            "UPDATE notebook_clients SET name = ?2, phone = ?3, notes = ?4 WHERE id = ?1",
            params![id, n, c.telefono, c.notas],
        )
        .map_err(fallo)?
        == 0
    {
        return Err(ScError::NotFound);
    }
    Ok(())
}

pub fn archivar_cliente(db: &BaseDeDatos, id: i64, archivar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE notebook_clients SET archived = ?2 WHERE id = ?1",
        params![id, archivar],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn crear_acuerdo(db: &BaseDeDatos, a: &NuevoAcuerdo) -> ScResult<i64> {
    if !matches!(a.tipo.as_str(), "loan" | "sale")
        || a.descripcion.trim().is_empty()
        || a.descripcion.chars().count() > 120
        || a.total_minor <= 0
        || a.total_minor > crate::movimientos::MAX_MONTO
        || !crate::perfil::moneda_valida(&a.moneda)
        || a.interes_bp > 100_000
        || !(1..=120).contains(&a.cuotas)
        || !(1..=366).contains(&a.cada_dias)
        || fechas::de_clave(&a.inicio).is_none()
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO notebook_deals (client_id, kind, description, total_minor, currency,
            interest_bp, installments, frequency_days, start_on)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            a.cliente,
            a.tipo,
            a.descripcion.trim(),
            a.total_minor,
            a.moneda,
            a.interes_bp,
            a.cuotas,
            a.cada_dias,
            a.inicio
        ],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn borrar_acuerdo(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM notebook_deals WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

/// Registra un abono y cierra el acuerdo si queda saldado.
pub fn abonar(
    db: &BaseDeDatos,
    acuerdo: i64,
    monto: i64,
    fecha: &str,
    nota: Option<String>,
) -> ScResult<()> {
    if monto <= 0 || monto > crate::movimientos::MAX_MONTO || fechas::de_clave(fecha).is_none() {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO notebook_payments (deal_id, amount_minor, paid_on, note) VALUES (?1, ?2, ?3, ?4)",
        params![acuerdo, monto, fecha, nota.as_deref().map(str::trim).filter(|s| !s.is_empty())],
    )
    .map_err(fallo)?;
    actualizar_cierre(&tx, acuerdo)?;
    tx.commit().map_err(fallo)
}

pub fn borrar_abono(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    let acuerdo: Option<i64> = tx
        .query_row(
            "SELECT deal_id FROM notebook_payments WHERE id = ?1",
            [id],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    let acuerdo = acuerdo.ok_or(ScError::NotFound)?;
    tx.execute("DELETE FROM notebook_payments WHERE id = ?1", [id])
        .map_err(fallo)?;
    actualizar_cierre(&tx, acuerdo)?;
    tx.commit().map_err(fallo)
}

fn actualizar_cierre(conn: &Connection, acuerdo: i64) -> ScResult<()> {
    let (total, interes, pagado): (i64, u32, i64) = conn
        .query_row(
            "SELECT total_minor, interest_bp,
                coalesce((SELECT sum(amount_minor) FROM notebook_payments WHERE deal_id = d.id), 0)
             FROM notebook_deals d WHERE id = ?1",
            [acuerdo],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .map_err(fallo)?;
    let saldado = pagado >= con_interes(total, interes);
    conn.execute(
        "UPDATE notebook_deals SET closed_at = CASE WHEN ?2 THEN coalesce(closed_at, ?3) ELSE NULL END
         WHERE id = ?1",
        params![acuerdo, saldado, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    Ok(())
}

fn abonos(conn: &Connection, acuerdo: i64) -> ScResult<Vec<Abono>> {
    let mut st = conn
        .prepare(
            "SELECT id, amount_minor, paid_on, note FROM notebook_payments
             WHERE deal_id = ?1 ORDER BY paid_on, id",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([acuerdo], |f| {
            Ok(Abono {
                id: f.get(0)?,
                monto_minor: f.get(1)?,
                fecha: f.get(2)?,
                nota: f.get(3)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

/// Acuerdos, de un cliente o de todos; abiertos primero.
pub fn acuerdos(conn: &Connection, cliente: Option<i64>) -> ScResult<Vec<Acuerdo>> {
    let mut st = conn
        .prepare(
            "SELECT d.id, d.client_id, c.name, d.kind, d.description, d.total_minor, d.currency,
                d.interest_bp, d.installments, d.frequency_days, d.start_on, d.closed_at
             FROM notebook_deals d JOIN notebook_clients c ON c.id = d.client_id
             WHERE (?1 IS NULL OR d.client_id = ?1)
             ORDER BY d.closed_at IS NOT NULL, d.start_on DESC",
        )
        .map_err(fallo)?;
    let filas: Vec<_> = st
        .query_map([cliente], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, i64>(1)?,
                f.get::<_, String>(2)?,
                f.get::<_, String>(3)?,
                f.get::<_, String>(4)?,
                f.get::<_, i64>(5)?,
                f.get::<_, String>(6)?,
                f.get::<_, u32>(7)?,
                f.get::<_, u16>(8)?,
                f.get::<_, u16>(9)?,
                f.get::<_, String>(10)?,
                f.get::<_, Option<String>>(11)?,
            ))
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    filas
        .into_iter()
        .map(
            |(id, cli, nom, tipo, desc, total, moneda, interes, cuotas, cada, inicio, cerrado)| {
                let abonos = abonos(conn, id)?;
                let pagado: i64 = abonos.iter().map(|a| a.monto_minor).sum();
                let a_cobrar = con_interes(total, interes);
                let ini = fechas::de_clave(&inicio).unwrap_or_else(fechas::hoy);
                Ok(Acuerdo {
                    id,
                    cliente: cli,
                    nombre_cliente: nom,
                    tipo,
                    descripcion: desc,
                    total_minor: total,
                    a_cobrar_minor: a_cobrar,
                    pagado_minor: pagado,
                    moneda,
                    interes_bp: interes,
                    cuotas,
                    cada_dias: cada,
                    inicio,
                    cerrado,
                    calendario: calendario(a_cobrar, cuotas, cada, ini, pagado),
                    abonos,
                })
            },
        )
        .collect()
}

pub fn clientes(conn: &Connection) -> ScResult<Vec<Cliente>> {
    let hoy = fechas::clave(fechas::hoy());
    let todos = acuerdos(conn, None)?;
    let mut st = conn
        .prepare("SELECT id, name, phone, notes, archived FROM notebook_clients ORDER BY archived, name COLLATE NOCASE")
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok(Cliente {
                id: f.get(0)?,
                nombre: f.get(1)?,
                telefono: f.get(2)?,
                notas: f.get(3)?,
                saldo_minor: 0,
                sin_tasa: Vec::new(),
                cuotas_vencidas: 0,
                archivado: f.get(4)?,
            })
        })
        .map_err(fallo)?;
    let mut v: Vec<Cliente> = filas.collect::<Result<_, _>>().map_err(fallo)?;
    let base = crate::perfil::moneda(conn)?;
    for c in &mut v {
        for a in todos
            .iter()
            .filter(|a| a.cliente == c.id && a.cerrado.is_none())
        {
            let debe = a.a_cobrar_minor - a.pagado_minor;
            match crate::laboratorio::convertir(conn, debe, &a.moneda, &base)? {
                Some(x) => c.saldo_minor += x,
                None if !c.sin_tasa.contains(&a.moneda) => c.sin_tasa.push(a.moneda.clone()),
                None => {}
            }
            c.cuotas_vencidas += u32::try_from(
                a.calendario
                    .iter()
                    .filter(|q| q.fecha < hoy && q.pagado_minor < q.monto_minor)
                    .count(),
            )
            .unwrap_or(0);
        }
    }
    Ok(v)
}

/// La próxima cuota sin pagar de un acuerdo abierto.
#[derive(Debug, Clone)]
pub struct CuotaPendiente {
    pub acuerdo: i64,
    pub cliente: String,
    pub fecha: String,
    pub monto_minor: i64,
    pub moneda: String,
}

/// La primera cuota pendiente de cada acuerdo abierto que vence hasta `hasta`
/// (incluidas las ya vencidas).
pub fn cuotas_pendientes(
    conn: &Connection,
    hasta: chrono::NaiveDate,
) -> ScResult<Vec<CuotaPendiente>> {
    let limite = fechas::clave(hasta);
    Ok(acuerdos(conn, None)?
        .into_iter()
        .filter(|a| a.cerrado.is_none())
        .filter_map(|a| {
            let q = a
                .calendario
                .iter()
                .find(|q| q.pagado_minor < q.monto_minor && q.fecha <= limite)?;
            Some(CuotaPendiente {
                acuerdo: a.id,
                cliente: a.nombre_cliente.clone(),
                fecha: q.fecha.clone(),
                monto_minor: q.monto_minor - q.pagado_minor,
                moneda: a.moneda.clone(),
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_ultima_cuota_absorbe_el_redondeo_y_los_abonos_van_en_orden() {
        let ini = fechas::de_clave("2027-01-01").unwrap();
        let c = calendario(1_000, 3, 15, ini, 400);
        assert_eq!(
            c.iter().map(|q| q.monto_minor).collect::<Vec<_>>(),
            [333, 333, 334]
        );
        assert_eq!(
            c.iter().map(|q| q.pagado_minor).collect::<Vec<_>>(),
            [333, 67, 0]
        );
        assert_eq!(c[2].fecha, "2027-01-31");
    }

    #[test]
    fn el_saldo_de_un_cliente_no_suma_dolares_como_pesos() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::prestar(&db);
        let conn = db.conexion().unwrap();
        let cliente = clientes(&conn).unwrap()[0].id;
        drop(conn);
        crear_acuerdo(
            &db,
            &NuevoAcuerdo {
                cliente,
                tipo: "loan".into(),
                descripcion: "En dólares".into(),
                total_minor: 10_000,
                moneda: "USD".into(),
                interes_bp: 0,
                cuotas: 1,
                cada_dias: 30,
                inicio: "2026-12-20".into(),
            },
        )
        .unwrap();
        let conn = db.conexion().unwrap();
        let c = &clientes(&conn).unwrap()[0];
        assert_eq!(
            (c.saldo_minor, c.sin_tasa.as_slice()),
            (50_000, &["USD".to_owned()][..])
        );
        crate::laboratorio::fijar_tasa(&conn, "USD", "COP", 4_000.0, "manual").unwrap();
        let c = &clientes(&conn).unwrap()[0];
        assert_eq!((c.saldo_minor, c.sin_tasa.len()), (40_050_000, 0));
    }

    #[test]
    fn interes_simple() {
        assert_eq!(con_interes(100_000, 1_000), 110_000);
    }
}

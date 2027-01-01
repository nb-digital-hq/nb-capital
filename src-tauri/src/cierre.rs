//! El cierre del mes: lo que quedó suelto, junto y con su arreglo al lado.
//!
//! No califica ni lleva rachas. Cada paso se puede saltar, dejar a medias y retomar en
//! otro momento o en el teléfono.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;
use crate::laboratorio::Cambio;

/// Los pasos, en orden. El nombre se guarda: no se cambia una vez publicado.
pub const PASOS: [&str; 6] = [
    "summary",
    "categories",
    "duplicates",
    "subscriptions",
    "pockets",
    "next",
];
/// Los meses que se pueden cerrar hacia atrás.
const MESES_ATRAS: u32 = 6;

/// Movimientos sin categoría del mismo lugar, para resolverlos de una vez.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SinCategoria {
    #[ts(type = "Array<number>")]
    pub movimientos: Vec<i64>,
    pub nombre: String,
    /// `income` o `expense`.
    pub tipo: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub moneda: String,
    pub fecha: String,
    /// La que más se ha usado antes con ese mismo lugar.
    #[ts(type = "number | null")]
    pub sugerida: Option<i64>,
}

/// Dos cargos iguales del mismo lugar en pocos días.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Repetido {
    pub huella: String,
    #[ts(type = "number")]
    pub primero: i64,
    #[ts(type = "number")]
    pub segundo: i64,
    pub nombre: String,
    #[ts(type = "number")]
    pub monto_minor: i64,
    pub moneda: String,
    pub fecha_primero: String,
    pub fecha_segundo: String,
}

/// Una suscripción que este mes cobró algo distinto de lo que hay anotado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SuscripcionDistinta {
    pub huella: String,
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    #[ts(type = "number")]
    pub anotado_minor: i64,
    #[ts(type = "number")]
    pub cobrado_minor: i64,
    pub moneda: String,
    pub fecha: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct BolsilloDelMes {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    pub icono: String,
    #[ts(type = "number")]
    pub meta_minor: i64,
    /// Lo gastado en el mes que se cierra.
    #[ts(type = "number")]
    pub gastado_minor: i64,
    #[ts(type = "number")]
    pub saldo_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Cierre {
    /// `AAAA-MM`.
    pub mes: String,
    pub moneda: String,
    /// Los meses que se pueden cerrar, del más nuevo al más viejo.
    pub meses: Vec<String>,
    pub pasos_hechos: Vec<String>,
    pub cerrado: bool,
    #[ts(type = "number")]
    pub ingresos_minor: i64,
    #[ts(type = "number")]
    pub gastos_minor: i64,
    /// Los del mes anterior, para comparar; `None` si no hubo movimientos.
    #[ts(type = "number | null")]
    pub gastos_antes_minor: Option<i64>,
    pub sin_categoria: Vec<SinCategoria>,
    pub repetidos: Vec<Repetido>,
    pub suscripciones: Vec<SuscripcionDistinta>,
    pub bolsillos: Vec<BolsilloDelMes>,
    #[ts(type = "number")]
    pub por_asignar_minor: i64,
    /// Lo que se espera ganar en un mes normal.
    #[ts(type = "number")]
    pub ingreso_normal_minor: i64,
    /// Lo que ya tiene fecha en el mes siguiente.
    pub lo_que_viene: Vec<crate::futuro::EventoCercano>,
    pub monedas_sin_tasa: Vec<String>,
}

fn mes_valido(mes: &str) -> ScResult<chrono::NaiveDate> {
    if mes.len() != 7 {
        return Err(ScError::InvalidInput);
    }
    fechas::de_clave(&format!("{mes}-01")).ok_or(ScError::InvalidInput)
}

fn sumar_meses(d: chrono::NaiveDate, n: i32) -> chrono::NaiveDate {
    let m = chrono::Months::new(n.unsigned_abs());
    if n < 0 {
        d.checked_sub_months(m)
    } else {
        d.checked_add_months(m)
    }
    .unwrap_or(d)
}

fn clave_mes(d: chrono::NaiveDate) -> String {
    fechas::clave(d)[..7].to_owned()
}

/// Los avisos que la persona ya miró y dio por buenos.
///
/// # Errors
/// Si falla la base.
pub fn revisados(conn: &Connection) -> ScResult<BTreeSet<String>> {
    let mut st = conn
        .prepare("SELECT fingerprint FROM finding_reviews")
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| f.get(0))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo);
    filas
}

/// La huella de un cobro repetido sale de lo que es, no de sus números de fila: así vale en
/// el teléfono y en el PC.
#[must_use]
pub fn huella_repetido(
    nombre: &str,
    monto: i64,
    moneda: &str,
    primero: &str,
    segundo: &str,
) -> String {
    format!(
        "dup:{primero}:{segundo}:{monto}:{moneda}:{}",
        nombre.trim().to_lowercase()
    )
}

fn totales(conn: &Connection, mes: &str, c: &mut Cambio<'_>) -> ScResult<Option<(i64, i64)>> {
    let mut st = conn
        .prepare(
            "SELECT currency, coalesce(sum(CASE kind WHEN 'income' THEN amount_minor END), 0),
                coalesce(sum(CASE kind WHEN 'expense' THEN amount_minor END), 0)
             FROM transactions
             WHERE pending = 0 AND kind IN ('income', 'expense') AND substr(occurred_on, 1, 7) = ?1
             GROUP BY currency",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([mes], |f| {
            Ok((
                f.get::<_, String>(0)?,
                f.get::<_, i64>(1)?,
                f.get::<_, i64>(2)?,
            ))
        })
        .map_err(fallo)?;
    let mut total = None;
    for fila in filas {
        let (moneda, entra, sale) = fila.map_err(fallo)?;
        let (a, b) = total.unwrap_or((0, 0));
        total = Some((a + c.a_base(entra, &moneda)?, b + c.a_base(sale, &moneda)?));
    }
    Ok(total)
}

fn sin_categoria(conn: &Connection, mes: &str) -> ScResult<Vec<SinCategoria>> {
    let mut st = conn
        .prepare(
            "SELECT id, coalesce(nullif(trim(merchant), ''), trim(description)), kind,
                amount_minor, currency, occurred_on
             FROM transactions
             WHERE category_id IS NULL AND kind IN ('income', 'expense')
               AND substr(occurred_on, 1, 7) = ?1
             ORDER BY occurred_on DESC, id DESC",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([mes], |f| {
            Ok(SinCategoria {
                movimientos: vec![f.get(0)?],
                nombre: f.get(1)?,
                tipo: f.get(2)?,
                monto_minor: f.get(3)?,
                moneda: f.get(4)?,
                fecha: f.get(5)?,
                sugerida: None,
            })
        })
        .map_err(fallo)?;
    let mut grupos: Vec<SinCategoria> = Vec::new();
    let mut sitio: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for fila in filas {
        let s = fila.map_err(fallo)?;
        let clave = (s.nombre.to_lowercase(), s.tipo.clone(), s.moneda.clone());
        // Sin nombre no se sabe si son lo mismo: cada uno por su lado.
        if let Some(i) = sitio.get(&clave).filter(|_| !s.nombre.is_empty()) {
            let g = &mut grupos[*i];
            g.movimientos.extend(s.movimientos);
            g.monto_minor += s.monto_minor;
        } else {
            sitio.insert(clave, grupos.len());
            grupos.push(s);
        }
    }
    let mut st = conn
        .prepare(
            "SELECT t.category_id FROM transactions t JOIN categories c ON c.id = t.category_id
             WHERE t.kind = ?2 AND c.archived = 0
               AND lower(coalesce(nullif(trim(t.merchant), ''), trim(t.description))) = lower(?1)
             GROUP BY t.category_id ORDER BY count(*) DESC, max(t.occurred_on) DESC LIMIT 1",
        )
        .map_err(fallo)?;
    for g in grupos.iter_mut().filter(|g| !g.nombre.is_empty()) {
        g.sugerida = st
            .query_row([&g.nombre, &g.tipo], |f| f.get(0))
            .optional()
            .map_err(fallo)?;
    }
    Ok(grupos)
}

fn repetidos(conn: &Connection, mes: &str, vistos: &BTreeSet<String>) -> ScResult<Vec<Repetido>> {
    let mut st = conn
        .prepare(
            "SELECT a.id, b.id, coalesce(b.merchant, b.description), b.amount_minor, b.currency,
                a.occurred_on, b.occurred_on
             FROM transactions a JOIN transactions b
               ON b.id > a.id AND b.account_id = a.account_id AND b.amount_minor = a.amount_minor
              AND b.kind = 'expense' AND a.kind = 'expense'
              AND lower(coalesce(b.merchant, b.description)) = lower(coalesce(a.merchant, a.description))
              AND abs(julianday(b.occurred_on) - julianday(a.occurred_on)) <= 3
             WHERE substr(b.occurred_on, 1, 7) = ?1
             ORDER BY b.occurred_on, a.id, b.id LIMIT 100",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([mes], |f| {
            let (nombre, monto, moneda): (String, i64, String) = (f.get(2)?, f.get(3)?, f.get(4)?);
            let (a, b): (String, String) = (f.get(5)?, f.get(6)?);
            Ok(Repetido {
                huella: huella_repetido(&nombre, monto, &moneda, &a, &b),
                primero: f.get(0)?,
                segundo: f.get(1)?,
                nombre,
                monto_minor: monto,
                moneda,
                fecha_primero: a,
                fecha_segundo: b,
            })
        })
        .map_err(fallo)?;
    let mut v: Vec<Repetido> = Vec::new();
    for fila in filas {
        let r = fila.map_err(fallo)?;
        // De tres iguales salen tres parejas: basta con enseñar cada cargo una vez.
        if !vistos.contains(&r.huella) && !v.iter().any(|o| o.segundo == r.segundo) {
            v.push(r);
        }
    }
    Ok(v)
}

fn suscripciones_distintas(
    conn: &Connection,
    mes: &str,
    vistos: &BTreeSet<String>,
) -> ScResult<Vec<SuscripcionDistinta>> {
    let mut st = conn
        .prepare(
            "SELECT s.id, s.name, s.amount_minor, t.amount_minor, s.currency, max(t.occurred_on)
             FROM subscriptions s JOIN transactions t
               ON lower(trim(coalesce(t.merchant, t.description))) = lower(trim(s.name))
              AND t.currency = s.currency AND t.kind = 'expense'
             WHERE s.cancelled_on IS NULL AND substr(t.occurred_on, 1, 7) = ?1
             GROUP BY s.id HAVING abs(t.amount_minor - s.amount_minor) * 100 > s.amount_minor
             ORDER BY s.name COLLATE NOCASE LIMIT 50",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([mes], |f| {
            let nombre: String = f.get(1)?;
            let cobrado: i64 = f.get(3)?;
            let fecha: String = f.get(5)?;
            Ok(SuscripcionDistinta {
                huella: format!("sub:{fecha}:{cobrado}:{}", nombre.trim().to_lowercase()),
                id: f.get(0)?,
                nombre,
                anotado_minor: f.get(2)?,
                cobrado_minor: cobrado,
                moneda: f.get(4)?,
                fecha,
            })
        })
        .map_err(fallo)?;
    let v: Vec<SuscripcionDistinta> = filas.collect::<Result<_, _>>().map_err(fallo)?;
    Ok(v.into_iter()
        .filter(|s| !vistos.contains(&s.huella))
        .collect())
}

fn bolsillos_del_mes(conn: &Connection, mes: &str) -> ScResult<Vec<BolsilloDelMes>> {
    let mut st = conn
        .prepare(
            "SELECT p.id, p.name, p.icon, p.monthly_target_minor,
                coalesce((SELECT -sum(m.amount_minor) FROM pocket_movements m
                          WHERE m.pocket_id = p.id AND m.reason = 'spend'
                            AND substr(m.occurred_on, 1, 7) = ?1), 0), p.balance_minor
             FROM pockets p WHERE p.archived = 0 ORDER BY p.sort_order, p.id",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([mes], |f| {
            Ok(BolsilloDelMes {
                id: f.get(0)?,
                nombre: f.get(1)?,
                icono: f.get(2)?,
                meta_minor: f.get(3)?,
                gastado_minor: f.get(4)?,
                saldo_minor: f.get(5)?,
            })
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo);
    filas
}

/// Todo lo de un mes. Sin `mes`, el que toca: el último que terminó, o el actual si ese ya
/// está cerrado o no tiene nada.
///
/// # Errors
/// [`ScError::InvalidInput`] si el mes no es `AAAA-MM`; si no hay perfil o falla la base.
pub fn cierre(conn: &Connection, mes: Option<&str>) -> ScResult<Cierre> {
    let partida = crate::futuro::partida(conn)?;
    let primero = fechas::de_clave(&format!("{}-01", &partida.hoy[..7])).unwrap_or(fechas::hoy());
    let con_algo: BTreeSet<String> = conn
        .prepare(
            "SELECT DISTINCT substr(occurred_on, 1, 7) FROM transactions
             WHERE kind IN ('income', 'expense')",
        )
        .map_err(fallo)?
        .query_map([], |f| f.get(0))
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let actual = clave_mes(primero);
    let meses: Vec<String> = (0..=MESES_ATRAS)
        .map(|n| clave_mes(sumar_meses(primero, -i32::try_from(n).unwrap_or(0))))
        .filter(|m| *m == actual || con_algo.contains(m))
        .collect();
    let guardado = |m: &str| -> ScResult<(Vec<String>, bool)> {
        Ok(conn
            .query_row(
                "SELECT steps, closed_at IS NOT NULL FROM month_closes WHERE month = ?1",
                [m],
                |f| Ok((f.get::<_, String>(0)?, f.get::<_, bool>(1)?)),
            )
            .optional()
            .map_err(fallo)?
            .map_or((Vec::new(), false), |(p, c)| {
                let pasos = p.split(',').filter(|x| PASOS.contains(x));
                (pasos.map(str::to_owned).collect(), c)
            }))
    };
    let mes = if let Some(m) = mes {
        clave_mes(mes_valido(m)?)
    } else {
        let anterior = clave_mes(sumar_meses(primero, -1));
        if con_algo.contains(&anterior) && !guardado(&anterior)?.1 {
            anterior
        } else {
            actual
        }
    };
    let dia_uno = mes_valido(&mes)?;
    let (pasos_hechos, cerrado) = guardado(&mes)?;
    let mut c = Cambio::nuevo(conn, partida.moneda.clone());
    let (ingresos, gastos) = totales(conn, &mes, &mut c)?.unwrap_or((0, 0));
    let antes = totales(conn, &clave_mes(sumar_meses(dia_uno, -1)), &mut c)?;
    let vistos = revisados(conn)?;
    let siguiente = clave_mes(sumar_meses(dia_uno, 1));
    Ok(Cierre {
        meses,
        pasos_hechos,
        cerrado,
        ingresos_minor: ingresos,
        gastos_minor: gastos,
        gastos_antes_minor: antes.map(|(_, g)| g),
        sin_categoria: sin_categoria(conn, &mes)?,
        repetidos: repetidos(conn, &mes, &vistos)?,
        suscripciones: suscripciones_distintas(conn, &mes, &vistos)?,
        bolsillos: bolsillos_del_mes(conn, &mes)?,
        por_asignar_minor: crate::bolsillos::por_asignar(conn)?,
        ingreso_normal_minor: partida
            .supuestos
            .ingreso_minor
            .unwrap_or(partida.ingreso_minor),
        lo_que_viene: partida
            .eventos
            .into_iter()
            .filter(|e| e.fecha.starts_with(&siguiente))
            .collect(),
        moneda: partida.moneda,
        mes,
        monedas_sin_tasa: c.sin_tasa(),
    })
}

/// Marca un paso como visto, o lo vuelve a dejar pendiente.
///
/// # Errors
/// [`ScError::InvalidInput`] si el mes o el paso no existen.
pub fn marcar_paso(db: &BaseDeDatos, mes: &str, paso: &str, hecho: bool) -> ScResult<()> {
    let mes = clave_mes(mes_valido(mes)?);
    if !PASOS.contains(&paso) {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let antes: Option<String> = tx
        .query_row(
            "SELECT steps FROM month_closes WHERE month = ?1",
            [&mes],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    let ya: BTreeSet<&str> = antes.as_deref().unwrap_or("").split(',').collect();
    if ya.contains(paso) == hecho {
        return Ok(());
    }
    // Siempre en el mismo orden: dos equipos que hicieron lo mismo guardan lo mismo.
    let pasos = PASOS
        .into_iter()
        .filter(|p| if *p == paso { hecho } else { ya.contains(p) })
        .collect::<Vec<_>>()
        .join(",");
    tx.execute(
        "INSERT INTO month_closes (month, steps) VALUES (?1, ?2)
         ON CONFLICT (month) DO UPDATE SET steps = excluded.steps",
        [&mes, &pasos],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

/// Da el mes por cerrado, o lo vuelve a abrir.
///
/// # Errors
/// [`ScError::InvalidInput`] si el mes no existe.
pub fn cerrar(db: &BaseDeDatos, mes: &str, cerrado: bool) -> ScResult<()> {
    let mes = clave_mes(mes_valido(mes)?);
    let cuando = cerrado.then(|| fechas::texto(fechas::ahora()));
    db.conexion()?
        .execute(
            "INSERT INTO month_closes (month, closed_at) VALUES (?1, ?2)
             ON CONFLICT (month) DO UPDATE SET closed_at = excluded.closed_at",
            params![mes, cuando],
        )
        .map_err(fallo)?;
    Ok(())
}

/// Recuerda que un aviso está bien, para no volver a enseñarlo.
///
/// # Errors
/// [`ScError::InvalidInput`] si la huella no es de un aviso.
pub fn marcar_revisado(db: &BaseDeDatos, huella: &str) -> ScResult<()> {
    let conocida = huella.starts_with("dup:") || huella.starts_with("sub:");
    if !conocida || huella.chars().count() > 400 {
        return Err(ScError::InvalidInput);
    }
    db.conexion()?
        .execute(
            "INSERT INTO finding_reviews (fingerprint, reviewed_on) VALUES (?1, ?2)
             ON CONFLICT (fingerprint) DO NOTHING",
            params![huella, fechas::clave(fechas::hoy())],
        )
        .map_err(fallo)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mover(
        db: &BaseDeDatos,
        monto: i64,
        fecha: &str,
        lugar: &str,
        categoria: Option<i64>,
    ) -> i64 {
        let conn = db.conexion().unwrap();
        conn.execute(
            "INSERT INTO transactions (account_id, kind, amount_minor, currency, occurred_on,
                description, merchant, category_id)
             VALUES ((SELECT min(id) FROM accounts), 'expense', ?1, 'COP', ?2, '', ?3, ?4)",
            params![monto, fecha, lugar, categoria],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn de_gasto(db: &BaseDeDatos) -> i64 {
        db.conexion()
            .unwrap()
            .query_row(
                "SELECT min(id) FROM categories WHERE kind = 'expense'",
                [],
                |f| f.get(0),
            )
            .unwrap()
    }

    // La fecha de las pruebas es el 20 de noviembre de 2026.
    #[test]
    fn toca_el_mes_que_termino_hasta_que_se_cierra() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let cual = || cierre(&db.conexion().unwrap(), None).unwrap().mes;
        assert_eq!(cual(), "2026-11");
        mover(&db, 100, "2026-10-03", "Tienda", None);
        assert_eq!(cual(), "2026-10");
        cerrar(&db, "2026-10", true).unwrap();
        assert_eq!(cual(), "2026-11");
        let c = cierre(&db.conexion().unwrap(), Some("2026-10")).unwrap();
        assert!(c.cerrado);
        assert_eq!(c.meses, ["2026-11", "2026-10"]);
        cerrar(&db, "2026-10", false).unwrap();
        assert_eq!(cual(), "2026-10");
        assert_eq!(
            cierre(&db.conexion().unwrap(), Some("2026-1")),
            Err(ScError::InvalidInput)
        );
    }

    #[test]
    fn lo_del_mismo_lugar_va_junto_y_con_la_categoria_de_siempre() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let cat = de_gasto(&db);
        mover(&db, 10, "2026-08-01", "Panadería", Some(cat));
        let a = mover(&db, 100, "2026-10-03", "Panadería", None);
        let b = mover(&db, 200, "2026-10-09", "PANADERÍA", None);
        mover(&db, 300, "2026-10-09", "", None);
        mover(&db, 300, "2026-10-10", "", None);
        let c = cierre(&db.conexion().unwrap(), Some("2026-10")).unwrap();
        // Las tildes mayúsculas no las iguala SQLite, pero el grupo se hace en Rust.
        assert_eq!(c.sin_categoria.len(), 3);
        let g = c
            .sin_categoria
            .iter()
            .find(|g| !g.nombre.is_empty())
            .unwrap();
        assert_eq!((g.movimientos.clone(), g.monto_minor), (vec![b, a], 300));
        assert_eq!((c.gastos_minor, c.gastos_antes_minor), (900, None));
        crate::movimientos::recategorizar(&db, &g.movimientos, Some(cat)).unwrap();
        let c = cierre(&db.conexion().unwrap(), Some("2026-10")).unwrap();
        assert_eq!(c.sin_categoria.len(), 2);
    }

    #[test]
    fn un_repetido_que_esta_bien_no_vuelve_a_salir() {
        let db = crate::perfil::pruebas::base_con_perfil();
        for _ in 0..3 {
            mover(&db, 500, "2026-10-03", "Bus", None);
        }
        let ver = || {
            cierre(&db.conexion().unwrap(), Some("2026-10"))
                .unwrap()
                .repetidos
        };
        assert_eq!(ver().len(), 2);
        marcar_revisado(&db, &ver()[0].huella).unwrap();
        assert!(ver().is_empty());
        let panel = crate::panel::hallazgos(&db.conexion().unwrap()).unwrap();
        assert!(!panel
            .iter()
            .any(|h| matches!(h, crate::panel::Hallazgo::Duplicado { .. })));
        assert_eq!(marcar_revisado(&db, "otra"), Err(ScError::InvalidInput));
    }

    #[test]
    fn avisa_si_una_suscripcion_cobro_otra_cosa() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::perfil::pruebas::suscribir(&db, de_gasto(&db));
        mover(&db, 1_690_000, "2026-09-01", "Música", None);
        mover(&db, 1_990_000, "2026-10-01", "música", None);
        let ver = |m: &str| {
            cierre(&db.conexion().unwrap(), Some(m))
                .unwrap()
                .suscripciones
        };
        assert!(ver("2026-09").is_empty());
        let s = ver("2026-10");
        assert_eq!(
            (s.len(), s[0].anotado_minor, s[0].cobrado_minor),
            (1, 1_690_000, 1_990_000)
        );
        marcar_revisado(&db, &s[0].huella).unwrap();
        assert!(ver("2026-10").is_empty());
    }

    #[test]
    fn los_pasos_se_guardan_en_orden_y_se_pueden_soltar() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let ver = || {
            cierre(&db.conexion().unwrap(), Some("2026-10"))
                .unwrap()
                .pasos_hechos
        };
        marcar_paso(&db, "2026-10", "pockets", true).unwrap();
        marcar_paso(&db, "2026-10", "summary", true).unwrap();
        assert_eq!(ver(), ["summary", "pockets"]);
        marcar_paso(&db, "2026-10", "pockets", false).unwrap();
        assert_eq!(ver(), ["summary"]);
        assert_eq!(
            marcar_paso(&db, "2026-10", "otro", true),
            Err(ScError::InvalidInput)
        );
    }
}

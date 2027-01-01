//! El Mostrador: para quien vende. Un catálogo, vender en dos toques, fiar apoyándose en
//! El Cuaderno, la mercancía que queda y la caja de cada día.
//!
//! No es facturación electrónica ni contabilidad, y la interfaz lo dice.
//!
//! Las existencias no se guardan en ninguna parte: son lo que entró menos lo vendido. Así
//! dos equipos que venden a la vez no se pisan la cuenta.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;
use crate::movimientos::MAX_MONTO;

const METODOS: [&str; 4] = ["cash", "transfer", "card", "credit"];
const CANTIDAD_MAXIMA: i64 = 100_000;
const LINEAS_MAXIMAS: usize = 60;
/// Lo que suma la cantidad de un artículo: entradas menos lo vendido que no se anuló.
const EXISTENCIAS: &str =
    "coalesce((SELECT sum(quantity) FROM shop_stock_entries e WHERE e.product_id = p.id), 0)
    - coalesce((SELECT sum(i.quantity) FROM shop_sale_items i JOIN shop_sales s ON s.id = i.sale_id
                WHERE i.product_id = p.id AND s.voided_at IS NULL), 0)";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Negocio {
    pub nombre: String,
    /// Teléfono, dirección o lo que se quiera en el recibo.
    pub contacto: Option<String>,
    /// `data:` de una imagen pequeña.
    pub logo: Option<String>,
    /// A dónde entra el dinero de las ventas de contado.
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevoArticulo {
    pub nombre: String,
    #[ts(type = "number")]
    pub precio_minor: i64,
    #[ts(type = "number | null")]
    pub costo_minor: Option<i64>,
    /// Si se cuenta cuántos quedan.
    pub con_existencias: bool,
    /// Avisar cuando queden estos o menos.
    #[ts(type = "number")]
    pub avisar_en: i64,
    pub foto: Option<String>,
    pub icono: String,
    /// Solo al crearlo: cuántos hay ya.
    #[ts(type = "number")]
    pub iniciales: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Articulo {
    #[ts(type = "number")]
    pub id: i64,
    pub nombre: String,
    #[ts(type = "number")]
    pub precio_minor: i64,
    #[ts(type = "number | null")]
    pub costo_minor: Option<i64>,
    pub moneda: String,
    pub con_existencias: bool,
    #[ts(type = "number")]
    pub existencias: i64,
    #[ts(type = "number")]
    pub avisar_en: i64,
    pub foto: Option<String>,
    pub icono: String,
    pub archivado: bool,
    /// Unidades vendidas en los últimos treinta días: los que más salen van primero.
    #[ts(type = "number")]
    pub vendidos_30d: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LineaDeVenta {
    /// `None` en algo suelto que no está en el catálogo.
    #[ts(type = "number | null")]
    pub articulo: Option<i64>,
    pub nombre: String,
    #[ts(type = "number")]
    pub cantidad: i64,
    #[ts(type = "number")]
    pub precio_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaVenta {
    pub lineas: Vec<LineaDeVenta>,
    #[ts(type = "number")]
    pub descuento_minor: i64,
    /// `cash`, `transfer`, `card` o `credit` (fiado).
    pub metodo: String,
    /// La cuenta a la que entra. `None` deja la venta sin movimiento.
    #[ts(type = "number | null")]
    pub cuenta: Option<i64>,
    /// Quién compra. En una venta fiada hace falta.
    #[ts(type = "number | null")]
    pub cliente: Option<i64>,
    /// En una fiada, en cuántas cuotas y cada cuántos días.
    pub cuotas: u16,
    pub cada_dias: u16,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LineaVendida {
    pub nombre: String,
    #[ts(type = "number")]
    pub cantidad: i64,
    #[ts(type = "number")]
    pub precio_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Venta {
    #[ts(type = "number")]
    pub id: i64,
    /// `AAAA-MM-DDTHH:MM:SS.mmm ±HH:MM`, en la hora de quien vendió.
    pub cuando: String,
    pub moneda: String,
    #[ts(type = "number")]
    pub total_minor: i64,
    #[ts(type = "number")]
    pub descuento_minor: i64,
    pub metodo: String,
    pub cliente: Option<String>,
    pub nota: Option<String>,
    pub anulada: bool,
    pub lineas: Vec<LineaVendida>,
}

/// Lo que dejó un artículo en un periodo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct GananciaDeArticulo {
    pub nombre: String,
    #[ts(type = "number")]
    pub cantidad: i64,
    #[ts(type = "number")]
    pub vendido_minor: i64,
    /// `None` si alguna de sus ventas no tenía costo: sin él no se sabe la ganancia.
    #[ts(type = "number | null")]
    pub ganancia_minor: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Caja {
    pub dia: String,
    #[ts(type = "number")]
    pub ventas: i64,
    #[ts(type = "number")]
    pub total_minor: i64,
    #[ts(type = "number")]
    pub efectivo_minor: i64,
    #[ts(type = "number")]
    pub transferencias_minor: i64,
    #[ts(type = "number")]
    pub tarjetas_minor: i64,
    #[ts(type = "number")]
    pub fiado_minor: i64,
    /// Con lo que se empezó: lo último que se contó, si no se ha cerrado este día.
    #[ts(type = "number")]
    pub base_minor: i64,
    /// Lo contado al cerrar; `None` si aún no se cierra.
    #[ts(type = "number | null")]
    pub contado_minor: Option<i64>,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ResumenDeVentas {
    #[ts(type = "number")]
    pub ventas: i64,
    #[ts(type = "number")]
    pub total_minor: i64,
    #[ts(type = "number")]
    pub ganancia_minor: i64,
    /// Unidades vendidas sin costo anotado: la ganancia no las cuenta.
    #[ts(type = "number")]
    pub sin_costo: i64,
    pub articulos: Vec<GananciaDeArticulo>,
}

fn limpio(t: Option<&str>) -> Option<&str> {
    t.map(str::trim).filter(|t| !t.is_empty())
}

fn texto_ok(t: &str, max: usize) -> bool {
    let n = t.trim().chars().count();
    (1..=max).contains(&n) && !t.chars().any(|c| c.is_control() && c != '\n')
}

/// El negocio, o `None` si aún no se ha puesto.
///
/// # Errors
/// Si falla la base.
pub fn negocio(conn: &Connection) -> ScResult<Option<Negocio>> {
    conn.query_row(
        "SELECT name, contact, logo, account_id FROM shop_profiles ORDER BY id LIMIT 1",
        [],
        |f| {
            Ok(Negocio {
                nombre: f.get(0)?,
                contacto: f.get(1)?,
                logo: f.get(2)?,
                cuenta: f.get(3)?,
            })
        },
    )
    .optional()
    .map_err(fallo)
}

/// # Errors
/// [`ScError::InvalidInput`] si falta el nombre o la imagen no sirve.
pub fn guardar_negocio(db: &BaseDeDatos, n: &Negocio) -> ScResult<()> {
    if !texto_ok(&n.nombre, 60)
        || limpio(n.contacto.as_deref()).is_some_and(|c| !texto_ok(c, 160))
        || !crate::imagenes::pequena_ok(n.logo.as_deref())
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let valores = params![
        n.nombre.trim(),
        limpio(n.contacto.as_deref()),
        n.logo,
        n.cuenta
    ];
    let cambiadas = tx
        .execute(
            "UPDATE shop_profiles SET name = ?1, contact = ?2, logo = ?3, account_id = ?4",
            valores,
        )
        .map_err(fallo)?;
    if cambiadas == 0 {
        let moneda = crate::perfil::moneda(&tx)?;
        tx.execute(
            "INSERT INTO shop_profiles (name, contact, logo, account_id, currency)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                n.nombre.trim(),
                limpio(n.contacto.as_deref()),
                n.logo,
                n.cuenta,
                moneda
            ],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

/// La moneda en la que vende: la que tenía al empezar, o la del perfil.
fn moneda(conn: &Connection) -> ScResult<String> {
    let suya = conn
        .query_row(
            "SELECT currency FROM shop_profiles ORDER BY id LIMIT 1",
            [],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    suya.map_or_else(|| crate::perfil::moneda(conn), Ok)
}

/// # Errors
/// Si falla la base.
pub fn articulos(conn: &Connection) -> ScResult<Vec<Articulo>> {
    let desde = fechas::clave(fechas::mas_dias(fechas::hoy(), -30));
    let mut st = conn
        .prepare(&format!(
            "SELECT p.id, p.name, p.price_minor, p.cost_minor, p.currency, p.tracks_stock,
                {EXISTENCIAS}, p.low_stock, p.photo, p.icon, p.archived,
                coalesce((SELECT sum(i.quantity) FROM shop_sale_items i
                          JOIN shop_sales s ON s.id = i.sale_id
                          WHERE i.product_id = p.id AND s.voided_at IS NULL AND s.sold_at >= ?1), 0)
             FROM shop_products p ORDER BY p.archived, 12 DESC, p.name COLLATE NOCASE"
        ))
        .map_err(fallo)?;
    let filas = st
        .query_map([desde], |f| {
            Ok(Articulo {
                id: f.get(0)?,
                nombre: f.get(1)?,
                precio_minor: f.get(2)?,
                costo_minor: f.get(3)?,
                moneda: f.get(4)?,
                con_existencias: f.get(5)?,
                existencias: f.get(6)?,
                avisar_en: f.get(7)?,
                foto: f.get(8)?,
                icono: f.get(9)?,
                archivado: f.get(10)?,
                vendidos_30d: f.get(11)?,
            })
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo);
    filas
}

fn validar_articulo(a: &NuevoArticulo) -> ScResult<()> {
    if texto_ok(&a.nombre, 60)
        && (1..=MAX_MONTO).contains(&a.precio_minor)
        && a.costo_minor.is_none_or(|c| (0..=MAX_MONTO).contains(&c))
        && (0..=CANTIDAD_MAXIMA).contains(&a.avisar_en)
        && (0..=CANTIDAD_MAXIMA).contains(&a.iniciales)
        && texto_ok(&a.icono, 30)
        && crate::imagenes::pequena_ok(a.foto.as_deref())
    {
        Ok(())
    } else {
        Err(ScError::InvalidInput)
    }
}

/// # Errors
/// [`ScError::InvalidInput`] si algo no vale.
pub fn crear_articulo(db: &BaseDeDatos, a: &NuevoArticulo) -> ScResult<i64> {
    validar_articulo(a)?;
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let moneda = moneda(&tx)?;
    tx.execute(
        "INSERT INTO shop_products (name, price_minor, cost_minor, currency, tracks_stock,
            low_stock, photo, icon) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            a.nombre.trim(),
            a.precio_minor,
            a.costo_minor,
            moneda,
            a.con_existencias,
            a.avisar_en,
            a.foto,
            a.icono
        ],
    )
    .map_err(fallo)?;
    let id = tx.last_insert_rowid();
    if a.con_existencias && a.iniciales > 0 {
        entrar(&tx, id, a.iniciales, a.costo_minor, None)?;
    }
    tx.commit().map_err(fallo)?;
    Ok(id)
}

/// # Errors
/// [`ScError::InvalidInput`] si algo no vale; [`ScError::NotFound`] si ya no existe.
pub fn editar_articulo(db: &BaseDeDatos, id: i64, a: &NuevoArticulo) -> ScResult<()> {
    validar_articulo(a)?;
    let n = db
        .conexion()?
        .execute(
            "UPDATE shop_products SET name = ?1, price_minor = ?2, cost_minor = ?3,
                tracks_stock = ?4, low_stock = ?5, photo = ?6, icon = ?7 WHERE id = ?8",
            params![
                a.nombre.trim(),
                a.precio_minor,
                a.costo_minor,
                a.con_existencias,
                a.avisar_en,
                a.foto,
                a.icono,
                id
            ],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

/// Lo quita del mostrador sin perder sus ventas.
///
/// # Errors
/// [`ScError::NotFound`] si ya no existe.
pub fn archivar_articulo(db: &BaseDeDatos, id: i64, archivar: bool) -> ScResult<()> {
    let n = db
        .conexion()?
        .execute(
            "UPDATE shop_products SET archived = ?1 WHERE id = ?2",
            params![archivar, id],
        )
        .map_err(fallo)?;
    if n == 0 {
        return Err(ScError::NotFound);
    }
    Ok(())
}

fn entrar(
    conn: &Connection,
    articulo: i64,
    cantidad: i64,
    costo: Option<i64>,
    nota: Option<&str>,
) -> ScResult<()> {
    conn.execute(
        "INSERT INTO shop_stock_entries (product_id, quantity, unit_cost_minor, occurred_on, note)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            articulo,
            cantidad,
            costo,
            fechas::clave(fechas::hoy()),
            limpio(nota)
        ],
    )
    .map_err(fallo)?;
    Ok(())
}

/// Entra mercancía (cantidad positiva) o se corrige la cuenta (negativa: rota, perdida).
/// Un costo nuevo pasa a ser el del artículo.
///
/// # Errors
/// [`ScError::InvalidInput`] si algo no vale; [`ScError::NotFound`] si no se le cuentan
/// existencias a ese artículo.
pub fn registrar_entrada(
    db: &BaseDeDatos,
    articulo: i64,
    cantidad: i64,
    costo: Option<i64>,
    nota: Option<String>,
) -> ScResult<()> {
    if cantidad == 0
        || cantidad.abs() > CANTIDAD_MAXIMA
        || costo.is_some_and(|c| !(0..=MAX_MONTO).contains(&c))
        || limpio(nota.as_deref()).is_some_and(|n| !texto_ok(n, 120))
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    tx.query_row(
        "SELECT 1 FROM shop_products WHERE id = ?1 AND tracks_stock = 1",
        [articulo],
        |_| Ok(()),
    )
    .map_err(|_| ScError::NotFound)?;
    entrar(&tx, articulo, cantidad, costo, nota.as_deref())?;
    if let Some(c) = costo.filter(|_| cantidad > 0) {
        tx.execute(
            "UPDATE shop_products SET cost_minor = ?1 WHERE id = ?2",
            params![c, articulo],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

fn total_de(v: &NuevaVenta) -> ScResult<i64> {
    let mut suma = 0i64;
    for l in &v.lineas {
        if !(1..=CANTIDAD_MAXIMA).contains(&l.cantidad)
            || !(0..=MAX_MONTO).contains(&l.precio_minor)
            || !texto_ok(&l.nombre, 60)
        {
            return Err(ScError::InvalidInput);
        }
        suma = l
            .cantidad
            .checked_mul(l.precio_minor)
            .and_then(|x| x.checked_add(suma))
            .filter(|x| *x <= MAX_MONTO)
            .ok_or(ScError::InvalidInput)?;
    }
    let total = suma - v.descuento_minor;
    if v.descuento_minor < 0 || total <= 0 {
        return Err(ScError::InvalidInput);
    }
    Ok(total)
}

/// «2 × Pan, Café»: lo que se ve en Movimientos o en El Cuaderno.
fn descripcion(v: &NuevaVenta) -> String {
    let partes: Vec<String> = v
        .lineas
        .iter()
        .map(|l| {
            if l.cantidad == 1 {
                l.nombre.trim().to_owned()
            } else {
                format!("{} × {}", l.cantidad, l.nombre.trim())
            }
        })
        .collect();
    let texto = partes.join(", ");
    if texto.chars().count() <= 118 {
        texto
    } else {
        format!("{}…", texto.chars().take(117).collect::<String>())
    }
}

/// Registra una venta con todo lo que arrastra: el ingreso si es de contado, o el acuerdo
/// de El Cuaderno si es fiada. O entra todo o no entra nada.
///
/// # Errors
/// [`ScError::InvalidInput`] si no hay nada que vender o falta quién lo debe;
/// [`ScError::RateMissing`] si la cuenta es de otra moneda y no hay tasa.
pub fn registrar_venta(db: &BaseDeDatos, v: &NuevaVenta) -> ScResult<i64> {
    let fiada = v.metodo == "credit";
    if v.lineas.is_empty()
        || v.lineas.len() > LINEAS_MAXIMAS
        || !METODOS.contains(&v.metodo.as_str())
        || (fiada && v.cliente.is_none())
        || (fiada && (!(1..=120).contains(&v.cuotas) || !(1..=366).contains(&v.cada_dias)))
        || limpio(v.nota.as_deref()).is_some_and(|n| !texto_ok(n, 200))
    {
        return Err(ScError::InvalidInput);
    }
    let total = total_de(v)?;
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let moneda = moneda(&tx)?;
    let ahora = fechas::ahora();
    let hoy = fechas::clave(fechas::hoy());
    if let Some(c) = v.cliente {
        tx.query_row("SELECT 1 FROM notebook_clients WHERE id = ?1", [c], |_| {
            Ok(())
        })
        .map_err(|_| ScError::NotFound)?;
    }
    let movimiento = match v.cuenta.filter(|_| !fiada) {
        Some(cuenta) => Some(crate::movimientos::insertar(
            &tx,
            &crate::movimientos::NuevoMovimiento {
                cuenta,
                tipo: "income".into(),
                monto_minor: crate::movimientos::en_moneda_de_cuenta(&tx, total, &moneda, cuenta)?,
                fecha: hoy.clone(),
                descripcion: descripcion(v),
                comercio: None,
                categoria: crate::categorias::por_clave(&tx, "sales")?,
                bolsillo: None,
                contrapartida: None,
                cuotas: None,
                notas: None,
                pendiente: None,
            },
            "manual",
            None,
            None,
        )?),
        None => None,
    };
    let acuerdo = if fiada {
        tx.execute(
            "INSERT INTO notebook_deals (client_id, kind, description, total_minor, currency,
                interest_bp, installments, frequency_days, start_on)
             VALUES (?1, 'sale', ?2, ?3, ?4, 0, ?5, ?6, ?7)",
            params![
                v.cliente,
                descripcion(v),
                total,
                moneda,
                v.cuotas,
                v.cada_dias,
                hoy
            ],
        )
        .map_err(fallo)?;
        Some(tx.last_insert_rowid())
    } else {
        None
    };
    tx.execute(
        "INSERT INTO shop_sales (sold_at, currency, total_minor, discount_minor, method,
            client_id, deal_id, transaction_id, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            fechas::texto(ahora),
            moneda,
            total,
            v.descuento_minor,
            v.metodo,
            v.cliente,
            acuerdo,
            movimiento,
            limpio(v.nota.as_deref())
        ],
    )
    .map_err(fallo)?;
    let venta = tx.last_insert_rowid();
    for l in &v.lineas {
        let costo: Option<i64> = match l.articulo {
            Some(a) => tx
                .query_row(
                    "SELECT cost_minor FROM shop_products WHERE id = ?1",
                    [a],
                    |f| f.get(0),
                )
                .map_err(|_| ScError::NotFound)?,
            None => None,
        };
        tx.execute(
            "INSERT INTO shop_sale_items (sale_id, product_id, name, quantity, unit_price_minor,
                unit_cost_minor) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                venta,
                l.articulo,
                l.nombre.trim(),
                l.cantidad,
                l.precio_minor,
                costo
            ],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)?;
    Ok(venta)
}

/// Anula una venta: se va su ingreso o su acuerdo y vuelve la mercancía. La venta se queda,
/// tachada.
///
/// # Errors
/// [`ScError::NotFound`] si no existe o ya estaba anulada; [`ScError::InvalidInput`] si es
/// fiada y ya recibió abonos: primero hay que resolver ese dinero en El Cuaderno.
pub fn marcar_anulada(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let (movimiento, acuerdo): (Option<i64>, Option<i64>) = tx
        .query_row(
            "SELECT transaction_id, deal_id FROM shop_sales WHERE id = ?1 AND voided_at IS NULL",
            [id],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )
        .map_err(|_| ScError::NotFound)?;
    if let Some(a) = acuerdo {
        let abonos: i64 = tx
            .query_row(
                "SELECT count(*) FROM notebook_payments WHERE deal_id = ?1",
                [a],
                |f| f.get(0),
            )
            .map_err(fallo)?;
        if abonos > 0 {
            return Err(ScError::InvalidInput);
        }
        tx.execute("DELETE FROM notebook_deals WHERE id = ?1", [a])
            .map_err(fallo)?;
    }
    if let Some(m) = movimiento {
        crate::movimientos::borrar_en(&tx, &[m])?;
    }
    tx.execute(
        "UPDATE shop_sales SET voided_at = ?1 WHERE id = ?2",
        params![fechas::texto(fechas::ahora()), id],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

fn rango(desde: &str, hasta: &str) -> ScResult<(String, String)> {
    if fechas::de_clave(desde).is_none() || fechas::de_clave(hasta).is_none() || desde > hasta {
        return Err(ScError::InvalidInput);
    }
    Ok((desde.to_owned(), format!("{hasta}T99")))
}

/// Las ventas entre dos días, de la más nueva a la más vieja.
///
/// # Errors
/// [`ScError::InvalidInput`] si las fechas no valen.
pub fn ventas(conn: &Connection, desde: &str, hasta: &str) -> ScResult<Vec<Venta>> {
    let (a, b) = rango(desde, hasta)?;
    let mut st = conn
        .prepare(
            "SELECT s.id, s.sold_at, s.currency, s.total_minor, s.discount_minor, s.method,
                c.name, s.note, s.voided_at IS NOT NULL
             FROM shop_sales s LEFT JOIN notebook_clients c ON c.id = s.client_id
             WHERE s.sold_at BETWEEN ?1 AND ?2 ORDER BY s.sold_at DESC, s.id DESC LIMIT 500",
        )
        .map_err(fallo)?;
    let mut v: Vec<Venta> = st
        .query_map([a, b], |f| {
            Ok(Venta {
                id: f.get(0)?,
                cuando: f.get(1)?,
                moneda: f.get(2)?,
                total_minor: f.get(3)?,
                descuento_minor: f.get(4)?,
                metodo: f.get(5)?,
                cliente: f.get(6)?,
                nota: f.get(7)?,
                anulada: f.get(8)?,
                lineas: Vec::new(),
            })
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let mut st = conn
        .prepare(
            "SELECT name, quantity, unit_price_minor FROM shop_sale_items
             WHERE sale_id = ?1 ORDER BY id",
        )
        .map_err(fallo)?;
    for venta in &mut v {
        venta.lineas = st
            .query_map([venta.id], |f| {
                Ok(LineaVendida {
                    nombre: f.get(0)?,
                    cantidad: f.get(1)?,
                    precio_minor: f.get(2)?,
                })
            })
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
    }
    Ok(v)
}

/// Cuánto se vendió y qué dejó cada artículo entre dos días. El descuento de una venta se
/// resta de la ganancia de todo, no de un artículo.
///
/// # Errors
/// [`ScError::InvalidInput`] si las fechas no valen.
pub fn resumen(conn: &Connection, desde: &str, hasta: &str) -> ScResult<ResumenDeVentas> {
    let (a, b) = rango(desde, hasta)?;
    let (n, total, descuentos): (i64, i64, i64) = conn
        .query_row(
            "SELECT count(*), coalesce(sum(total_minor), 0), coalesce(sum(discount_minor), 0)
             FROM shop_sales WHERE voided_at IS NULL AND sold_at BETWEEN ?1 AND ?2",
            [&a, &b],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .map_err(fallo)?;
    let mut st = conn
        .prepare(
            "SELECT coalesce(max(p.name), max(i.name)), sum(i.quantity),
                sum(i.quantity * i.unit_price_minor),
                coalesce(sum(i.quantity * (i.unit_price_minor - i.unit_cost_minor)), 0),
                sum(CASE WHEN i.unit_cost_minor IS NULL THEN i.quantity ELSE 0 END)
             FROM shop_sale_items i JOIN shop_sales s ON s.id = i.sale_id
             LEFT JOIN shop_products p ON p.id = i.product_id
             WHERE s.voided_at IS NULL AND s.sold_at BETWEEN ?1 AND ?2
             GROUP BY coalesce('p' || i.product_id, lower(i.name)) ORDER BY 3 DESC LIMIT 200",
        )
        .map_err(fallo)?;
    let filas: Vec<(GananciaDeArticulo, i64, i64)> = st
        .query_map([a, b], |f| {
            let (ganancia, sin_costo): (i64, i64) = (f.get(3)?, f.get(4)?);
            Ok((
                GananciaDeArticulo {
                    nombre: f.get(0)?,
                    cantidad: f.get(1)?,
                    vendido_minor: f.get(2)?,
                    ganancia_minor: (sin_costo == 0).then_some(ganancia),
                },
                ganancia,
                sin_costo,
            ))
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    Ok(ResumenDeVentas {
        ventas: n,
        total_minor: total,
        ganancia_minor: filas.iter().map(|x| x.1).sum::<i64>() - descuentos,
        sin_costo: filas.iter().map(|x| x.2).sum(),
        articulos: filas.into_iter().map(|x| x.0).collect(),
    })
}

/// La caja de un día.
///
/// # Errors
/// [`ScError::InvalidInput`] si el día no vale.
pub fn caja(conn: &Connection, dia: &str) -> ScResult<Caja> {
    let (a, b) = rango(dia, dia)?;
    let cierre: Option<(i64, i64, Option<String>)> = conn
        .query_row(
            "SELECT opening_minor, counted_minor, note FROM shop_day_closes WHERE day = ?1",
            [dia],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
        )
        .optional()
        .map_err(fallo)?;
    let anterior: i64 = conn
        .query_row(
            "SELECT counted_minor FROM shop_day_closes WHERE day < ?1 ORDER BY day DESC LIMIT 1",
            [dia],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?
        .unwrap_or(0);
    conn.query_row(
        "SELECT count(*), coalesce(sum(total_minor), 0),
            coalesce(sum(CASE method WHEN 'cash' THEN total_minor END), 0),
            coalesce(sum(CASE method WHEN 'transfer' THEN total_minor END), 0),
            coalesce(sum(CASE method WHEN 'card' THEN total_minor END), 0),
            coalesce(sum(CASE method WHEN 'credit' THEN total_minor END), 0)
         FROM shop_sales WHERE voided_at IS NULL AND sold_at BETWEEN ?1 AND ?2",
        [a, b],
        |f| {
            Ok(Caja {
                dia: dia.to_owned(),
                ventas: f.get(0)?,
                total_minor: f.get(1)?,
                efectivo_minor: f.get(2)?,
                transferencias_minor: f.get(3)?,
                tarjetas_minor: f.get(4)?,
                fiado_minor: f.get(5)?,
                base_minor: cierre.as_ref().map_or(anterior, |c| c.0),
                contado_minor: cierre.as_ref().map(|c| c.1),
                nota: cierre.as_ref().and_then(|c| c.2.clone()),
            })
        },
    )
    .map_err(fallo)
}

/// Cierra la caja de un día, o corrige un cierre anterior.
///
/// # Errors
/// [`ScError::InvalidInput`] si el día o los montos no valen.
pub fn cerrar_caja(
    db: &BaseDeDatos,
    dia: &str,
    base: i64,
    contado: i64,
    nota: Option<String>,
) -> ScResult<()> {
    if !(0..=MAX_MONTO).contains(&base)
        || !(0..=MAX_MONTO).contains(&contado)
        || limpio(nota.as_deref()).is_some_and(|n| !texto_ok(n, 200))
    {
        return Err(ScError::InvalidInput);
    }
    let mut conn = db.conexion()?;
    let tx = crate::db::transaccion_de_escritura(&mut conn)?;
    let esperado = base + caja(&tx, dia)?.efectivo_minor;
    let moneda = moneda(&tx)?;
    tx.execute(
        "INSERT INTO shop_day_closes (day, currency, opening_minor, expected_minor, counted_minor,
            note, closed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT (day) DO UPDATE SET opening_minor = excluded.opening_minor,
            expected_minor = excluded.expected_minor, counted_minor = excluded.counted_minor,
            note = excluded.note, closed_at = excluded.closed_at",
        params![
            dia,
            moneda,
            base,
            esperado,
            contado,
            limpio(nota.as_deref()),
            fechas::texto(fechas::ahora())
        ],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOY: &str = "2026-11-20";

    fn pan(iniciales: i64) -> NuevoArticulo {
        NuevoArticulo {
            nombre: "Pan".into(),
            precio_minor: 500,
            costo_minor: Some(300),
            con_existencias: true,
            avisar_en: 2,
            foto: None,
            icono: "etiqueta".into(),
            iniciales,
        }
    }

    fn vender(articulo: Option<i64>, cantidad: i64, metodo: &str) -> NuevaVenta {
        NuevaVenta {
            lineas: vec![LineaDeVenta {
                articulo,
                nombre: "Pan".into(),
                cantidad,
                precio_minor: 500,
            }],
            descuento_minor: 0,
            metodo: metodo.into(),
            cuenta: Some(1),
            cliente: None,
            cuotas: 1,
            cada_dias: 30,
            nota: None,
        }
    }

    fn cuantos(db: &BaseDeDatos, tabla: &str) -> i64 {
        db.conexion()
            .unwrap()
            .query_row(&format!("SELECT count(*) FROM {tabla}"), [], |f| f.get(0))
            .unwrap()
    }

    #[test]
    fn vender_de_contado_suma_a_la_cuenta_y_baja_la_mercancia() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear_articulo(&db, &pan(10)).unwrap();
        let mut v = vender(Some(id), 3, "cash");
        v.descuento_minor = 100;
        let venta = registrar_venta(&db, &v).unwrap();
        let conn = db.conexion().unwrap();
        assert_eq!(articulos(&conn).unwrap()[0].existencias, 7);
        let saldo = crate::cuentas::listar(&conn, false).unwrap()[0].saldo_minor;
        assert_eq!(saldo, 10_000_000 + 1_400);
        let r = resumen(&conn, HOY, HOY).unwrap();
        assert_eq!((r.ventas, r.total_minor, r.ganancia_minor), (1, 1_400, 500));
        let c = caja(&conn, HOY).unwrap();
        assert_eq!((c.efectivo_minor, c.fiado_minor), (1_400, 0));
        assert_eq!(ventas(&conn, HOY, HOY).unwrap()[0].lineas[0].cantidad, 3);
        drop(conn);

        marcar_anulada(&db, venta).unwrap();
        let conn = db.conexion().unwrap();
        assert_eq!(articulos(&conn).unwrap()[0].existencias, 10);
        assert_eq!(
            crate::cuentas::listar(&conn, false).unwrap()[0].saldo_minor,
            10_000_000
        );
        assert_eq!(resumen(&conn, HOY, HOY).unwrap().ventas, 0);
        assert!(ventas(&conn, HOY, HOY).unwrap()[0].anulada);
        drop(conn);
        assert_eq!(marcar_anulada(&db, venta), Err(ScError::NotFound));
    }

    #[test]
    fn fiar_crea_el_acuerdo_en_el_cuaderno_y_no_mueve_la_cuenta() {
        let db = crate::perfil::pruebas::base_con_perfil();
        assert_eq!(
            registrar_venta(&db, &vender(None, 1, "credit")),
            Err(ScError::InvalidInput)
        );
        let cliente = crate::cuaderno::crear_cliente(
            &db,
            &crate::cuaderno::NuevoCliente {
                nombre: "Ana".into(),
                telefono: None,
                notas: None,
            },
        )
        .unwrap();
        let mut v = vender(None, 4, "credit");
        v.cliente = Some(cliente);
        v.cuotas = 2;
        let venta = registrar_venta(&db, &v).unwrap();
        let acuerdos = crate::cuaderno::acuerdos(&db.conexion().unwrap(), None).unwrap();
        assert_eq!(acuerdos.len(), 1);
        assert_eq!(
            (acuerdos[0].total_minor, acuerdos[0].descripcion.as_str()),
            (2_000, "4 × Pan")
        );
        assert_eq!(cuantos(&db, "transactions"), 0);

        crate::cuaderno::abonar(&db, acuerdos[0].id, 100, HOY, None).unwrap();
        assert_eq!(marcar_anulada(&db, venta), Err(ScError::InvalidInput));
        crate::cuaderno::borrar_abono(&db, 1).unwrap();
        marcar_anulada(&db, venta).unwrap();
        assert_eq!(cuantos(&db, "notebook_deals"), 0);
    }

    #[test]
    fn la_mercancia_entra_se_corrige_y_cambia_el_costo() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let id = crear_articulo(&db, &pan(1)).unwrap();
        registrar_entrada(&db, id, 5, Some(350), None).unwrap();
        registrar_entrada(&db, id, -2, None, Some("Rotos".into())).unwrap();
        let a = &articulos(&db.conexion().unwrap()).unwrap()[0];
        assert_eq!((a.existencias, a.costo_minor), (4, Some(350)));
        assert_eq!(
            registrar_entrada(&db, id, 0, None, None),
            Err(ScError::InvalidInput)
        );
        let suelto = crear_articulo(
            &db,
            &NuevoArticulo {
                con_existencias: false,
                nombre: "Corte".into(),
                ..pan(9)
            },
        )
        .unwrap();
        assert_eq!(
            registrar_entrada(&db, suelto, 1, None, None),
            Err(ScError::NotFound)
        );
    }

    #[test]
    fn sin_costo_no_se_inventa_la_ganancia() {
        let db = crate::perfil::pruebas::base_con_perfil();
        registrar_venta(&db, &vender(None, 2, "transfer")).unwrap();
        let r = resumen(&db.conexion().unwrap(), HOY, HOY).unwrap();
        assert_eq!((r.ganancia_minor, r.sin_costo), (0, 2));
        assert_eq!(r.articulos[0].ganancia_minor, None);
    }

    #[test]
    fn la_caja_empieza_con_lo_que_se_conto_la_ultima_vez() {
        let db = crate::perfil::pruebas::base_con_perfil();
        cerrar_caja(&db, "2026-11-18", 0, 5_000, None).unwrap();
        registrar_venta(&db, &vender(None, 2, "cash")).unwrap();
        let ver = || caja(&db.conexion().unwrap(), HOY).unwrap();
        assert_eq!((ver().base_minor, ver().contado_minor), (5_000, None));
        cerrar_caja(&db, HOY, 5_000, 5_900, Some("Faltó cambio".into())).unwrap();
        cerrar_caja(&db, HOY, 5_000, 6_000, None).unwrap();
        assert_eq!((ver().contado_minor, ver().nota), (Some(6_000), None));
        assert_eq!(cuantos(&db, "shop_day_closes"), 2);
    }

    #[test]
    fn el_negocio_es_uno_y_su_logo_tiene_que_ser_una_imagen_pequena() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let n = Negocio {
            nombre: "La Esquina".into(),
            contacto: None,
            logo: Some("data:image/webp;base64,AAAA".into()),
            cuenta: Some(1),
        };
        guardar_negocio(&db, &n).unwrap();
        guardar_negocio(&db, &n).unwrap();
        assert_eq!(cuantos(&db, "shop_profiles"), 1);
        assert_eq!(negocio(&db.conexion().unwrap()).unwrap(), Some(n.clone()));
        for logo in [
            "https://ejemplo.com/a.png",
            "data:text/html;base64,AAAA",
            "data:image/png;base64,<b>",
        ] {
            let malo = Negocio {
                logo: Some(logo.into()),
                ..n.clone()
            };
            assert_eq!(guardar_negocio(&db, &malo), Err(ScError::InvalidInput));
        }
    }
}

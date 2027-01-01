//! Control de inversiones: acciones, ETF, criptomonedas y fondos.
//!
//! Funciona 100 % offline con precios escritos a mano. Solo si la persona activa
//! «cotización en línea» en una inversión, y además consiente el servicio en
//! Ajustes > Privacidad, se pide el precio público tras la puerta única de red.
//! Nunca se piden llaves privadas ni credenciales de bróker.
//!
//! Costo promedio ponderado: una compra sube el costo; una venta realiza
//! ganancia contra el costo promedio vigente y no lo cambia.
//!
//! Sin coma flotante (ADR-012): montos en centésimas (`*_minor`); cantidades y
//! precios por unidad en decimal fijo de ocho cifras (`*_e8`, ver `dinero`), que
//! viajan a la interfaz como texto decimal exacto.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::dinero::{a_e8, e8_a_minor, producto_e8_a_minor, redondear, texto_e8};
use crate::error::{ScError, ScResult};
use crate::fechas;

pub const TIPOS: [&str; 5] = ["stock", "etf", "crypto", "fund", "other"];

/// Tope de una comisión, en centésimas (diez billones de unidades de la moneda).
const MAXIMO_MINOR: i64 = 1_000_000_000_000_000;

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaInversion {
    pub simbolo: String,
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub cotizacion_en_linea: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct NuevaOperacion {
    #[ts(type = "number")]
    pub inversion: i64,
    /// `buy`, `sell`, `dividend` o `fee`.
    pub lado: String,
    /// Unidades, en texto decimal (`"0.00012345"`).
    pub cantidad: String,
    /// Precio por unidad en texto decimal (en un dividendo o comisión, el monto total).
    pub precio: String,
    #[ts(type = "number")]
    pub comision_minor: i64,
    pub fecha: String,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Operacion {
    #[ts(type = "number")]
    pub id: i64,
    pub lado: String,
    /// Unidades × 10^8; a la interfaz va `cantidad`.
    #[serde(skip)]
    pub cantidad_e8: i64,
    /// Precio por unidad × 10^8 (o el monto total en un dividendo o comisión).
    #[serde(skip)]
    pub precio_e8: i64,
    /// `cantidad_e8` en texto decimal.
    pub cantidad: String,
    /// `precio_e8` en texto decimal.
    pub precio: String,
    #[ts(type = "number")]
    pub comision_minor: i64,
    pub fecha: String,
    pub nota: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Posicion {
    /// Unidades que quedan, × 10^8.
    #[serde(skip)]
    pub cantidad_e8: i64,
    /// Unidades que quedan, en texto decimal.
    pub cantidad: String,
    /// Costo promedio por unidad, en texto decimal.
    pub costo_promedio: String,
    #[ts(type = "number")]
    pub costo_total_minor: i64,
    #[ts(type = "number")]
    pub ganancia_realizada_minor: i64,
    #[ts(type = "number")]
    pub dividendos_minor: i64,
    #[ts(type = "number")]
    pub comisiones_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Inversion {
    #[ts(type = "number")]
    pub id: i64,
    pub simbolo: String,
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    /// Último precio por unidad, en texto decimal.
    pub ultimo_precio: Option<String>,
    pub precio_del: Option<String>,
    pub cotizacion_en_linea: bool,
    pub posicion: Posicion,
    #[ts(type = "number | null")]
    pub valor_actual_minor: Option<i64>,
    #[ts(type = "number | null")]
    pub ganancia_no_realizada_minor: Option<i64>,
    /// Peso en el portafolio, en puntos básicos (0..=10 000).
    pub peso_bp: u32,
    pub operaciones: Vec<Operacion>,
}

/// Recorre las operaciones en orden y calcula la posición. Pura y en enteros: una
/// venta saca del costo la parte proporcional a lo vendido, sin pasar por un
/// promedio redondeado, así que vender todo deja el costo en cero exacto.
#[must_use]
pub fn posicion(ops: &[Operacion]) -> Posicion {
    let mut cantidad: i64 = 0;
    let mut costo: i64 = 0;
    let mut p = Posicion::default();
    for o in ops {
        p.comisiones_minor += o.comision_minor;
        match o.lado.as_str() {
            "buy" => {
                costo += producto_e8_a_minor(o.cantidad_e8, o.precio_e8) + o.comision_minor;
                cantidad += o.cantidad_e8;
            }
            "sell" => {
                let q = o.cantidad_e8.min(cantidad);
                let sale = if q == cantidad {
                    costo
                } else {
                    redondear(i128::from(costo) * i128::from(q), i128::from(cantidad))
                };
                p.ganancia_realizada_minor +=
                    producto_e8_a_minor(q, o.precio_e8) - sale - o.comision_minor;
                costo -= sale;
                cantidad -= q;
            }
            "dividend" => p.dividendos_minor += e8_a_minor(o.precio_e8),
            _ => p.ganancia_realizada_minor -= e8_a_minor(o.precio_e8),
        }
    }
    p.cantidad_e8 = cantidad;
    p.cantidad = texto_e8(cantidad);
    p.costo_total_minor = costo;
    // Promedio por unidad en e8: centésimas × 10^6 / unidades.
    p.costo_promedio = texto_e8(if cantidad > 0 {
        redondear(
            i128::from(costo) * 100_000_000_000_000,
            i128::from(cantidad),
        )
    } else {
        0
    });
    p
}

fn simbolo_valido(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 20
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c))
}

pub fn crear(db: &BaseDeDatos, i: &NuevaInversion) -> ScResult<i64> {
    if !simbolo_valido(&i.simbolo)
        || i.nombre.trim().is_empty()
        || i.nombre.chars().count() > 80
        || !TIPOS.contains(&i.tipo.as_str())
        || !crate::perfil::moneda_valida(&i.moneda)
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO investments (symbol, name, kind, currency, quote_online) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![i.simbolo.to_ascii_uppercase(), i.nombre.trim(), i.tipo, i.moneda, i.cotizacion_en_linea],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn editar(db: &BaseDeDatos, id: i64, i: &NuevaInversion) -> ScResult<()> {
    if !simbolo_valido(&i.simbolo)
        || i.nombre.trim().is_empty()
        || !TIPOS.contains(&i.tipo.as_str())
        || !crate::perfil::moneda_valida(&i.moneda)
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE investments SET symbol = ?2, name = ?3, kind = ?4, currency = ?5, quote_online = ?6 WHERE id = ?1",
        params![id, i.simbolo.to_ascii_uppercase(), i.nombre.trim(), i.tipo, i.moneda, i.cotizacion_en_linea],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn archivar(db: &BaseDeDatos, id: i64, archivar: bool) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute(
        "UPDATE investments SET archived = ?2 WHERE id = ?1",
        params![id, archivar],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn borrar(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM investments WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

pub fn operar(db: &BaseDeDatos, o: &NuevaOperacion) -> ScResult<i64> {
    let cantidad = a_e8(&o.cantidad).ok_or(ScError::InvalidInput)?;
    let precio = a_e8(&o.precio).ok_or(ScError::InvalidInput)?;
    if !matches!(o.lado.as_str(), "buy" | "sell" | "dividend" | "fee")
        || !(0..=MAXIMO_MINOR).contains(&o.comision_minor)
        || (matches!(o.lado.as_str(), "buy" | "sell") && cantidad == 0)
        || fechas::de_clave(&o.fecha).is_none()
    {
        return Err(ScError::InvalidInput);
    }
    let conn = db.conexion()?;
    conn.execute(
        "INSERT INTO investment_trades (investment_id, side, quantity_e8, price_e8, fee_minor, occurred_on, note)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![o.inversion, o.lado, cantidad, precio, o.comision_minor, o.fecha, o.nota],
    )
    .map_err(fallo)?;
    Ok(conn.last_insert_rowid())
}

pub fn borrar_operacion(db: &BaseDeDatos, id: i64) -> ScResult<()> {
    let conn = db.conexion()?;
    conn.execute("DELETE FROM investment_trades WHERE id = ?1", [id])
        .map_err(fallo)?;
    Ok(())
}

/// Fija el precio actual por unidad (a mano o desde una cotización), en texto decimal.
pub fn fijar_precio(conn: &Connection, id: i64, precio: &str) -> ScResult<()> {
    fijar_precio_e8(conn, id, a_e8(precio).ok_or(ScError::InvalidInput)?)
}

fn fijar_precio_e8(conn: &Connection, id: i64, precio: i64) -> ScResult<()> {
    conn.execute(
        "UPDATE investments SET last_price_e8 = ?2, last_price_at = ?3 WHERE id = ?1",
        params![id, precio, fechas::texto(fechas::ahora())],
    )
    .map_err(fallo)?;
    Ok(())
}

fn operaciones(conn: &Connection, id: i64) -> ScResult<Vec<Operacion>> {
    let mut st = conn
        .prepare("SELECT id, side, quantity_e8, price_e8, fee_minor, occurred_on, note FROM investment_trades WHERE investment_id = ?1 ORDER BY occurred_on, id")
        .map_err(fallo)?;
    let filas = st
        .query_map([id], |f| {
            let (cantidad_e8, precio_e8): (i64, i64) = (f.get(2)?, f.get(3)?);
            Ok(Operacion {
                id: f.get(0)?,
                lado: f.get(1)?,
                cantidad_e8,
                precio_e8,
                cantidad: texto_e8(cantidad_e8),
                precio: texto_e8(precio_e8),
                comision_minor: f.get(4)?,
                fecha: f.get(5)?,
                nota: f.get(6)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

pub fn listar(conn: &Connection) -> ScResult<Vec<Inversion>> {
    let mut st = conn
        .prepare("SELECT id, symbol, name, kind, currency, last_price_e8, last_price_at, quote_online FROM investments WHERE archived = 0 ORDER BY kind, symbol")
        .map_err(fallo)?;
    let base: Vec<_> = st
        .query_map([], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, String>(2)?,
                f.get::<_, String>(3)?,
                f.get::<_, String>(4)?,
                f.get::<_, Option<i64>>(5)?,
                f.get::<_, Option<String>>(6)?,
                f.get::<_, bool>(7)?,
            ))
        })
        .map_err(fallo)?
        .collect::<Result<_, _>>()
        .map_err(fallo)?;
    let mut v: Vec<Inversion> = base
        .into_iter()
        .map(
            |(id, simbolo, nombre, tipo, moneda, precio, del, en_linea)| {
                let ops = operaciones(conn, id)?;
                let p = posicion(&ops);
                let valor = precio.map(|x| producto_e8_a_minor(p.cantidad_e8, x));
                Ok(Inversion {
                    id,
                    simbolo,
                    nombre,
                    tipo,
                    moneda,
                    ultimo_precio: precio.map(texto_e8),
                    precio_del: del,
                    cotizacion_en_linea: en_linea,
                    ganancia_no_realizada_minor: valor.map(|x| x - p.costo_total_minor),
                    valor_actual_minor: valor,
                    posicion: p,
                    peso_bp: 0,
                    operaciones: ops,
                })
            },
        )
        .collect::<ScResult<_>>()?;
    repartir_pesos(conn, &mut v)?;
    Ok(v)
}

/// El valor con el que cuenta una inversión: el de mercado si hay precio, y si no, lo
/// que costó.
fn valor_minor(i: &Inversion) -> i64 {
    i.valor_actual_minor.unwrap_or(i.posicion.costo_total_minor)
}

/// Parte de `total` que es `valor`, en puntos básicos.
fn puntos_basicos(valor: i64, total: i64) -> u32 {
    u32::try_from(redondear(i128::from(valor) * 10_000, i128::from(total)).clamp(0, 10_000))
        .unwrap_or(0)
}

/// El peso de cada inversión en todo el portafolio, en la moneda principal. Si a
/// alguna moneda le falta tasa, sumar sería inventar un tipo de cambio: entonces el
/// peso se calcula dentro de cada moneda, que sigue siendo cierto.
fn repartir_pesos(conn: &Connection, v: &mut [Inversion]) -> ScResult<()> {
    let base = crate::perfil::moneda(conn)?;
    let mut en_base = Vec::with_capacity(v.len());
    for i in v.iter() {
        en_base.push(if i.moneda == base {
            Some(valor_minor(i))
        } else {
            crate::laboratorio::convertir(conn, valor_minor(i), &i.moneda, &base)?
        });
    }
    if en_base.iter().all(Option::is_some) {
        let total: i64 = en_base.iter().flatten().sum();
        if total > 0 {
            for (i, x) in v.iter_mut().zip(en_base.iter().flatten()) {
                i.peso_bp = puntos_basicos(*x, total);
            }
        }
        return Ok(());
    }
    let mut totales: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for i in v.iter() {
        *totales.entry(i.moneda.clone()).or_default() += valor_minor(i);
    }
    for i in v.iter_mut() {
        let t = totales.get(&i.moneda).copied().unwrap_or(0);
        if t > 0 {
            i.peso_bp = puntos_basicos(valor_minor(i), t);
        }
    }
    Ok(())
}

// --- Cotizaciones en línea (opt-in) -------------------------------------------

// Los precios se leen del texto tal cual llega, sin pasar por coma flotante.

/// Lee el precio de cierre (× 10^8) de la respuesta CSV de la fuente pública de acciones.
#[must_use]
pub fn leer_csv_stooq(texto: &str) -> Option<i64> {
    let mut lineas = texto.lines();
    let cab: Vec<&str> = lineas.next()?.split(',').collect();
    let fila: Vec<&str> = lineas.next()?.split(',').collect();
    let i = cab.iter().position(|c| c.eq_ignore_ascii_case("close"))?;
    a_e8(fila.get(i)?).filter(|x| *x > 0)
}

/// Lee el precio (× 10^8) de la respuesta JSON de la fuente pública de criptomonedas.
#[must_use]
pub fn leer_json_cripto(json: &serde_json::Value, id: &str, moneda: &str) -> Option<i64> {
    match json.get(id)?.get(moneda.to_ascii_lowercase())? {
        serde_json::Value::Number(n) => a_e8(&n.to_string()).filter(|x| *x > 0),
        _ => None,
    }
}

/// La moneda en la que cotiza un símbolo de la fuente pública, por el sufijo de su bolsa.
#[must_use]
pub fn moneda_de_bolsa(simbolo: &str) -> Option<&'static str> {
    match simbolo.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "us" => Some("USD"),
        "de" => Some("EUR"),
        "jp" => Some("JPY"),
        "hk" => Some("HKD"),
        "hu" => Some("HUF"),
        _ => None,
    }
}

/// Actualiza las inversiones con cotización en línea. Devuelve cuántas cambió. Un precio en
/// otra moneda que la de la inversión no se guarda: 250 dólares no son 250 pesos. Si una
/// fuente falla, las demás siguen; solo es un error cuando no se pudo consultar ninguna.
pub fn actualizar_cotizaciones(db: &BaseDeDatos, red: &crate::net::Red) -> ScResult<u32> {
    use crate::net::Servicio;
    let pedidas: Vec<(i64, String, String, String)> = {
        let conn = db.conexion()?;
        let mut st = conn
            .prepare("SELECT id, symbol, kind, currency FROM investments WHERE quote_online = 1 AND archived = 0")
            .map_err(fallo)?;
        let v = st
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)))
            .map_err(fallo)?
            .collect::<Result<_, _>>()
            .map_err(fallo)?;
        v
    };
    let (mut n, mut leidas, mut error) = (0, 0, None);
    for (id, simbolo, tipo, moneda) in pedidas {
        let precio = if tipo == "crypto" {
            let clave = simbolo.to_ascii_lowercase();
            let url = format!(
                "https://api.coingecko.com/api/v3/simple/price?ids={clave}&vs_currencies={}",
                moneda.to_ascii_lowercase()
            );
            let bytes = match red.obtener(Servicio::Cripto, &url, &[]) {
                Ok(b) => b,
                Err(e) => {
                    error.get_or_insert(e);
                    continue;
                }
            };
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .ok()
                .and_then(|j| leer_json_cripto(&j, &clave, &moneda))
        } else if moneda_de_bolsa(&simbolo).is_some_and(|m| m != moneda) {
            None
        } else {
            let url = format!(
                "https://stooq.com/q/l/?s={}&f=sd2t2ohlcv&h&e=csv",
                simbolo.to_ascii_lowercase()
            );
            let bytes = match red.obtener(Servicio::Cotizaciones, &url, &[]) {
                Ok(b) => b,
                Err(e) => {
                    error.get_or_insert(e);
                    continue;
                }
            };
            leer_csv_stooq(&String::from_utf8_lossy(&bytes))
        };
        leidas += 1;
        if let Some(p) = precio {
            let conn = db.conexion()?;
            fijar_precio_e8(&conn, id, p)?;
            n += 1;
        }
    }
    match error {
        Some(e) if leidas == 0 => Err(e),
        _ => Ok(n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(lado: &str, q: &str, p: &str) -> Operacion {
        let (cantidad_e8, precio_e8) = (a_e8(q).unwrap(), a_e8(p).unwrap());
        Operacion {
            id: 0,
            lado: lado.into(),
            cantidad_e8,
            precio_e8,
            cantidad: q.into(),
            precio: p.into(),
            comision_minor: 0,
            fecha: "2026-01-01".into(),
            nota: None,
        }
    }

    fn nueva(simbolo: &str, moneda: &str) -> NuevaInversion {
        NuevaInversion {
            simbolo: simbolo.into(),
            nombre: simbolo.into(),
            tipo: "stock".into(),
            moneda: moneda.into(),
            cotizacion_en_linea: false,
        }
    }

    fn compra(inversion: i64, cantidad: &str, precio: &str) -> NuevaOperacion {
        NuevaOperacion {
            inversion,
            lado: "buy".into(),
            cantidad: cantidad.into(),
            precio: precio.into(),
            comision_minor: 0,
            fecha: "2026-01-01".into(),
            nota: None,
        }
    }

    #[test]
    fn el_peso_suma_todo_el_portafolio_en_la_moneda_principal() {
        let db = crate::db::BaseDeDatos::en_memoria().unwrap();
        crate::perfil::completar_bienvenida(&db, &crate::perfil::pruebas::bienvenida()).unwrap();
        let usd = crear(&db, &nueva("VOO", "USD")).unwrap();
        let cop = crear(&db, &nueva("PFB", "COP")).unwrap();
        operar(&db, &compra(usd, "1", "100")).unwrap();
        operar(&db, &compra(cop, "1", "400000")).unwrap();
        // Sin tasa no se inventa un cambio: cada moneda pesa por su cuenta.
        let pesos = |db: &crate::db::BaseDeDatos| {
            listar(&db.conexion().unwrap())
                .unwrap()
                .iter()
                .map(|i| i.peso_bp)
                .collect::<Vec<_>>()
        };
        assert_eq!(pesos(&db), [10_000, 10_000]);
        // Con tasa, 100 USD a 4.000 = 400.000 COP: mitad y mitad del total.
        crate::laboratorio::fijar_tasa(&db.conexion().unwrap(), "USD", "COP", 4_000.0, "manual")
            .unwrap();
        assert_eq!(pesos(&db), [5_000, 5_000]);
    }

    #[test]
    fn costo_promedio_y_ganancia_realizada() {
        let p = posicion(&[
            op("buy", "10", "100"),
            op("buy", "10", "200"),
            op("sell", "5", "300"),
        ]);
        assert_eq!(p.costo_promedio, "150");
        assert_eq!(p.cantidad, "15");
        assert_eq!(p.costo_total_minor, 225_000);
        assert_eq!(p.ganancia_realizada_minor, 75_000);
    }

    #[test]
    fn la_moneda_de_un_simbolo_sale_de_su_bolsa() {
        assert_eq!(moneda_de_bolsa("AAPL.US"), Some("USD"));
        assert_eq!(moneda_de_bolsa("sap.de"), Some("EUR"));
        assert_eq!(moneda_de_bolsa("ECOPETROL"), None);
    }

    #[test]
    fn una_cripto_de_fracciones_de_centavo_no_pierde_precision() {
        // 12.345.678,9 unidades a 0,00001234: la suma flotante acumulaba error; en
        // enteros vender todo deja el costo en cero exacto.
        let p = posicion(&[
            op("buy", "12345678.9", "0.00001234"),
            op("buy", "0.1", "0.00001234"),
            op("sell", "12345679", "0.00002"),
        ]);
        assert_eq!(p.cantidad, "0");
        assert_eq!(p.costo_total_minor, 0);
        assert_eq!(p.costo_promedio, "0");
        // Costo 152,35 (152,345679... redondeado); venta 246,91.
        assert_eq!(p.ganancia_realizada_minor, 24_691 - 15_235);
    }

    #[test]
    fn el_precio_y_la_operacion_rechazan_lo_que_no_es_un_numero() {
        let db = crate::db::BaseDeDatos::en_memoria().unwrap();
        crate::perfil::completar_bienvenida(&db, &crate::perfil::pruebas::bienvenida()).unwrap();
        let id = crear(&db, &nueva("BTC", "USD")).unwrap();
        for (q, p) in [("-1", "1"), ("1", "NaN"), ("0", "1"), ("1", "1e30")] {
            assert!(operar(&db, &compra(id, q, p)).is_err(), "{q} × {p}");
        }
        let conn = db.conexion().unwrap();
        assert!(fijar_precio(&conn, id, "-3").is_err());
        fijar_precio(&conn, id, "0.000012345").unwrap();
        operar(&db, &compra(id, "1000000", "0.00001")).unwrap();
        let i = &listar(&conn).unwrap()[0];
        assert_eq!(i.ultimo_precio.as_deref(), Some("0.00001235"));
        assert_eq!(i.valor_actual_minor, Some(1_235));
        assert_eq!(i.ganancia_no_realizada_minor, Some(235));
    }

    #[test]
    fn lee_las_fuentes_publicas() {
        let csv = "Symbol,Date,Time,Open,High,Low,Close,Volume\nAAPL.US,2026-12-18,22:00:00,1,2,0.5,251.3,100\n";
        assert_eq!(leer_csv_stooq(csv), Some(25_130_000_000));
        assert_eq!(leer_csv_stooq("Symbol,Close\nX,N/D\n"), None);
        let j = serde_json::json!({"bitcoin": {"usd": 101000.5}, "pepe": {"usd": 9.8e-6}});
        assert_eq!(
            leer_json_cripto(&j, "bitcoin", "USD"),
            Some(10_100_050_000_000)
        );
        assert_eq!(leer_json_cripto(&j, "pepe", "USD"), Some(980));
    }
}

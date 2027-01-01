//! Laboratorio financiero: calculadoras conectadas a los datos reales.
//!
//! Amortización (cuota fija, tabla mes a mes), interés compuesto con aportes,
//! impacto de abonos a capital (reducir plazo o cuota) y conversor multidivisa.
//! Las tasas de cambio se escriben a mano o, con consentimiento, se piden a una
//! fuente pública tras la puerta única de red.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use crate::db::{fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FilaAmortizacion {
    pub mes: u32,
    #[ts(type = "number")]
    pub cuota_minor: i64,
    #[ts(type = "number")]
    pub interes_minor: i64,
    #[ts(type = "number")]
    pub capital_minor: i64,
    #[ts(type = "number")]
    pub saldo_minor: i64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Amortizacion {
    #[ts(type = "number")]
    pub cuota_minor: i64,
    #[ts(type = "number")]
    pub total_intereses_minor: i64,
    pub meses: u32,
    pub tabla: Vec<FilaAmortizacion>,
}

/// Tabla de amortización de cuota fija con un abono extra mensual opcional
/// (que reduce el plazo). Pura.
#[must_use]
pub fn amortizar(capital: i64, ea_bp: u32, plazo: u16, extra_mensual: i64) -> Amortizacion {
    let cuota = crate::productos::costo_cuotas(capital, plazo.max(2), ea_bp).cuota_minor;
    let cuota = if plazo <= 1 { capital } else { cuota };
    let mut saldo = capital;
    let mut tabla = Vec::new();
    let mut mes = 0;
    while saldo > 0 && mes < 1200 {
        mes += 1;
        let interes = crate::deudas::interes_mensual(saldo, ea_bp);
        // La última cuota del plazo absorbe el residuo del redondeo de la cuota,
        // como hacen los bancos, en vez de abrir un mes extra de unos pesos.
        let pago = if mes >= u32::from(plazo.max(1)) {
            saldo + interes
        } else {
            (cuota + extra_mensual.max(0)).min(saldo + interes)
        };
        let capital_pagado = pago - interes;
        if capital_pagado <= 0 {
            break;
        }
        saldo -= capital_pagado;
        tabla.push(FilaAmortizacion {
            mes,
            cuota_minor: pago,
            interes_minor: interes,
            capital_minor: capital_pagado,
            saldo_minor: saldo,
        });
    }
    Amortizacion {
        cuota_minor: cuota,
        total_intereses_minor: tabla.iter().map(|f| f.interes_minor).sum(),
        meses: mes,
        tabla,
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Crecimiento {
    #[ts(type = "number")]
    pub final_minor: i64,
    #[ts(type = "number")]
    pub aportado_minor: i64,
    #[ts(type = "number")]
    pub rendimiento_minor: i64,
    /// Saldo al final de cada año.
    #[ts(type = "Array<number>")]
    pub por_ano: Vec<i64>,
}

/// Interés compuesto mensual con aporte al final de cada mes. Pura.
#[must_use]
pub fn interes_compuesto(inicial: i64, aporte_mensual: i64, ea_bp: u32, anos: u16) -> Crecimiento {
    let i = crate::deudas::tasa_mensual(ea_bp);
    let mut saldo = inicial as f64;
    let mut por_ano = Vec::new();
    for m in 1..=u32::from(anos) * 12 {
        saldo = saldo * (1.0 + i) + aporte_mensual as f64;
        if m % 12 == 0 {
            por_ano.push(saldo.round() as i64);
        }
    }
    let aportado = inicial + aporte_mensual * i64::from(anos) * 12;
    let final_ = saldo.round() as i64;
    Crecimiento {
        final_minor: final_,
        aportado_minor: aportado,
        rendimiento_minor: final_ - aportado,
        por_ano,
    }
}

/// Un abono único a capital: cuánto ahorra si se reduce el plazo o la cuota.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ImpactoAbonoCapital {
    pub meses_antes: u32,
    pub meses_despues: u32,
    #[ts(type = "number")]
    pub intereses_ahorrados_plazo_minor: i64,
    #[ts(type = "number")]
    pub cuota_nueva_minor: i64,
    #[ts(type = "number")]
    pub intereses_ahorrados_cuota_minor: i64,
}

/// Pura.
#[must_use]
pub fn abono_a_capital(
    saldo: i64,
    ea_bp: u32,
    meses_restantes: u16,
    abono: i64,
) -> ImpactoAbonoCapital {
    let antes = amortizar(saldo, ea_bp, meses_restantes, 0);
    let nuevo = (saldo - abono).max(0);
    // Reducir plazo: misma cuota, saldo menor.
    let mut s = nuevo;
    let mut meses = 0u32;
    let mut int_plazo = 0;
    while s > 0 && meses < 1200 {
        meses += 1;
        let i = crate::deudas::interes_mensual(s, ea_bp);
        int_plazo += i;
        s -= (antes.cuota_minor - i).max(1).min(s);
    }
    let cuota_nueva = amortizar(nuevo, ea_bp, meses_restantes, 0);
    ImpactoAbonoCapital {
        meses_antes: antes.meses,
        meses_despues: meses,
        intereses_ahorrados_plazo_minor: antes.total_intereses_minor - int_plazo,
        cuota_nueva_minor: cuota_nueva.cuota_minor,
        intereses_ahorrados_cuota_minor: antes.total_intereses_minor
            - cuota_nueva.total_intereses_minor,
    }
}

// --- Multidivisa --------------------------------------------------------------

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Tasa {
    pub moneda: String,
    pub base: String,
    /// Cuántas unidades de `base` vale una de `moneda`.
    pub tasa: f64,
    pub fecha: String,
    pub origen: String,
}

pub fn fijar_tasa(
    conn: &Connection,
    moneda: &str,
    base: &str,
    tasa: f64,
    origen: &str,
) -> ScResult<()> {
    if !crate::perfil::moneda_valida(moneda)
        || !crate::perfil::moneda_valida(base)
        || !tasa.is_finite()
        || tasa <= 0.0
        || moneda == base
    {
        return Err(ScError::InvalidInput);
    }
    conn.execute(
        "INSERT INTO exchange_rates (currency, base, rate, as_of, source) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (currency, base, as_of) DO UPDATE SET rate = excluded.rate, source = excluded.source",
        params![moneda, base, tasa, fechas::clave(fechas::hoy()), origen],
    )
    .map_err(fallo)?;
    Ok(())
}

pub fn tasas(conn: &Connection) -> ScResult<Vec<Tasa>> {
    let mut st = conn
        .prepare(
            "SELECT currency, base, rate, as_of, source FROM exchange_rates r
             WHERE as_of = (SELECT max(as_of) FROM exchange_rates x WHERE x.currency = r.currency AND x.base = r.base)
             ORDER BY currency",
        )
        .map_err(fallo)?;
    let filas = st
        .query_map([], |f| {
            Ok(Tasa {
                moneda: f.get(0)?,
                base: f.get(1)?,
                tasa: f.get(2)?,
                fecha: f.get(3)?,
                origen: f.get(4)?,
            })
        })
        .map_err(fallo)?;
    filas.collect::<Result<_, _>>().map_err(fallo)
}

/// La tasa más reciente de `de` a `a`, directa, inversa o cruzada por una
/// tercera moneda. `None` si no se puede calcular.
pub fn tasa_entre(conn: &Connection, de: &str, a: &str) -> ScResult<Option<f64>> {
    if de == a {
        return Ok(Some(1.0));
    }
    let directa = |x: &str, y: &str| -> ScResult<Option<f64>> {
        conn.query_row(
            "SELECT rate FROM exchange_rates WHERE currency = ?1 AND base = ?2 ORDER BY as_of DESC LIMIT 1",
            params![x, y],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)
    };
    if let Some(t) = directa(de, a)? {
        return Ok(Some(t));
    }
    if let Some(t) = directa(a, de)? {
        return Ok(Some(1.0 / t));
    }
    for t in tasas(conn)? {
        let x = if t.moneda == de {
            Some(t.tasa)
        } else if t.base == de {
            Some(1.0 / t.tasa)
        } else {
            None
        };
        let puente = if t.moneda == de { &t.base } else { &t.moneda };
        if let Some(x) = x {
            if let Some(y) = directa(puente, a)?.or(directa(a, puente)?.map(|v| 1.0 / v)) {
                return Ok(Some(x * y));
            }
        }
    }
    Ok(None)
}

/// Convierte un monto en unidades menores entre monedas.
pub fn convertir(conn: &Connection, monto_minor: i64, de: &str, a: &str) -> ScResult<Option<i64>> {
    Ok(tasa_entre(conn, de, a)?.map(|t| (monto_minor as f64 * t).round() as i64))
}

/// Convierte a la moneda del perfil y recuerda las que no se pudieron convertir.
pub struct Cambio<'a> {
    conn: &'a Connection,
    base: String,
    tasas: std::collections::BTreeMap<String, Option<f64>>,
}

impl<'a> Cambio<'a> {
    #[must_use]
    pub fn nuevo(conn: &'a Connection, base: String) -> Self {
        Self {
            conn,
            base,
            tasas: std::collections::BTreeMap::new(),
        }
    }

    /// Lo que vale en la moneda del perfil; cero si falta la tasa, y queda anotada.
    ///
    /// # Errors
    /// Si falla la base.
    pub fn a_base(&mut self, monto: i64, moneda: &str) -> ScResult<i64> {
        if moneda == self.base {
            return Ok(monto);
        }
        if !self.tasas.contains_key(moneda) {
            let t = tasa_entre(self.conn, moneda, &self.base)?;
            self.tasas.insert(moneda.to_owned(), t);
        }
        let tasa = self.tasas.get(moneda).copied().flatten();
        Ok(tasa.map_or(0, |t| (monto as f64 * t).round() as i64))
    }

    /// Las monedas que no se pudieron convertir.
    #[must_use]
    pub fn sin_tasa(self) -> Vec<String> {
        self.tasas
            .into_iter()
            .filter_map(|(m, t)| t.is_none().then_some(m))
            .collect()
    }
}

/// Pide las tasas públicas del día para la moneda principal (con consentimiento).
pub fn actualizar_tasas(db: &BaseDeDatos, red: &crate::net::Red) -> ScResult<u32> {
    let base = {
        let conn = db.conexion()?;
        crate::perfil::moneda(&conn)?
    };
    let url = format!("https://open.er-api.com/v6/latest/{base}");
    let bytes = red.obtener(crate::net::Servicio::TasasDeCambio, &url, &[])?;
    let json: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| ScError::NetworkFailure)?;
    let tasas = json
        .get("rates")
        .and_then(|r| r.as_object())
        .ok_or(ScError::NetworkFailure)?;
    let conn = db.conexion()?;
    let mut n = 0;
    for m in crate::perfil::MONEDAS {
        if m == base {
            continue;
        }
        // La respuesta da cuántas `m` vale una `base`; se guarda al revés.
        if let Some(x) = tasas
            .get(m)
            .and_then(serde_json::Value::as_f64)
            .filter(|x| *x > 0.0)
        {
            fijar_tasa(&conn, m, &base, 1.0 / x, "online")?;
            n += 1;
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_tabla_de_amortizacion_cierra_en_cero() {
        let a = amortizar(10_000_000, 1_800, 24, 0);
        assert_eq!(a.meses, 24);
        assert_eq!(a.tabla.last().unwrap().saldo_minor, 0);
        let con_extra = amortizar(10_000_000, 1_800, 24, 100_000);
        assert!(con_extra.meses < 24);
        assert!(con_extra.total_intereses_minor < a.total_intereses_minor);
    }

    #[test]
    fn interes_compuesto_sin_tasa_es_la_suma_de_aportes() {
        let c = interes_compuesto(100, 10, 0, 1);
        assert_eq!(c.final_minor, 220);
        assert_eq!(c.rendimiento_minor, 0);
    }

    #[test]
    fn un_abono_a_capital_ahorra_interes_por_plazo_o_por_cuota() {
        let i = abono_a_capital(20_000_000, 2_000, 36, 3_000_000);
        assert!(i.meses_despues < i.meses_antes);
        assert!(i.intereses_ahorrados_plazo_minor > i.intereses_ahorrados_cuota_minor);
        assert!(i.intereses_ahorrados_cuota_minor > 0);
    }

    #[test]
    fn convierte_directo_inverso_y_cruzado() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let conn = db.conexion().unwrap();
        fijar_tasa(&conn, "USD", "COP", 4_000.0, "manual").unwrap();
        fijar_tasa(&conn, "EUR", "COP", 4_400.0, "manual").unwrap();
        assert_eq!(convertir(&conn, 100, "USD", "COP").unwrap(), Some(400_000));
        assert_eq!(convertir(&conn, 400_000, "COP", "USD").unwrap(), Some(100));
        assert_eq!(convertir(&conn, 100, "EUR", "USD").unwrap(), Some(110));
    }

    #[test]
    fn la_amortizacion_termina_exactamente_en_el_plazo() {
        let a = amortizar(2_000_000_000, 1_800, 36, 0);
        assert_eq!(a.meses, 36);
        assert_eq!(a.tabla.last().unwrap().saldo_minor, 0);
        let ultima = a.tabla.last().unwrap().cuota_minor;
        assert!(
            (ultima - a.cuota_minor).abs() < 10_000,
            "la última cuota apenas cambia"
        );
        assert!(amortizar(2_000_000_000, 1_800, 36, 20_000_000).meses < 36);
    }
}

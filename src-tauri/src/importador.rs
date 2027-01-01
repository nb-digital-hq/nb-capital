//! Motor forense de extractos: CSV, OFX y PDF, y el QR de la factura electrónica.
//!
//! Todo ocurre en el equipo. Importar es en dos pasos: `analizar` lee el archivo
//! y devuelve una vista previa con cada fila clasificada (fecha, descripción,
//! monto con signo, categoría sugerida) y marcada si ya existe; `confirmar`
//! guarda solo las filas elegidas. Cada fila lleva una huella estable (fecha,
//! monto, descripción normalizada y su ordinal en el archivo) que el índice único
//! `(cuenta, huella)` usa para no duplicar al importar dos veces el mismo extracto.
//!
//! La categoría se sugiere primero por lo ya categorizado del mismo comercio y,
//! si no hay, por palabras clave de las categorías de fábrica.

use std::collections::HashSet;
use std::path::Path;

use chrono::{Datelike, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::db::{self, fallo, BaseDeDatos};
use crate::error::{ScError, ScResult};
use crate::fechas;

const MAX_ARCHIVO: u64 = 30 * 1024 * 1024;
const MAX_FILAS: usize = 20_000;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FilaImportada {
    pub indice: u32,
    pub fecha: String,
    pub descripcion: String,
    /// Con signo: negativo es un gasto.
    #[ts(type = "number")]
    pub monto_minor: i64,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    pub duplicada: bool,
    /// El movimiento que ya estaba anotado con ese monto en esas fechas, si lo hay.
    pub anotada: Option<String>,
    #[serde(skip)]
    pub huella: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct VistaPrevia {
    pub archivo: String,
    pub formato: String,
    #[ts(type = "number")]
    pub cuenta: i64,
    pub filas: Vec<FilaImportada>,
    /// Filas que no se pudieron leer.
    pub ignoradas: u32,
}

/// Un lote en espera de confirmación (vive en memoria del runtime).
#[derive(Debug, Clone)]
pub struct Lote {
    pub vista: VistaPrevia,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct Eleccion {
    pub indice: u32,
    #[ts(type = "number | null")]
    pub categoria: Option<i64>,
    /// Si la persona invirtió el signo en la vista previa.
    pub invertir: bool,
}

// --- Números y fechas ---------------------------------------------------------

/// Lee un monto escrito a mano o por un banco: `1.234.567,89`, `1,234,567.89`,
/// `-$ 12.000`, `(500.00)`, `12.000-`. Devuelve unidades menores con signo. Pura.
#[must_use]
pub fn leer_monto(texto: &str) -> Option<i64> {
    let t = texto.trim();
    if t.is_empty() {
        return None;
    }
    // Una fecha o una hora no son un monto: `01/12/2026` se leería como 1.122.026.
    if t.trim_matches(|c: char| !c.is_ascii_digit())
        .contains(['/', ':', '-'])
    {
        return None;
    }
    // El signo puede ir en cualquier lado: `-$ 12`, `US$ -12`, `12-`, `(12)`, `12 DB`.
    let mayus = t.to_uppercase();
    let negativo = t.contains(['-', '\u{2212}', '\u{2013}'])
        || (t.starts_with('(') && t.ends_with(')'))
        || mayus.ends_with("DB")
        || mayus.ends_with("DR");
    let limpio: String = t
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    if limpio.is_empty() || !limpio.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let ultimo_punto = limpio.rfind('.');
    let ultima_coma = limpio.rfind(',');
    let decimal = match (ultimo_punto, ultima_coma) {
        (Some(p), Some(c)) => Some(p.max(c)),
        // Un solo separador es de miles si deja tres cifras detrás y tres o menos delante:
        // `1.250` son mil doscientos cincuenta y `1250.500`, no.
        (Some(p), None) => (limpio.matches('.').count() == 1
            && (limpio.len() - p - 1 != 3 || p > 3 || p == 0))
            .then_some(p),
        (None, Some(c)) => (limpio.matches(',').count() == 1
            && (limpio.len() - c - 1 != 3 || c > 3 || c == 0))
            .then_some(c),
        (None, None) => None,
    };
    let (entero, frac) = match decimal {
        Some(i) => (&limpio[..i], &limpio[i + 1..]),
        None => (limpio.as_str(), ""),
    };
    let entero: String = entero.chars().filter(char::is_ascii_digit).collect();
    let mut frac: String = frac.chars().filter(char::is_ascii_digit).take(2).collect();
    while frac.len() < 2 {
        frac.push('0');
    }
    let n: i64 = format!("{}{frac}", if entero.is_empty() { "0" } else { &entero })
        .parse()
        .ok()?;
    (n <= crate::movimientos::MAX_MONTO).then_some(if negativo { -n } else { n })
}

const MESES: [[&str; 3]; 12] = [
    ["enero", "january", "janeiro"],
    ["febrero", "february", "fevereiro"],
    ["marzo", "march", "março"],
    ["abril", "april", "abril"],
    ["mayo", "may", "maio"],
    ["junio", "june", "junho"],
    ["julio", "july", "julho"],
    ["agosto", "august", "agosto"],
    ["septiembre", "september", "setembro"],
    ["octubre", "october", "outubro"],
    ["noviembre", "november", "novembro"],
    ["diciembre", "december", "dezembro"],
];

/// El mes que nombra una palabra, entera o abreviada (`dic`, `sept.`, `março`). Exacta:
/// «MARKET» no es marzo.
fn mes_de(palabra: &str) -> Option<u32> {
    let p = palabra.trim_end_matches('.').to_lowercase();
    if p.chars().count() < 3 {
        return None;
    }
    MESES
        .iter()
        .position(|nombres| {
            nombres.iter().any(|n| {
                *n == p
                    || (p.chars().count() <= 4 && n.starts_with(p.as_str()))
                    || (p == "marco" && *n == "março")
            })
        })
        .map(|i| i as u32 + 1)
}

/// Lee una fecha: `2026-12-01`, `01/12/2026`, `01-12-26`, `20261201`,
/// `1 dic 2026`, `01-DIC-2026`. Día antes que mes salvo en el formato ISO. Pura.
#[must_use]
pub fn leer_fecha(texto: &str) -> Option<NaiveDate> {
    leer_fecha_con(texto, false)
}

/// Como [`leer_fecha`], y con `mes_primero` lee `12/25/2026` como en Estados Unidos.
fn leer_fecha_con(texto: &str, mes_primero: bool) -> Option<NaiveDate> {
    let t = texto.trim().to_lowercase();
    let t = t
        .split(['t', ' '])
        .next()
        .filter(|x| x.len() >= 6 && x.chars().all(|c| c.is_ascii_digit() || "-/.".contains(c)))
        .map_or(t.clone(), str::to_owned);
    if t.len() >= 8 && t.as_bytes()[..8].iter().all(u8::is_ascii_digit) {
        return NaiveDate::parse_from_str(&t[..8], "%Y%m%d").ok();
    }
    let partes: Vec<&str> = t
        .split(|c: char| "-/., ".contains(c))
        .filter(|p| !p.is_empty() && *p != "de" && *p != "del")
        .collect();
    if partes.len() < 3 {
        return None;
    }
    let mes = |p: &str| p.parse().ok().or_else(|| mes_de(p));
    let (a, m, d) = if partes[0].len() == 4 && partes[0].parse::<i32>().is_ok() {
        (
            partes[0].parse::<i32>().ok()?,
            mes(partes[1])?,
            partes[2].parse::<u32>().ok()?,
        )
    } else {
        if !matches!(partes[2].len(), 2 | 4) {
            return None;
        }
        let ano: i32 = partes[2].parse().ok()?;
        let ano = if ano < 100 { 2000 + ano } else { ano };
        // `Dec 25, 2026` nombra el mes: no hay duda del orden.
        if mes_primero || mes_de(partes[0]).is_some() {
            (ano, mes(partes[0])?, partes[1].parse::<u32>().ok()?)
        } else {
            (ano, mes(partes[1])?, partes[0].parse::<u32>().ok()?)
        }
    };
    NaiveDate::from_ymd_opt(a, m, d).filter(|_| (1900..2200).contains(&a))
}

/// Si las fechas de un extracto van con el mes delante. Lo dice la primera que solo puede
/// leerse de una forma (`12/25/2026`); si todas valen de las dos, manda `por_defecto`.
fn mes_primero<'a>(fechas: impl Iterator<Item = &'a str>, por_defecto: bool) -> bool {
    for f in fechas {
        let mut n = f
            .trim()
            .split(['/', '-', '.', ' '])
            .take(2)
            .map(|p| (p.len() <= 2).then(|| p.parse::<u32>().ok()).flatten());
        if let (Some(Some(a)), Some(Some(b))) = (n.next(), n.next()) {
            if a > 12 && b <= 12 {
                return false;
            }
            if b > 12 && a <= 12 {
                return true;
            }
        }
    }
    por_defecto
}

/// Lo que se sabe de la cuenta y ayuda a leer su extracto.
#[derive(Debug, Clone, Copy, Default)]
pub struct Contexto {
    /// La persona vive donde el mes va delante.
    pub mes_primero: bool,
    /// En una tarjeta, lo que sale sin signo son compras y los pagos van en negativo.
    pub tarjeta: bool,
}

fn normalizar(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn huella(fecha: &str, monto: i64, descripcion: &str, ordinal: u32) -> String {
    let mut h = Sha256::new();
    h.update(format!(
        "{fecha}\u{1f}{monto}\u{1f}{}\u{1f}{ordinal}",
        normalizar(descripcion)
    ));
    h.finalize()
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Filas crudas: `(fecha, descripción, monto con signo, id externo opcional)`.
type Cruda = (NaiveDate, String, i64, Option<String>);

/// Una fila antes de decidir si entró o salió dinero.
struct SinSigno {
    fecha: NaiveDate,
    descripcion: String,
    /// Con el signo del archivo, si lo trae.
    monto: i64,
    /// El archivo dice de qué lado va (un signo, su columna o su tipo).
    seguro: bool,
    saldo: Option<i64>,
}

/// Decide el signo de cada fila. Por orden: lo que dice el archivo; el saldo que deja
/// (si subió justo ese monto, entró dinero); en una tarjeta, al revés que en una cuenta;
/// y por último lo que dice el texto. Con `positivo_entra`, un monto sin signo es dinero
/// que entró: así son los CSV y no los PDF, donde la falta de signo no dice nada.
fn con_signo(
    filas: Vec<SinSigno>,
    saldo_inicial: Option<i64>,
    tarjeta: bool,
    positivo_entra: bool,
    segun_texto: impl Fn(&str) -> bool,
) -> Vec<Cruda> {
    let saldos: Vec<Option<i64>> = filas.iter().map(|f| f.saldo).collect();
    let por_saldo = |i: usize, m: i64| -> Option<i64> {
        let suyo = saldos[i]?;
        // De arriba abajo, el saldo anterior es el de la fila previa; si el extracto
        // empieza por lo más reciente, el de la siguiente.
        let vecinos = [
            if i == 0 { saldo_inicial } else { saldos[i - 1] },
            saldos.get(i + 1).copied().flatten(),
        ];
        vecinos.into_iter().flatten().find_map(|anterior| {
            [m, -m]
                .into_iter()
                .find(|x| anterior.checked_add(*x) == Some(suyo))
        })
    };
    // Las compras son mayoría en una tarjeta. Si la mayoría va sin signo, el signo menos
    // marca los pagos y hay que darle la vuelta a todo.
    let negativas = filas.iter().filter(|f| f.monto < 0).count();
    let tarjeta_al_reves = tarjeta && negativas * 2 < filas.len();
    let hay_signos = negativas > 0;
    filas
        .into_iter()
        .enumerate()
        .map(|(i, f)| {
            let monto = if f.seguro {
                f.monto
            } else if let Some(m) = por_saldo(i, f.monto.abs()) {
                m
            } else if tarjeta_al_reves {
                let pago_sin_signo = !hay_signos && segun_texto(&f.descripcion);
                if pago_sin_signo {
                    f.monto
                } else {
                    -f.monto
                }
            } else if f.monto < 0 || positivo_entra || tarjeta || segun_texto(&f.descripcion) {
                f.monto
            } else {
                -f.monto
            };
            (f.fecha, f.descripcion, monto, None)
        })
        .collect()
}

// --- CSV ----------------------------------------------------------------------

fn separar_csv(linea: &str, sep: char) -> Vec<String> {
    let mut v = Vec::new();
    let mut actual = String::new();
    let mut comillas = false;
    let mut chars = linea.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if comillas && chars.peek() == Some(&'"') => {
                actual.push('"');
                chars.next();
            }
            '"' => comillas = !comillas,
            c if c == sep && !comillas => v.push(std::mem::take(&mut actual)),
            c => actual.push(c),
        }
    }
    v.push(actual);
    v.into_iter().map(|s| s.trim().to_owned()).collect()
}

/// Las líneas de un CSV, sin partir los campos entre comillas que ocupan varias.
fn lineas_csv(texto: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut abierta = false;
    for l in texto.lines() {
        match v.last_mut().filter(|_| abierta) {
            // Unas comillas que nunca se cierran no se tragan el resto del archivo.
            Some(u) if u.len() < 4_000 => {
                u.push(' ');
                u.push_str(l);
            }
            _ if l.trim().is_empty() => continue,
            _ => v.push(l.to_owned()),
        }
        abierta = v
            .last()
            .is_some_and(|u| !u.matches('"').count().is_multiple_of(2));
    }
    v
}

fn sin_tildes(s: &str) -> String {
    normalizar(s)
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ã' | 'â' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'õ' | 'ô' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            otro => otro,
        })
        .collect()
}

/// La columna que se llama como uno de `nombres`; si no hay, la primera que empieza así.
/// Las de `excepto` no cuentan: «Monto débito» no es la columna del monto.
fn columna(cab: &[String], nombres: &[&str], excepto: &[&str]) -> Option<usize> {
    let vale = |c: &&String| !excepto.iter().any(|x| c.contains(x));
    cab.iter()
        .position(|c| vale(&c) && nombres.contains(&c.as_str()))
        .or_else(|| {
            cab.iter()
                .position(|c| vale(&c) && nombres.iter().any(|n| c.starts_with(n)))
        })
        .or_else(|| {
            cab.iter().position(|c| {
                vale(&c)
                    && c.split(|x: char| !x.is_alphanumeric())
                        .any(|p| nombres.contains(&p))
            })
        })
}

const DEBITO: [&str; 9] = [
    "debito", "debitos", "debit", "cargo", "cargos", "retiro", "retiros", "salida", "egreso",
];
const CREDITO: [&str; 10] = [
    "credito",
    "creditos",
    "credit",
    "abono",
    "abonos",
    "deposito",
    "depositos",
    "entrada",
    "ingreso",
    "deposit",
];
const FECHA: [&str; 4] = ["fecha", "date", "data", "fec"];

/// Qué hay en cada columna de un CSV.
#[derive(Default)]
struct Columnas {
    fecha: usize,
    descripcion: Option<usize>,
    monto: Option<usize>,
    debito: Option<usize>,
    credito: Option<usize>,
    saldo: Option<usize>,
    tipo: Option<usize>,
}

impl Columnas {
    /// Por los nombres de la cabecera. `None` si no nombra una fecha y un monto.
    fn de_cabecera(cab: &[String]) -> Option<Self> {
        let cab: Vec<String> = cab.iter().map(|c| sin_tildes(c)).collect();
        let fecha = columna(&cab, &FECHA, &[])?;
        let otras: Vec<&str> = FECHA.to_vec();
        let mut no_monto = otras.clone();
        no_monto.extend(DEBITO);
        no_monto.extend(CREDITO);
        no_monto.extend(["saldo", "balance", "tipo", "type", "moneda", "currency"]);
        let mut no_saldo = otras.clone();
        no_saldo.extend(["saldo", "balance", "tipo", "type"]);
        let mut c = Self {
            fecha,
            descripcion: None,
            monto: columna(
                &cab,
                &[
                    "valor", "monto", "amount", "importe", "value", "cantidad", "total",
                ],
                &no_monto,
            ),
            debito: columna(&cab, &DEBITO, &no_saldo),
            credito: columna(&cab, &CREDITO, &no_saldo),
            saldo: columna(&cab, &["saldo", "balance"], &otras),
            tipo: columna(
                &cab,
                &[
                    "tipo",
                    "type",
                    "naturaleza",
                    "d/c",
                    "dc",
                    "signo",
                    "operacion",
                ],
                &otras,
            ),
        };
        if c.monto.is_none() && c.debito.is_none() && c.credito.is_none() {
            return None;
        }
        // «Débito/Crédito» en una sola columna dice de qué lado va el monto.
        if c.debito.is_some() && c.debito == c.credito {
            c.tipo = c.tipo.or(c.debito);
            (c.debito, c.credito) = (None, None);
        }
        c.descripcion = columna(
            &cab,
            &[
                "descripcion",
                "description",
                "concepto",
                "detalle",
                "detalles",
                "details",
                "descricao",
                "historico",
                "lancamento",
                "glosa",
                "movimiento",
                "transaccion",
                "comercio",
                "establecimiento",
                "merchant",
                "payee",
                "name",
                "nombre",
                "memo",
                "narrative",
                "referencia",
                "reference",
            ],
            &otras,
        )
        .filter(|i| ![Some(c.fecha), c.monto, c.debito, c.credito, c.saldo].contains(&Some(*i)));
        Some(c)
    }

    /// Sin cabecera: por lo que contienen las filas.
    fn de_contenido(filas: &[Vec<String>], mes_primero: bool) -> Option<Self> {
        let muestra = &filas[..filas.len().min(50)];
        let ancho = muestra.iter().map(Vec::len).max()?;
        let cuantas = |i: usize, f: &dyn Fn(&str) -> bool| {
            muestra
                .iter()
                .filter(|c| c.get(i).is_some_and(|x| f(x)))
                .count()
        };
        let es_fecha = |x: &str| {
            leer_fecha_con(x, mes_primero).is_some() || leer_fecha_con(x, !mes_primero).is_some()
        };
        let mitad = muestra.len() / 2 + 1;
        let fecha = (0..ancho).find(|i| cuantas(*i, &es_fecha) >= mitad)?;
        let de_numeros: Vec<usize> = (0..ancho)
            .filter(|i| {
                *i != fecha
                    && cuantas(*i, &|x| {
                        !es_fecha(x) && !x.contains(char::is_alphabetic) && leer_monto(x).is_some()
                    }) >= mitad
            })
            .collect();
        // Un número de referencia también son cifras; un monto lleva signo o decimales.
        let mut montos: Vec<usize> = de_numeros
            .iter()
            .copied()
            .filter(|i| cuantas(*i, &|x| x.contains(['.', ',', '-'])) >= mitad)
            .collect();
        if montos.is_empty() {
            montos = de_numeros;
        }
        let monto = *montos.first()?;
        let saldo = montos.get(1).copied();
        let descripcion = (0..ancho)
            .filter(|i| cuantas(*i, &|x| x.contains(char::is_alphabetic)) >= mitad)
            .max_by_key(|i| {
                muestra
                    .iter()
                    .filter_map(|c| c.get(*i))
                    .map(String::len)
                    .sum::<usize>()
            });
        Some(Self {
            fecha,
            descripcion,
            monto: Some(monto),
            saldo,
            ..Self::default()
        })
    }
}

/// Lo que dice una columna de tipo: `Some(true)` si entró dinero.
fn lado(tipo: &str) -> Option<bool> {
    let t = sin_tildes(tipo);
    let empieza = |l: &[&str]| l.iter().any(|p| t.starts_with(p));
    if matches!(t.as_str(), "d" | "db" | "dr" | "-")
        || empieza(&[
            "deb", "carg", "retir", "compra", "egres", "gast", "sali", "expen", "purch", "withd",
        ])
    {
        Some(false)
    } else if matches!(t.as_str(), "c" | "cr" | "+")
        || empieza(&[
            "cred", "abon", "depos", "ingres", "entr", "incom", "refund", "consig",
        ])
    {
        Some(true)
    } else {
        None
    }
}

/// Lee un CSV de banco, con cabecera o sin ella. Pura.
#[must_use]
pub fn leer_csv(texto: &str, contexto: Contexto) -> (Vec<Cruda>, u32) {
    let lineas = lineas_csv(texto.trim_start_matches('\u{feff}'));
    let sep_de = |l: &str| {
        [';', ',', '\t', '|']
            .into_iter()
            .max_by_key(|s| l.matches(*s).count())
            .unwrap_or(',')
    };
    // La cabecera es la primera línea que nombra una fecha y un monto: antes puede haber
    // datos del titular («Fecha de corte; 15/12/2026»).
    let cabecera = lineas.iter().enumerate().find_map(|(i, l)| {
        let sep = sep_de(l);
        Columnas::de_cabecera(&separar_csv(l, sep)).map(|c| (i + 1, sep, c))
    });
    let (desde, sep, columnas) = match cabecera {
        Some((i, sep, c)) => (i, sep, Some(c)),
        None => (0, lineas.last().map_or(',', |l| sep_de(l)), None),
    };
    let filas: Vec<Vec<String>> = lineas[desde..]
        .iter()
        .map(|l| separar_csv(l, sep))
        .collect();
    let Some(c) = columnas.or_else(|| Columnas::de_contenido(&filas, contexto.mes_primero)) else {
        return (Vec::new(), u32::try_from(filas.len()).unwrap_or(u32::MAX));
    };
    fn campo(fila: &[String], i: Option<usize>) -> &str {
        i.and_then(|i| fila.get(i)).map_or("", String::as_str)
    }
    let mes_delante = mes_primero(
        filas.iter().map(|f| campo(f, Some(c.fecha))),
        contexto.mes_primero,
    );
    let mut v = Vec::new();
    let mut malas = 0u32;
    for f in &filas {
        let fecha = leer_fecha_con(campo(f, Some(c.fecha)), mes_delante);
        let monto = [
            (c.monto, None),
            (c.debito, Some(false)),
            (c.credito, Some(true)),
        ]
        .into_iter()
        .find_map(|(i, lado)| {
            leer_monto(campo(f, i))
                .filter(|m| *m != 0)
                .map(|m| (m, lado))
        });
        let (Some(fecha), Some((monto, de_columna))) = (fecha, monto) else {
            malas += 1;
            continue;
        };
        let entro = de_columna.or_else(|| lado(campo(f, c.tipo)));
        v.push(SinSigno {
            fecha,
            descripcion: campo(f, c.descripcion).to_owned(),
            monto: match entro {
                Some(true) => monto.abs(),
                Some(false) => -monto.abs(),
                None => monto,
            },
            seguro: entro.is_some(),
            saldo: leer_monto(campo(f, c.saldo)),
        });
    }
    (
        con_signo(v, None, contexto.tarjeta, true, |d| {
            entra_segun(d, contexto)
        }),
        malas,
    )
}

// --- OFX ----------------------------------------------------------------------

fn etiqueta<'a>(bloque: &'a str, nombre: &str) -> Option<&'a str> {
    let abre = format!("<{nombre}>");
    let i = bloque.find(&abre)? + abre.len();
    let resto = &bloque[i..];
    let fin = resto.find(['<', '\n', '\r']).unwrap_or(resto.len());
    Some(resto[..fin].trim())
}

/// `&amp;` y compañía, tal como los escribe un OFX.
fn sin_entidades(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

/// Lee los movimientos `STMTTRN` de un OFX (SGML o XML). Pura.
pub fn leer_ofx(texto: &str) -> (Vec<Cruda>, u32) {
    // Mayúsculas solo en ASCII, para que los desplazamientos coincidan con el original.
    let mayus = texto.to_ascii_uppercase();
    let mut v = Vec::new();
    let mut malas = 0;
    for bloque in mayus.split("<STMTTRN>").skip(1) {
        let fin = bloque.find("</STMTTRN>").unwrap_or(bloque.len());
        let b = &bloque[..fin];
        // Los textos se recuperan del original para conservar mayúsculas y tildes.
        let desplaz = bloque.as_ptr() as usize - mayus.as_ptr() as usize;
        let original = &texto[desplaz..desplaz + fin];
        let fecha = etiqueta(b, "DTPOSTED").and_then(leer_fecha);
        let monto = etiqueta(b, "TRNAMT").and_then(|m| {
            // OFX usa siempre punto decimal.
            let m = m.replace(',', ".");
            m.parse::<f64>()
                .ok()
                .map(|x| (x * 100.0).round() as i64)
                .or_else(|| leer_monto(etiqueta(b, "TRNAMT")?))
        });
        let nombre = etiqueta(original, "NAME")
            .or_else(|| etiqueta(original, "name"))
            .unwrap_or("");
        let memo = etiqueta(original, "MEMO")
            .or_else(|| etiqueta(original, "memo"))
            .unwrap_or("");
        let desc = if memo.is_empty() || memo == nombre {
            nombre.to_owned()
        } else if nombre.is_empty() {
            memo.to_owned()
        } else {
            format!("{nombre} · {memo}")
        };
        match (fecha, monto) {
            (Some(f), Some(m)) if m != 0 => v.push((
                f,
                sin_entidades(&desc),
                m,
                etiqueta(b, "FITID").map(str::to_owned),
            )),
            _ => malas += 1,
        }
    }
    (v, malas)
}

// --- PDF ----------------------------------------------------------------------

const PALABRAS_DE_INGRESO: [&str; 18] = [
    "abono",
    "consignacion",
    "consignación",
    "deposito",
    "depósito",
    "nomina",
    "nómina",
    "pago recibido",
    "transferencia recibida",
    "intereses",
    "credit",
    "deposit",
    "payroll",
    "rendimiento",
    "reintegro",
    "devolucion",
    "devolución",
    "refund",
];

/// Si el texto de un movimiento dice que entró dinero.
fn entra_segun(descripcion: &str, contexto: Contexto) -> bool {
    let d = descripcion.to_lowercase();
    PALABRAS_DE_INGRESO.iter().any(|p| d.contains(p))
        || (contexto.tarjeta && (d.starts_with("pago") || d.contains("payment")))
}

/// Una fecha completa al principio de `palabras`, en una (`03/12/2026`) o en varias
/// (`3 de diciembre de 2026`). Con varias tiene que nombrar el mes, y el año corto se
/// devuelve marcado: «03 DIC 10 CUOTAS» no es de 2010.
fn fecha_completa(palabras: &[&str], mes_delante: bool) -> Option<(NaiveDate, usize, bool)> {
    (1..=5.min(palabras.len())).find_map(|n| {
        let trozo = &palabras[..n];
        if n > 1 && !trozo.iter().any(|p| mes_de(p).is_some()) {
            return None;
        }
        let corto = n > 1
            && !trozo
                .iter()
                .any(|p| p.trim_end_matches(',').len() == 4 && p.starts_with("20"));
        leer_fecha_con(&trozo.join(" "), mes_delante).map(|f| (f, n, corto))
    })
}

/// La fecha con la que empieza una línea y cuántas palabras ocupa. Sin año (`03 DIC`,
/// `03/12`), el del extracto: el último en que ese día no queda después de `corte`.
fn fecha_inicial(
    palabras: &[&str],
    mes_delante: bool,
    corte: NaiveDate,
) -> Option<(NaiveDate, usize)> {
    if let Some((f, n, corto)) = fecha_completa(palabras, mes_delante) {
        if !corto || (f.year() - corte.year()).abs() <= 1 {
            return Some((f, n));
        }
    }
    let dia_mes = |a: &str, b: &str| -> Option<(u32, u32)> {
        let dia = |x: &str| (x.len() <= 2).then(|| x.parse::<u32>().ok()).flatten();
        match (mes_de(a), mes_de(b)) {
            (None, Some(m)) => Some((dia(a)?, m)),
            (Some(m), None) => Some((dia(b.trim_end_matches(','))?, m)),
            _ => None,
        }
    };
    let (dia, mes, usadas) =
        if let Some((d, m)) = palabras.get(1).and_then(|b| dia_mes(palabras[0], b)) {
            (d, m, 2)
        } else {
            let (a, b) = palabras.first()?.split_once(['/', '-'])?;
            if let Some((d, m)) = dia_mes(a, b) {
                (d, m, 1)
            } else {
                let dos = |x: &str| (x.len() == 2).then(|| x.parse::<u32>().ok()).flatten();
                let (a, b) = (dos(a)?, dos(b)?);
                if mes_delante {
                    (b, a, 1)
                } else {
                    (a, b, 1)
                }
            }
        };
    let limite = fechas::mas_dias(corte, 5);
    (0..5)
        .filter_map(|n| NaiveDate::from_ymd_opt(limite.year() - n, mes, dia))
        .find(|f| *f <= limite)
        .map(|f| (f, usadas))
}

/// Los montos con los que acaba una línea, de izquierda a derecha, y cuántas palabras
/// quedan antes. Cada uno dice si trae una marca que no admite duda (`CR`, `DB`, `+`).
fn montos_finales(palabras: &[&str]) -> (Vec<(i64, bool)>, usize) {
    let mut v: Vec<(i64, bool)> = Vec::new();
    let mut fin = palabras.len();
    // `CR`, `DB` o un signo suelto detrás de un monto son suyos; delante, del siguiente.
    let mut detras: Option<bool> = None;
    while fin > 0 {
        let p = palabras[fin - 1];
        let mayus = p.to_uppercase();
        match mayus.as_str() {
            "$" | "US$" | "R$" | "S/" | "€" | "COP" | "USD" | "EUR" | "MXN" | "BRL" => {}
            "CR" | "C" => detras = Some(true),
            "DB" | "DR" | "D" => detras = Some(false),
            "+" | "-" | "\u{2212}" => match v.last_mut().filter(|_| detras.is_none()) {
                Some(m) if p == "+" => *m = (m.0.abs(), true),
                Some(m) => m.0 = -m.0.abs(),
                None => detras = Some(p == "+"),
            },
            _ => {
                let cifra = p.chars().any(|c| c.is_ascii_digit())
                    && !p.contains('%')
                    && (p.contains(['.', ',']) || (p == "0" && !v.is_empty()));
                let Some(m) = leer_monto(p).filter(|_| cifra) else {
                    // «VITAMINA C 45.000»: esa letra era parte del texto.
                    if detras.is_some() && !v.is_empty() {
                        fin += 1;
                    }
                    break;
                };
                let pegado = if mayus.ends_with("CR") {
                    Some(true)
                } else if mayus.ends_with("DB") || mayus.ends_with("DR") {
                    Some(false)
                } else {
                    None
                };
                let entro = detras.take().or(pegado);
                v.push(match entro {
                    Some(true) => (m.abs(), true),
                    Some(false) => (-m.abs(), true),
                    None => (m, p.starts_with('+')),
                });
            }
        }
        fin -= 1;
    }
    v.reverse();
    (v, fin)
}

/// Lee movimientos de las líneas de texto de un extracto: una fecha al principio y uno o
/// varios montos al final (valor; valor y saldo; débito, crédito y saldo). El signo sale
/// del propio monto o del saldo que deja; sin ninguno, es un gasto salvo que la línea
/// diga que entró dinero. Pura.
#[must_use]
pub fn leer_lineas(texto: &str, contexto: Contexto) -> (Vec<Cruda>, u32) {
    let lineas: Vec<Vec<&str>> = texto
        .lines()
        .map(|l| l.split_whitespace().collect())
        .collect();
    let mes_delante = mes_primero(
        lineas.iter().filter_map(|l| l.first().copied()),
        contexto.mes_primero,
    );
    // Hasta cuándo llega el extracto: la fecha completa más tardía que nombra.
    let corte = lineas
        .iter()
        .flat_map(|l| {
            (0..l.len()).filter_map(move |i| {
                fecha_completa(&l[i..], mes_delante)
                    .filter(|(_, _, corto)| !corto)
                    .map(|(f, _, _)| f)
            })
        })
        .filter(|f| *f <= fechas::mas_dias(fechas::hoy(), 60))
        .max()
        .unwrap_or_else(fechas::hoy);
    let mut saldo_inicial = None;
    let mut v: Vec<SinSigno> = Vec::new();
    for palabras in &lineas {
        let (montos, fin) = montos_finales(palabras);
        let Some(ultimo) = montos.last().copied() else {
            continue;
        };
        let minus = palabras[..fin].join(" ").to_lowercase();
        let es_saldo = [
            "saldo anterior",
            "saldo inicial",
            "previous balance",
            "opening balance",
            "beginning balance",
        ]
        .iter()
        .any(|p| minus.contains(p));
        if es_saldo {
            if v.is_empty() {
                saldo_inicial = Some(ultimo.0);
            }
            continue;
        }
        let Some((fecha, mut usadas)) = fecha_inicial(palabras, mes_delante, corte) else {
            continue;
        };
        // Muchos extractos ponen dos fechas: la de la operación y la de su registro.
        if let Some((_, n)) = palabras
            .get(usadas..fin)
            .and_then(|r| fecha_inicial(r, mes_delante, corte))
        {
            usadas += n;
        }
        if usadas >= fin {
            continue;
        }
        let cola = &montos[montos.len().saturating_sub(3)..];
        let ((monto, seguro), saldo) = match cola {
            [uno] => (*uno, None),
            // Débito, crédito y saldo: una de las dos primeras va en cero.
            [(d, _), (0, _), (s, _)] if *d != 0 => ((-d.abs(), true), Some(*s)),
            [(0, _), (c, _), (s, _)] if *c != 0 => ((c.abs(), true), Some(*s)),
            [(0, _), (c, _)] => ((c.abs(), true), None),
            [.., valor, (s, _)] => (*valor, Some(*s)),
            [] => continue,
        };
        if monto == 0 {
            continue;
        }
        v.push(SinSigno {
            fecha,
            descripcion: palabras[usadas..fin].join(" "),
            monto,
            seguro,
            saldo,
        });
    }
    let filas = con_signo(v, saldo_inicial, contexto.tarjeta, false, |d| {
        entra_segun(d, contexto)
    });
    (filas, 0)
}

/// Los movimientos de un PDF: por renglones tal como se ven y, si así no sale ninguno,
/// por el orden en que están escritos.
fn leer_pdf(bytes: &[u8], clave: Option<&str>, contexto: Contexto) -> ScResult<(Vec<Cruda>, u32)> {
    let doc = crate::texto_pdf::abrir(bytes, clave)?;
    let leido = leer_lineas(&crate::texto_pdf::renglones(&doc), contexto);
    if !leido.0.is_empty() {
        return Ok(leido);
    }
    let paginas: Vec<u32> = doc.get_pages().keys().copied().collect();
    let corrido = doc.extract_text(&paginas).unwrap_or_default();
    Ok(leer_lineas(&corrido, contexto))
}

/// El texto de un PDF sin clave (un ticket de compra).
fn texto_de_pdf(bytes: &[u8]) -> ScResult<String> {
    let doc = crate::texto_pdf::abrir(bytes, None)?;
    Ok(crate::texto_pdf::renglones(&doc))
}

// --- Categorías sugeridas -----------------------------------------------------

const CLAVES: [(&str, &[&str]); 14] = [
    (
        "groceries",
        &[
            "mercado",
            "supermercado",
            "exito",
            "éxito",
            "carulla",
            "jumbo",
            "olimpica",
            "d1",
            "ara ",
            "makro",
            "grocery",
            "market",
        ],
    ),
    (
        "restaurants",
        &[
            "restaurante",
            "rappi",
            "ifood",
            "domicilio",
            "pizza",
            "burger",
            "cafe ",
            "café",
            "restaurant",
        ],
    ),
    (
        "transport",
        &[
            "uber",
            "didi",
            "cabify",
            "taxi",
            "transmilenio",
            "metro",
            "bus ",
            "peaje",
        ],
    ),
    (
        "vehicle",
        &[
            "gasolina",
            "combustible",
            "terpel",
            "primax",
            "texaco",
            "parqueadero",
            "fuel",
        ],
    ),
    (
        "utilities",
        &[
            "energia",
            "energía",
            "acueducto",
            "gas natural",
            "epm",
            "codensa",
            "vanti",
            "enel",
        ],
    ),
    (
        "internet",
        &[
            "claro", "movistar", "tigo", "etb", "wom", "internet", "telefon",
        ],
    ),
    (
        "subscriptions",
        &[
            "netflix",
            "spotify",
            "disney",
            "prime video",
            "youtube",
            "apple.com",
            "google ",
            "hbo",
            "max.com",
            "suscrip",
        ],
    ),
    (
        "health",
        &[
            "drogueria",
            "droguería",
            "farmacia",
            "eps",
            "clinica",
            "clínica",
            "medic",
            "pharmacy",
        ],
    ),
    (
        "education",
        &[
            "universidad",
            "colegio",
            "curso",
            "udemy",
            "platzi",
            "matricula",
            "matrícula",
        ],
    ),
    (
        "fees",
        &[
            "cuota de manejo",
            "comision",
            "comisión",
            "gmf",
            "4x1000",
            "iva comision",
            "fee",
        ],
    ),
    (
        "interest_paid",
        &[
            "interes corriente",
            "interés corriente",
            "intereses de mora",
            "interest charge",
        ],
    ),
    ("taxes", &["dian", "impuesto", "predial", "tax"]),
    (
        "salary",
        &["nomina", "nómina", "salario", "payroll", "sueldo"],
    ),
    (
        "interest",
        &["rendimientos", "intereses ganados", "interest paid to you"],
    ),
];

/// Si `texto` nombra `clave` al principio de una palabra; una clave corta tiene que ser la
/// palabra entera: «coffee» no es una comisión (`fee`) ni «taxi» un impuesto (`tax`).
fn nombra(texto: &str, clave: &str) -> bool {
    let clave = clave.trim();
    let corta = clave.chars().count() <= 4;
    texto.match_indices(clave).any(|(i, _)| {
        !texto[..i].ends_with(char::is_alphanumeric)
            && !(corta && texto[i + clave.len()..].starts_with(char::is_alphanumeric))
    })
}

fn sugerir(conn: &Connection, descripcion: &str, ingreso: bool) -> ScResult<Option<i64>> {
    let d = normalizar(descripcion);
    let previa: Option<i64> = conn
        .query_row(
            "SELECT t.category_id FROM transactions t JOIN categories c ON c.id = t.category_id
             WHERE lower(coalesce(t.merchant, t.description)) = ?1 AND c.kind = ?2
             ORDER BY t.occurred_on DESC LIMIT 1",
            params![d, if ingreso { "income" } else { "expense" }],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    if previa.is_some() {
        return Ok(previa);
    }
    for (clave, palabras) in CLAVES {
        let es_ingreso = matches!(clave, "salary" | "interest");
        if es_ingreso == ingreso && palabras.iter().any(|p| nombra(&d, p)) {
            return crate::categorias::por_clave(conn, clave);
        }
    }
    crate::categorias::por_clave(conn, if ingreso { "other_in" } else { "other_out" })
}

// --- Análisis y confirmación --------------------------------------------------

/// El texto de un archivo de banco: UTF-8, UTF-16 con marca o el Latin-1 de siempre.
fn como_texto(bytes: &[u8]) -> String {
    let utf16 = |de: fn([u8; 2]) -> u16| {
        let u: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| de([p[0], p[1]]))
            .collect();
        String::from_utf16_lossy(&u)
    };
    match bytes {
        [0xFF, 0xFE, ..] => utf16(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => utf16(u16::from_be_bytes),
        _ => std::str::from_utf8(bytes).map_or_else(
            |_| bytes.iter().map(|b| char::from(*b)).collect(),
            str::to_owned,
        ),
    }
}

/// Lo que la persona ya había anotado y el banco repite: el mismo monto en la misma cuenta,
/// con unos días de margen porque el banco lo asienta después. Si ya vino de otro extracto,
/// tiene que ser el mismo día. Cada movimiento responde por una sola fila.
fn ya_anotado(
    conn: &Connection,
    cuenta: i64,
    f: &FilaImportada,
    usados: &mut HashSet<i64>,
) -> ScResult<Option<String>> {
    let mut consulta = conn
        .prepare_cached(
            "SELECT id, description, ABS(julianday(occurred_on) - julianday(?4)) AS dias
             FROM transactions
             WHERE amount_minor = ?2
               AND ((account_id = ?1 AND kind = CASE WHEN ?3 THEN 'income' ELSE 'expense' END)
                 OR (kind = 'transfer'
                     AND ?1 = CASE WHEN ?3 THEN counter_account_id ELSE account_id END))
               AND dias <= CASE WHEN fingerprint IS NULL THEN 4 ELSE 0 END
             ORDER BY dias, id",
        )
        .map_err(fallo)?;
    let candidatos = consulta
        .query_map(
            params![cuenta, f.monto_minor.abs(), f.monto_minor > 0, f.fecha],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .map_err(fallo)?;
    for c in candidatos {
        let (id, descripcion) = c.map_err(fallo)?;
        if usados.insert(id) {
            return Ok(Some(descripcion));
        }
    }
    Ok(None)
}

/// Lee un extracto y prepara la vista previa contra una cuenta. Un PDF con clave la pide
/// con [`ScError::PasswordRequired`]; la clave solo se usa para abrirlo y no se guarda.
pub fn analizar(
    db: &BaseDeDatos,
    ruta: &Path,
    cuenta: i64,
    clave: Option<&str>,
) -> ScResult<VistaPrevia> {
    let meta = std::fs::metadata(ruta).map_err(|_| ScError::FileNotFound)?;
    if !meta.is_file() || meta.len() > MAX_ARCHIVO {
        return Err(ScError::InvalidInput);
    }
    let bytes = std::fs::read(ruta).map_err(|_| ScError::FileNotFound)?;
    let ext = ruta
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let conn = db.conexion()?;
    crate::cuentas::moneda_de(&conn, cuenta)?;
    let contexto = Contexto {
        mes_primero: crate::perfil::leer(&conn)?.is_some_and(|p| p.pais == "US"),
        tarjeta: conn
            .query_row(
                "SELECT kind = 'credit_card' FROM accounts WHERE id = ?1",
                [cuenta],
                |f| f.get(0),
            )
            .map_err(fallo)?,
    };
    let (formato, (crudas, malas)) = if bytes[..bytes.len().min(1024)]
        .windows(4)
        .any(|v| v == b"%PDF")
    {
        ("pdf", leer_pdf(&bytes, clave, contexto)?)
    } else {
        let texto = como_texto(&bytes);
        if ext == "ofx" || ext == "qfx" || texto.to_uppercase().contains("<OFX>") {
            ("ofx", leer_ofx(&texto))
        } else {
            ("csv", leer_csv(&texto, contexto))
        }
    };
    if crudas.is_empty() || crudas.len() > MAX_FILAS {
        return Err(ScError::InvalidInput);
    }
    let mut usados = HashSet::new();
    let mut filas = Vec::with_capacity(crudas.len());
    let mut vistas: std::collections::HashMap<(String, i64, String), u32> = Default::default();
    for (i, (fecha, desc, monto, externo)) in crudas.into_iter().enumerate() {
        let f = fechas::clave(fecha);
        let ordinal = vistas
            .entry((
                f.clone(),
                monto,
                externo.clone().unwrap_or_else(|| normalizar(&desc)),
            ))
            .or_insert(0);
        // Hay bancos que repiten el identificador en todas las filas: el ordinal evita que
        // un movimiento de verdad se tome por repetido.
        let h = huella(&f, monto, externo.as_deref().unwrap_or(&desc), *ordinal);
        *ordinal += 1;
        let ya: Option<i64> = conn
            .query_row(
                "SELECT id FROM transactions WHERE account_id = ?1 AND fingerprint = ?2",
                params![cuenta, h],
                |r| r.get(0),
            )
            .optional()
            .map_err(fallo)?;
        usados.extend(ya);
        filas.push(FilaImportada {
            indice: u32::try_from(i).unwrap_or(u32::MAX),
            categoria: sugerir(&conn, &desc, monto > 0)?,
            fecha: f,
            descripcion: desc.chars().take(200).collect(),
            monto_minor: monto,
            duplicada: ya.is_some(),
            anotada: None,
            huella: h,
        });
    }
    for f in filas.iter_mut().filter(|f| !f.duplicada) {
        f.anotada = ya_anotado(&conn, cuenta, f, &mut usados)?;
    }
    Ok(VistaPrevia {
        archivo: ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_owned(),
        formato: formato.to_owned(),
        cuenta,
        filas,
        ignoradas: malas,
    })
}

/// Guarda las filas elegidas. Devuelve cuántas entraron.
fn categoria_del_tipo(conn: &Connection, id: Option<i64>, tipo: &str) -> ScResult<Option<i64>> {
    conn.query_row(
        "SELECT id FROM categories WHERE id = ?1 AND kind = ?2",
        params![id, tipo],
        |r| r.get(0),
    )
    .optional()
    .map_err(fallo)
}

pub fn confirmar(db: &BaseDeDatos, lote: &Lote, elegidas: &[Eleccion]) -> ScResult<u32> {
    let v = &lote.vista;
    let mut conn = db.conexion()?;
    let tx = db::transaccion_de_escritura(&mut conn)?;
    tx.execute(
        "INSERT INTO import_batches (file_name, format, account_id, rows_total) VALUES (?1, ?2, ?3, ?4)",
        params![v.archivo, v.formato, v.cuenta, i64::try_from(v.filas.len()).unwrap_or(0)],
    )
    .map_err(fallo)?;
    let id_lote = tx.last_insert_rowid();
    let (mut entraron, mut repetidas) = (0u32, 0u32);
    for e in elegidas {
        let Some(f) = v.filas.iter().find(|f| f.indice == e.indice) else {
            return Err(ScError::InvalidInput);
        };
        let existe: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM transactions WHERE account_id = ?1 AND fingerprint = ?2)",
                params![v.cuenta, f.huella],
                |r| r.get(0),
            )
            .map_err(fallo)?;
        if existe {
            repetidas += 1;
            continue;
        }
        let monto = if e.invertir {
            -f.monto_minor
        } else {
            f.monto_minor
        };
        let tipo = if monto > 0 { "income" } else { "expense" };
        crate::movimientos::insertar(
            &tx,
            &crate::movimientos::NuevoMovimiento {
                cuenta: v.cuenta,
                tipo: tipo.into(),
                monto_minor: monto.abs(),
                fecha: f.fecha.clone(),
                descripcion: f.descripcion.clone(),
                comercio: Some(f.descripcion.clone()),
                categoria: categoria_del_tipo(&tx, e.categoria, tipo)?,
                bolsillo: None,
                contrapartida: None,
                cuotas: None,
                notas: None,
                pendiente: None,
            },
            "import",
            Some(&f.huella),
            Some(id_lote),
        )?;
        entraron += 1;
    }
    tx.execute(
        "UPDATE import_batches SET rows_imported = ?2, rows_duplicated = ?3 WHERE id = ?1",
        params![id_lote, entraron, repetidas],
    )
    .map_err(fallo)?;
    tx.commit().map_err(fallo)?;
    Ok(entraron)
}

// --- QR de la factura electrónica (DIAN) --------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FacturaQr {
    /// Solo en los tickets: el comercio de la cabecera.
    pub comercio: Option<String>,
    pub numero: Option<String>,
    pub fecha: Option<String>,
    pub nit_emisor: Option<String>,
    #[ts(type = "number | null")]
    pub total_minor: Option<i64>,
    #[ts(type = "number | null")]
    pub iva_minor: Option<i64>,
    pub cufe: Option<String>,
}

/// Lee el texto del QR de una factura electrónica colombiana. Pura.
#[must_use]
pub fn leer_qr_dian(texto: &str) -> Option<FacturaQr> {
    let campo = |nombres: &[&str]| -> Option<String> {
        nombres.iter().find_map(|n| {
            texto.lines().find_map(|l| {
                let (k, v) = l.split_once(':').or_else(|| l.split_once('='))?;
                (k.trim().to_lowercase() == *n)
                    .then(|| v.trim().to_owned())
                    .filter(|v| !v.is_empty())
            })
        })
    };
    let total = campo(&["valtolfac", "valtotfac", "valfac"])
        .and_then(|v| v.replace(',', "").parse::<f64>().ok());
    let cufe = campo(&["cufe", "cude"]).or_else(|| {
        texto
            .split(['?', '&'])
            .find_map(|p| p.strip_prefix("documentkey=").map(str::to_owned))
    });
    let f = FacturaQr {
        comercio: None,
        numero: campo(&["numfac", "numdoc"]),
        fecha: campo(&["fecfac", "fecdoc"])
            .and_then(|f| leer_fecha(&f))
            .map(fechas::clave),
        nit_emisor: campo(&["nitfac", "nitemisor"]),
        total_minor: total.map(|t| (t * 100.0).round() as i64),
        iva_minor: campo(&["valiva"])
            .and_then(|v| v.replace(',', "").parse::<f64>().ok())
            .map(|t| (t * 100.0).round() as i64),
        cufe,
    };
    (f.total_minor.is_some() || f.cufe.is_some()).then_some(f)
}

// --- Tickets de compra ---------------------------------------------------------

/// El último monto de una línea: «TOTAL A PAGAR  $ 45.900» → 4_590_000.
fn monto_al_final(linea: &str) -> Option<i64> {
    let partes: Vec<&str> = linea.split_whitespace().collect();
    (1..=partes.len().min(3)).find_map(|n| {
        let cola = partes[partes.len() - n..].join("");
        leer_monto(&cola).filter(|m| *m > 0)
    })
}

/// Lee el texto de un ticket de compra (el PDF que envía el comercio o el texto
/// copiado del recibo): comercio de la cabecera, NIT, fecha, total e IVA. Toma
/// el último «total» que no sea subtotal, porque los tickets repiten el total
/// tras descuentos y propinas. Pura.
#[must_use]
pub fn leer_ticket(texto: &str) -> Option<FacturaQr> {
    let lineas: Vec<&str> = texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(400)
        .collect();
    let minus = |l: &str| l.to_lowercase();
    let total = lineas
        .iter()
        .filter(|l| {
            let m = minus(l);
            m.contains("total") && !m.contains("subtotal") && !m.contains("sub total")
        })
        .filter_map(|l| monto_al_final(l))
        .next_back()?;
    let iva = lineas
        .iter()
        .filter(|l| {
            minus(l)
                .split(|c: char| !c.is_alphanumeric())
                .any(|p| p == "iva")
        })
        .filter_map(|l| monto_al_final(l))
        .next_back();
    let fecha = lineas.iter().find_map(|l| {
        l.split_whitespace()
            .find_map(|p| leer_fecha(p.trim_matches(|c: char| c == ',' || c == ';')))
            .map(fechas::clave)
    });
    let nit = lineas.iter().find_map(|l| {
        let m = minus(l);
        let pos = m.find("nit")?;
        let resto: String = l[pos + 3..]
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
            .collect();
        let resto = resto.trim_end_matches(['.', '-']).to_owned();
        (resto.chars().filter(char::is_ascii_digit).count() >= 6).then_some(resto)
    });
    let comercio = lineas
        .iter()
        .find(|l| {
            let letras = l.chars().filter(|c| c.is_alphabetic()).count();
            let m = minus(l);
            letras >= 3 && l.chars().count() <= 60 && !m.contains("nit") && !m.contains("total")
        })
        .map(|l| (*l).to_owned());
    Some(FacturaQr {
        comercio,
        numero: None,
        fecha,
        nit_emisor: nit,
        total_minor: Some(total),
        iva_minor: iva,
        cufe: None,
    })
}

/// Un ticket en PDF o texto plano.
pub fn ticket_de_archivo(ruta: &Path) -> ScResult<FacturaQr> {
    let meta = std::fs::metadata(ruta).map_err(|_| ScError::NotFound)?;
    if meta.len() > MAX_ARCHIVO {
        return Err(ScError::InvalidInput);
    }
    let bytes = std::fs::read(ruta).map_err(|_| ScError::NotFound)?;
    let texto = if bytes.starts_with(b"%PDF") {
        texto_de_pdf(&bytes)?
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };
    leer_qr_dian(&texto)
        .or_else(|| leer_ticket(&texto))
        .ok_or(ScError::InvalidInput)
}

/// Decodifica el QR de una foto (PNG o JPEG) y lo lee como factura.
pub fn qr_de_imagen(ruta: &Path) -> ScResult<FacturaQr> {
    let bytes = crate::imagenes::leer_imagen(ruta)?;
    let (ancho, alto, gris) = match crate::imagenes::tipo(&bytes) {
        Some("image/png") => {
            let mut dec = png::Decoder::new(std::io::Cursor::new(&bytes));
            dec.set_transformations(png::Transformations::normalize_to_color8());
            let mut r = dec.read_info().map_err(|_| ScError::InvalidInput)?;
            let mut buf = vec![0; r.output_buffer_size().ok_or(ScError::InvalidInput)?];
            let info = r.next_frame(&mut buf).map_err(|_| ScError::InvalidInput)?;
            let canales = info.color_type.samples();
            let gris: Vec<u8> = buf[..info.buffer_size()]
                .chunks(canales)
                .map(|p| {
                    if canales >= 3 {
                        ((u16::from(p[0]) * 3 + u16::from(p[1]) * 6 + u16::from(p[2])) / 10) as u8
                    } else {
                        p[0]
                    }
                })
                .collect();
            (info.width as usize, info.height as usize, gris)
        }
        Some("image/jpeg") => {
            let opciones = zune_jpeg::zune_core::options::DecoderOptions::default()
                .jpeg_set_out_colorspace(zune_jpeg::zune_core::colorspace::ColorSpace::Luma);
            let mut dec =
                zune_jpeg::JpegDecoder::new_with_options(std::io::Cursor::new(&bytes), opciones);
            let gris = dec.decode().map_err(|_| ScError::InvalidInput)?;
            let (w, h) = dec.dimensions().ok_or(ScError::InvalidInput)?;
            (w, h, gris)
        }
        _ => return Err(ScError::InvalidInput),
    };
    let mut img =
        rqrr::PreparedImage::prepare_from_greyscale(ancho, alto, |x, y| gris[y * ancho + x]);
    let texto = img
        .detect_grids()
        .into_iter()
        .find_map(|g| g.decode().ok().map(|(_, t)| t))
        .ok_or(ScError::NotFound)?;
    leer_qr_dian(&texto).ok_or(ScError::InvalidInput)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(t: &str) -> NaiveDate {
        fechas::de_clave(t).unwrap()
    }

    #[test]
    fn lee_un_ticket_con_comercio_nit_fecha_total_e_iva() {
        let t = "SUPERMERCADO LA ESQUINA\nNIT 900.123.456-7\nFecha: 15/11/2026 10:32\n\
                 Arroz 1kg      6.000\nLeche          4.500\nSUBTOTAL      10.500\n\
                 IVA 19%        1.995\nTOTAL A PAGAR $ 12.495\n";
        let f = leer_ticket(t).unwrap();
        assert_eq!(f.comercio.as_deref(), Some("SUPERMERCADO LA ESQUINA"));
        assert_eq!(f.nit_emisor.as_deref(), Some("900.123.456-7"));
        assert_eq!(f.fecha.as_deref(), Some("2026-11-15"));
        assert_eq!(f.total_minor, Some(1_249_500));
        assert_eq!(f.iva_minor, Some(199_500));
    }

    #[test]
    fn un_texto_sin_total_no_es_un_ticket() {
        assert_eq!(leer_ticket("Hola\nSubtotal 1.000"), None);
    }

    #[test]
    fn lee_montos_en_formatos_de_banco() {
        assert_eq!(leer_monto("1.234.567,89"), Some(123_456_789));
        assert_eq!(leer_monto("1,234,567.89"), Some(123_456_789));
        assert_eq!(leer_monto("-$ 12.000"), Some(-1_200_000));
        assert_eq!(leer_monto("(500.00)"), Some(-50_000));
        assert_eq!(leer_monto("12.000-"), Some(-1_200_000));
        assert_eq!(leer_monto("45,5"), Some(4_550));
        assert_eq!(leer_monto("abc"), None);
    }

    #[test]
    fn lee_fechas_en_formatos_de_banco() {
        assert_eq!(leer_fecha("2026-12-01"), Some(d("2026-12-01")));
        assert_eq!(leer_fecha("01/12/2026"), Some(d("2026-12-01")));
        assert_eq!(leer_fecha("01-12-26"), Some(d("2026-12-01")));
        assert_eq!(leer_fecha("20261201120000[-5:COT]"), Some(d("2026-12-01")));
        assert_eq!(leer_fecha("1 dic 2026"), Some(d("2026-12-01")));
        assert_eq!(leer_fecha("01-DEC-2026"), Some(d("2026-12-01")));
    }

    #[test]
    fn un_csv_con_debito_y_credito() {
        let csv = "Banco X\nFecha;Descripción;Débito;Crédito;Saldo\n01/12/2026;\"Netflix; plan\";38.900,00;;1.000.000\n02/12/2026;Nómina;;2.500.000,00;3.500.000\nbasura;;;;\n";
        let (v, malas) = leer_csv(csv, Contexto::default());
        assert_eq!(v.len(), 2);
        assert_eq!(malas, 1);
        assert_eq!(v[0].1, "Netflix; plan");
        assert_eq!(v[0].2, -3_890_000);
        assert_eq!(v[1].2, 250_000_000);
    }

    #[test]
    fn un_ofx_sgml() {
        let ofx = "OFXHEADER:100\n<OFX><BANKTRANLIST>\n<STMTTRN>\n<TRNTYPE>DEBIT\n<DTPOSTED>20261203\n<TRNAMT>-45000.50\n<FITID>abc1\n<NAME>Éxito Calle 80\n</STMTTRN>\n<STMTTRN><TRNTYPE>CREDIT<DTPOSTED>20261204<TRNAMT>100<FITID>abc2<MEMO>Pago recibido</STMTTRN></BANKTRANLIST></OFX>";
        let (v, malas) = leer_ofx(ofx);
        assert_eq!(malas, 0);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].1, "Éxito Calle 80");
        assert_eq!(v[0].2, -4_500_050);
        assert_eq!(v[0].3.as_deref(), Some("ABC1"));
        assert_eq!(v[1].1, "Pago recibido");
    }

    #[test]
    fn lo_que_ya_se_anoto_a_mano_se_reconoce_una_sola_vez() {
        let db = crate::perfil::pruebas::base_con_perfil();
        crate::movimientos::crear(
            &db,
            &crate::movimientos::NuevoMovimiento {
                cuenta: 1,
                tipo: "expense".into(),
                monto_minor: 1_850_000,
                fecha: "2026-12-01".into(),
                descripcion: "Café con Marta".into(),
                comercio: None,
                categoria: None,
                bolsillo: None,
                contrapartida: None,
                cuotas: None,
                notas: None,
                pendiente: None,
            },
        )
        .unwrap();
        let ruta =
            std::env::temp_dir().join(format!("nb-capital-anotado-{}.csv", std::process::id()));
        std::fs::write(
            &ruta,
            "Fecha,Descripcion,Valor\n2026-12-03,CAFETALES,-18500.00\n2026-12-03,CAFETALES,-18500.00\n2026-12-09,CAFETALES,-18500.00\n2026-12-01,ABONO,18500.00\n",
        )
        .unwrap();
        let vista = analizar(&db, &ruta, 1, None).unwrap();
        let _ = std::fs::remove_file(&ruta);
        let anotadas: Vec<Option<&str>> =
            vista.filas.iter().map(|f| f.anotada.as_deref()).collect();
        assert_eq!(anotadas, [Some("Café con Marta"), None, None, None]);
    }

    #[test]
    fn al_invertir_un_signo_no_queda_la_categoria_del_otro_tipo() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let conn = db.conexion().unwrap();
        let de = |tipo: &str| -> i64 {
            conn.query_row(
                "SELECT MIN(id) FROM categories WHERE kind = ?1",
                [tipo],
                |r| r.get(0),
            )
            .unwrap()
        };
        let (gasto, ingreso) = (de("expense"), de("income"));
        assert_eq!(
            categoria_del_tipo(&conn, Some(gasto), "income").unwrap(),
            None
        );
        assert_eq!(
            categoria_del_tipo(&conn, Some(ingreso), "income").unwrap(),
            Some(ingreso)
        );
        assert_eq!(categoria_del_tipo(&conn, None, "income").unwrap(), None);
    }

    #[test]
    fn un_banco_que_repite_el_identificador_no_pierde_movimientos() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let ruta =
            std::env::temp_dir().join(format!("nb-capital-fitid-{}.ofx", std::process::id()));
        let fila = |n: &str| {
            format!("<STMTTRN><DTPOSTED>20261203<TRNAMT>-10.00<FITID>0<NAME>{n}</STMTTRN>")
        };
        std::fs::write(
            &ruta,
            format!("<OFX>{}{}</OFX>", fila("Pan &amp; café"), fila("Taxi")),
        )
        .unwrap();
        let vista = analizar(&db, &ruta, 1, None).unwrap();
        let _ = std::fs::remove_file(&ruta);
        assert_eq!(vista.filas[0].descripcion, "Pan & café");
        assert_ne!(vista.filas[0].huella, vista.filas[1].huella);
    }

    #[test]
    fn lineas_de_un_extracto_en_pdf() {
        let t = "EXTRACTO\n03 DIC 2026 COMPRA EXITO CALLE 80 45.000,00 955.000,00\n05/12/2026 ABONO NOMINA 2.500.000,00\nTotal 1\n";
        let (v, _) = leer_lineas(t, Contexto::default());
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].1, "COMPRA EXITO CALLE 80");
        assert_eq!(v[0].2, -4_500_000);
        assert_eq!(v[1].2, 250_000_000);
    }

    fn montos(v: &[Cruda]) -> Vec<i64> {
        v.iter().map(|x| x.2).collect()
    }

    #[test]
    fn el_signo_se_lee_en_cualquier_sitio() {
        for (texto, valor) in [
            ("US$ -45.20", -4_520),
            ("$ -1.250", -125_000),
            ("\u{2212}45,20", -4_520),
            ("45.20 DB", -4_520),
            ("+ 300", 30_000),
            ("1250.500", 125_050),
            ("1.250", 125_000),
        ] {
            assert_eq!(leer_monto(texto), Some(valor), "{texto}");
        }
    }

    #[test]
    fn las_fechas_de_estados_unidos_se_reconocen_por_el_conjunto() {
        let csv = "Posting Date,Description,Amount,Balance\n12/03/2026,GROCERY STORE,-45.20,954.80\n12/25/2026,PAYROLL,\"1,200.00\",\"2,154.80\"\n";
        let (v, malas) = leer_csv(csv, Contexto::default());
        assert_eq!(malas, 0);
        assert_eq!(v[0].0, d("2026-12-03"));
        assert_eq!(v[1].0, d("2026-12-25"));
        assert_eq!(montos(&v), [-4_520, 120_000]);
        // Sin una fecha que lo aclare, decide dónde vive la persona.
        let corto = "Date,Description,Amount\n03/04/2026,X,-1.00\n";
        assert_eq!(leer_csv(corto, Contexto::default()).0[0].0, d("2026-04-03"));
        let alla = Contexto {
            mes_primero: true,
            tarjeta: false,
        };
        assert_eq!(leer_csv(corto, alla).0[0].0, d("2026-03-04"));
    }

    #[test]
    fn csv_con_datos_del_titular_y_monto_debito_y_credito() {
        let csv = "Titular;PERSONA DEMO\nFecha de corte;15/12/2026\n\nFecha;Oficina;Descripción;Monto débito;Monto crédito;Saldo\n01/12/2026;Centro;COMPRA;45.000,00;0,00;955.000,00\n02/12/2026;Centro;\"PAGO\nDE NÓMINA\";0,00;2.500.000,00;3.455.000,00\n";
        let (v, malas) = leer_csv(csv, Contexto::default());
        assert_eq!((v.len(), malas), (2, 0));
        assert_eq!(montos(&v), [-4_500_000, 250_000_000]);
        assert_eq!(v[1].1, "PAGO DE NÓMINA");
    }

    #[test]
    fn csv_con_el_lado_en_otra_columna() {
        for (cab, d_, c_) in [
            ("Tipo", "Débito", "Crédito"),
            ("Débito/Crédito", "D", "C"),
            ("Type", "Purchase", "Refund"),
        ] {
            let csv = format!(
                "Fecha,Concepto,Valor,{cab}\n01/12/2026,A,100.00,{d_}\n02/12/2026,B,50.00,{c_}\n"
            );
            let (v, _) = leer_csv(&csv, Contexto::default());
            assert_eq!(montos(&v), [-10_000, 5_000], "{cab}");
        }
    }

    #[test]
    fn sin_signo_ni_lado_manda_el_saldo_en_cualquier_orden() {
        let viejo = "Fecha,Detalle,Valor,Saldo\n01/12/2026,A,100.00,900.00\n02/12/2026,B,40.00,860.00\n03/12/2026,C,500.00,1360.00\n";
        let (v, _) = leer_csv(viejo, Contexto::default());
        assert_eq!(montos(&v)[1..], [-4_000, 50_000]);
        let nuevo = "Fecha,Detalle,Valor,Saldo\n03/12/2026,C,500.00,1360.00\n02/12/2026,B,40.00,860.00\n01/12/2026,A,100.00,900.00\n";
        let (v, _) = leer_csv(nuevo, Contexto::default());
        assert_eq!(montos(&v)[..2], [50_000, -4_000]);
    }

    #[test]
    fn un_csv_sin_cabecera_se_entiende_por_su_contenido() {
        let csv = "2026-12-01,8841,PANADERIA LA ESPIGA,-12500.00,987500.00\n2026-12-02,8842,NOMINA,2500000.00,3487500.00\n";
        let (v, malas) = leer_csv(csv, Contexto::default());
        assert_eq!(malas, 0);
        assert_eq!(v[0].1, "PANADERIA LA ESPIGA");
        assert!(montos(&v)[1] > 0 && montos(&v)[0] < 0);
    }

    #[test]
    fn en_una_tarjeta_lo_que_va_sin_signo_son_compras() {
        let tarjeta = Contexto {
            mes_primero: false,
            tarjeta: true,
        };
        let csv = "Date,Description,Amount\n2026-12-01,STORE,45.20\n2026-12-02,CAFE,8.00\n2026-12-03,PAYMENT THANK YOU,-500.00\n";
        assert_eq!(montos(&leer_csv(csv, tarjeta).0), [-4_520, -800, 50_000]);
        // Si el banco ya escribe las compras en negativo, se respeta.
        let csv = "Date,Description,Amount\n2026-12-01,STORE,-45.20\n2026-12-02,CAFE,-8.00\n2026-12-03,PAYMENT,500.00\n";
        assert_eq!(montos(&leer_csv(csv, tarjeta).0), [-4_520, -800, 50_000]);
        let pdf = "CORTE 28/12/2026\n03 DIC RESTAURANTE 96.000,00\n05 DIC ALMACÉN 1/12 54.000,00\n10 DIC PAGO POR PSE 500.000,00-\n";
        assert_eq!(
            montos(&leer_lineas(pdf, tarjeta).0),
            [-9_600_000, -5_400_000, 50_000_000]
        );
    }

    #[test]
    fn un_pdf_sin_ano_en_las_fechas_toma_el_del_extracto() {
        let t = "Período: 16/12/2025 a 15/01/2026\nSALDO ANTERIOR $ 1.000.000,00\n\
                 28 DIC 28 DIC COMPRA LA ESPIGA $ 45.000,00 $ 955.000,00\n\
                 02/01 TRANSF DE MARTA 200.000,00 1.155.000,00\n\
                 03 de enero de 2026 RETIRO 100.000,00 1.055.000,00\n\
                 04 ENE VITAMINA C 45.000,00 1.010.000,00\n";
        let (v, _) = leer_lineas(t, Contexto::default());
        let fechas: Vec<String> = v.iter().map(|x| fechas::clave(x.0)).collect();
        assert_eq!(
            fechas,
            ["2025-12-28", "2026-01-02", "2026-01-03", "2026-01-04"]
        );
        assert_eq!(
            montos(&v),
            [-4_500_000, 20_000_000, -10_000_000, -4_500_000]
        );
        assert_eq!(v[0].1, "COMPRA LA ESPIGA");
        assert_eq!(v[3].1, "VITAMINA C");
    }

    #[test]
    fn un_pdf_con_columnas_de_debito_credito_y_saldo() {
        let t = "01/12/2026 COMPRA 45.000,00 0,00 955.000,00\n02/12/2026 TRASLADO 0,00 80.000,00 1.035.000,00\n03/12/2026 AJUSTE 5.000,00 CR\n";
        let (v, _) = leer_lineas(t, Contexto::default());
        assert_eq!(montos(&v), [-4_500_000, 8_000_000, 500_000]);
    }

    /// Un PDF como los de verdad: cada celda es su propio trozo, escritas por columnas.
    fn pdf_de_celdas(apaisado: bool, clave: Option<&str>) -> Vec<u8> {
        use lopdf::content::{Content, Operation};
        use lopdf::{dictionary, Document, Object, Stream};
        let mut doc = Document::with_version("1.5");
        let paginas = doc.new_object_id();
        let fuente = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let filas = [
            ["01/12/2026", "COMPRA LA ESPIGA", "45.000,00", "955.000,00"],
            [
                "02/12/2026",
                "TRASLADO DE MARTA",
                "80.000,00",
                "1.035.000,00",
            ],
        ];
        let mut ops = Vec::new();
        for (columna, x) in [40, 140, 330, 440].into_iter().enumerate() {
            for (n, fila) in filas.iter().enumerate() {
                let y = 700 - 14 * n as i64;
                let m: Vec<Object> = if apaisado {
                    vec![
                        0.into(),
                        1.into(),
                        (-1).into(),
                        0.into(),
                        (-y + 800).into(),
                        x.into(),
                    ]
                } else {
                    vec![1.into(), 0.into(), 0.into(), 1.into(), x.into(), y.into()]
                };
                ops.push(Operation::new("BT", vec![]));
                ops.push(Operation::new("Tf", vec!["F1".into(), 9.into()]));
                ops.push(Operation::new("Tm", m));
                ops.push(Operation::new(
                    "Tj",
                    vec![Object::string_literal(fila[columna])],
                ));
                ops.push(Operation::new("ET", vec![]));
            }
        }
        let contenido = doc.add_object(Stream::new(
            dictionary! {},
            Content { operations: ops }.encode().unwrap(),
        ));
        let pagina = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => paginas, "Contents" => contenido,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => fuente } },
        });
        doc.objects.insert(
            paginas,
            Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1,
            }),
        );
        let raiz = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => paginas });
        doc.trailer.set("Root", raiz);
        if let Some(clave) = clave {
            doc.trailer.set(
                "ID",
                vec![
                    Object::string_literal("nb-capital-prueba"),
                    Object::string_literal("nb-capital-prueba"),
                ],
            );
            let version = lopdf::EncryptionVersion::V2 {
                document: &doc,
                owner_password: "otra",
                user_password: clave,
                key_length: 128,
                permissions: lopdf::Permissions::all(),
            };
            let estado = lopdf::EncryptionState::try_from(version).unwrap();
            doc.encrypt(&estado).unwrap();
        }
        let mut v = Vec::new();
        doc.save_to(&mut v).unwrap();
        v
    }

    #[test]
    fn un_pdf_hecho_de_celdas_se_lee_por_renglones() {
        for apaisado in [false, true] {
            let (v, _) =
                leer_pdf(&pdf_de_celdas(apaisado, None), None, Contexto::default()).unwrap();
            assert_eq!(v.len(), 2, "apaisado: {apaisado}");
            assert_eq!(v[0].1, "COMPRA LA ESPIGA");
            assert_eq!(v[1].1, "TRASLADO DE MARTA");
            assert_eq!(montos(&v), [-4_500_000, 8_000_000]);
        }
    }

    #[test]
    fn un_pdf_con_clave_la_pide_y_se_abre_con_ella() {
        let pdf = pdf_de_celdas(false, Some("1020304050"));
        let leer = |c| leer_pdf(&pdf, c, Contexto::default());
        assert!(matches!(leer(None), Err(ScError::PasswordRequired)));
        assert!(matches!(leer(Some("mala")), Err(ScError::PasswordRequired)));
        assert_eq!(leer(Some("1020304050")).unwrap().0.len(), 2);
    }

    /// Enseña cómo se leen los extractos de una carpeta, para probar con archivos de verdad:
    /// `NB_EXTRACTOS=/ruta NB_CLAVE=… cargo test extractos_de_una_carpeta -- --ignored --nocapture`.
    #[test]
    #[ignore = "necesita una carpeta con extractos"]
    fn extractos_de_una_carpeta() {
        let carpeta = std::env::var("NB_EXTRACTOS").expect("NB_EXTRACTOS");
        let clave = std::env::var("NB_CLAVE").ok();
        let db = crate::perfil::pruebas::base_con_perfil();
        for archivo in std::fs::read_dir(carpeta).unwrap().flatten() {
            let ruta = archivo.path();
            println!("\n== {}", ruta.display());
            match analizar(&db, &ruta, 1, None) {
                Err(ScError::PasswordRequired) => {
                    println!("pide clave");
                    let con_clave = analizar(&db, &ruta, 1, clave.as_deref());
                    println!("{:#?}", con_clave.map(|v| v.filas.len()));
                }
                Err(e) => println!("{e}"),
                Ok(v) => {
                    for f in v.filas {
                        println!("{} {:>14} {}", f.fecha, f.monto_minor, f.descripcion);
                    }
                }
            }
        }
    }

    #[test]
    fn un_archivo_utf16_o_latin1_conserva_las_tildes() {
        let t = "Fecha;Descripción;Valor\n01/12/2026;Panadería;-5,00\n";
        let mut utf16 = vec![0xFF, 0xFE];
        utf16.extend(t.encode_utf16().flat_map(u16::to_le_bytes));
        let latin1: Vec<u8> = t.chars().map(|c| c as u8).collect();
        for b in [t.as_bytes(), &utf16, &latin1] {
            assert_eq!(
                leer_csv(&como_texto(b), Contexto::default()).0[0].1,
                "Panadería"
            );
        }
    }

    #[test]
    fn la_categoria_se_sugiere_por_palabras_enteras() {
        assert!(!nombra("coffee house", "fee"));
        assert!(!nombra("taxi libre", "tax"));
        assert!(!nombra("epson tintas", "eps"));
        assert!(nombra("atm fee dec", "fee"));
        assert!(nombra("combustibles norte", "combustible"));
    }

    /// RUSTSEC-2026-0187: un PDF con objetos anidados sin fin desbordaba la pila al
    /// leerlo y cerraba la app. Ahora se rechaza o se lee vacío. Corre en un hilo
    /// con la pila por defecto de un hilo secundario, que es donde lo lee la importación.
    #[test]
    fn un_pdf_con_objetos_anidados_sin_fin_se_rechaza_sin_cerrar_la_app() {
        let profundo = "[".repeat(200_000);
        let pdf = format!(
            "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R /X {profundo} >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF\n"
        );
        let resultado = std::thread::spawn(move || texto_de_pdf(pdf.as_bytes()))
            .join()
            .expect("leer el PDF no debe desbordar la pila");
        // lopdf lo rechaza o lo lee sin texto: en ningún caso salen movimientos.
        assert!(
            resultado.map_or(true, |texto| leer_lineas(&texto, Contexto::default())
                .0
                .is_empty())
        );
    }

    #[test]
    fn el_qr_de_una_factura_dian() {
        let t = "NumFac: SETP990000002\nFecFac: 2026-12-10\nHorFac: 10:00:00-05:00\nNitFac: 900373115\nDocAdq: 1000\nValFac: 100000.00\nValIva: 19000.00\nValOtroIm: 0.00\nValTolFac: 119000.00\nCUFE: abc123\nQRCode: https://catalogo-vpfe.dian.gov.co/document/searchqr?documentkey=abc123";
        let f = leer_qr_dian(t).unwrap();
        assert_eq!(f.total_minor, Some(11_900_000));
        assert_eq!(f.iva_minor, Some(1_900_000));
        assert_eq!(f.fecha.as_deref(), Some("2026-12-10"));
        assert_eq!(f.cufe.as_deref(), Some("abc123"));
        assert_eq!(leer_qr_dian("hola"), None);
    }

    #[test]
    fn importar_dos_veces_el_mismo_extracto_no_duplica() {
        let db = crate::perfil::pruebas::base_con_perfil();
        let dir = std::env::temp_dir().join(format!("nb-capital-imp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("extracto.csv");
        std::fs::write(&ruta, "fecha,descripcion,valor\n2026-11-01,Netflix,-38900\n2026-11-01,Netflix,-38900\n2026-11-02,Nomina,2500000\n").unwrap();
        let vista = analizar(&db, &ruta, 1, None).unwrap();
        assert_eq!(vista.filas.len(), 3);
        let elegir = |v: &VistaPrevia| {
            v.filas
                .iter()
                .map(|f| Eleccion {
                    indice: f.indice,
                    categoria: f.categoria,
                    invertir: false,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            confirmar(
                &db,
                &Lote {
                    vista: vista.clone()
                },
                &elegir(&vista)
            )
            .unwrap(),
            3
        );
        let otra = analizar(&db, &ruta, 1, None).unwrap();
        assert!(otra.filas.iter().all(|f| f.duplicada));
        assert_eq!(
            confirmar(
                &db,
                &Lote {
                    vista: otra.clone()
                },
                &elegir(&otra)
            )
            .unwrap(),
            0
        );
        let conn = db.conexion().unwrap();
        let sub: Option<i64> = crate::categorias::por_clave(&conn, "subscriptions").unwrap();
        let cat: Option<i64> = conn
            .query_row(
                "SELECT category_id FROM transactions WHERE description = 'Netflix' LIMIT 1",
                [],
                |f| f.get(0),
            )
            .unwrap();
        assert_eq!(cat, sub);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn la_fecha_valor_de_un_extracto_no_se_toma_por_el_monto() {
        for fecha in ["01/12/2026", "2026-12-01", "12:30", "01-12-26"] {
            assert_eq!(leer_monto(fecha), None, "{fecha}");
        }
        assert_eq!(leer_monto("12.000-"), Some(-1_200_000));
        assert_eq!(leer_monto("-$ 12.000"), Some(-1_200_000));
        for cabecera in [
            "Date,Value date,Description,Amount",
            "Booking date,Value date,Details,Amount (EUR)",
            "Fecha,Fecha valor,Descripción,Valor",
        ] {
            let sep = format!("{cabecera}\n01/12/2026,03/12/2026,Libro,-12.50\n");
            let (v, malas) = leer_csv(&sep, Contexto::default());
            assert_eq!((v.len(), malas), (1, 0), "{cabecera}");
            assert_eq!(v[0].2, -1_250, "{cabecera}");
            assert_eq!(fechas::clave(v[0].0), "2026-12-01", "{cabecera}");
        }
    }
}

//! El texto de un PDF, línea por línea tal como se ve.
//!
//! Un extracto suele estar maquetado en celdas: la fecha, el detalle y el valor son
//! trozos de texto sueltos con su posición, a menudo ni siquiera en orden. Quien solo
//! encadena los trozos obtiene una celda por línea y ningún movimiento. Aquí se sigue la
//! posición de cada trozo (matrices de texto y de página), se juntan los de la misma
//! altura y se ordenan de izquierda a derecha.

use std::collections::BTreeMap;

use lopdf::content::Content;
use lopdf::{Dictionary, Document, Encoding, LoadOptions, Object};

use crate::error::{ScError, ScResult};

/// Tope de páginas y de formularios anidados: un extracto real está muy por debajo.
const MAX_PAGINAS: usize = 600;
const MAX_ANIDADOS: u8 = 4;
const MAX_CONTENIDO: usize = 64 * 1024 * 1024;

/// Abre un PDF. Con clave y sin ella (o con una que no es), [`ScError::PasswordRequired`].
pub fn abrir(bytes: &[u8], clave: Option<&str>) -> ScResult<Document> {
    if let Some(clave) = clave {
        return Document::load_mem_with_options(bytes, LoadOptions::with_password(clave))
            .ok()
            .filter(|d| !d.is_encrypted() || d.encryption_state.is_some())
            .ok_or(ScError::PasswordRequired);
    }
    match Document::load_mem(bytes) {
        // Con la clave de usuario vacía se abre solo: es lo que hace cualquier visor.
        Ok(d) if d.is_encrypted() && d.encryption_state.is_none() => Err(ScError::PasswordRequired),
        Ok(d) => Ok(d),
        Err(lopdf::Error::Decryption(_) | lopdf::Error::InvalidPassword) => {
            Err(ScError::PasswordRequired)
        }
        Err(_) => Err(ScError::InvalidInput),
    }
}

type Matriz = [f64; 6];
const IDENTIDAD: Matriz = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn por(m: Matriz, n: Matriz) -> Matriz {
    [
        m[0] * n[0] + m[1] * n[2],
        m[0] * n[1] + m[1] * n[3],
        m[2] * n[0] + m[3] * n[2],
        m[2] * n[1] + m[3] * n[3],
        m[4] * n[0] + m[5] * n[2] + n[4],
        m[4] * n[1] + m[5] * n[3] + n[5],
    ]
}

fn numero(o: &Object) -> Option<f64> {
    match o {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(r) => Some(*r),
        _ => None,
    }
}

/// Cuánto avanza cada carácter, en milésimas del cuerpo.
enum Anchos {
    /// Un byte por carácter: primer código y su lista.
    Simple(i64, Vec<f64>),
    /// Dos bytes por carácter (fuentes compuestas): los que se salen del ancho por defecto.
    Compuesta(BTreeMap<u16, f64>, f64),
    Desconocidos,
}

impl Anchos {
    fn de(doc: &Document, fuente: &Dictionary) -> Self {
        let lista = |o: &Object| -> Option<Vec<Object>> {
            doc.dereference(o).ok()?.1.as_array().ok().cloned()
        };
        if let Some(hija) = fuente
            .get(b"DescendantFonts")
            .ok()
            .and_then(lista)
            .and_then(|l| doc.dereference(l.first()?).ok()?.1.as_dict().ok().cloned())
        {
            let defecto = hija.get(b"DW").ok().and_then(numero).unwrap_or(1000.0);
            let mut mapa = BTreeMap::new();
            let w = hija.get(b"W").ok().and_then(lista).unwrap_or_default();
            let mut i = 0;
            while i + 1 < w.len() {
                let Some(primero) = numero(&w[i]) else { break };
                if let Some(anchos) = lista(&w[i + 1]) {
                    for (k, a) in anchos.iter().enumerate() {
                        if let (Some(a), Ok(c)) = (numero(a), u16::try_from(primero as usize + k)) {
                            mapa.insert(c, a);
                        }
                    }
                    i += 2;
                } else if let (Some(ultimo), Some(a)) =
                    (numero(&w[i + 1]), w.get(i + 2).and_then(numero))
                {
                    for c in primero as u32..=(ultimo as u32).min(65_535) {
                        mapa.insert(c as u16, a);
                    }
                    i += 3;
                } else {
                    break;
                }
            }
            return Self::Compuesta(mapa, defecto);
        }
        match (
            fuente.get(b"FirstChar").ok().and_then(numero),
            fuente.get(b"Widths").ok().and_then(lista),
        ) {
            (Some(p), Some(w)) => Self::Simple(
                p as i64,
                w.iter().map(|a| numero(a).unwrap_or(0.0)).collect(),
            ),
            _ => Self::Desconocidos,
        }
    }

    /// El avance de `bytes` y cuántos caracteres son.
    fn medir(&self, bytes: &[u8]) -> (f64, usize) {
        match self {
            Self::Simple(primero, w) => (
                bytes
                    .iter()
                    .map(|b| {
                        usize::try_from(i64::from(*b) - primero)
                            .ok()
                            .and_then(|i| w.get(i).copied())
                            .unwrap_or(500.0)
                    })
                    .sum(),
                bytes.len(),
            ),
            Self::Compuesta(mapa, defecto) => (
                bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| {
                        mapa.get(&u16::from_be_bytes([p[0], p[1]]))
                            .copied()
                            .unwrap_or(*defecto)
                    })
                    .sum(),
                bytes.len() / 2,
            ),
            // Las catorce fuentes de siempre no traen anchos: los de Helvetica, por encima.
            Self::Desconocidos => (
                bytes
                    .iter()
                    .map(|b| match b {
                        b' ' | b'.' | b',' | b'i' | b'l' | b'I' => 278.0,
                        b'A'..=b'Z' => 680.0,
                        _ => 540.0,
                    })
                    .sum(),
                bytes.len(),
            ),
        }
    }
}

/// Un trozo de texto en su sitio.
struct Trozo {
    x: f64,
    hasta: f64,
    y: f64,
    cuerpo: f64,
    texto: String,
}

struct Fuente<'a> {
    codificacion: Option<Encoding<'a>>,
    anchos: Anchos,
}

/// Un diccionario de recursos, por nombre: `Font` o `XObject`.
fn recurso<'a>(
    doc: &'a Document,
    recursos: &[&'a Dictionary],
    clase: &[u8],
    nombre: &[u8],
) -> Option<&'a Object> {
    recursos.iter().find_map(|r| {
        let grupo = doc.dereference(r.get(clase).ok()?).ok()?.1.as_dict().ok()?;
        Some(doc.dereference(grupo.get(nombre).ok()?).ok()?.1)
    })
}

struct Lector<'a> {
    doc: &'a Document,
    trozos: Vec<Trozo>,
}

impl<'a> Lector<'a> {
    fn recorrer(
        &mut self,
        contenido: &[u8],
        recursos: &[&'a Dictionary],
        base: Matriz,
        nivel: u8,
    ) -> Option<()> {
        let ops = Content::decode(contenido).ok()?.operations;
        let mut fuentes: BTreeMap<Vec<u8>, Fuente<'a>> = BTreeMap::new();
        let (mut ctm, mut pila) = (base, Vec::new());
        let (mut tm, mut linea) = (IDENTIDAD, IDENTIDAD);
        let (mut cuerpo, mut interlineado) = (1.0_f64, 0.0_f64);
        let (mut entre_letras, mut entre_palabras) = (0.0_f64, 0.0_f64);
        let mut actual: Vec<u8> = Vec::new();
        for op in ops {
            let n: Vec<f64> = op.operands.iter().filter_map(numero).collect();
            let matriz = || -> Option<Matriz> { n.get(..6)?.try_into().ok() };
            let bajar = |l: Matriz, x: f64, y: f64| por([1.0, 0.0, 0.0, 1.0, x, y], l);
            match op.operator.as_str() {
                "q" => pila.push(ctm),
                "Q" => ctm = pila.pop().unwrap_or(ctm),
                "cm" => ctm = matriz().map_or(ctm, |m| por(m, ctm)),
                "BT" => (tm, linea) = (IDENTIDAD, IDENTIDAD),
                "Tm" => {
                    if let Some(m) = matriz() {
                        (tm, linea) = (m, m);
                    }
                }
                "Td" | "TD" if n.len() == 2 => {
                    if op.operator == "TD" {
                        interlineado = -n[1];
                    }
                    linea = bajar(linea, n[0], n[1]);
                    tm = linea;
                }
                "T*" => {
                    linea = bajar(linea, 0.0, -interlineado);
                    tm = linea;
                }
                "TL" => interlineado = n.first().copied().unwrap_or(interlineado),
                "Tc" => entre_letras = n.first().copied().unwrap_or(0.0),
                "Tw" => entre_palabras = n.first().copied().unwrap_or(0.0),
                "Tf" => {
                    cuerpo = n.first().copied().unwrap_or(cuerpo);
                    if let Some(Object::Name(nombre)) = op.operands.first() {
                        actual.clone_from(nombre);
                        if !fuentes.contains_key(nombre) {
                            if let Some(d) = recurso(self.doc, recursos, b"Font", nombre)
                                .and_then(|o| o.as_dict().ok())
                            {
                                fuentes.insert(
                                    nombre.clone(),
                                    Fuente {
                                        codificacion: d
                                            .get_font_encoding_with_limit(self.doc, MAX_CONTENIDO)
                                            .ok(),
                                        anchos: Anchos::de(self.doc, d),
                                    },
                                );
                            }
                        }
                    }
                }
                "Tj" | "TJ" | "'" | "\"" => {
                    if matches!(op.operator.as_str(), "'" | "\"") {
                        linea = bajar(linea, 0.0, -interlineado);
                        tm = linea;
                    }
                    let Some(fuente) = fuentes.get(&actual) else {
                        continue;
                    };
                    let piezas: &[Object] = match op.operands.last() {
                        Some(Object::Array(a)) => a,
                        Some(o) => std::slice::from_ref(o),
                        None => continue,
                    };
                    let mut texto = String::new();
                    let mut avance = 0.0; // en unidades de texto, ya con el cuerpo
                    let mut desde = 0.0;
                    for p in piezas {
                        if let Object::String(b, _) = p {
                            let (ancho, letras) = fuente.anchos.medir(b);
                            let espacios = b.iter().filter(|c| **c == b' ').count();
                            avance += ancho / 1000.0 * cuerpo
                                + entre_letras * letras as f64
                                + entre_palabras * espacios as f64;
                            if let Some(t) = fuente
                                .codificacion
                                .as_ref()
                                .and_then(|c| Document::decode_text(c, b).ok())
                            {
                                texto.push_str(&t);
                            }
                        } else if let Some(n) = numero(p) {
                            avance -= n / 1000.0 * cuerpo;
                            // Más de cuerpo y medio es otra columna; un hueco menor, un espacio.
                            if n < -1500.0 {
                                self.anotar(&mut texto, por(tm, ctm), desde, avance, cuerpo);
                                desde = avance;
                            } else if n < -180.0 && !texto.ends_with(' ') {
                                texto.push(' ');
                            }
                        }
                    }
                    self.anotar(&mut texto, por(tm, ctm), desde, avance, cuerpo);
                    tm = bajar(tm, avance, 0.0);
                }
                "Do" if nivel < MAX_ANIDADOS => {
                    let Some(Object::Name(nombre)) = op.operands.first() else {
                        continue;
                    };
                    let Some(f) = recurso(self.doc, recursos, b"XObject", nombre)
                        .and_then(|o| o.as_stream().ok())
                        .filter(|s| {
                            s.dict
                                .get(b"Subtype")
                                .and_then(Object::as_name)
                                .is_ok_and(|n| n == b"Form")
                        })
                    else {
                        continue;
                    };
                    let propia = f
                        .dict
                        .get(b"Matrix")
                        .and_then(Object::as_array)
                        .ok()
                        .and_then(|a| {
                            let m: Vec<f64> = a.iter().filter_map(numero).collect();
                            m.try_into().ok()
                        })
                        .unwrap_or(IDENTIDAD);
                    let mut suyos = Vec::new();
                    if let Some(r) = f
                        .dict
                        .get(b"Resources")
                        .ok()
                        .and_then(|r| self.doc.dereference(r).ok())
                        .and_then(|r| r.1.as_dict().ok())
                    {
                        suyos.push(r);
                    }
                    suyos.extend_from_slice(recursos);
                    let dentro = f
                        .decompressed_content()
                        .unwrap_or_else(|_| f.content.clone());
                    if dentro.len() <= MAX_CONTENIDO {
                        self.recorrer(&dentro, &suyos, por(propia, ctm), nivel + 1);
                    }
                }
                _ => {}
            }
        }
        Some(())
    }

    /// Guarda un trozo que va de `desde` a `hasta` sobre la línea base de `m`.
    fn anotar(&mut self, texto: &mut String, m: Matriz, desde: f64, hasta: f64, cuerpo: f64) {
        let texto = std::mem::take(texto);
        if texto.trim().is_empty() {
            return;
        }
        let escala = (m[0].powi(2) + m[1].powi(2)).sqrt();
        // Una página apaisada se guarda girada: se lee por su otro eje.
        let (x, y) = if m[1].abs() > m[0].abs() {
            (m[5] * m[1].signum(), -m[4] * m[1].signum())
        } else {
            (m[4], m[5])
        };
        self.trozos.push(Trozo {
            x: x + desde * escala,
            hasta: x + hasta * escala,
            y,
            cuerpo: (cuerpo * (m[2].powi(2) + m[3].powi(2)).sqrt())
                .abs()
                .max(1.0),
            texto,
        });
    }

    /// Los trozos de una página, en líneas.
    fn lineas(&mut self) -> Vec<String> {
        let mut trozos = std::mem::take(&mut self.trozos);
        trozos.sort_by(|a, b| b.y.total_cmp(&a.y));
        let mut lineas: Vec<Vec<Trozo>> = Vec::new();
        for t in trozos {
            match lineas.last_mut() {
                Some(l) if (l[0].y - t.y).abs() <= 0.4 * l[0].cuerpo.min(t.cuerpo) => l.push(t),
                _ => lineas.push(vec![t]),
            }
        }
        lineas
            .into_iter()
            .map(|mut l| {
                l.sort_by(|a, b| a.x.total_cmp(&b.x));
                let mut salida = String::new();
                let mut hasta = f64::MIN;
                for t in l {
                    if !salida.is_empty() && t.x - hasta > 0.15 * t.cuerpo {
                        salida.push(' ');
                    }
                    salida.push_str(&t.texto);
                    hasta = t.hasta;
                }
                salida
            })
            .collect()
    }
}

/// El texto del documento, una línea por cada renglón que se ve.
#[must_use]
pub fn renglones(doc: &Document) -> String {
    let mut lector = Lector {
        doc,
        trozos: Vec::new(),
    };
    let mut salida = String::new();
    for id in doc.get_pages().into_values().take(MAX_PAGINAS) {
        let Ok((propio, heredados)) = doc.get_page_resources(id) else {
            continue;
        };
        let mut recursos: Vec<&Dictionary> = propio.into_iter().collect();
        recursos.extend(heredados.iter().filter_map(|r| doc.get_dictionary(*r).ok()));
        let Ok(contenido) = doc.get_page_content_with_limit(id, MAX_CONTENIDO) else {
            continue;
        };
        lector.recorrer(&contenido, &recursos, IDENTIDAD, 0);
        for l in lector.lineas() {
            salida.push_str(&l);
            salida.push('\n');
        }
    }
    salida
}

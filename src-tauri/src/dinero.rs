//! Formato de montos en texto (recibos, resúmenes para compartir y avisos).
//!
//! La interfaz formatea con la configuración regional del navegador; esto es para
//! lo que sale del runtime en texto plano o PDF.

/// Decimales de cada moneda (ISO 4217). Las demás, dos.
#[must_use]
pub fn decimales(moneda: &str) -> u32 {
    match moneda {
        "COP" | "CLP" | "PYG" | "JPY" | "KRW" | "VND" | "ISK" | "UGX" => 0,
        _ => 2,
    }
}

// Todo `*_minor` de NB Capital son centésimas, también en las monedas sin decimales
// (ADR-003): [`decimales`] dice cuántos se **enseñan**, no la escala en que se guarda. Lo
// que entra o sale de la suite cambia de escala aquí y en ningún otro sitio.

/// Un importe entero que llega de otra app con `decimales` cifras decimales (el campo
/// `decimales` de `compras-v1.json`: 0 en yenes, 2 en pesos, 3 en dinares) → centésimas,
/// redondeado a la mitad y saturado.
#[must_use]
pub fn a_centesimas(importe: i64, decimales: u32) -> i64 {
    redondear(
        i128::from(importe) * 100,
        10_i128.checked_pow(decimales).unwrap_or(i128::MAX),
    )
}

/// Centésimas → el número en unidades de la moneda que esperan las otras apps
/// (`1_250_000` → `12500.0`, sea en pesos o en dólares).
#[must_use]
pub fn en_unidades(minor: i64) -> f64 {
    minor as f64 / 100.0
}

/// Cómo se escriben las cifras donde vive la persona. Igual que en la interfaz
/// (`localeCifras`), manda el país y no el idioma; sin país conocido, el idioma.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Convencion {
    PorIdioma = 0,
    /// `$ 1.250,50`
    PuntoComa = 1,
    /// `$ 1,250.50`
    ComaPunto = 2,
    /// `1.250,50 €`
    SimboloDetras = 3,
    /// `₡ 1 250,50`, con espacio que no parte la línea.
    EspacioComa = 4,
}

fn convencion_de(pais: &str) -> Convencion {
    match pais {
        "MX" | "PE" | "US" | "GT" | "DO" | "PA" => Convencion::ComaPunto,
        "ES" => Convencion::SimboloDetras,
        "CR" => Convencion::EspacioComa,
        "CO" | "AR" | "CL" | "EC" | "UY" | "BR" | "VE" | "BO" | "PY" => Convencion::PuntoComa,
        _ => Convencion::PorIdioma,
    }
}

// Como el idioma, es un valor del proceso: los recibos y los avisos se escriben sin una
// conexión a mano. En las pruebas es de cada hilo, porque corren en paralelo.
#[cfg(not(test))]
static CONVENCION: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
#[cfg(test)]
thread_local! {
    static CONVENCION: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// Fija el país con el que se escriben las cifras. Lo llama el perfil cada vez que se lee.
pub fn fijar_pais(pais: &str) {
    let c = convencion_de(pais) as u8;
    #[cfg(not(test))]
    CONVENCION.store(c, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    CONVENCION.with(|x| x.set(c));
}

/// Separador de miles, separador decimal y si el símbolo va detrás.
fn signos() -> (char, char, bool) {
    #[cfg(not(test))]
    let c = CONVENCION.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    let c = CONVENCION.with(std::cell::Cell::get);
    match c {
        1 => ('.', ',', false),
        2 => (',', '.', false),
        3 => ('.', ',', true),
        4 => ('\u{a0}', ',', false),
        _ if crate::idioma::actual() == crate::idioma::Idioma::En => (',', '.', false),
        _ => ('.', ',', false),
    }
}

/// Puntos básicos con la coma del país: `18,5 %` en español; `18.5%` en inglés y portugués.
#[must_use]
pub fn porcentaje(bp: i64) -> String {
    let (_, dec, _) = signos();
    let a = bp.unsigned_abs();
    let decimales = match (a / 10 % 10, a % 10) {
        (0, 0) => String::new(),
        (d, 0) => format!("{dec}{d}"),
        (d, c) => format!("{dec}{d}{c}"),
    };
    let signo = if bp < 0 { "-" } else { "" };
    let espacio = crate::idioma::t("\u{a0}", "", "");
    format!("{signo}{}{decimales}{espacio}%", a / 100)
}

/// `1234567` (centésimas) en COP → `$ 12.345,67`; en USD → `US$ 12.345,67`.
#[must_use]
pub fn formatear(minor: i64, moneda: &str) -> String {
    let (miles, dec, detras) = signos();
    let negativo = minor < 0;
    let a = minor.unsigned_abs();
    let entero = a / 100;
    let centavos = a % 100;
    let digitos = entero.to_string();
    let mut con_miles = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            con_miles.push(miles);
        }
        con_miles.push(c);
    }
    let simbolo = match moneda {
        "USD" => "US$",
        "EUR" => "€",
        "BRL" => "R$",
        "COP" | "MXN" | "ARS" | "CLP" | "UYU" => "$",
        otro => otro,
    };
    let mut cifra = con_miles;
    if decimales(moneda) > 0 || centavos != 0 {
        cifra.push(dec);
        cifra.push_str(&format!("{centavos:02}"));
    }
    let signo = if negativo { "-" } else { "" };
    if detras {
        format!("{signo}{cifra} {simbolo}")
    } else {
        format!("{signo}{simbolo} {cifra}")
    }
}

// --- Decimal fijo de ocho cifras (`*_e8`) ----------------------------------------
//
// Cantidades y precios por unidad de las inversiones: una criptomoneda vale
// fracciones de centavo y se compra por fracciones de unidad, así que las
// centésimas no bastan. Se guardan como enteros × 10^8 (ADR-012) y viajan a la
// interfaz como texto decimal exacto, porque superan el entero seguro de JavaScript.

/// Escala de los valores `*_e8`.
pub const ESCALA_E8: i64 = 100_000_000;

/// Lo más grande que se acepta en un `*_e8`: mil millones de unidades. Con dos de
/// ellos el producto cabe de sobra en `i128`.
const MAXIMO_E8: i128 = 1_000_000_000 * ESCALA_E8 as i128;

/// Texto decimal no negativo (`"0.00012345"`, `"430000000"`, `"1e-7"`, `"12,5"`) →
/// entero × 10^8, redondeando a la octava cifra. `None` si no es un número, es
/// negativo o pasa de mil millones.
#[must_use]
pub fn a_e8(texto: &str) -> Option<i64> {
    let t = texto.trim().replace(',', ".");
    let (mantisa, exponente) = match t.find(['e', 'E']) {
        Some(i) => (&t[..i], t[i + 1..].parse::<i32>().ok()?),
        None => (t.as_str(), 0),
    };
    let (entero, fraccion) = mantisa.split_once('.').unwrap_or((mantisa, ""));
    if (entero.is_empty() && fraccion.is_empty())
        || !entero.bytes().all(|b| b.is_ascii_digit())
        || !fraccion.bytes().all(|b| b.is_ascii_digit())
        || entero.len() + fraccion.len() > 40
    {
        return None;
    }
    // Todas las cifras como un entero, y cuántas posiciones correr la coma.
    let cifras: i128 = format!("{entero}{fraccion}")
        .trim_start_matches('0')
        .parse()
        .unwrap_or(0);
    let corrimiento = 8 + exponente - i32::try_from(fraccion.len()).ok()?;
    let valor = if corrimiento >= 0 {
        cifras.checked_mul(10_i128.checked_pow(corrimiento.unsigned_abs())?)?
    } else {
        let divisor = 10_i128
            .checked_pow(corrimiento.unsigned_abs())
            .unwrap_or(i128::MAX);
        // Redondeo a la mitad hacia arriba (todo es no negativo).
        cifras / divisor + i128::from(cifras % divisor * 2 >= divisor)
    };
    (valor <= MAXIMO_E8)
        .then(|| i64::try_from(valor).ok())
        .flatten()
}

/// Entero × 10^8 → texto decimal sin ceros sobrantes (`12345000000` → `"123.45"`).
#[must_use]
pub fn texto_e8(valor: i64) -> String {
    let signo = if valor < 0 { "-" } else { "" };
    let a = valor.unsigned_abs();
    let escala = ESCALA_E8.unsigned_abs();
    let fraccion = format!("{:08}", a % escala);
    let fraccion = fraccion.trim_end_matches('0');
    if fraccion.is_empty() {
        format!("{signo}{}", a / escala)
    } else {
        format!("{signo}{}.{fraccion}", a / escala)
    }
}

/// Cantidad × precio, los dos en `*_e8`, → monto en centésimas, redondeado.
#[must_use]
pub fn producto_e8_a_minor(cantidad_e8: i64, precio_e8: i64) -> i64 {
    // e8 × e8 = e16; las centésimas son e2: se divide entre 10^14.
    redondear(
        i128::from(cantidad_e8) * i128::from(precio_e8),
        100_000_000_000_000,
    )
}

/// Un monto `*_e8` (dividendo, comisión suelta) → centésimas, redondeado.
#[must_use]
pub fn e8_a_minor(monto_e8: i64) -> i64 {
    redondear(i128::from(monto_e8), 1_000_000)
}

/// `numerador / divisor` con redondeo a la mitad lejos del cero, saturado a `i64`.
#[must_use]
pub fn redondear(numerador: i128, divisor: i128) -> i64 {
    if divisor == 0 {
        return 0;
    }
    let mitad = divisor.abs() / 2;
    let ajustado = if (numerador < 0) == (divisor < 0) {
        numerador + mitad * divisor.signum()
    } else {
        numerador - mitad * divisor.signum()
    };
    i64::try_from(ajustado / divisor).unwrap_or(if (numerador < 0) == (divisor < 0) {
        i64::MAX
    } else {
        i64::MIN
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn el_decimal_fijo_lee_y_escribe_sin_perder_nada() {
        assert_eq!(super::a_e8("0.00012345"), Some(12_345));
        assert_eq!(super::a_e8("430000000"), Some(43_000_000_000_000_000));
        assert_eq!(super::a_e8("12,5"), Some(1_250_000_000));
        assert_eq!(super::a_e8("1e-7"), Some(10));
        assert_eq!(super::a_e8("9.8e-6"), Some(980));
        // La novena cifra redondea la octava.
        assert_eq!(super::a_e8("0.000000015"), Some(2));
        assert_eq!(super::a_e8("0.000000014"), Some(1));
        assert_eq!(super::a_e8(".5"), Some(50_000_000));
        for malo in ["", ".", "-1", "1.2.3", "abc", "1e", "2000000000", "1e400"] {
            assert_eq!(super::a_e8(malo), None, "{malo}");
        }
        assert_eq!(super::texto_e8(12_345), "0.00012345");
        assert_eq!(super::texto_e8(12_345_000_000), "123.45");
        assert_eq!(super::texto_e8(43_000_000_000_000_000), "430000000");
        assert_eq!(super::texto_e8(0), "0");
    }

    #[test]
    fn los_productos_redondean_a_centesimas() {
        // 0,5 BTC a 101.000,50 USD = 50.500,25 USD.
        let mitad = super::a_e8("0.5").unwrap();
        let precio = super::a_e8("101000.50").unwrap();
        assert_eq!(super::producto_e8_a_minor(mitad, precio), 5_050_025);
        // 1.000.000 de unidades a 0,0000098 = 9,80.
        assert_eq!(
            super::producto_e8_a_minor(
                super::a_e8("1000000").unwrap(),
                super::a_e8("0.0000098").unwrap()
            ),
            980
        );
        // Lo más grande que se acepta no desborda.
        let max = super::a_e8("1000000000").unwrap();
        assert!(super::producto_e8_a_minor(max, max) > 0);
        assert_eq!(super::e8_a_minor(super::a_e8("12.345").unwrap()), 1_235);
        assert_eq!(super::redondear(-5, 10), -1);
        assert_eq!(super::redondear(-4, 10), 0);
    }

    #[test]
    fn lo_que_llega_de_otra_app_queda_en_centesimas_sea_cual_sea_su_escala() {
        // Yenes (0 decimales), pesos y dólares (2), dinares (3) y unidades de fomento (4).
        assert_eq!(super::a_centesimas(1_500, 0), 150_000);
        assert_eq!(super::a_centesimas(5_000_000, 2), 5_000_000);
        assert_eq!(super::a_centesimas(12_345, 3), 1_235);
        assert_eq!(super::a_centesimas(123_449, 4), 1_234);
        assert_eq!(super::a_centesimas(i64::MAX, 0), i64::MAX);
        assert_eq!(super::a_centesimas(1, 60), 0);
        // El mismo dinero escrito con cualquier escala es el mismo dinero.
        for unidades in [1_i64, 7, 50_000, 1_234_567] {
            for d in 0..=4_u32 {
                assert_eq!(
                    super::a_centesimas(unidades * 10_i64.pow(d), d),
                    unidades * 100,
                    "{unidades} con {d} decimales"
                );
            }
        }
        assert_eq!(super::en_unidades(5_000_000), 50_000.0);
        assert_eq!(super::en_unidades(-1_250), -12.5);
    }

    #[test]
    fn el_porcentaje_sigue_la_coma_del_pais_y_el_signo_del_idioma() {
        use crate::idioma::{fijar, Idioma};
        fijar(Idioma::Es);
        assert_eq!(super::porcentaje(1_850), "18,5\u{a0}%");
        assert_eq!(super::porcentaje(500), "5\u{a0}%");
        assert_eq!(super::porcentaje(1_205), "12,05\u{a0}%");
        fijar(Idioma::En);
        assert_eq!(super::porcentaje(1_850), "18.5%");
        fijar(Idioma::Pt);
        assert_eq!(super::porcentaje(-1_850), "-18,5%");
    }

    #[test]
    fn formatea_con_miles_y_sin_decimales_en_cop() {
        crate::idioma::fijar(crate::idioma::Idioma::Es);
        assert_eq!(super::formatear(123_456_700, "COP"), "$ 1.234.567");
        assert_eq!(super::formatear(-150, "USD"), "-US$ 1,50");
    }

    #[test]
    fn las_cifras_se_escriben_como_en_el_pais_y_no_como_en_el_idioma() {
        crate::idioma::fijar(crate::idioma::Idioma::En);
        for (pais, esperado) in [
            ("ZZ", "$ 1,250.50"),
            ("CO", "$ 1.250,50"),
            ("MX", "$ 1,250.50"),
            ("ES", "1.250,50 $"),
            ("CR", "$ 1\u{a0}250,50"),
        ] {
            super::fijar_pais(pais);
            assert_eq!(super::formatear(125_050, "MXN"), esperado, "{pais}");
        }
        crate::idioma::fijar(crate::idioma::Idioma::Es);
        super::fijar_pais("MX");
        assert_eq!(super::formatear(-125_050, "MXN"), "-$ 1,250.50");
        super::fijar_pais("");
    }
}

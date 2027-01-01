//! Imágenes locales (foto de perfil, imagen de cada meta): solo PNG, JPEG o WebP
//! de hasta 8 MiB, guardadas en la carpeta de datos y nunca sincronizadas.

use std::path::Path;

use crate::error::{ScError, ScResult};

const MAX: u64 = 8 * 1024 * 1024;

/// Una imagen reducida viaja dentro de su fila al otro equipo, y una fila no pasa de 64 KiB.
const MAX_PEQUENA: usize = 48 * 1024;

/// Si `imagen` falta o es un `data:` de una imagen pequeña. La interfaz ya la redujo; aquí se
/// comprueba, porque también puede llegar de otro equipo.
#[must_use]
pub fn pequena_ok(imagen: Option<&str>) -> bool {
    imagen.is_none_or(|i| {
        i.len() <= MAX_PEQUENA
            && ["image/webp", "image/jpeg", "image/png"].iter().any(|t| {
                i.strip_prefix(&format!("data:{t};base64,"))
                    .is_some_and(|b| {
                        !b.is_empty()
                            && b.bytes()
                                .all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))
                    })
            })
    })
}

#[must_use]
pub fn tipo(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

/// Lee una imagen elegida por la persona y comprueba que lo sea.
pub fn leer_imagen(origen: &Path) -> ScResult<Vec<u8>> {
    let meta = std::fs::metadata(origen).map_err(|_| ScError::FileNotFound)?;
    if !meta.is_file() || meta.len() > MAX {
        return Err(ScError::InvalidInput);
    }
    let bytes = std::fs::read(origen).map_err(|_| ScError::FileNotFound)?;
    tipo(&bytes).ok_or(ScError::InvalidInput)?;
    Ok(bytes)
}

/// La imagen guardada como `data:` URL; `None` si no hay.
pub fn como_data_url(ruta: &Path) -> ScResult<Option<String>> {
    use base64::Engine;
    let Ok(bytes) = std::fs::read(ruta) else {
        return Ok(None);
    };
    Ok(tipo(&bytes).map(|t| {
        format!(
            "data:{t};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&bytes)
        )
    }))
}

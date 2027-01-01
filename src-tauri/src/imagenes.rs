//! Imágenes locales (foto de perfil, imagen de cada meta): solo PNG, JPEG o WebP
//! de hasta 8 MiB, guardadas en la carpeta de datos y nunca sincronizadas.

use std::path::Path;

use crate::error::{ScError, ScResult};

const MAX: u64 = 8 * 1024 * 1024;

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

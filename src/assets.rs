//! Decodificación explícita del PNG embebido.
//!
//! `egui`/`eframe` 0.37 con features por defecto no registran ningún
//! `ImageLoader` para `bytes://`, así que `Image::from_bytes` muestra el
//! icono amarillo de advertencia. En su lugar decodificamos con el crate
//! `image` y subimos la textura a mano con `Context::load_texture`:
//! determinista y testeable sin ventana.

/// Píxeles RGBA8 en orden de filas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImageData {
    /// Ancho en píxeles.
    pub width: u32,
    /// Alto en píxeles.
    pub height: u32,
    /// `width * height * 4` bytes RGBA.
    pub rgba: Vec<u8>,
}

/// Error de decodificación con contexto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError(pub String);

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "no se pudo decodificar el PNG embebido: {}", self.0)
    }
}

impl std::error::Error for DecodeError {}

/// Decodifica un PNG en memoria a RGBA8.
///
/// El formato se fija a PNG (sin adivinar por contenido) y se rechazan
/// dimensiones cero o buffers inconsistentes.
pub fn decode_png(bytes: &[u8]) -> Result<RgbaImageData, DecodeError> {
    let dynamic = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|err| DecodeError(err.to_string()))?;
    let buffer = dynamic.to_rgba8();
    let (width, height) = buffer.dimensions();
    if width == 0 || height == 0 {
        return Err(DecodeError("dimensiones cero".to_owned()));
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4));
    let rgba = buffer.into_raw();
    if Some(rgba.len()) != expected {
        return Err(DecodeError("buffer inconsistente".to_owned()));
    }
    Ok(RgbaImageData {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use crate::config;

    use super::*;

    #[test]
    fn decodes_embedded_png_with_expected_dimensions() {
        let decoded = decode_png(config::IMAGE_BYTES).expect("el PNG embebido debe decodificar");
        assert_eq!(decoded.width, config::IMAGE_WIDTH as u32);
        assert_eq!(decoded.height, config::IMAGE_HEIGHT as u32);
        assert_eq!(
            decoded.rgba.len(),
            decoded.width as usize * decoded.height as usize * 4
        );
    }

    #[test]
    fn rejects_garbage_bytes() {
        assert!(decode_png(b"esto no es un png").is_err());
    }

    #[test]
    fn rejects_empty_bytes() {
        assert!(decode_png(&[]).is_err());
    }

    #[test]
    fn error_message_has_context() {
        let err = decode_png(&[]).expect_err("vacío debe fallar");
        assert!(err.to_string().contains("PNG embebido"));
    }
}

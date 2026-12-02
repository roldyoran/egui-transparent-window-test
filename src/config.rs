//! Constantes de la app: título, tamaños e imagen embebida.
//!
//! La imagen va embebida con `include_bytes!` para que el `.exe` no dependa
//! de archivos externos. Si cambias el PNG, actualiza `IMAGE_WIDTH` y
//! `IMAGE_HEIGHT` con sus dimensiones reales.

/// Título de la ventana nativa.
pub const WINDOW_TITLE: &str = "egui transparent window test";

/// Tamaño inicial de la ventana flotante (píxeles virtuales).
pub const INITIAL_WIDTH: f32 = 640.0;
/// Tamaño inicial de la ventana flotante (píxeles virtuales).
pub const INITIAL_HEIGHT: f32 = 640.0;

/// Tamaño mínimo para no colapsar la ventana sin bordes.
pub const MIN_WIDTH: f32 = 240.0;
/// Tamaño mínimo para no colapsar la ventana sin bordes.
pub const MIN_HEIGHT: f32 = 240.0;

/// URI estable para la caché de imágenes de egui.
pub const IMAGE_URI: &str = "bytes://preevolucion.png";

/// Dimensiones reales del PNG (`preevolucion.png`, 1500x1500).
pub const IMAGE_WIDTH: f32 = 1500.0;
/// Dimensiones reales del PNG (`preevolucion.png`, 1500x1500).
pub const IMAGE_HEIGHT: f32 = 1500.0;

/// Bytes del PNG embebidos en el binario.
pub const IMAGE_BYTES: &[u8] = include_bytes!("../assets/preevolucion.png");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_defaults_are_sane() {
        assert!(INITIAL_WIDTH >= MIN_WIDTH);
        assert!(INITIAL_HEIGHT >= MIN_HEIGHT);
        assert!(MIN_WIDTH > 0.0 && MIN_HEIGHT > 0.0);
    }

    #[test]
    fn image_dimensions_are_positive() {
        assert!(IMAGE_WIDTH > 0.0 && IMAGE_HEIGHT > 0.0);
    }

    #[test]
    fn embedded_image_is_a_png() {
        // Firma mágica PNG: 89 50 4E 47 0D 0A 1A 0A.
        let signature: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        assert!(IMAGE_BYTES.len() > signature.len());
        assert_eq!(&IMAGE_BYTES[..signature.len()], signature);
    }
}

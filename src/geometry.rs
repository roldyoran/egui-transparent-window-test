//! Geometría pura para encajar la imagen en la ventana.
//!
//! No depende de `eframe` ni crea ventanas: solo matemática `f32`.
//! Se verifica con `cargo test` en GitHub Actions.

/// Tamaño lógico en píxeles virtuales.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    /// Ancho en píxeles virtuales.
    pub width: f32,
    /// Alto en píxeles virtuales.
    pub height: f32,
}

impl Size {
    /// Crea un tamaño; valores no finitos o negativos se normalizan a `0.0`.
    #[must_use]
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width: sanitize_dimension(width),
            height: sanitize_dimension(height),
        }
    }

    /// `true` si ambas dimensiones son mayores que cero.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }
}

fn sanitize_dimension(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// Calcula el tamaño más grande que cabe en `available` manteniendo la
/// proporción de `image`.
///
/// Si alguna dimensión es cero, devuelve un tamaño vacío en lugar de
/// dividir entre cero.
#[must_use]
pub fn fit_size(image: Size, available: Size) -> Size {
    if image.is_empty() || available.is_empty() {
        return Size::new(0.0, 0.0);
    }
    let scale = (available.width / image.width).min(available.height / image.height);
    if !scale.is_finite() || scale <= 0.0 {
        return Size::new(0.0, 0.0);
    }
    Size::new(image.width * scale, image.height * scale)
}

/// Como [`fit_size`], pero además limita el lado mayor a `max_side`.
///
/// Sirve para mostrar la imagen a un tamaño fijo aunque la ventana sea más
/// grande (ej. maximizada). Un `max_side` no positivo o no finito ignora
/// el límite.
#[must_use]
pub fn fit_size_limited(image: Size, available: Size, max_side: f32) -> Size {
    if image.is_empty() || available.is_empty() {
        return Size::new(0.0, 0.0);
    }
    let mut scale = (available.width / image.width).min(available.height / image.height);
    if max_side.is_finite() && max_side > 0.0 {
        scale = scale
            .min(max_side / image.width)
            .min(max_side / image.height);
    }
    if !scale.is_finite() || scale <= 0.0 {
        return Size::new(0.0, 0.0);
    }
    Size::new(image.width * scale, image.height * scale)
}

/// Origen `(x, y)` para centrar `content` dentro de `available`.
///
/// Si el contenido es más grande que el espacio, el origen puede ser
/// negativo: el llamador decide si recortar o permitir desbordamiento.
#[must_use]
pub fn centered_origin(available: Size, content: Size) -> (f32, f32) {
    (
        (available.width - content.width) / 2.0,
        (available.height - content.height) / 2.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_image_fills_square_window() {
        let fit = fit_size(Size::new(1500.0, 1500.0), Size::new(640.0, 640.0));
        assert!((fit.width - 640.0).abs() < 0.001);
        assert!((fit.height - 640.0).abs() < 0.001);
    }

    #[test]
    fn fit_preserves_aspect_ratio() {
        let fit = fit_size(Size::new(1500.0, 1000.0), Size::new(640.0, 640.0));
        assert!((fit.width - 640.0).abs() < 0.001);
        assert!((fit.height - 426.666).abs() < 0.5);
    }

    #[test]
    fn fit_is_limited_by_height_for_tall_images() {
        let fit = fit_size(Size::new(500.0, 1000.0), Size::new(640.0, 480.0));
        assert!((fit.height - 480.0).abs() < 0.001);
        assert!((fit.width - 240.0).abs() < 0.001);
    }

    #[test]
    fn fit_never_exceeds_available_space() {
        let available = Size::new(640.0, 480.0);
        let fit = fit_size(Size::new(1500.0, 1500.0), available);
        assert!(fit.width <= available.width + 0.001);
        assert!(fit.height <= available.height + 0.001);
    }

    #[test]
    fn zero_or_invalid_sizes_yield_empty() {
        assert_eq!(
            fit_size(Size::new(0.0, 0.0), Size::new(640.0, 640.0)),
            Size::new(0.0, 0.0)
        );
        assert_eq!(
            fit_size(Size::new(1500.0, 1500.0), Size::new(0.0, 0.0)),
            Size::new(0.0, 0.0)
        );
        assert_eq!(
            fit_size(Size::new(-5.0, 100.0), Size::new(640.0, 640.0)),
            Size::new(0.0, 0.0)
        );
    }

    #[test]
    fn limited_caps_large_windows_to_max_side() {
        let fit = fit_size_limited(Size::new(1500.0, 1500.0), Size::new(1920.0, 1080.0), 1000.0);
        assert!((fit.width - 1000.0).abs() < 0.001);
        assert!((fit.height - 1000.0).abs() < 0.001);
    }

    #[test]
    fn limited_keeps_smaller_window_size() {
        let fit = fit_size_limited(Size::new(1500.0, 1500.0), Size::new(640.0, 640.0), 1000.0);
        assert!((fit.width - 640.0).abs() < 0.001);
        assert!((fit.height - 640.0).abs() < 0.001);
    }

    #[test]
    fn invalid_max_side_ignores_the_cap() {
        let fit = fit_size_limited(Size::new(1500.0, 1500.0), Size::new(1920.0, 1920.0), 0.0);
        assert!((fit.width - 1920.0).abs() < 0.001);
    }

    #[test]
    fn centered_origin_places_content_in_middle() {
        let (x, y) = centered_origin(Size::new(640.0, 640.0), Size::new(320.0, 320.0));
        assert!((x - 160.0).abs() < 0.001);
        assert!((y - 160.0).abs() < 0.001);
    }

    #[test]
    fn centered_origin_is_zero_when_same_size() {
        let (x, y) = centered_origin(Size::new(640.0, 640.0), Size::new(640.0, 640.0));
        assert!(x.abs() < 0.001);
        assert!(y.abs() < 0.001);
    }
}

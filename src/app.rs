//! Ventana transparente con la imagen centrada.
//!
//! Buenas prácticas egui/eframe aplicadas:
//! - `clear_color` totalmente transparente + `ViewportBuilder::with_transparent`.
//! - Ventana normal con decoraciones (título, minimizar, maximizar, cerrar).
//! - Sin panel opaco: se usa `CentralPanel::no_frame`.
//! - La imagen se decodifica con el crate `image` (ver [`crate::assets`])
//!   porque egui/eframe 0.37 no traen loader de PNG por defecto.
//! - Lógica de encaje en `geometry` (testeable sin ventana).

use crate::assets::DecodeError;
use crate::config;
use crate::geometry::{Size, fit_size_limited};

/// App mínima: solo dibuja la imagen centrada.
pub struct TransparentApp {
    texture: egui::TextureHandle,
}

impl std::fmt::Debug for TransparentApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransparentApp")
            .field("texture", &self.texture.id())
            .finish()
    }
}

impl TransparentApp {
    /// Opciones nativas: ventana normal (con título y botones) y fondo
    /// del área cliente transparente.
    #[must_use]
    pub fn native_options() -> eframe::NativeOptions {
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title(config::WINDOW_TITLE)
                .with_transparent(true)
                .with_resizable(true)
                .with_inner_size([config::INITIAL_WIDTH, config::INITIAL_HEIGHT])
                .with_min_inner_size([config::MIN_WIDTH, config::MIN_HEIGHT]),
            ..Default::default()
        }
    }

    /// Decodifica el PNG embebido, lo sube como textura y aplica
    /// visuales transparentes.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, DecodeError> {
        Self::apply_transparent_visuals(&cc.egui_ctx);
        let decoded = crate::assets::decode_png(config::IMAGE_BYTES)?;
        let color = egui::ColorImage::from_rgba_unmultiplied(
            [decoded.width as usize, decoded.height as usize],
            &decoded.rgba,
        );
        let texture = cc.egui_ctx.load_texture(
            config::IMAGE_URI,
            color,
            egui::TextureOptions::LINEAR,
        );
        Ok(Self { texture })
    }

    /// Visuales con rellenos transparentes para no tapar el `clear_color`.
    fn apply_transparent_visuals(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::TRANSPARENT;
        visuals.window_fill = egui::Color32::TRANSPARENT;
        visuals.extreme_bg_color = egui::Color32::TRANSPARENT;
        ctx.set_visuals(visuals);
    }
}

impl eframe::App for TransparentApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Alfa 0: el compositor de Windows muestra el escritorio detrás.
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Atajo sin botones: Esc cierra (además del botón X de la barra).
        if ui.ctx().input(|input| input.key_pressed(egui::Key::Escape)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        egui::CentralPanel::no_frame().show(ui, |ui| {
            let available = ui.available_size();
            let fit = fit_size_limited(
                Size::new(config::IMAGE_WIDTH, config::IMAGE_HEIGHT),
                Size::new(available.x, available.y),
                config::MAX_IMAGE_SIDE,
            );

            ui.centered_and_justified(|ui| {
                let sized = egui::load::SizedTexture::new(
                    self.texture.id(),
                    egui::vec2(fit.width, fit.height),
                );
                let image = egui::Image::from_texture(sized).sense(egui::Sense::click_and_drag());
                let response = ui.add(image);
                // Arrastrar la imagen también mueve la ventana.
                if response.drag_started() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            });
        });
    }
}

/// Crea la app: decodifica el PNG, crea la textura y aplica visuales.
pub fn create_app(
    cc: &eframe::CreationContext<'_>,
) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
    Ok(Box::new(TransparentApp::new(cc)?))
}

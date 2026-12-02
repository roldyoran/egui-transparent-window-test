//! Ventana transparente con la imagen centrada.
//!
//! Buenas prácticas egui/eframe aplicadas:
//! - `clear_color` totalmente transparente + `ViewportBuilder::with_transparent`.
//! - Sin `CentralPanel` opaco: se usa `Frame::NONE`.
//! - Lógica de encaje en `geometry` (testeable sin ventana).

use crate::config;
use crate::geometry::{Size, fit_size};

/// App mínima: solo dibuja la imagen centrada.
#[derive(Debug, Default)]
pub struct TransparentApp;

impl TransparentApp {
    /// Opciones nativas: ventana sin bordes y fondo transparente.
    #[must_use]
    pub fn native_options() -> eframe::NativeOptions {
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title(config::WINDOW_TITLE)
                .with_transparent(true)
                .with_decorations(false)
                .with_has_shadow(false)
                .with_resizable(true)
                .with_inner_size([config::INITIAL_WIDTH, config::INITIAL_HEIGHT])
                .with_min_inner_size([config::MIN_WIDTH, config::MIN_HEIGHT]),
            ..Default::default()
        }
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

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Salida rápida sin bordes: Esc cierra (no hay botón X visible).
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let available = ui.available_size();
                let fit = fit_size(
                    Size::new(config::IMAGE_WIDTH, config::IMAGE_HEIGHT),
                    Size::new(available.x, available.y),
                );

                ui.centered_and_justified(|ui| {
                    let image = egui::Image::from_bytes(config::IMAGE_URI, config::IMAGE_BYTES)
                        .fit_to_exact_size(egui::vec2(fit.width, fit.height))
                        .sense(egui::Sense::click_and_drag());
                    let response = ui.add(image);
                    // La ventana no tiene barra de título: arrastrar la imagen mueve la ventana.
                    if response.drag_started() {
                        ui.ctx()
                            .send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });
            });
    }
}

/// Crea la app con visuales transparentes.
pub fn create_app(
    cc: &eframe::CreationContext<'_>,
) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
    TransparentApp::apply_transparent_visuals(&cc.egui_ctx);
    Ok(Box::new(TransparentApp))
}

pub mod app;
pub mod event_bus;
pub mod menus;
pub mod panels;
pub mod proxy;
pub mod scanner;
pub mod storage;
pub mod theme;
pub mod types;
pub mod utils;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Orvion Security Toolkit")
            .with_inner_size([1440.0, 960.0])
            .with_min_inner_size([1024.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Orvion",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            cc.egui_ctx.set_style_of(egui::Theme::Dark, theme::orvion_style());
            Ok(Box::new(app::OrvionApp::new(cc)))
        }),
    )
}

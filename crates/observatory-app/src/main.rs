mod app;
mod theme;
mod widgets;

use std::path::PathBuf;

use app::ObservatoryApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let initial_root = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Code Observatory")
            .with_inner_size([1480.0, 920.0])
            .with_min_inner_size([1100.0, 700.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "Code Observatory",
        options,
        Box::new(move |creation_context| {
            theme::install(&creation_context.egui_ctx);
            Ok(Box::new(ObservatoryApp::new(initial_root)))
        }),
    )
}

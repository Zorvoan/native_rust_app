//! Lepík – Sticky Notes
//!
//! Nativní desktopová aplikace pro správu připínacích lístečků.
//! Každý lísteček je samostatné nativní okno (egui viewport).

// V release buildu na Windows nechceme konzolové okno.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod logging;
mod models;
mod theme;
mod ui;

use eframe::egui;

const APP_NAME: &str = "Lepík";
pub const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

fn main() -> eframe::Result<()> {
    let _log_guard = logging::init(None);
    tracing::info!("Spouštím {APP_NAME} {}", env!("CARGO_PKG_VERSION"));

    let icon = eframe::icon_data::from_png_bytes(ICON_PNG).unwrap_or_default();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_app_id("lepik")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([920.0, 600.0])
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(app::LepikApp::new(cc)))),
    )
}

//! Lepík – Sticky Notes
//!
//! Nativní desktopová aplikace pro správu připínacích lístečků.
//! Každý lísteček je samostatné nativní okno (egui viewport).

// V release buildu na Windows nechceme konzolové okno.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod logging;
mod models;
mod platform;
mod state;
mod storage;
mod theme;
mod ui;

use std::path::PathBuf;

use eframe::egui;

use crate::{state::AppState, storage::JsonStorage};

pub const APP_NAME: &str = "Lepík";
pub const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// Parametry příkazové řádky.
#[derive(Debug, Default)]
struct Args {
    /// Spustit se skrytým hlavním oknem (používá automatické spuštění s Windows).
    minimized: bool,
    /// Jiná datová složka (užitečné pro testování).
    data_dir: Option<PathBuf>,
}

fn parse_args() -> Args {
    let mut args = Args::default();
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--minimized" | "--hidden" => args.minimized = true,
            "--data-dir" => args.data_dir = iter.next().map(PathBuf::from),
            other => eprintln!("Neznámý parametr: {other}"),
        }
    }
    args
}

fn main() -> eframe::Result<()> {
    let args = parse_args();
    let data_dir = args
        .data_dir
        .clone()
        .unwrap_or_else(JsonStorage::default_dir);
    logging::init(Some(&data_dir));
    tracing::info!(
        "Spouštím {APP_NAME} {} (data: {})",
        env!("CARGO_PKG_VERSION"),
        data_dir.display()
    );

    let storage = JsonStorage::open(&data_dir)
        .inspect_err(|e| tracing::error!("Nelze otevřít datovou složku: {e}"))
        .ok();
    let state = AppState::load(storage);

    let icon = eframe::icon_data::from_png_bytes(ICON_PNG).unwrap_or_default();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_app_id("lepik")
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([920.0, 600.0])
        .with_icon(icon);
    let mut centered = true;
    if let Some(geometry) = state.settings.main_window.filter(|g| g.is_valid()) {
        viewport = viewport
            .with_position([geometry.x, geometry.y])
            .with_inner_size([geometry.width, geometry.height]);
        centered = false;
    }

    let options = eframe::NativeOptions {
        viewport,
        centered,
        ..Default::default()
    };

    let launch = app::LaunchOptions {
        start_hidden: args.minimized || state.settings.start_minimized,
    };
    let shared = state.into_shared();
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(app::LepikApp::new(cc, shared, launch)))),
    )
}

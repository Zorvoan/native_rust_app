//! Logování přes `tracing`: výpis na stderr a do souboru `lepik.log` v datové složce.

use std::{fs::OpenOptions, path::Path, sync::Mutex};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

/// Inicializuje globální subscriber. Úroveň lze změnit proměnnou `RUST_LOG`
/// (např. `RUST_LOG=lepik=debug`).
///
/// Vrací `true`, pokud se podařilo otevřít i logovací soubor.
pub fn init(log_dir: Option<&Path>) -> bool {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("lepik=info,warn"));

    let file = log_dir.and_then(|dir| {
        std::fs::create_dir_all(dir).ok()?;
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("lepik.log"))
            .ok()
    });
    let has_file = file.is_some();

    let file_layer = file.map(|f| fmt::layer().with_ansi(false).with_writer(Mutex::new(f)));

    let result = tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(std::io::stderr).with_target(false))
        .with(file_layer)
        .try_init();

    result.is_ok() && has_file
}

//! Lepík – Sticky Notes
//!
//! Nativní desktopová aplikace pro správu připínacích lístečků.
//! Každý lísteček je samostatné nativní okno (egui deferred viewport).
//!
//! Struktura:
//! * [`models`] – datové modely (lísteček, kolekce, nastavení), bez závislosti na UI,
//! * [`storage`] – bezpečné ukládání do JSON,
//! * [`state`] – sdílený stav aplikace a automatické ukládání,
//! * [`ui`] – vykreslování hlavního okna a oken lístečků,
//! * [`platform`] – okna lístečků, Win32 API, tray, automatické spuštění,
//! * [`theme`] – barvy, písma a styl.

pub mod app;
pub mod logging;
pub mod models;
pub mod platform;
pub mod state;
pub mod storage;
pub mod theme;
pub mod ui;

/// Název aplikace.
pub const APP_NAME: &str = "Lepík";
/// Ikona aplikace (PNG 256×256).
pub const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

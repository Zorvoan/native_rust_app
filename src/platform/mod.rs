//! Integrace s operačním systémem: okna lístečků (viewporty), nativní Windows API,
//! ikona v oznamovací oblasti a automatické spuštění.

pub mod autostart;
pub mod single_instance;
#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod win32;
pub mod window_manager;

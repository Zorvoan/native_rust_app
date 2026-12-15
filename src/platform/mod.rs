//! Integrace s operačním systémem: okna lístečků (viewporty), nativní Windows API,
//! ikona v oznamovací oblasti a automatické spuštění.

#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod win32;
pub mod window_manager;

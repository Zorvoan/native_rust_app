//! Uživatelské nastavení aplikace.

use serde::{Deserialize, Serialize};

use super::NoteColor;

/// Poloha a velikost hlavního okna (v logických bodech).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowGeometry {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl WindowGeometry {
    /// Je geometrie použitelná pro obnovení okna?
    pub fn is_valid(&self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|v| v.is_finite())
            && self.width >= 400.0
            && self.height >= 300.0
            && self.x.abs() < 32_000.0
            && self.y.abs() < 32_000.0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Spouštět Lepík při přihlášení do Windows.
    pub launch_at_startup: bool,
    /// Po spuštění nechat hlavní okno skryté (jen lístečky + ikona v oznamovací oblasti).
    pub start_minimized: bool,
    /// Zavření hlavního okna jej pouze schová do oznamovací oblasti.
    pub close_to_tray: bool,
    /// Barva nově vytvářených lístečků.
    pub default_color: NoteColor,
    /// Nové lístečky budou automaticky připnuté navrch.
    pub pin_new_notes: bool,
    /// Poslední poloha hlavního okna.
    pub main_window: Option<WindowGeometry>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_startup: false,
            start_minimized: false,
            close_to_tray: true,
            default_color: NoteColor::Yellow,
            pin_new_notes: true,
            main_window: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_json_uses_defaults() {
        let s: Settings = serde_json::from_str(r#"{ "start_minimized": true }"#).unwrap();
        assert!(s.start_minimized);
        assert!(s.close_to_tray);
        assert_eq!(s.default_color, NoteColor::Yellow);
    }

    #[test]
    fn geometry_validation() {
        let ok = WindowGeometry {
            x: 10.0,
            y: 10.0,
            width: 1000.0,
            height: 700.0,
        };
        assert!(ok.is_valid());
        assert!(!WindowGeometry { width: 10.0, ..ok }.is_valid());
        assert!(!WindowGeometry { x: f32::NAN, ..ok }.is_valid());
    }
}

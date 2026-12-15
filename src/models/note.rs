//! Model lístečku.

use serde::{Deserialize, Serialize};

/// Šest pastelových barev lístečků.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteColor {
    #[default]
    Yellow,
    Pink,
    Blue,
    Green,
    Purple,
    Orange,
}

impl NoteColor {
    pub const ALL: [NoteColor; 6] = [
        NoteColor::Yellow,
        NoteColor::Pink,
        NoteColor::Blue,
        NoteColor::Green,
        NoteColor::Purple,
        NoteColor::Orange,
    ];

    /// Český název barvy pro UI.
    pub fn label(self) -> &'static str {
        match self {
            NoteColor::Yellow => "Žlutá",
            NoteColor::Pink => "Růžová",
            NoteColor::Blue => "Modrá",
            NoteColor::Green => "Zelená",
            NoteColor::Purple => "Fialová",
            NoteColor::Orange => "Oranžová",
        }
    }

    /// RGB hodnota barvy (paleta zadání).
    pub fn rgb(self) -> [u8; 3] {
        match self {
            NoteColor::Yellow => [0xFF, 0xF0, 0xA6],
            NoteColor::Pink => [0xFF, 0xC5, 0xD5],
            NoteColor::Blue => [0xB9, 0xDE, 0xFF],
            NoteColor::Green => [0xC5, 0xF2, 0xC7],
            NoteColor::Purple => [0xDE, 0xC9, 0xFF],
            NoteColor::Orange => [0xFF, 0xD2, 0xA6],
        }
    }
}

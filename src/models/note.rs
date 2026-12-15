//! Model lístečku.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

/// Jeden lísteček včetně geometrie jeho okna na ploše.
///
/// Pozice a velikost jsou v logických bodech (egui "points"), takže nezávisí
/// na DPI škálování monitoru.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: Uuid,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub color: NoteColor,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default = "default_x")]
    pub position_x: f32,
    #[serde(default = "default_y")]
    pub position_y: f32,
    #[serde(default = "default_width")]
    pub width: f32,
    #[serde(default = "default_height")]
    pub height: f32,
    #[serde(default)]
    pub is_pinned: bool,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub is_archived: bool,
    #[serde(default)]
    pub is_completed: bool,
    #[serde(default)]
    pub is_visible: bool,
}

fn default_x() -> f32 {
    Note::DEFAULT_X
}
fn default_y() -> f32 {
    Note::DEFAULT_Y
}
fn default_width() -> f32 {
    Note::DEFAULT_WIDTH
}
fn default_height() -> f32 {
    Note::DEFAULT_HEIGHT
}

impl Note {
    pub const DEFAULT_X: f32 = 120.0;
    pub const DEFAULT_Y: f32 = 120.0;
    pub const DEFAULT_WIDTH: f32 = 290.0;
    pub const DEFAULT_HEIGHT: f32 = 300.0;
    pub const MIN_WIDTH: f32 = 220.0;
    pub const MIN_HEIGHT: f32 = 170.0;
    pub const MAX_SIZE: f32 = 4000.0;
    /// Pozice mimo tento rozsah považujeme za neplatné (např. poškozená data).
    pub const MAX_COORD: f32 = 32_000.0;
    /// Maximální délka názvu ve znacích.
    pub const MAX_TITLE_CHARS: usize = 120;

    /// Vytvoří nový, viditelný lísteček.
    pub fn new(title: impl Into<String>, color: NoteColor) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            content: String::new(),
            color,
            created_at: now,
            updated_at: now,
            position_x: Self::DEFAULT_X,
            position_y: Self::DEFAULT_Y,
            width: Self::DEFAULT_WIDTH,
            height: Self::DEFAULT_HEIGHT,
            is_pinned: false,
            is_favorite: false,
            is_archived: false,
            is_completed: false,
            is_visible: true,
        }
    }

    /// Název pro zobrazení – prázdný název nahradí zástupným textem.
    pub fn display_title(&self) -> &str {
        let t = self.title.trim();
        if t.is_empty() { "Bez názvu" } else { t }
    }

    /// Zkrácený náhled obsahu: zachová řádky, ale sloučí mezery a vynechá prázdné řádky.
    pub fn preview(&self, max_chars: usize) -> String {
        let collapsed = self
            .content
            .lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if collapsed.chars().count() <= max_chars {
            collapsed
        } else {
            let cut: String = collapsed
                .chars()
                .take(max_chars.saturating_sub(1))
                .collect();
            format!("{}…", cut.trim_end())
        }
    }

    /// Aktualizuje čas poslední úpravy.
    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    /// Aktivní = není archivovaný ani dokončený.
    pub fn is_active(&self) -> bool {
        !self.is_archived && !self.is_completed
    }

    /// Je lísteček právě zobrazený jako okno na ploše?
    pub fn is_on_desktop(&self) -> bool {
        self.is_visible && !self.is_archived
    }

    /// Odpovídá lísteček hledanému výrazu? Hledá v názvu i obsahu,
    /// bez ohledu na velikost písmen a diakritiku. Všechna slova dotazu
    /// musí být nalezena.
    pub fn matches_query(&self, query: &str) -> bool {
        let query = normalize(query);
        if query.trim().is_empty() {
            return true;
        }
        let haystack = normalize(&format!("{}\n{}", self.title, self.content));
        query.split_whitespace().all(|word| haystack.contains(word))
    }

    pub fn set_color(&mut self, color: NoteColor) {
        if self.color != color {
            self.color = color;
            self.touch();
        }
    }

    pub fn set_completed(&mut self, completed: bool) {
        if self.is_completed != completed {
            self.is_completed = completed;
            self.touch();
        }
    }

    /// Archivace zároveň skryje okno lístečku z plochy.
    pub fn set_archived(&mut self, archived: bool) {
        if self.is_archived != archived {
            self.is_archived = archived;
            if archived {
                self.is_visible = false;
            }
            self.touch();
        }
    }

    /// Opraví nesmyslné hodnoty (např. po ruční úpravě JSONu).
    /// Vrací `true`, pokud bylo potřeba něco změnit.
    pub fn sanitize(&mut self) -> bool {
        let before = self.clone();
        if !self.width.is_finite() {
            self.width = Self::DEFAULT_WIDTH;
        }
        if !self.height.is_finite() {
            self.height = Self::DEFAULT_HEIGHT;
        }
        self.width = self.width.clamp(Self::MIN_WIDTH, Self::MAX_SIZE);
        self.height = self.height.clamp(Self::MIN_HEIGHT, Self::MAX_SIZE);
        if !self.position_x.is_finite() || self.position_x.abs() > Self::MAX_COORD {
            self.position_x = Self::DEFAULT_X;
        }
        if !self.position_y.is_finite() || self.position_y.abs() > Self::MAX_COORD {
            self.position_y = Self::DEFAULT_Y;
        }
        if self.title.chars().count() > Self::MAX_TITLE_CHARS {
            self.title = self.title.chars().take(Self::MAX_TITLE_CHARS).collect();
        }
        if self.is_archived {
            self.is_visible = false;
        }
        if self.updated_at < self.created_at {
            self.updated_at = self.created_at;
        }
        *self != before
    }
}

/// Normalizace textu pro vyhledávání: malá písmena a odstranění české
/// (a běžné středoevropské) diakritiky, aby "ukol" našlo "Úkol".
pub fn normalize(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ą' => 'a',
            'č' | 'ć' | 'ç' => 'c',
            'ď' => 'd',
            'é' | 'ě' | 'è' | 'ê' | 'ë' | 'ę' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ľ' | 'ĺ' | 'ł' => 'l',
            'ň' | 'ń' | 'ñ' => 'n',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ő' => 'o',
            'ř' | 'ŕ' => 'r',
            'š' | 'ś' => 's',
            'ť' => 't',
            'ú' | 'ů' | 'ù' | 'û' | 'ü' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ž' | 'ź' | 'ż' => 'z',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_note_has_sane_defaults() {
        let note = Note::new("Nákup", NoteColor::Green);
        assert_eq!(note.title, "Nákup");
        assert_eq!(note.color, NoteColor::Green);
        assert!(note.is_visible);
        assert!(!note.is_pinned && !note.is_favorite && !note.is_archived && !note.is_completed);
        assert_eq!(note.created_at, note.updated_at);
        assert!(note.width >= Note::MIN_WIDTH && note.height >= Note::MIN_HEIGHT);
    }

    #[test]
    fn ids_are_unique() {
        let a = Note::new("a", NoteColor::Yellow);
        let b = Note::new("a", NoteColor::Yellow);
        assert_ne!(a.id, b.id);
    }

    #[test]
    fn display_title_falls_back_for_empty() {
        let mut note = Note::new("   ", NoteColor::Yellow);
        assert_eq!(note.display_title(), "Bez názvu");
        note.title = "  Úkoly ".into();
        assert_eq!(note.display_title(), "Úkoly");
    }

    #[test]
    fn preview_collapses_whitespace_and_truncates() {
        let mut note = Note::new("", NoteColor::Yellow);
        note.content = "První řádek\n\n   druhý   řádek".into();
        assert_eq!(note.preview(100), "První řádek\ndruhý řádek");
        let short = note.preview(8);
        assert!(short.ends_with('…'));
        assert!(short.chars().count() <= 8);
    }

    #[test]
    fn search_ignores_case_and_diacritics() {
        let mut note = Note::new("Úkoly na týden", NoteColor::Blue);
        note.content = "Koupit ŽLUŤOUČKÉHO koně".into();
        assert!(note.matches_query("ukoly"));
        assert!(note.matches_query("TYDEN"));
        assert!(note.matches_query("zlutoucke kone"));
        assert!(note.matches_query("  "));
        assert!(!note.matches_query("pes"));
        assert!(!note.matches_query("ukoly pes"));
    }

    #[test]
    fn archiving_hides_the_window() {
        let mut note = Note::new("x", NoteColor::Yellow);
        assert!(note.is_on_desktop());
        note.set_archived(true);
        assert!(!note.is_visible);
        assert!(!note.is_on_desktop());
        assert!(!note.is_active());
    }

    #[test]
    fn completion_changes_activity_and_timestamp() {
        let mut note = Note::new("x", NoteColor::Yellow);
        let before = note.updated_at;
        std::thread::sleep(std::time::Duration::from_millis(2));
        note.set_completed(true);
        assert!(note.is_completed);
        assert!(!note.is_active());
        assert!(note.updated_at > before);
    }

    #[test]
    fn sanitize_fixes_broken_geometry() {
        let mut note = Note::new("x", NoteColor::Yellow);
        note.position_x = f32::NAN;
        note.position_y = 1.0e9;
        note.width = 5.0;
        note.height = f32::INFINITY;
        note.is_archived = true;
        assert!(note.sanitize());
        assert_eq!(note.position_x, Note::DEFAULT_X);
        assert_eq!(note.position_y, Note::DEFAULT_Y);
        assert_eq!(note.width, Note::MIN_WIDTH);
        assert_eq!(note.height, Note::DEFAULT_HEIGHT);
        assert!(!note.is_visible);
        assert!(!note.sanitize(), "druhé volání už nic nemění");
    }

    #[test]
    fn serde_roundtrip_uses_required_field_names() {
        let mut note = Note::new("Test", NoteColor::Purple);
        note.content = "obsah".into();
        note.is_pinned = true;
        let json = serde_json::to_value(&note).unwrap();
        for key in [
            "id",
            "title",
            "content",
            "color",
            "created_at",
            "updated_at",
            "position_x",
            "position_y",
            "width",
            "height",
            "is_pinned",
            "is_favorite",
            "is_archived",
            "is_completed",
            "is_visible",
        ] {
            assert!(json.get(key).is_some(), "chybí klíč {key}");
        }
        assert_eq!(json["color"], "purple");
        let back: Note = serde_json::from_value(json).unwrap();
        assert_eq!(back, note);
    }

    #[test]
    fn missing_optional_fields_get_defaults() {
        let json = r#"{
            "id": "6f1c1f0e-8a43-4a43-9c0b-0f6a3c1b2d4e",
            "created_at": "2026-01-01T10:00:00Z",
            "updated_at": "2026-01-01T10:00:00Z"
        }"#;
        let note: Note = serde_json::from_str(json).unwrap();
        assert_eq!(note.color, NoteColor::Yellow);
        assert_eq!(note.width, Note::DEFAULT_WIDTH);
        assert!(!note.is_visible);
    }

    #[test]
    fn color_labels_are_czech_and_unique() {
        let labels: std::collections::HashSet<_> =
            NoteColor::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(labels.len(), 6);
        assert_eq!(NoteColor::Pink.label(), "Růžová");
    }
}

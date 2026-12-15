//! Uživatelské rozhraní hlavního okna a oken lístečků.

pub mod dashboard;
pub mod note_card;
pub mod note_window;
pub mod settings;
pub mod sidebar;
pub mod toasts;
pub mod widgets;

use uuid::Uuid;

use crate::models::Note;

/// Stránky hlavního okna dostupné ze sidebaru.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Overview,
    AllNotes,
    Favorites,
    Archived,
    Settings,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Overview => "Přehled",
            Page::AllNotes => "Všechny lístečky",
            Page::Favorites => "Oblíbené",
            Page::Archived => "Archivované",
            Page::Settings => "Nastavení",
        }
    }

    pub fn icon(self) -> &'static str {
        use egui_phosphor::regular as icons;
        match self {
            Page::Overview => icons::HOUSE,
            Page::AllNotes => icons::SQUARES_FOUR,
            Page::Favorites => icons::STAR,
            Page::Archived => icons::ARCHIVE,
            Page::Settings => icons::GEAR_SIX,
        }
    }
}

/// Akce vyvolané v UI hlavního okna. Sbírají se během vykreslení
/// a provedou se až poté (jednodušší práce se sdíleným stavem).
#[derive(Debug, Clone)]
pub enum Action {
    NewNote,
    /// Zobrazí lísteček na ploše a přenese na něj fokus.
    Open(Uuid),
    /// Skryje okno lístečku (obsah zůstává uložen).
    Hide(Uuid),
    ToggleFavorite(Uuid),
    ToggleCompleted(Uuid),
    SetArchived(Uuid, bool),
    /// Zobrazí potvrzovací dialog pro smazání.
    RequestDelete(Uuid),
    ConfirmDelete(Uuid),
    Undo(Box<Note>),
    ShowAll,
    HideAll,
    /// Přesune všechny lístečky na ploše zpět na hlavní obrazovku.
    ArrangeNotes,
    Navigate(Page),
}

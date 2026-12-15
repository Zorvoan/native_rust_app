//! Sdílený stav aplikace: lístečky, nastavení a automatické ukládání.
//!
//! Stav je sdílený mezi hlavním oknem a okny lístečků (každé okno lístečku
//! je samostatný egui viewport s vlastním vykreslovacím callbackem), proto je
//! zabalený v `Arc<Mutex<_>>`.

use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

use uuid::Uuid;

use crate::{
    models::{Note, NoteCollection, Settings},
    storage::JsonStorage,
};

/// Prodleva mezi poslední změnou a uložením na disk.
pub const SAVE_DELAY: Duration = Duration::from_millis(600);

pub type SharedState = Arc<Mutex<AppState>>;

/// Zamkne sdílený stav. Pokud jiné vlákno zpanikařilo uprostřed práce,
/// pokračujeme s daty tak, jak jsou – je to lepší než ztratit poznámky.
pub fn lock(state: &SharedState) -> MutexGuard<'_, AppState> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Info,
    Success,
    Warning,
    Error,
}

/// Zpráva pro uživatele (zobrazí se jako toast v hlavním okně).
#[derive(Debug, Clone)]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: String,
    /// Smazaný lísteček, který lze vrátit zpět.
    pub undo: Option<Note>,
}

impl Notice {
    pub fn new(kind: NoticeKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            undo: None,
        }
    }
}

pub struct AppState {
    pub notes: NoteCollection,
    pub settings: Settings,
    storage: Option<JsonStorage>,
    notes_dirty: bool,
    settings_dirty: bool,
    last_change: Instant,
    last_save_failed: bool,
    notices: Vec<Notice>,
}

impl AppState {
    /// Načte data z úložiště. Varování (např. obnova ze zálohy) se zobrazí uživateli.
    pub fn load(storage: Option<JsonStorage>) -> Self {
        let mut notices = Vec::new();
        let (notes, settings) = match &storage {
            Some(storage) => {
                let notes = storage.load_notes();
                let settings = storage.load_settings();
                for warning in [notes.warning, settings.warning].into_iter().flatten() {
                    notices.push(Notice::new(NoticeKind::Warning, warning));
                }
                tracing::info!(
                    "Načteno {} lístečků z {}",
                    notes.value.len(),
                    storage.dir().display()
                );
                (notes.value, settings.value)
            }
            None => {
                notices.push(Notice::new(
                    NoticeKind::Error,
                    "Nepodařilo se otevřít datovou složku. Změny nebude možné uložit.",
                ));
                (Vec::new(), Settings::default())
            }
        };
        Self {
            notes: NoteCollection::new(notes),
            settings,
            storage,
            notes_dirty: false,
            settings_dirty: false,
            last_change: Instant::now(),
            last_save_failed: false,
            notices,
        }
    }

    pub fn into_shared(self) -> SharedState {
        Arc::new(Mutex::new(self))
    }

    pub fn storage(&self) -> Option<&JsonStorage> {
        self.storage.as_ref()
    }

    pub fn notify(&mut self, notice: Notice) {
        self.notices.push(notice);
    }

    pub fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
    }

    pub fn mark_notes_dirty(&mut self) {
        self.notes_dirty = true;
        self.last_change = Instant::now();
    }

    pub fn mark_settings_dirty(&mut self) {
        self.settings_dirty = true;
        self.last_change = Instant::now();
    }

    pub fn is_dirty(&self) -> bool {
        self.notes_dirty || self.settings_dirty
    }

    /// Uloží změny, pokud od poslední změny uplynulo [`SAVE_DELAY`].
    /// Vrací `true`, pokud se ukládalo.
    pub fn save_if_due(&mut self, now: Instant) -> bool {
        if self.is_dirty() && now.duration_since(self.last_change) >= SAVE_DELAY {
            self.save_now();
            true
        } else {
            false
        }
    }

    /// Okamžitě uloží všechny neuložené změny.
    pub fn save_now(&mut self) {
        let Some(storage) = &self.storage else {
            self.notes_dirty = false;
            self.settings_dirty = false;
            return;
        };
        let mut failed = None;
        if self.notes_dirty {
            match storage.save_notes(self.notes.as_slice()) {
                Ok(()) => self.notes_dirty = false,
                Err(e) => failed = Some(e.to_string()),
            }
        }
        if self.settings_dirty {
            match storage.save_settings(&self.settings) {
                Ok(()) => self.settings_dirty = false,
                Err(e) => failed = Some(e.to_string()),
            }
        }
        match failed {
            Some(err) => {
                tracing::error!("Ukládání selhalo: {err}");
                // Další pokus až po prodlevě; uživatele upozorníme jen jednou.
                self.last_change = Instant::now();
                if !self.last_save_failed {
                    self.notices.push(Notice::new(
                        NoticeKind::Error,
                        format!("Změny se nepodařilo uložit: {err}"),
                    ));
                }
                self.last_save_failed = true;
            }
            None => {
                if self.last_save_failed {
                    self.notices
                        .push(Notice::new(NoticeKind::Success, "Ukládání opět funguje."));
                }
                self.last_save_failed = false;
                tracing::debug!("Uloženo");
            }
        }
    }

    // -----------------------------------------------------------------------
    // Operace s lístečky (vždy označí data k uložení)

    /// Vytvoří nový lísteček podle výchozího nastavení a zobrazí ho na ploše.
    pub fn create_note(&mut self) -> Uuid {
        let id = self
            .notes
            .create(self.settings.default_color, self.settings.pin_new_notes);
        self.mark_notes_dirty();
        tracing::info!("Vytvořen lísteček {id}");
        id
    }

    /// Trvale smaže lísteček a vrátí ho (pro případné "Vrátit zpět").
    pub fn delete_note(&mut self, id: Uuid) -> Option<Note> {
        let removed = self.notes.remove(id);
        if removed.is_some() {
            self.mark_notes_dirty();
            tracing::info!("Smazán lísteček {id}");
        }
        removed
    }

    /// Vrátí smazaný lísteček zpět.
    pub fn restore_note(&mut self, note: Note) {
        self.notes.insert(note);
        self.mark_notes_dirty();
    }

    /// Upraví lísteček a označí data k uložení. Vrací `false`, pokud neexistuje.
    pub fn update_note(&mut self, id: Uuid, f: impl FnOnce(&mut Note)) -> bool {
        match self.notes.get_mut(id) {
            Some(note) => {
                f(note);
                self.mark_notes_dirty();
                true
            }
            None => false,
        }
    }
}

impl Drop for AppState {
    fn drop(&mut self) {
        if self.is_dirty() {
            self.save_now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NoteColor;

    fn state() -> (tempfile::TempDir, AppState) {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonStorage::open(dir.path()).unwrap();
        (dir, AppState::load(Some(storage)))
    }

    #[test]
    fn create_uses_settings_defaults() {
        let (_d, mut s) = state();
        s.settings.default_color = NoteColor::Pink;
        s.settings.pin_new_notes = false;
        let id = s.create_note();
        let note = s.notes.get(id).unwrap();
        assert_eq!(note.color, NoteColor::Pink);
        assert!(!note.is_pinned);
        assert!(s.is_dirty());
    }

    #[test]
    fn save_is_debounced() {
        let (_d, mut s) = state();
        s.create_note();
        let now = Instant::now();
        assert!(!s.save_if_due(now), "hned po změně se neukládá");
        assert!(s.is_dirty());
        assert!(s.save_if_due(now + SAVE_DELAY + Duration::from_millis(1)));
        assert!(!s.is_dirty());
    }

    #[test]
    fn changes_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let id = {
            let mut s = AppState::load(Some(JsonStorage::open(dir.path()).unwrap()));
            let id = s.create_note();
            s.update_note(id, |n| {
                n.title = "Po restartu".into();
                n.content = "Obsah".into();
                n.position_x = 777.0;
            });
            id
            // Drop uloží neuložené změny.
        };
        let s = AppState::load(Some(JsonStorage::open(dir.path()).unwrap()));
        let note = s.notes.get(id).expect("lísteček po restartu existuje");
        assert_eq!(note.title, "Po restartu");
        assert_eq!(note.content, "Obsah");
        assert_eq!(note.position_x, 777.0);
    }

    #[test]
    fn delete_and_undo() {
        let (_d, mut s) = state();
        let id = s.create_note();
        let removed = s.delete_note(id).unwrap();
        assert!(s.notes.get(id).is_none());
        s.restore_note(removed);
        assert!(s.notes.get(id).is_some());
    }

    #[test]
    fn update_missing_note_returns_false() {
        let (_d, mut s) = state();
        assert!(!s.update_note(Uuid::new_v4(), |_| {}));
        assert!(!s.is_dirty());
    }

    #[test]
    fn works_without_storage() {
        let mut s = AppState::load(None);
        assert_eq!(s.take_notices().len(), 1);
        s.create_note();
        s.save_now();
        assert!(!s.is_dirty());
    }
}

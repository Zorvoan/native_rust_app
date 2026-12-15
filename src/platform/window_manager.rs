//! Správa samostatných oken lístečků.
//!
//! Každý lísteček zobrazený na ploše je samostatné nativní okno – egui
//! *deferred viewport*. Deferred viewport má vlastní vykreslovací callback,
//! takže se lísteček překresluje nezávisle na hlavním okně (i když je hlavní
//! okno skryté v oznamovací oblasti nebo minimalizované).

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};

use eframe::egui::{self, IconData, ViewportBuilder, ViewportCommand, ViewportId, WindowLevel};
use uuid::Uuid;

use crate::{
    models::Note,
    state::{self, SharedState},
    ui::note_window,
};

/// Stav okna, který nepatří do uložených dat (žije jen po dobu otevření okna).
#[derive(Debug, Default)]
pub struct WindowRuntime {
    /// Počet vykreslených snímků od otevření okna.
    pub frames: u64,
    /// Titulek, který už byl oknu nastaven.
    pub applied_title: Option<String>,
    /// Úroveň okna (vždy navrchu / normální), která už byla nastavena.
    pub applied_pinned: Option<bool>,
    /// Je rozbalený výběr barvy?
    pub palette_open: bool,
    /// Nativní handle okna (HWND) na Windows.
    pub native_handle: Option<isize>,
}

/// Geometrie, se kterou bylo okno otevřeno. Builder viewportu musí zůstat
/// stejný po celou dobu života okna, jinak by eframe okno přesouval zpět.
#[derive(Debug, Clone, Copy)]
struct SpawnGeometry {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

struct OpenWindow {
    geometry: SpawnGeometry,
    runtime: Arc<Mutex<WindowRuntime>>,
}

pub struct NoteWindows {
    shared: SharedState,
    icon: Option<Arc<IconData>>,
    open: HashMap<Uuid, OpenWindow>,
}

/// Stabilní ID viewportu pro lísteček.
pub fn viewport_id(id: Uuid) -> ViewportId {
    ViewportId::from_hash_of(("lepik-note", id))
}

/// Jedinečný počáteční titulek okna – podle něj se na Windows dohledá HWND.
pub fn initial_title(id: Uuid) -> String {
    format!("lepik-note-{}", id.simple())
}

/// Titulek okna zobrazovaný systémem (Alt+Tab, Správce úloh).
pub fn display_title(note: &Note) -> String {
    format!("{} – Lepík", note.display_title())
}

pub fn window_level(pinned: bool) -> WindowLevel {
    if pinned {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    }
}

impl NoteWindows {
    pub fn new(shared: SharedState, icon: Option<Arc<IconData>>) -> Self {
        Self {
            shared,
            icon,
            open: HashMap::new(),
        }
    }

    /// ID lístečků, jejichž okna jsou právě otevřená.
    pub fn open_ids(&self) -> HashSet<Uuid> {
        self.open.keys().copied().collect()
    }

    pub fn is_open(&self, id: Uuid) -> bool {
        self.open.contains_key(&id)
    }

    /// Přenese fokus na okno lístečku.
    pub fn focus(&self, ctx: &egui::Context, id: Uuid) {
        if self.is_open(id) {
            ctx.send_viewport_cmd_to(viewport_id(id), ViewportCommand::Visible(true));
            ctx.send_viewport_cmd_to(viewport_id(id), ViewportCommand::Focus);
        }
    }

    /// Musí se volat v každém průchodu UI hlavního okna: otevře okna nově
    /// zobrazených lístečků a zavře okna skrytých/smazaných lístečků
    /// (okno, které se v průchodu neohlásí, eframe zavře).
    pub fn show(&mut self, ctx: &egui::Context) {
        let desired: Vec<(Uuid, SpawnGeometry, bool)> = {
            let state = state::lock(&self.shared);
            state
                .notes
                .as_slice()
                .iter()
                .filter(|n| n.is_on_desktop())
                .map(|n| {
                    (
                        n.id,
                        SpawnGeometry {
                            x: n.position_x,
                            y: n.position_y,
                            width: n.width,
                            height: n.height,
                        },
                        n.is_pinned,
                    )
                })
                .collect()
        };

        let wanted: HashSet<Uuid> = desired.iter().map(|(id, ..)| *id).collect();
        self.open.retain(|id, _| {
            let keep = wanted.contains(id);
            if !keep {
                tracing::debug!("Zavírám okno lístečku {id}");
            }
            keep
        });

        for (id, geometry, pinned) in desired {
            let window = self.open.entry(id).or_insert_with(|| {
                tracing::debug!("Otevírám okno lístečku {id}");
                OpenWindow {
                    geometry,
                    runtime: Arc::default(),
                }
            });
            let g = window.geometry;
            let mut builder = ViewportBuilder::default()
                .with_title(initial_title(id))
                .with_app_id("lepik-note")
                .with_decorations(false)
                .with_resizable(true)
                .with_taskbar(false)
                .with_position([g.x, g.y])
                .with_inner_size([g.width, g.height])
                .with_min_inner_size([Note::MIN_WIDTH, Note::MIN_HEIGHT])
                .with_window_level(window_level(pinned));
            if let Some(icon) = &self.icon {
                builder = builder.with_icon(icon.clone());
            }

            let shared = self.shared.clone();
            let runtime = window.runtime.clone();
            ctx.show_viewport_deferred(viewport_id(id), builder, move |ui, _class| {
                note_window::show(ui, &shared, &runtime, id);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NoteColor;

    #[test]
    fn viewport_ids_are_stable_and_distinct() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        assert_eq!(viewport_id(a), viewport_id(a));
        assert_ne!(viewport_id(a), viewport_id(b));
        assert_ne!(viewport_id(a), ViewportId::ROOT);
    }

    #[test]
    fn initial_title_is_unique_per_note() {
        let note = Note::new("x", NoteColor::Yellow);
        let title = initial_title(note.id);
        assert!(title.starts_with("lepik-note-"));
        assert!(title.ends_with(&note.id.simple().to_string()));
    }

    #[test]
    fn display_title_and_level() {
        let note = Note::new("", NoteColor::Yellow);
        assert_eq!(display_title(&note), "Bez názvu – Lepík");
        assert_eq!(window_level(true), WindowLevel::AlwaysOnTop);
        assert_eq!(window_level(false), WindowLevel::Normal);
    }
}

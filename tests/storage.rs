//! Integrační testy ukládání: celý životní cyklus dat přes veřejné API.

use std::fs;

use lepik::{
    models::{Note, NoteColor, Settings},
    state::AppState,
    storage::JsonStorage,
};

fn open(dir: &tempfile::TempDir) -> AppState {
    AppState::load(Some(JsonStorage::open(dir.path()).expect("datová složka")))
}

#[test]
fn full_lifecycle_survives_restarts() {
    let dir = tempfile::tempdir().unwrap();

    // 1. spuštění: vytvoření a úprava lístečků
    let (keep, archived, deleted) = {
        let mut state = open(&dir);
        let keep = state.create_note();
        let archived = state.create_note();
        let deleted = state.create_note();
        state.update_note(keep, |n| {
            n.title = "Nákup".into();
            n.content = "mléko\nchléb".into();
            n.set_color(NoteColor::Green);
            n.is_favorite = true;
            n.is_pinned = true;
            n.position_x = 1500.0;
            n.position_y = 42.0;
            n.width = 410.0;
            n.height = 380.0;
        });
        state.update_note(archived, |n| n.set_archived(true));
        state.delete_note(deleted).expect("smazání");
        state.save_now();
        (keep, archived, deleted)
    };

    // 2. spuštění: vše obnoveno
    let mut state = open(&dir);
    assert_eq!(state.notes.len(), 2);
    let note = state.notes.get(keep).expect("lísteček existuje");
    assert_eq!(note.title, "Nákup");
    assert_eq!(note.content, "mléko\nchléb");
    assert_eq!(note.color, NoteColor::Green);
    assert!(note.is_favorite && note.is_pinned && note.is_visible);
    assert_eq!(
        (note.position_x, note.position_y, note.width, note.height),
        (1500.0, 42.0, 410.0, 380.0)
    );
    let arch = state.notes.get(archived).unwrap();
    assert!(arch.is_archived && !arch.is_visible);
    assert!(state.notes.get(deleted).is_none());

    // zavření okna lístečku = jen skrytí, obsah zůstává
    state.update_note(keep, |n| n.is_visible = false);
    drop(state); // Drop uloží neuložené změny

    // 3. spuštění: skrytý lísteček má stále obsah a jde obnovit
    let mut state = open(&dir);
    let note = state.notes.get(keep).unwrap();
    assert!(!note.is_visible);
    assert_eq!(note.content, "mléko\nchléb");
    assert_eq!(state.notes.show_all(), 1, "archivovaný se neobnoví");
    assert!(state.notes.get(keep).unwrap().is_visible);
}

#[test]
fn settings_survive_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let mut state = open(&dir);
        state.settings.default_color = NoteColor::Purple;
        state.settings.close_to_tray = false;
        state.mark_settings_dirty();
    }
    let state = open(&dir);
    assert_eq!(state.settings.default_color, NoteColor::Purple);
    assert!(!state.settings.close_to_tray);
    assert_ne!(state.settings, Settings::default());
}

#[test]
fn corrupted_database_is_recovered_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    let id = {
        let mut state = open(&dir);
        let id = state.create_note();
        state.update_note(id, |n| n.content = "důležitý obsah".into());
        state.save_now();
        state.update_note(id, |n| n.title = "druhá verze".into());
        state.save_now(); // teď existuje i záloha .bak
        id
    };
    // Simulace poškození souboru (např. výpadek proudu u jiného programu).
    fs::write(
        dir.path().join("notes.json"),
        "{ \"version\": 1, \"notes\": [",
    )
    .unwrap();

    let mut state = open(&dir);
    let note = state.notes.get(id).expect("obnoveno ze zálohy");
    assert_eq!(note.content, "důležitý obsah");
    let notices = state.take_notices();
    assert_eq!(notices.len(), 1, "uživatel je upozorněn");
}

#[test]
fn json_file_is_human_readable_and_complete() {
    let dir = tempfile::tempdir().unwrap();
    let storage = JsonStorage::open(dir.path()).unwrap();
    let mut note = Note::new("Čeština – ěščřžýáíé", NoteColor::Orange);
    note.content = "Řádek 1\nŘádek 2".into();
    storage.save_notes(&[note]).unwrap();

    let text = fs::read_to_string(storage.notes_path()).unwrap();
    assert!(text.contains("Čeština – ěščřžýáíé"), "UTF-8 bez escapování");
    assert!(text.contains('\n'), "formátovaný JSON");
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    let keys: Vec<_> = value["notes"][0]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert_eq!(keys.len(), 15);
}

#[test]
fn many_notes_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let storage = JsonStorage::open(dir.path()).unwrap();
    let notes: Vec<Note> = (0..500)
        .map(|i| {
            let mut n = Note::new(format!("Lísteček {i}"), NoteColor::ALL[i % 6]);
            n.content = "x".repeat(i);
            n
        })
        .collect();
    storage.save_notes(&notes).unwrap();
    assert_eq!(storage.load_notes().value, notes);
}

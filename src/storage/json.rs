//! JSON "databáze" v uživatelské datové složce.
//!
//! Bezpečnost proti poškození:
//! 1. data se zapíší do dočasného souboru `*.tmp` a zavolá se `fsync`,
//! 2. předchozí platná verze se zkopíruje do `*.bak`,
//! 3. dočasný soubor se atomicky přejmenuje na cílový
//!    (na Windows `MoveFileExW` s `MOVEFILE_REPLACE_EXISTING`).
//!
//! Při pádu během zápisu tak vždy zůstane buď stará, nebo nová kompletní verze.
//! Pokud je hlavní soubor přesto nečitelný, odloží se stranou a načte se záloha.

use std::{
    fmt, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::models::{Note, Settings};

const NOTES_FILE: &str = "notes.json";
const SETTINGS_FILE: &str = "settings.json";
const SCHEMA_VERSION: u32 = 1;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Io(e) => write!(f, "chyba souboru: {e}"),
            StorageError::Json(e) => write!(f, "neplatný JSON: {e}"),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<io::Error> for StorageError {
    fn from(e: io::Error) -> Self {
        StorageError::Io(e)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(e: serde_json::Error) -> Self {
        StorageError::Json(e)
    }
}

/// Výsledek načtení: data a případné varování pro uživatele
/// (např. "soubor byl poškozený, obnoveno ze zálohy").
#[derive(Debug)]
pub struct Loaded<T> {
    pub value: T,
    pub warning: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct NotesFile {
    version: u32,
    notes: Vec<Note>,
}

#[derive(Debug, Clone)]
pub struct JsonStorage {
    dir: PathBuf,
}

impl JsonStorage {
    /// Otevře (a případně vytvoří) datovou složku.
    pub fn open(dir: impl Into<PathBuf>) -> io::Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    /// Výchozí datová složka: `%APPDATA%\Lepik` na Windows,
    /// `~/.local/share/Lepik` na Linuxu.
    pub fn default_dir() -> PathBuf {
        dirs::data_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Lepik")
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn notes_path(&self) -> PathBuf {
        self.dir.join(NOTES_FILE)
    }

    pub fn settings_path(&self) -> PathBuf {
        self.dir.join(SETTINGS_FILE)
    }

    pub fn load_notes(&self) -> Loaded<Vec<Note>> {
        let loaded = self.load_with_recovery::<NotesFile>(&self.notes_path(), "lístečky");
        let mut value = loaded.value.map(|f| f.notes).unwrap_or_default();
        for note in &mut value {
            note.sanitize();
        }
        Loaded {
            value,
            warning: loaded.warning,
        }
    }

    pub fn save_notes(&self, notes: &[Note]) -> Result<(), StorageError> {
        #[derive(Serialize)]
        struct NotesFileRef<'a> {
            version: u32,
            notes: &'a [Note],
        }
        let json = serde_json::to_vec_pretty(&NotesFileRef {
            version: SCHEMA_VERSION,
            notes,
        })?;
        write_atomic(&self.notes_path(), &json)?;
        Ok(())
    }

    pub fn load_settings(&self) -> Loaded<Settings> {
        let loaded = self.load_with_recovery::<Settings>(&self.settings_path(), "nastavení");
        Loaded {
            value: loaded.value.unwrap_or_default(),
            warning: loaded.warning,
        }
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), StorageError> {
        let json = serde_json::to_vec_pretty(settings)?;
        write_atomic(&self.settings_path(), &json)?;
        Ok(())
    }

    /// Načte soubor; při chybě zkusí zálohu a poškozený soubor odloží stranou.
    /// `Ok(None)` znamená, že soubor zatím neexistuje (první spuštění).
    fn load_with_recovery<T: DeserializeOwned>(
        &self,
        path: &Path,
        what: &str,
    ) -> Loaded<Option<T>> {
        match read_json::<T>(path) {
            Ok(value) => Loaded {
                value,
                warning: None,
            },
            Err(err) => {
                tracing::error!("Nelze načíst {}: {err}", path.display());
                let quarantined = quarantine(path);
                let backup = backup_path(path);
                match read_json::<T>(&backup) {
                    Ok(Some(value)) => {
                        tracing::warn!("Obnoveno ze zálohy {}", backup.display());
                        Loaded {
                            value: Some(value),
                            warning: Some(format!(
                                "Soubor s daty ({what}) byl poškozený. Data byla obnovena z poslední zálohy."
                            )),
                        }
                    }
                    _ => Loaded {
                        value: None,
                        warning: Some(match quarantined {
                            Some(p) => format!(
                                "Soubor s daty ({what}) byl poškozený a nešel obnovit. Původní soubor byl uložen jako {}.",
                                p.display()
                            ),
                            None => format!("Soubor s daty ({what}) nešel načíst: {err}"),
                        }),
                    },
                }
            }
        }
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, StorageError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bak");
    path.with_file_name(name)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

/// Přejmenuje nečitelný soubor na `<název>.corrupt-<čas>`, aby se nepřepsal.
fn quarantine(path: &Path) -> Option<PathBuf> {
    if !path.exists() {
        return None;
    }
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let mut name = path.file_name()?.to_os_string();
    name.push(format!(".corrupt-{stamp}"));
    let target = path.with_file_name(name);
    fs::rename(path, &target).ok()?;
    Some(target)
}

/// Atomický zápis souboru (viz dokumentace modulu).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = temp_path(path);
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    // Zálohu děláme jen z čitelné (platné) verze, ať si nepřepíšeme dobrou zálohu.
    if fs::read(path)
        .ok()
        .is_some_and(|old| serde_json::from_slice::<serde_json::Value>(&old).is_ok())
        && let Err(e) = fs::copy(path, backup_path(path))
    {
        tracing::warn!("Nelze vytvořit zálohu {}: {e}", path.display());
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    #[cfg(unix)]
    if let Some(parent) = path.parent()
        && let Ok(dir) = fs::File::open(parent)
    {
        let _ = dir.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NoteColor;

    fn storage() -> (tempfile::TempDir, JsonStorage) {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonStorage::open(dir.path().join("data")).unwrap();
        (dir, storage)
    }

    #[test]
    fn first_start_is_empty_without_warning() {
        let (_d, s) = storage();
        let notes = s.load_notes();
        assert!(notes.value.is_empty());
        assert!(notes.warning.is_none());
        let settings = s.load_settings();
        assert_eq!(settings.value, Settings::default());
        assert!(settings.warning.is_none());
    }

    #[test]
    fn notes_roundtrip() {
        let (_d, s) = storage();
        let mut a = Note::new("Nákup", NoteColor::Green);
        a.content = "mléko\nrohlíky".into();
        a.position_x = 640.0;
        a.position_y = 210.5;
        a.width = 333.0;
        a.is_pinned = true;
        let b = Note::new("Druhý", NoteColor::Pink);
        s.save_notes(&[a.clone(), b.clone()]).unwrap();

        let loaded = s.load_notes();
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.value, vec![a, b]);
    }

    #[test]
    fn file_has_version_and_no_temp_leftovers() {
        let (_d, s) = storage();
        s.save_notes(&[Note::new("x", NoteColor::Yellow)]).unwrap();
        let raw: serde_json::Value =
            serde_json::from_slice(&fs::read(s.notes_path()).unwrap()).unwrap();
        assert_eq!(raw["version"], SCHEMA_VERSION);
        assert_eq!(raw["notes"].as_array().unwrap().len(), 1);
        assert!(!temp_path(&s.notes_path()).exists());
    }

    #[test]
    fn second_save_creates_backup_of_previous_version() {
        let (_d, s) = storage();
        let first = Note::new("první", NoteColor::Yellow);
        s.save_notes(std::slice::from_ref(&first)).unwrap();
        s.save_notes(&[first.clone(), Note::new("druhý", NoteColor::Blue)])
            .unwrap();
        let backup: NotesFile =
            serde_json::from_slice(&fs::read(backup_path(&s.notes_path())).unwrap()).unwrap();
        assert_eq!(backup.notes, vec![first]);
    }

    #[test]
    fn corrupted_file_is_recovered_from_backup() {
        let (_d, s) = storage();
        let note = Note::new("důležité", NoteColor::Purple);
        s.save_notes(std::slice::from_ref(&note)).unwrap();
        s.save_notes(std::slice::from_ref(&note)).unwrap(); // vznikne .bak
        // Simulace pádu / poškození: useknutý soubor.
        fs::write(s.notes_path(), b"{\"version\":1,\"notes\":[{\"id\":").unwrap();

        let loaded = s.load_notes();
        assert_eq!(loaded.value, vec![note]);
        assert!(loaded.warning.unwrap().contains("zálohy"));
        // Poškozený soubor byl odložen stranou.
        let quarantined = fs::read_dir(s.dir())
            .unwrap()
            .filter_map(Result::ok)
            .any(|e| e.file_name().to_string_lossy().contains(".corrupt-"));
        assert!(quarantined);
    }

    #[test]
    fn corrupted_file_without_backup_starts_empty_with_warning() {
        let (_d, s) = storage();
        fs::write(s.notes_path(), b"tohle neni json").unwrap();
        let loaded = s.load_notes();
        assert!(loaded.value.is_empty());
        assert!(loaded.warning.is_some());
        assert!(!s.notes_path().exists(), "poškozený soubor byl přesunut");
    }

    #[test]
    fn leftover_temp_file_does_not_break_loading() {
        let (_d, s) = storage();
        let note = Note::new("ok", NoteColor::Yellow);
        s.save_notes(std::slice::from_ref(&note)).unwrap();
        // Pád uprostřed zápisu nechá jen rozepsaný .tmp – hlavní soubor je netknutý.
        fs::write(temp_path(&s.notes_path()), b"{\"version\":1,\"no").unwrap();
        assert_eq!(s.load_notes().value, vec![note.clone()]);
        // Další uložení dočasný soubor přepíše a uklidí.
        s.save_notes(&[note]).unwrap();
        assert!(!temp_path(&s.notes_path()).exists());
    }

    #[test]
    fn settings_roundtrip() {
        let (_d, s) = storage();
        let settings = Settings {
            start_minimized: true,
            default_color: NoteColor::Orange,
            ..Settings::default()
        };
        s.save_settings(&settings).unwrap();
        assert_eq!(s.load_settings().value, settings);
    }

    #[test]
    fn invalid_values_are_sanitized_on_load() {
        let (_d, s) = storage();
        let mut note = Note::new("x", NoteColor::Yellow);
        note.width = 1.0;
        s.save_notes(&[note]).unwrap();
        assert_eq!(s.load_notes().value[0].width, Note::MIN_WIDTH);
    }
}

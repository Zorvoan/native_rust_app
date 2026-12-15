//! Automatické spuštění aplikace po přihlášení uživatele.
//!
//! * **Windows:** hodnota `Lepik` v klíči registru
//!   `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`
//!   (nepotřebuje administrátorská práva).
//! * **Linux:** soubor `~/.config/autostart/lepik.desktop` (XDG Autostart).
//!
//! Zdrojem pravdy je systém, ne `settings.json` – stav se při startu načte
//! ze systému, aby odpovídal i po ruční změně ve Správci úloh.

/// Argument, se kterým se aplikace spouští automaticky (bez hlavního okna).
pub const MINIMIZED_ARG: &str = "--minimized";

/// Příkaz, který se má spouštět: cesta k aktuálnímu .exe + parametr.
fn command_line(minimized: bool) -> Result<String, String> {
    let exe =
        std::env::current_exe().map_err(|e| format!("nelze zjistit cestu k programu: {e}"))?;
    let mut cmd = format!("\"{}\"", exe.display());
    if minimized {
        cmd.push(' ');
        cmd.push_str(MINIMIZED_ARG);
    }
    Ok(cmd)
}

#[cfg(windows)]
mod imp {
    use windows::{
        Win32::{
            Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR},
            System::Registry::{
                HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey,
                RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
            },
        },
        core::{PCWSTR, w},
    };

    const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    const VALUE_NAME: PCWSTR = w!("Lepik");

    fn check(err: WIN32_ERROR, what: &str) -> Result<(), String> {
        if err.is_ok() {
            Ok(())
        } else {
            Err(format!(
                "{what}: {}",
                windows::core::Error::from(err.to_hresult()).message()
            ))
        }
    }

    /// Načte uložený příkaz z registru (`None`, pokud hodnota neexistuje).
    pub fn read() -> Result<Option<String>, String> {
        let mut buffer = vec![0u16; 2048];
        let mut size = (buffer.len() * 2) as u32;
        // SAFETY: buffer i velikost jsou platné, velikost je v bajtech.
        let err = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                VALUE_NAME,
                RRF_RT_REG_SZ,
                None,
                Some(buffer.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        if err == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        check(err, "čtení registru")?;
        let chars = (size as usize / 2).min(buffer.len());
        let value = String::from_utf16_lossy(&buffer[..chars]);
        Ok(Some(value.trim_end_matches('\0').to_owned()))
    }

    fn with_run_key<T>(f: impl FnOnce(HKEY) -> Result<T, String>) -> Result<T, String> {
        let mut key = HKEY::default();
        // SAFETY: výstupní parametr je lokální proměnná; klíč po použití zavřeme.
        let err =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, Some(0), KEY_SET_VALUE, &mut key) };
        check(err, "otevření klíče registru")?;
        let result = f(key);
        // SAFETY: klíč byl úspěšně otevřen výše.
        let _ = unsafe { RegCloseKey(key) };
        result
    }

    pub fn write(command: &str) -> Result<(), String> {
        let wide: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: převod u16 → u8 slice se stejnou délkou v bajtech.
        let bytes =
            unsafe { std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2) };
        with_run_key(|key| {
            // SAFETY: platný otevřený klíč a data typu REG_SZ ukončená nulou.
            let err = unsafe { RegSetValueExW(key, VALUE_NAME, Some(0), REG_SZ, Some(bytes)) };
            check(err, "zápis do registru")
        })
    }

    pub fn remove() -> Result<(), String> {
        with_run_key(|key| {
            // SAFETY: platný otevřený klíč.
            let err = unsafe { RegDeleteValueW(key, VALUE_NAME) };
            if err == ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                check(err, "odstranění z registru")
            }
        })
    }

    pub const MINIMIZED: bool = true;
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use std::{fs, path::PathBuf};

    fn desktop_file() -> Result<PathBuf, String> {
        dirs::config_dir()
            .map(|d| d.join("autostart").join("lepik.desktop"))
            .ok_or_else(|| "nelze zjistit konfigurační složku".to_owned())
    }

    pub fn read() -> Result<Option<String>, String> {
        match fs::read_to_string(desktop_file()?) {
            Ok(text) => Ok(text
                .lines()
                .find_map(|l| l.strip_prefix("Exec="))
                .map(str::to_owned)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn write(command: &str) -> Result<(), String> {
        let path = desktop_file()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let content = format!(
            "[Desktop Entry]\nType=Application\nName=Lepík\nComment=Připínací lístečky\nExec={command}\nX-GNOME-Autostart-enabled=true\n"
        );
        fs::write(path, content).map_err(|e| e.to_string())
    }

    pub fn remove() -> Result<(), String> {
        match fs::remove_file(desktop_file()?) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Na Linuxu nemáme ikonu v oznamovací oblasti, hlavní okno tedy neskrýváme.
    pub const MINIMIZED: bool = false;
}

#[cfg(target_os = "macos")]
mod imp {
    const UNSUPPORTED: &str = "automatické spuštění není na macOS podporováno";
    pub fn read() -> Result<Option<String>, String> {
        Ok(None)
    }
    pub fn write(_: &str) -> Result<(), String> {
        Err(UNSUPPORTED.to_owned())
    }
    pub fn remove() -> Result<(), String> {
        Err(UNSUPPORTED.to_owned())
    }
    pub const MINIMIZED: bool = false;
}

/// Podporuje tento systém automatické spuštění?
pub fn is_supported() -> bool {
    cfg!(any(windows, all(unix, not(target_os = "macos"))))
}

/// Je automatické spuštění zapnuté?
pub fn is_enabled() -> bool {
    match imp::read() {
        Ok(value) => value.is_some(),
        Err(e) => {
            tracing::warn!("Nelze zjistit stav automatického spuštění: {e}");
            false
        }
    }
}

/// Zapne nebo vypne automatické spuštění.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let result = if enabled {
        imp::write(&command_line(imp::MINIMIZED)?)
    } else {
        imp::remove()
    };
    match &result {
        Ok(()) => tracing::info!(
            "Automatické spuštění {}",
            if enabled { "zapnuto" } else { "vypnuto" }
        ),
        Err(e) => tracing::error!("Změna automatického spuštění selhala: {e}"),
    }
    result
}

/// Pokud je automatické spuštění zapnuté, ale ukazuje na jinou cestu
/// (program byl přesunut), přepíše záznam na aktuální cestu.
pub fn repair_if_moved() {
    if let (Ok(Some(stored)), Ok(current)) = (imp::read(), command_line(imp::MINIMIZED))
        && stored != current
    {
        tracing::info!("Aktualizuji cestu pro automatické spuštění");
        let _ = imp::write(&current);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_is_quoted_and_has_argument() {
        let cmd = command_line(true).unwrap();
        assert!(cmd.starts_with('"'));
        assert!(cmd.ends_with(MINIMIZED_ARG));
        let plain = command_line(false).unwrap();
        assert!(plain.ends_with('"'));
    }
}

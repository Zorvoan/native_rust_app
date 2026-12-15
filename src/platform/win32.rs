//! Nativní funkce Windows (crate `windows`).
//!
//! egui/winit pokrývá většinu práce s okny, ale některé věci řešíme přímo
//! přes Win32 API:
//! * vyhledání HWND okna lístečku (egui ho pro vedlejší okna nezpřístupňuje),
//! * připnutí navrch pomocí `SetWindowPos(HWND_TOPMOST)`,
//! * zaoblené rohy okna lístečku na Windows 11 (DWM),
//! * informační dialog `MessageBoxW`.

use std::ffi::c_void;

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute},
        System::Threading::GetCurrentProcessId,
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextW, GetWindowThreadProcessId, HWND_NOTOPMOST, HWND_TOPMOST,
            IsWindow, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MessageBoxW, SWP_NOACTIVATE,
            SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
        },
    },
    core::{BOOL, HSTRING},
};

fn hwnd(handle: isize) -> HWND {
    HWND(handle as *mut c_void)
}

struct Search {
    pid: u32,
    title: String,
    found: Option<HWND>,
}

unsafe extern "system" fn enum_windows_proc(window: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` je ukazatel na `Search`, který žije po celou dobu `EnumWindows`.
    let search = unsafe { &mut *(lparam.0 as *mut Search) };
    let mut pid = 0u32;
    // SAFETY: platný HWND předaný systémem, výstupní parametr je lokální proměnná.
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if pid != search.pid {
        return BOOL(1);
    }
    let mut buffer = [0u16; 512];
    // SAFETY: buffer je dostatečně velký, délka se předává implicitně slicem.
    let len = unsafe { GetWindowTextW(window, &mut buffer) };
    let len = usize::try_from(len).unwrap_or(0).min(buffer.len());
    if String::from_utf16_lossy(&buffer[..len]) == search.title {
        search.found = Some(window);
        return BOOL(0); // nalezeno – ukončí výčet
    }
    BOOL(1)
}

/// Najde top-level okno tohoto procesu s přesně daným titulkem.
pub fn find_own_window(title: &str) -> Option<isize> {
    let mut search = Search {
        // SAFETY: bez parametrů, vždy úspěšné.
        pid: unsafe { GetCurrentProcessId() },
        title: title.to_owned(),
        found: None,
    };
    // SAFETY: callback dostane ukazatel na `search`, který přežije volání.
    // `EnumWindows` vrací chybu i v případě, že výčet ukončíme dřív – to ignorujeme.
    let _ = unsafe {
        EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut search as *mut Search as isize),
        )
    };
    search.found.map(|h| h.0 as isize)
}

/// Existuje okno s tímto handlem stále?
pub fn is_window(handle: isize) -> bool {
    // SAFETY: IsWindow je bezpečné volat s libovolnou hodnotou.
    unsafe { IsWindow(Some(hwnd(handle))).as_bool() }
}

/// Nastaví nebo zruší režim "vždy navrchu" (`HWND_TOPMOST` / `HWND_NOTOPMOST`).
pub fn set_topmost(handle: isize, topmost: bool) -> bool {
    let insert_after = if topmost {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    // SAFETY: handle patří oknu našeho procesu (ověřeno přes `is_window`).
    let result = unsafe {
        SetWindowPos(
            hwnd(handle),
            Some(insert_after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
    if let Err(e) = &result {
        tracing::warn!("SetWindowPos selhalo: {e}");
    }
    result.is_ok()
}

/// Zapne zaoblené rohy okna (Windows 11). Na starších verzích se nic nestane.
pub fn apply_rounded_corners(handle: isize) {
    let preference = DWMWCP_ROUND;
    // SAFETY: předáváme ukazatel na lokální hodnotu se správnou velikostí.
    let result = unsafe {
        DwmSetWindowAttribute(
            hwnd(handle),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const _ as *const c_void,
            std::mem::size_of_val(&preference) as u32,
        )
    };
    if let Err(e) = result {
        tracing::debug!("Zaoblené rohy nejsou podporovány: {e}");
    }
}

/// Zobrazí jednoduchý informační dialog Windows.
pub fn message_box(title: &str, text: &str) {
    // SAFETY: HSTRING zajišťuje platné, nulou ukončené UTF-16 řetězce.
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            &HSTRING::from(title),
            MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND,
        );
    }
}

//! Ikona v oznamovací oblasti Windows (system tray).
//!
//! Události z ikony a z kontextové nabídky přicházejí z Win32 smyčky zpráv
//! (kterou pohání winit). Přeposíláme je kanálem do aplikace a probudíme egui,
//! aby je zpracovalo – i když je hlavní okno skryté.

use std::sync::mpsc;

use eframe::egui;
use tray_icon::{
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem},
};

/// Příkazy z oznamovací oblasti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    /// Levé kliknutí na ikonu: zobrazí/skryje hlavní okno.
    ToggleMain,
    ShowMain,
    NewNote,
    ShowAllNotes,
    HideAllNotes,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    receiver: mpsc::Receiver<TrayCommand>,
}

impl Tray {
    pub fn new(ctx: &egui::Context, icon_png: &[u8]) -> Result<Self, String> {
        let menu = Menu::new();
        let open = MenuItem::new("Otevřít Lepík", true, None);
        let new_note = MenuItem::new("Nový lísteček", true, None);
        let show_all = MenuItem::new("Zobrazit všechny lístečky", true, None);
        let hide_all = MenuItem::new("Skrýt všechny lístečky", true, None);
        let quit = MenuItem::new("Ukončit Lepík", true, None);
        menu.append_items(&[
            &open,
            &new_note,
            &PredefinedMenuItem::separator(),
            &show_all,
            &hide_all,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .map_err(|e| e.to_string())?;

        let commands: Vec<(MenuId, TrayCommand)> = vec![
            (open.id().clone(), TrayCommand::ShowMain),
            (new_note.id().clone(), TrayCommand::NewNote),
            (show_all.id().clone(), TrayCommand::ShowAllNotes),
            (hide_all.id().clone(), TrayCommand::HideAllNotes),
            (quit.id().clone(), TrayCommand::Quit),
        ];

        let (sender, receiver) = mpsc::channel();

        let menu_sender = sender.clone();
        let menu_ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            if let Some((_, command)) = commands.iter().find(|(id, _)| *id == event.id) {
                let _ = menu_sender.send(*command);
                menu_ctx.request_repaint();
            }
        })));

        let icon_ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = sender.send(TrayCommand::ToggleMain);
                icon_ctx.request_repaint();
            }
        }));

        let icon = load_icon(icon_png)?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Lepík – připínací lístečky")
            .with_icon(icon)
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| e.to_string())?;

        tracing::info!("Ikona v oznamovací oblasti vytvořena");
        Ok(Self {
            _icon: tray,
            receiver,
        })
    }

    /// Vybere všechny čekající příkazy.
    pub fn poll(&self) -> Vec<TrayCommand> {
        self.receiver.try_iter().collect()
    }
}

fn load_icon(png: &[u8]) -> Result<tray_icon::Icon, String> {
    let image = image::load_from_memory(png)
        .map_err(|e| e.to_string())?
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    let (w, h) = image.dimensions();
    tray_icon::Icon::from_rgba(image.into_raw(), w, h).map_err(|e| e.to_string())
}

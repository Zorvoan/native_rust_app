//! Stránka "Nastavení".

use std::path::Path;

use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Stroke, Ui};
use egui_phosphor::regular as icons;

use super::{Action, widgets};
use crate::{
    models::{NoteColor, Settings},
    theme,
};

/// Co se v nastavení změnilo a vyžaduje akci mimo samotná data.
#[derive(Debug, Default)]
pub struct SettingsOutput {
    /// Uživatel přepnul automatické spuštění (nová hodnota).
    pub autostart: Option<bool>,
    /// Otevřít datovou složku v průzkumníku.
    pub open_data_dir: bool,
    /// Došlo ke změně nastavení, která se má uložit.
    pub changed: bool,
}

/// Informace o prostředí pro zobrazení v nastavení.
pub struct Environment<'a> {
    pub data_dir: Option<&'a Path>,
    pub has_tray: bool,
    pub autostart_supported: bool,
}

pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    env: &Environment<'_>,
    actions: &mut Vec<Action>,
) -> SettingsOutput {
    let mut out = SettingsOutput::default();
    ui.set_max_width(760.0);

    // --- Spouštění -------------------------------------------------------
    card(ui, icons::POWER, "Spouštění", |ui| {
        let mut autostart = settings.launch_at_startup;
        let label = if cfg!(windows) {
            "Spouštět Lepík při startu Windows"
        } else {
            "Spouštět Lepík po přihlášení"
        };
        if setting_row(
            ui,
            label,
            if cfg!(windows) {
                "Lístečky se po přihlášení samy objeví na ploše. Hlavní okno zůstane skryté v oznamovací oblasti."
            } else {
                "Lepík se spustí po přihlášení a obnoví lístečky na ploše."
            },
            &mut autostart,
            env.autostart_supported,
        ) {
            out.autostart = Some(autostart);
        }
        separator(ui);
        if setting_row(
            ui,
            "Po spuštění skrýt hlavní okno",
            "Při ručním spuštění se zobrazí jen lístečky a ikona v oznamovací oblasti.",
            &mut settings.start_minimized,
            env.has_tray,
        ) {
            out.changed = true;
        }
    });

    // --- Chování ---------------------------------------------------------
    card(ui, icons::SPARKLE, "Chování", |ui| {
        if setting_row(
            ui,
            "Zavřením hlavního okna jej skrýt do oznamovací oblasti",
            "Lepík poběží dál a lístečky zůstanou na ploše. Úplně ukončit ho můžete z nabídky ikony v oznamovací oblasti.",
            &mut settings.close_to_tray,
            env.has_tray,
        ) {
            out.changed = true;
        }
        separator(ui);
        if setting_row(
            ui,
            "Nové lístečky připnout navrch",
            "Nový lísteček bude vždy nad ostatními okny (lze změnit špendlíkem na lístečku).",
            &mut settings.pin_new_notes,
            true,
        ) {
            out.changed = true;
        }
    });

    // --- Vzhled ----------------------------------------------------------
    card(ui, icons::PALETTE, "Výchozí barva lístečku", |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for color in NoteColor::ALL {
                let selected = settings.default_color == color;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if widgets::color_dot(
                        ui,
                        theme::note_fill(color),
                        selected,
                        36.0,
                        color.label(),
                    )
                    .clicked()
                        && !selected
                    {
                        settings.default_color = color;
                        out.changed = true;
                    }
                    ui.label(
                        RichText::new(color.label())
                            .font(theme::regular(11.5))
                            .color(if selected {
                                theme::TEXT
                            } else {
                                theme::TEXT_SECONDARY
                            }),
                    );
                });
            }
        });
    });

    // --- Lístečky na ploše -----------------------------------------------
    card(ui, icons::MONITOR, "Lístečky na ploše", |ui| {
        description(
            ui,
            "Zavřený lísteček se jen skryje – jeho obsah zůstává uložený a kdykoli ho můžete vrátit na plochu.",
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if widgets::ghost_button(
                ui,
                icons::ARROW_COUNTER_CLOCKWISE,
                "Obnovit zavřené lístečky",
            )
            .clicked()
            {
                actions.push(Action::ShowAll);
            }
            if widgets::ghost_button(ui, icons::EYE_SLASH, "Skrýt všechny lístečky").clicked() {
                actions.push(Action::HideAll);
            }
        });
        ui.add_space(12.0);
        description(
            ui,
            "Ztratil se lísteček mimo obrazovku (např. po odpojení monitoru)? Srovnejte lístečky zpět na hlavní obrazovku.",
        );
        ui.add_space(8.0);
        if widgets::ghost_button(ui, icons::SQUARES_FOUR, "Srovnat lístečky").clicked() {
            actions.push(Action::ArrangeNotes);
        }
    });

    // --- Data ------------------------------------------------------------
    card(ui, icons::FLOPPY_DISK, "Data", |ui| {
        description(
            ui,
            "Lístečky se ukládají automaticky do souboru notes.json. Zápis je chráněný proti poškození při pádu a předchozí verze se zálohuje do notes.json.bak.",
        );
        ui.add_space(8.0);
        match env.data_dir {
            Some(dir) => {
                egui::Frame::new()
                    .fill(theme::INPUT)
                    .corner_radius(CornerRadius::same(theme::RADIUS_SM))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(dir.display().to_string())
                                .font(egui::FontId::monospace(12.5))
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                ui.add_space(8.0);
                if widgets::ghost_button(ui, icons::FOLDER_OPEN, "Otevřít složku s daty").clicked()
                {
                    out.open_data_dir = true;
                }
            }
            None => {
                ui.label(
                    RichText::new("Datová složka není dostupná – změny se neukládají.")
                        .color(theme::DANGER),
                );
            }
        }
    });

    // --- O aplikaci ------------------------------------------------------
    card(ui, icons::INFO, "O aplikaci", |ui| {
        ui.label(
            RichText::new(format!(
                "Lepík – Sticky Notes {}",
                env!("CARGO_PKG_VERSION")
            ))
            .font(theme::semibold(14.0))
            .color(theme::TEXT),
        );
        description(
            ui,
            "Nativní aplikace v jazyce Rust (egui + eframe). Každý lísteček je samostatné okno Windows.",
        );
        ui.add_space(10.0);
        egui::Grid::new("lepik-shortcuts")
            .num_columns(2)
            .spacing([24.0, 6.0])
            .show(ui, |ui| {
                for (keys, what) in [
                    ("Ctrl + N", "Nový lísteček (i z okna lístečku)"),
                    ("Ctrl + F", "Hledat v lístečcích"),
                    ("Esc", "Vymazat hledání"),
                    (
                        "Dvojklik na hlavičku",
                        "Zobrazit/skrýt výběr barvy lístečku",
                    ),
                ] {
                    kbd(ui, keys);
                    ui.label(
                        RichText::new(what)
                            .font(theme::regular(13.0))
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.end_row();
                }
            });
    });

    out
}

fn card(ui: &mut Ui, icon: &str, title: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(theme::RADIUS_LG))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(icon)
                        .font(theme::regular(18.0))
                        .color(theme::ACCENT_HOVER),
                );
                ui.label(
                    RichText::new(title)
                        .font(theme::semibold(16.0))
                        .color(theme::TEXT),
                );
            });
            ui.add_space(10.0);
            add(ui);
        });
    ui.add_space(16.0);
}

fn description(ui: &mut Ui, text: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(theme::regular(13.0))
                .color(theme::TEXT_SECONDARY),
        )
        .wrap(),
    );
}

fn separator(ui: &mut Ui) {
    ui.add_space(6.0);
    let rect = ui.available_rect_before_wrap();
    ui.painter()
        .hline(rect.x_range(), rect.top(), Stroke::new(1.0, theme::BORDER));
    ui.add_space(8.0);
}

/// Řádek s popisem a přepínačem. Vrací `true` při změně.
fn setting_row(ui: &mut Ui, title: &str, help: &str, value: &mut bool, enabled: bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let text_width = (ui.available_width() - 70.0).max(200.0);
        ui.allocate_ui_with_layout(
            egui::vec2(text_width, 0.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new(title)
                        .font(theme::regular(14.5))
                        .color(if enabled {
                            theme::TEXT
                        } else {
                            theme::TEXT_MUTED
                        }),
                );
                let help = if enabled {
                    help.to_owned()
                } else {
                    format!("{help} (Na tomto systému není k dispozici.)")
                };
                description(ui, &help);
            },
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                if widgets::toggle_switch(ui, value).changed() {
                    changed = true;
                }
            });
        });
    });
    changed
}

fn kbd(ui: &mut Ui, keys: &str) {
    egui::Frame::new()
        .fill(theme::INPUT)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(keys)
                    .font(theme::semibold(12.0))
                    .color(theme::TEXT),
            );
        });
}

/// Otevře složku v systémovém správci souborů.
pub fn open_folder(path: &Path) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program)
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

//! Hlavní obsah okna: hlavička, statistiky a přehledy lístečků.

use chrono::{Datelike, Local, Timelike};
use eframe::egui::{self, Align, Layout, RichText, Ui, vec2};
use egui_phosphor::regular as icons;

use super::{Action, Page, note_card, widgets};
use crate::{
    models::{Note, NoteStats},
    theme,
};

/// Pozdrav podle denní doby.
pub fn greeting(hour: u32) -> &'static str {
    match hour {
        5..=10 => "Dobré ráno",
        11..=17 => "Dobré odpoledne",
        _ => "Dobrý večer",
    }
}

/// Dnešní datum česky, např. "pondělí 15. prosince 2026".
pub fn czech_date(date: chrono::NaiveDate) -> String {
    const DAYS: [&str; 7] = [
        "pondělí",
        "úterý",
        "středa",
        "čtvrtek",
        "pátek",
        "sobota",
        "neděle",
    ];
    const MONTHS: [&str; 12] = [
        "ledna",
        "února",
        "března",
        "dubna",
        "května",
        "června",
        "července",
        "srpna",
        "září",
        "října",
        "listopadu",
        "prosince",
    ];
    format!(
        "{} {}. {} {}",
        DAYS[date.weekday().num_days_from_monday() as usize],
        date.day(),
        MONTHS[date.month0() as usize],
        date.year()
    )
}

/// Hlavička stránky: nadpis, podnadpis a tlačítko pro nový lísteček.
pub fn header(ui: &mut Ui, page: Page, actions: &mut Vec<Action>) {
    let now = Local::now();
    let (title, subtitle) = match page {
        Page::Overview => (
            greeting(now.hour()).to_owned(),
            format!("Dnes je {}", czech_date(now.date_naive())),
        ),
        Page::AllNotes => (
            page.title().to_owned(),
            "Všechny vaše lístečky na jednom místě".to_owned(),
        ),
        Page::Favorites => (
            page.title().to_owned(),
            "Lístečky označené hvězdičkou".to_owned(),
        ),
        Page::Archived => (
            page.title().to_owned(),
            "Odložené lístečky – kdykoli je můžete obnovit".to_owned(),
        ),
        Page::Settings => (page.title().to_owned(), "Přizpůsobte si Lepík".to_owned()),
    };

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(title)
                    .font(theme::bold(28.0))
                    .color(theme::TEXT),
            );
            ui.label(
                RichText::new(subtitle)
                    .font(theme::regular(14.0))
                    .color(theme::TEXT_SECONDARY),
            );
        });
        if page != Page::Settings {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::accent_button(ui, icons::PLUS, "Nový lísteček")
                    .on_hover_text("Vytvoří lísteček na ploše (Ctrl+N)")
                    .clicked()
                {
                    actions.push(Action::NewNote);
                }
            });
        }
    });
}

/// Řada karet se statistikami.
pub fn stats_row(ui: &mut Ui, stats: &NoteStats) {
    let gap = 16.0;
    let width = ((ui.available_width() - 3.0 * gap) / 4.0).floor();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        widgets::stat_card(
            ui,
            width,
            icons::STACK,
            theme::ACCENT_HOVER,
            stats.total,
            "Všechny lístečky",
        );
        widgets::stat_card(
            ui,
            width,
            icons::LIGHTNING,
            theme::WARNING,
            stats.active,
            "Aktivní lístečky",
        );
        widgets::stat_card(
            ui,
            width,
            icons::CHECKS,
            theme::SUCCESS,
            stats.completed,
            "Dokončené úkoly",
        );
        widgets::stat_card(
            ui,
            width,
            icons::MONITOR,
            egui::Color32::from_rgb(0x7C, 0xC4, 0xFF),
            stats.on_desktop,
            "Na ploše",
        );
    });
}

/// Stránka "Přehled".
pub fn overview(ui: &mut Ui, recent: &[Note], stats: &NoteStats, actions: &mut Vec<Action>) {
    stats_row(ui, stats);
    ui.add_space(30.0);

    ui.horizontal(|ui| {
        widgets::section_title(ui, "Naposledy upravené");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if stats.total > 0
                && ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!("Zobrazit vše  {}", icons::ARROW_UP_RIGHT))
                                .font(theme::semibold(13.0))
                                .color(theme::ACCENT_HOVER),
                        )
                        .frame(false),
                    )
                    .clicked()
            {
                actions.push(Action::Navigate(Page::AllNotes));
            }
            if stats.total > 0 {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!("{}  Skrýt vše", icons::EYE_SLASH))
                                .font(theme::semibold(13.0))
                                .color(theme::TEXT_SECONDARY),
                        )
                        .frame(false),
                    )
                    .on_hover_text("Schová všechna okna lístečků z plochy")
                    .clicked()
                {
                    actions.push(Action::HideAll);
                }
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!("{}  Zobrazit vše na ploše", icons::MONITOR))
                                .font(theme::semibold(13.0))
                                .color(theme::TEXT_SECONDARY),
                        )
                        .frame(false),
                    )
                    .on_hover_text("Obnoví všechna zavřená okna lístečků")
                    .clicked()
                {
                    actions.push(Action::ShowAll);
                }
            }
        });
    });
    ui.add_space(12.0);

    if recent.is_empty() {
        empty_state(
            ui,
            icons::NOTE_BLANK,
            "Zatím tu nejsou žádné lístečky",
            "Vytvořte první lísteček – objeví se přímo na ploše a můžete ho přesunout kamkoli.",
            true,
            actions,
        );
    } else {
        note_card::grid(ui, recent, actions);
    }
}

/// Stránky se seznamem lístečků (Všechny / Oblíbené / Archivované).
pub fn note_list(
    ui: &mut Ui,
    page: Page,
    notes: &[Note],
    filtered: bool,
    actions: &mut Vec<Action>,
) {
    if notes.is_empty() {
        let (icon, title, text, cta) = if filtered {
            (
                icons::MAGNIFYING_GLASS,
                "Nic jsme nenašli",
                "Zkuste upravit hledaný výraz nebo zrušit filtr barvy.",
                false,
            )
        } else {
            match page {
                Page::Favorites => (
                    icons::STAR,
                    "Žádné oblíbené lístečky",
                    "Klikněte na hvězdičku u lístečku a najdete ho tady.",
                    false,
                ),
                Page::Archived => (
                    icons::ARCHIVE,
                    "Archiv je prázdný",
                    "Archivované lístečky zmizí z plochy, ale nic se neztratí.",
                    false,
                ),
                _ => (
                    icons::NOTE_BLANK,
                    "Zatím tu nejsou žádné lístečky",
                    "Vytvořte první lísteček tlačítkem „Nový lísteček“.",
                    true,
                ),
            }
        };
        empty_state(ui, icon, title, text, cta, actions);
        return;
    }
    note_card::grid(ui, notes, actions);
}

fn empty_state(
    ui: &mut Ui,
    icon: &str,
    title: &str,
    text: &str,
    cta: bool,
    actions: &mut Vec<Action>,
) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(84.0, 84.0), egui::Sense::hover());
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(24),
            theme::ACCENT.gamma_multiply(0.14),
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            theme::regular(40.0),
            theme::ACCENT_HOVER,
        );
        ui.add_space(14.0);
        ui.label(
            RichText::new(title)
                .font(theme::semibold(18.0))
                .color(theme::TEXT),
        );
        ui.label(
            RichText::new(text)
                .font(theme::regular(14.0))
                .color(theme::TEXT_SECONDARY),
        );
        if cta {
            ui.add_space(14.0);
            if widgets::accent_button(ui, icons::PLUS, "Vytvořit lísteček").clicked() {
                actions.push(Action::NewNote);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greetings_by_hour() {
        assert_eq!(greeting(7), "Dobré ráno");
        assert_eq!(greeting(13), "Dobré odpoledne");
        assert_eq!(greeting(22), "Dobrý večer");
        assert_eq!(greeting(2), "Dobrý večer");
    }

    #[test]
    fn czech_date_format() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        assert_eq!(czech_date(date), "úterý 15. prosince 2026");
    }
}

//! Hlavní obsah okna: hlavička, statistiky a přehledy lístečků.

use chrono::{Datelike, Local, Timelike};
use eframe::egui::{self, Align, Layout, RichText, Ui, vec2};
use egui_phosphor::regular as icons;

use super::{Action, Page, note_card, widgets};
use crate::{
    models::{Note, NoteColor, NoteStats, SortOrder},
    theme,
};

/// Stav vyhledávání a filtrů v hlavním okně.
#[derive(Debug, Clone, Default)]
pub struct Filters {
    pub search: String,
    pub color: Option<NoteColor>,
    pub sort: SortOrder,
}

impl Filters {
    /// Je aktivní nějaký filtr (hledání nebo barva)?
    pub fn is_active(&self) -> bool {
        !self.search.trim().is_empty() || self.color.is_some()
    }
}

/// ID vyhledávacího pole (pro Ctrl+F).
pub fn search_id() -> egui::Id {
    egui::Id::unique("lepik-search")
}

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
pub fn header(ui: &mut Ui, page: Page, filters: &mut Filters, actions: &mut Vec<Action>) {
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
                ui.add_space(6.0);
                if search_box(ui, &mut filters.search).changed()
                    && page == Page::Overview
                    && !filters.search.trim().is_empty()
                {
                    // Hledání z přehledu přepne na seznam všech lístečků.
                    actions.push(Action::Navigate(Page::AllNotes));
                }
            });
        }
    });
}

/// Vyhledávací pole s ikonou lupy a tlačítkem pro smazání.
pub fn search_box(ui: &mut Ui, text: &mut String) -> egui::Response {
    let focused = ui.memory(|m| m.has_focus(search_id()));
    let t = ui
        .ctx()
        .animate_bool_with_time(search_id().with("focus"), focused, 0.15);
    let stroke_color = theme::BORDER.lerp_to_gamma(theme::ACCENT, t);
    let inner = egui::Frame::new()
        .fill(theme::INPUT)
        .stroke(egui::Stroke::new(1.0, stroke_color))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(10, 0))
        .show(ui, |ui| {
            ui.set_height(36.0);
            ui.set_width(260.0);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.label(
                    RichText::new(icons::MAGNIFYING_GLASS)
                        .font(theme::regular(16.0))
                        .color(theme::TEXT_SECONDARY),
                );
                let clear_w = if text.is_empty() { 0.0 } else { 26.0 };
                let mut response = ui.add(
                    egui::TextEdit::singleline(text)
                        .id(search_id())
                        .frame(egui::Frame::NONE)
                        .hint_text(
                            RichText::new("Hledat v lístečcích…  (Ctrl+F)")
                                .color(theme::TEXT_MUTED),
                        )
                        .font(egui::FontSelection::FontId(theme::regular(14.0)))
                        .align(egui::Align2::LEFT_CENTER)
                        .min_size(egui::vec2(0.0, 34.0))
                        .desired_width(ui.available_width() - clear_w),
                );
                if !text.is_empty()
                    && widgets::icon_button(
                        ui,
                        icons::X,
                        "Vymazat hledání",
                        theme::TEXT_SECONDARY,
                        theme::SURFACE_HOVER,
                        22.0,
                    )
                    .clicked()
                {
                    text.clear();
                    response.mark_changed();
                }
                // TextEdit při Esc sám odevzdá fokus, proto stačí i `lost_focus`.
                if (response.has_focus() || response.lost_focus())
                    && ui.input(|i| i.key_pressed(egui::Key::Escape))
                {
                    text.clear();
                    response.mark_changed();
                }
                response
            })
            .inner
        });
    inner.inner
}

/// Panel filtrů nad seznamem: barvy a řazení.
pub fn toolbar(ui: &mut Ui, filters: &mut Filters, shown: usize) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(
            RichText::new(icons::FUNNEL)
                .font(theme::regular(16.0))
                .color(theme::TEXT_SECONDARY),
        );
        ui.add_space(2.0);
        if widgets::chip(ui, "Všechny barvy", filters.color.is_none()).clicked() {
            filters.color = None;
        }
        ui.add_space(4.0);
        for color in NoteColor::ALL {
            let selected = filters.color == Some(color);
            if widgets::color_dot(ui, theme::note_fill(color), selected, 24.0, color.label())
                .clicked()
            {
                filters.color = if selected { None } else { Some(color) };
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::ComboBox::from_id_salt("lepik-sort")
                .selected_text(
                    RichText::new(format!(
                        "{}  {}",
                        icons::SORT_ASCENDING,
                        filters.sort.label()
                    ))
                    .font(theme::regular(13.5)),
                )
                .width(200.0)
                .show_ui(ui, |ui| {
                    for order in SortOrder::ALL {
                        ui.selectable_value(&mut filters.sort, order, order.label());
                    }
                });
            ui.label(
                RichText::new(match shown {
                    1 => "1 lísteček".to_owned(),
                    2..=4 => format!("{shown} lístečky"),
                    _ => format!("{shown} lístečků"),
                })
                .font(theme::regular(13.0))
                .color(theme::TEXT_SECONDARY),
            );
        });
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

#[cfg(test)]
mod filter_tests {
    use super::*;

    #[test]
    fn filters_activity() {
        let mut f = Filters::default();
        assert!(!f.is_active());
        f.search = "   ".into();
        assert!(!f.is_active(), "samé mezery nejsou filtr");
        f.search = "x".into();
        assert!(f.is_active());
        f.search.clear();
        f.color = Some(NoteColor::Blue);
        assert!(f.is_active());
    }
}

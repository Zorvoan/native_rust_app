//! Karta lístečku v mřížce na dashboardu.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Layout, Rect, Sense, Stroke,
    StrokeKind, TextWrapMode, Ui, UiBuilder, pos2, text::LayoutJob, vec2,
};
use egui_phosphor::regular as icons;

use super::{Action, widgets};
use crate::{models::Note, theme};

pub const CARD_HEIGHT: f32 = 206.0;
pub const CARD_MIN_WIDTH: f32 = 236.0;

/// Formát data pro karty, např. "15. 12. 2026".
pub fn format_date(note: &Note) -> String {
    note.created_at
        .with_timezone(&chrono::Local)
        .format("%-d. %-m. %Y")
        .to_string()
}

/// Vykreslí kartu a vrátí akce, které uživatel vyvolal.
pub fn show(ui: &mut Ui, note: &Note, width: f32, actions: &mut Vec<Action>) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, CARD_HEIGHT), Sense::click());
    let id = note.id;
    let hovered = ui.rect_contains_pointer(rect);
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), hovered, 0.16);

    if !ui.is_rect_visible(rect) {
        return;
    }

    // Jemné "nadzvednutí" karty při najetí myší.
    let card = rect.translate(vec2(0.0, -3.0 * t)).shrink(1.0);
    let fill = theme::note_fill(note.color);
    let radius = CornerRadius::same(theme::RADIUS_LG);
    {
        let painter = ui.painter();
        painter.add(theme::card_shadow(t).as_shape(card, radius));
        painter.rect(
            card,
            radius,
            fill,
            Stroke::new(1.0, theme::note_fill_dark(note.color, 0.06 + 0.06 * t)),
            StrokeKind::Inside,
        );
        if note.is_completed {
            // Dokončené lístečky jsou lehce "vybledlé".
            painter.rect_filled(card, radius, Color32::from_white_alpha(70));
        }
    }

    if response.clicked() {
        actions.push(open_or_restore(note));
    }
    response.on_hover_cursor(CursorIcon::PointingHand);

    let inner = card.shrink2(vec2(16.0, 14.0));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    let ui = &mut child;
    ui.visuals_mut().override_text_color = Some(theme::NOTE_INK);
    ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
    let ink = theme::NOTE_INK;
    let hover_bg = theme::note_fill_dark(note.color, 0.12);

    // --- Hlavička: název + oblíbené -------------------------------------
    ui.horizontal(|ui| {
        ui.set_height(26.0);
        let star_w = 28.0;
        let title_w = (ui.available_width() - star_w - 8.0).max(40.0);
        let mut job = LayoutJob::simple_singleline(
            note.display_title().to_owned(),
            theme::semibold(16.0),
            if note.title.trim().is_empty() {
                theme::NOTE_INK_SECONDARY
            } else {
                ink
            },
        );
        job.wrap.max_width = title_w;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let (title_rect, _) = ui.allocate_exact_size(vec2(title_w, 26.0), Sense::hover());
        let pos = pos2(
            title_rect.left(),
            title_rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley.clone(), ink);
        if note.is_completed {
            let y = title_rect.center().y + 1.0;
            ui.painter().line_segment(
                [
                    pos2(title_rect.left(), y),
                    pos2(title_rect.left() + galley.size().x, y),
                ],
                Stroke::new(1.5, ink.gamma_multiply(0.7)),
            );
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (glyph, font, tip) = if note.is_favorite {
                (icons::STAR, theme::icon_fill(17.0), "Odebrat z oblíbených")
            } else {
                (icons::STAR, theme::regular(17.0), "Přidat do oblíbených")
            };
            let color = if note.is_favorite {
                Color32::from_rgb(0xE0, 0x9A, 0x1A)
            } else {
                ink.gamma_multiply(0.55)
            };
            if widgets::icon_button_font(ui, glyph, font, tip, color, hover_bg, star_w).clicked() {
                actions.push(Action::ToggleFavorite(id));
            }
        });
    });

    // --- Náhled textu ---------------------------------------------------
    let preview = note.preview(400);
    let (preview_text, preview_color) = if preview.is_empty() {
        ("Prázdný lísteček".to_owned(), ink.gamma_multiply(0.45))
    } else {
        (preview, theme::NOTE_INK_SECONDARY)
    };
    let mut job = LayoutJob::simple(
        preview_text,
        theme::regular(13.5),
        preview_color,
        ui.available_width(),
    );
    job.wrap.max_rows = 4;
    job.wrap.overflow_character = Some('…');
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let (preview_rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), 84.0), Sense::hover());
    ui.painter()
        .galley(preview_rect.left_top(), galley, preview_color);

    // --- Patička: datum, stav, akce -------------------------------------
    let footer = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 30.0), inner.max);
    let mut footer_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(footer)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let ui = &mut footer_ui;
    ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
    ui.spacing_mut().item_spacing.x = 2.0;

    ui.painter().text(
        pos2(footer.left(), footer.top() - 14.0),
        Align2::LEFT_CENTER,
        format!("{}  {}", icons::CALENDAR_BLANK, format_date(note)),
        theme::regular(12.0),
        ink.gamma_multiply(0.65),
    );

    let pill_bg = Color32::from_black_alpha(18);
    if note.is_archived {
        widgets::status_pill(ui, icons::ARCHIVE, "Archiv", ink, pill_bg);
    } else if note.is_visible {
        widgets::status_pill(ui, icons::MONITOR, "Na ploše", ink, pill_bg);
    } else {
        widgets::status_pill(
            ui,
            icons::EYE_SLASH,
            "Skrytý",
            ink.gamma_multiply(0.7),
            pill_bg,
        );
    }
    if note.is_pinned && !note.is_archived {
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(icons::PUSH_PIN)
                .font(theme::icon_fill(14.0))
                .color(ink),
        )
        .on_hover_text("Připnuto navrch (vždy nahoře)");
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let size = 28.0;
        if widgets::icon_button(ui, icons::TRASH, "Smazat", ink, hover_bg, size).clicked() {
            actions.push(Action::RequestDelete(id));
        }
        if note.is_archived {
            if widgets::icon_button(
                ui,
                icons::ARROW_COUNTER_CLOCKWISE,
                "Obnovit z archivu",
                ink,
                hover_bg,
                size,
            )
            .clicked()
            {
                actions.push(Action::SetArchived(id, false));
            }
        } else {
            if widgets::icon_button(ui, icons::ARCHIVE, "Archivovat", ink, hover_bg, size).clicked()
            {
                actions.push(Action::SetArchived(id, true));
            }
            let (tip, glyph) = if note.is_completed {
                ("Označit jako nedokončené", icons::CHECK_CIRCLE)
            } else {
                ("Označit jako dokončené", icons::CHECK_CIRCLE)
            };
            let font = if note.is_completed {
                theme::icon_fill(16.0)
            } else {
                theme::regular(16.0)
            };
            if widgets::icon_button_font(ui, glyph, font, tip, ink, hover_bg, size).clicked() {
                actions.push(Action::ToggleCompleted(id));
            }
            if note.is_visible {
                if widgets::icon_button(ui, icons::EYE_SLASH, "Skrýt z plochy", ink, hover_bg, size)
                    .clicked()
                {
                    actions.push(Action::Hide(id));
                }
            } else if widgets::icon_button(
                ui,
                icons::ARROW_SQUARE_OUT,
                "Zobrazit na ploše",
                ink,
                hover_bg,
                size,
            )
            .clicked()
            {
                actions.push(Action::Open(id));
            }
        }
    });
}

fn open_or_restore(note: &Note) -> Action {
    if note.is_archived {
        Action::SetArchived(note.id, false)
    } else {
        Action::Open(note.id)
    }
}

/// Rozloží karty do responzivní mřížky.
pub fn grid(ui: &mut Ui, notes: &[Note], actions: &mut Vec<Action>) {
    let gap = 18.0;
    let available = ui.available_width();
    let columns = (((available + gap) / (CARD_MIN_WIDTH + gap)).floor() as usize).max(1);
    let width = ((available - gap * (columns as f32 - 1.0)) / columns as f32).floor();

    for row in notes.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for note in row {
                show(ui, note, width, actions);
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
}

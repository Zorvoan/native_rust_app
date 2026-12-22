//! Obsah samostatného okna lístečku.
//!
//! Okno nemá systémový rámeček – hlavičku, přesouvání a změnu velikosti
//! kreslíme sami, aby lísteček vypadal jako skutečný papírek.

use std::{sync::Mutex, time::Instant};

use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, FontSelection, Layout, Margin, PointerButton,
    Rect, ResizeDirection, RichText, Sense, Stroke, TextEdit, Ui, UiBuilder, ViewportCommand,
    ViewportId, pos2, vec2,
};
use egui_phosphor::regular as icons;
use uuid::Uuid;

use super::widgets;
use crate::{
    models::{Note, NoteColor},
    platform::window_manager::{self, WindowRuntime},
    state::{self, SharedState},
    theme,
};

const HEADER_HEIGHT: f32 = 42.0;
const PALETTE_HEIGHT: f32 = 38.0;
const FOOTER_HEIGHT: f32 = 30.0;
const RESIZE_BORDER: f32 = 6.0;
const RESIZE_CORNER: f32 = 18.0;

/// Vykreslí okno lístečku `id`. Volá se z callbacku deferred viewportu.
pub fn show(ui: &mut Ui, shared: &SharedState, runtime: &Mutex<WindowRuntime>, id: Uuid) {
    let ctx = ui.ctx().clone();
    let mut runtime = runtime.lock().unwrap_or_else(|e| e.into_inner());
    runtime.frames += 1;

    // Pracujeme s kopií – zámek stavu nedržíme během kreslení UI.
    let Some(original) = state::lock(shared).notes.get(id).cloned() else {
        // Lísteček byl mezitím smazán: hlavní okno toto okno při dalším průchodu zavře.
        ctx.request_repaint_of(ViewportId::ROOT);
        return;
    };
    if !original.is_on_desktop() {
        ctx.request_repaint_of(ViewportId::ROOT);
        return;
    }

    let mut note = original.clone();
    let info = ctx.input(|i| i.viewport().clone());

    // Zavření okna (Alt+F4 nebo naše tlačítko): lísteček se jen skryje, obsah zůstává.
    let mut close = info.close_requested();

    // Ctrl+N vytvoří nový lísteček i z okna lístečku.
    let create_new = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N));

    // --- Kreslení ---------------------------------------------------------
    let fill = theme::note_fill(note.color);
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, theme::note_fill_dark(note.color, 0.18)),
        egui::StrokeKind::Inside,
    );

    let palette_h = if runtime.palette_open {
        PALETTE_HEIGHT
    } else {
        0.0
    };
    let header_rect = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER_HEIGHT));
    let palette_rect = Rect::from_min_size(
        pos2(rect.left(), header_rect.bottom()),
        vec2(rect.width(), palette_h),
    );
    let footer_rect =
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - FOOTER_HEIGHT), rect.max);
    let body_rect = Rect::from_min_max(
        pos2(rect.left(), palette_rect.bottom()),
        pos2(rect.right(), footer_rect.top()),
    );

    // Hlavička – tmavší pruh, za který se okno přetahuje.
    ui.painter().rect_filled(
        header_rect.shrink(1.0),
        CornerRadius::ZERO,
        theme::note_fill_dark(note.color, 0.05),
    );
    let drag = ui.interact(
        header_rect,
        ui.scope_id().with("lepik-drag"),
        Sense::click_and_drag(),
    );
    let drag = drag.on_hover_cursor(egui::CursorIcon::Grab);
    if drag.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        // Přesun teď vede systém (správce oken) a uvolnění tlačítka do okna
        // nepřijde – bez tohohle by egui považovalo hlavičku dál za taženou
        // a další stisk v lístečku by se ztratil.
        ctx.stop_dragging();
    }
    if drag.double_clicked() {
        runtime.palette_open = !runtime.palette_open;
    }

    let ink = theme::NOTE_INK;
    let hover_bg = theme::note_fill_dark(note.color, 0.12);

    let mut header_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(header_rect.shrink2(vec2(10.0, 6.0)))
            .layout(Layout::right_to_left(Align::Center)),
    );
    {
        let ui = &mut header_ui;
        ui.spacing_mut().item_spacing.x = 2.0;
        let size = 28.0;

        if widgets::icon_button(
            ui,
            icons::X,
            "Zavřít (lísteček zůstane uložený)",
            ink,
            hover_bg,
            size,
        )
        .clicked()
        {
            close = true;
        }

        let (pin_font, pin_tip) = if note.is_pinned {
            (theme::icon_fill(16.0), "Odepnout (nebude vždy navrchu)")
        } else {
            (theme::regular(16.0), "Připnout – vždy navrchu")
        };
        if widgets::icon_button_font(ui, icons::PUSH_PIN, pin_font, pin_tip, ink, hover_bg, size)
            .clicked()
        {
            note.is_pinned = !note.is_pinned;
        }

        let palette_font = if runtime.palette_open {
            theme::icon_fill(16.0)
        } else {
            theme::regular(16.0)
        };
        if widgets::icon_button_font(
            ui,
            icons::PALETTE,
            palette_font,
            "Barva lístečku",
            ink,
            hover_bg,
            size,
        )
        .clicked()
        {
            runtime.palette_open = !runtime.palette_open;
        }

        ui.add_space(4.0);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
            ui.visuals_mut().selection.bg_fill = theme::ACCENT.gamma_multiply(0.35);
            ui.visuals_mut().text_cursor.stroke = Stroke::new(2.0, ink);
            let title_id = egui::Id::unique(("lepik-note-title", id));
            if runtime.frames == 1 && note.title.is_empty() && note.content.is_empty() {
                // Nový prázdný lísteček: rovnou můžeme psát název.
                ui.memory_mut(|m| m.request_focus(title_id));
            }
            // Pole nadpisu je jen tak široké jako text: zbytek hlavičky zůstává
            // volný pro přetahování okna.
            let title_font = theme::semibold(15.5);
            let measured = if note.title.is_empty() {
                "Název lístečku".to_owned()
            } else {
                note.title.clone()
            };
            let text_width = ui
                .painter()
                .layout_no_wrap(measured, title_font.clone(), ink)
                .size()
                .x;
            let title_width = (text_width + 14.0).clamp(60.0, ui.available_width());
            let response = ui.add(
                TextEdit::singleline(&mut note.title)
                    .id(title_id)
                    .frame(egui::Frame::NONE)
                    .font(FontSelection::FontId(title_font))
                    .text_color(ink)
                    .hint_text(RichText::new("Název lístečku").color(ink.gamma_multiply(0.4)))
                    .char_limit(Note::MAX_TITLE_CHARS)
                    .desired_width(title_width)
                    .margin(Margin::symmetric(4, 2)),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                ui.memory_mut(|m| m.request_focus(egui::Id::unique(("lepik-note-body", id))));
            }
        });
    }

    // Výběr barvy (rozbalovací pruh pod hlavičkou).
    if runtime.palette_open {
        let mut palette_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(palette_rect.shrink2(vec2(12.0, 4.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        palette_ui.spacing_mut().item_spacing.x = 6.0;
        for color in NoteColor::ALL {
            let selected = note.color == color;
            let r = widgets::color_dot(
                &mut palette_ui,
                theme::note_fill(color),
                selected,
                26.0,
                color.label(),
            );
            if r.clicked() {
                note.set_color(color);
            }
        }
        palette_ui.painter().line_segment(
            [
                pos2(palette_rect.left() + 12.0, palette_rect.bottom() - 0.5),
                pos2(palette_rect.right() - 12.0, palette_rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, theme::note_fill_dark(note.color, 0.1)),
        );
    }

    // Text lístečku.
    let mut body_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(body_rect.shrink2(vec2(10.0, 6.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    {
        let ui = &mut body_ui;
        ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
        ui.visuals_mut().selection.bg_fill = theme::ACCENT.gamma_multiply(0.35);
        ui.visuals_mut().text_cursor.stroke = Stroke::new(2.0, ink);
        ui.style_mut().spacing.scroll.foreground_color = false;
        ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, ink.gamma_multiply(0.4));
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let min = ui.available_size();
                ui.add(
                    TextEdit::multiline(&mut note.content)
                        .id(egui::Id::unique(("lepik-note-body", id)))
                        .frame(egui::Frame::NONE)
                        .font(FontSelection::FontId(theme::regular(15.0)))
                        .text_color(ink)
                        .hint_text(RichText::new("Začněte psát…").color(ink.gamma_multiply(0.4)))
                        .desired_width(f32::INFINITY)
                        .min_size(min)
                        .margin(Margin::symmetric(4, 4))
                        .lock_focus(true),
                );
            });
    }

    // Patička: dokončení úkolu a čas úpravy.
    let local = note.updated_at.with_timezone(&chrono::Local);
    let today = chrono::Local::now().date_naive() == local.date_naive();
    let stamp = if today {
        format!("Upraveno {}", local.format("%H:%M"))
    } else {
        format!("Upraveno {}", local.format("%-d. %-m. %H:%M"))
    };
    let mut footer_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(footer_rect.shrink2(vec2(8.0, 2.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    {
        let ui = &mut footer_ui;
        ui.spacing_mut().item_spacing.x = 4.0;
        let (done_font, done_tip) = if note.is_completed {
            (theme::icon_fill(16.0), "Označit jako nedokončené")
        } else {
            (theme::regular(16.0), "Označit jako dokončené")
        };
        let done_color = if note.is_completed {
            Color32::from_rgb(0x1E, 0x7B, 0x48)
        } else {
            theme::NOTE_INK_SECONDARY
        };
        if widgets::icon_button_font(
            ui,
            icons::CHECK_CIRCLE,
            done_font,
            done_tip,
            done_color,
            hover_bg,
            24.0,
        )
        .clicked()
        {
            note.set_completed(!note.is_completed);
        }
        let text = if note.is_completed {
            format!("Hotovo · {stamp}")
        } else {
            stamp
        };
        ui.label(
            RichText::new(text)
                .font(theme::regular(11.5))
                .color(theme::NOTE_INK_SECONDARY.gamma_multiply(0.85)),
        );
    }

    // Úchyty pro změnu velikosti (přidané nakonec, aby měly přednost).
    resize_handles(ui, &ctx, rect, note.color);

    // --- Zpracování změn -------------------------------------------------
    if note.title != original.title || note.content != original.content {
        note.touch();
    }
    track_geometry(&info, &runtime, &mut note);
    sync_window_properties(&ctx, &mut runtime, &note);

    if close {
        note.is_visible = false;
        tracing::debug!("Okno lístečku {id} zavřeno (lísteček zůstává uložen)");
    }

    let mut state = state::lock(shared);
    if note != original {
        state.update_note(id, |n| *n = note);
    }
    if create_new {
        state.create_note();
    }
    state.save_if_due(Instant::now());
    let dirty = state.is_dirty();
    drop(state);

    // Otevření/zavření oken řídí hlavní okno – musí proběhnout jeho průchod.
    if close || create_new {
        ctx.request_repaint_of(ViewportId::ROOT);
    }
    if dirty {
        ctx.request_repaint_after(state::SAVE_DELAY);
    }
    // Hlavní okno (dashboard) zobrazí změny – stačí občas, ne při každém znaku.
    ctx.request_repaint_after_for(std::time::Duration::from_millis(250), ViewportId::ROOT);
}

/// Promítne stav lístečku do vlastností okna (titulek, vždy navrchu).
fn sync_window_properties(ctx: &egui::Context, runtime: &mut WindowRuntime, note: &Note) {
    // Na Windows nejdřív dohledáme nativní HWND podle jedinečného počátečního
    // titulku – proto titulek měníme až potom.
    #[cfg(windows)]
    let ready_for_title = {
        use crate::platform::win32;
        if let Some(handle) = runtime.native_handle
            && !win32::is_window(handle)
        {
            runtime.native_handle = None;
        }
        if runtime.native_handle.is_none()
            && runtime.applied_title.is_none()
            && let Some(handle) = win32::find_own_window(&window_manager::initial_title(note.id))
        {
            tracing::debug!("Okno lístečku {} má HWND {handle:#x}", note.id);
            win32::apply_rounded_corners(handle);
            runtime.native_handle = Some(handle);
            runtime.applied_pinned = None; // vynutí nativní nastavení níže
        }
        runtime.native_handle.is_some() || runtime.frames > 10
    };
    #[cfg(not(windows))]
    let ready_for_title = true;

    let title = window_manager::display_title(note);
    if ready_for_title && runtime.applied_title.as_deref() != Some(title.as_str()) {
        ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
        runtime.applied_title = Some(title);
    }

    if runtime.applied_pinned != Some(note.is_pinned) {
        // Multiplatformně přes winit (na Windows interně SetWindowPos) ...
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(window_manager::window_level(
            note.is_pinned,
        )));
        // ... a na Windows navíc přímo přes Win32 API: SetWindowPos(HWND_TOPMOST).
        #[cfg(windows)]
        if let Some(handle) = runtime.native_handle {
            crate::platform::win32::set_topmost(handle, note.is_pinned);
        }
        runtime.applied_pinned = Some(note.is_pinned);
        tracing::debug!(
            "Lísteček {} je {}",
            note.id,
            if note.is_pinned {
                "vždy navrchu"
            } else {
                "v normální vrstvě"
            }
        );
    }
}

/// Uloží aktuální polohu a velikost okna do lístečku.
fn track_geometry(info: &egui::ViewportInfo, runtime: &WindowRuntime, note: &mut Note) {
    // První snímky po otevření okna ignorujeme – systém může okno ještě umisťovat.
    if runtime.frames < 3 || info.minimized == Some(true) {
        return;
    }
    if let Some(outer) = info.outer_rect
        && outer.width() > 1.0
    {
        if (outer.min.x - note.position_x).abs() > 0.5 {
            note.position_x = outer.min.x.round();
        }
        if (outer.min.y - note.position_y).abs() > 0.5 {
            note.position_y = outer.min.y.round();
        }
    }
    if let Some(inner) = info.inner_rect
        && inner.width() >= Note::MIN_WIDTH - 1.0
        && inner.height() >= Note::MIN_HEIGHT - 1.0
    {
        if (inner.width() - note.width).abs() > 0.5 {
            note.width = inner.width().round();
        }
        if (inner.height() - note.height).abs() > 0.5 {
            note.height = inner.height().round();
        }
    }
}

/// Neviditelné úchyty na okrajích a v rozích okna + viditelný úchyt vpravo dole.
fn resize_handles(ui: &mut Ui, ctx: &egui::Context, rect: Rect, color: NoteColor) {
    use ResizeDirection as D;
    let b = RESIZE_BORDER;
    let c = RESIZE_CORNER;
    let zones = [
        (
            Rect::from_min_max(
                pos2(rect.left() + c, rect.top()),
                pos2(rect.right() - c, rect.top() + b),
            ),
            D::North,
        ),
        (
            Rect::from_min_max(
                pos2(rect.left() + c, rect.bottom() - b),
                pos2(rect.right() - c, rect.bottom()),
            ),
            D::South,
        ),
        (
            Rect::from_min_max(
                pos2(rect.left(), rect.top() + c),
                pos2(rect.left() + b, rect.bottom() - c),
            ),
            D::West,
        ),
        (
            Rect::from_min_max(
                pos2(rect.right() - b, rect.top() + c),
                pos2(rect.right(), rect.bottom() - c),
            ),
            D::East,
        ),
        (
            Rect::from_min_size(rect.min, vec2(b * 1.5, b * 1.5)),
            D::NorthWest,
        ),
        (
            Rect::from_min_size(
                pos2(rect.right() - b * 1.5, rect.top()),
                vec2(b * 1.5, b * 1.5),
            ),
            D::NorthEast,
        ),
        (
            Rect::from_min_size(pos2(rect.left(), rect.bottom() - c), vec2(c, c)),
            D::SouthWest,
        ),
        (
            Rect::from_min_size(pos2(rect.right() - c, rect.bottom() - c), vec2(c, c)),
            D::SouthEast,
        ),
    ];
    for (i, (zone, direction)) in zones.into_iter().enumerate() {
        let response = ui.interact(zone, ui.scope_id().with(("lepik-resize", i)), Sense::drag());
        let cursor = match direction {
            D::North | D::South => CursorIcon::ResizeVertical,
            D::East | D::West => CursorIcon::ResizeHorizontal,
            D::NorthWest | D::SouthEast => CursorIcon::ResizeNwSe,
            D::NorthEast | D::SouthWest => CursorIcon::ResizeNeSw,
        };
        if response.hovered() || response.dragged() {
            ctx.set_cursor_icon(cursor);
        }
        if response.drag_started_by(PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
            // Tah teď vede správce oken a uvolnění tlačítka k nám už nedorazí.
            ctx.stop_dragging();
        }
    }

    // Viditelný úchyt (tři šikmé čárky) vpravo dole.
    let corner = rect.right_bottom() - vec2(8.0, 8.0);
    let stroke = Stroke::new(1.3, theme::note_fill_dark(color, 0.35));
    for k in 1..=3 {
        let d = k as f32 * 4.0;
        ui.painter()
            .line_segment([corner + vec2(-d, 0.0), corner + vec2(0.0, -d)], stroke);
    }
}

//! Znovupoužitelné UI komponenty v jednotném stylu aplikace.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Id, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, Vec2, pos2, vec2,
};

use crate::theme;

/// Plynulá hodnota 0..1 pro hover animace.
fn hover_t(ui: &Ui, id: Id, hovered: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id, hovered, 0.12)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// Položka navigace v sidebaru (ikona, text, volitelný počet).
pub fn nav_item(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    selected: bool,
    count: Option<usize>,
) -> Response {
    let height = 40.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let t = hover_t(ui, response.id, response.hovered());
    let sel = ui
        .ctx()
        .animate_bool_with_time(response.id.with("sel"), selected, 0.18);

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let base = lerp_color(theme::SIDEBAR, theme::SURFACE_HOVER, t * (1.0 - sel));
        let fill = lerp_color(base, Color32::from_rgb(0x26, 0x24, 0x3F), sel);
        painter.rect_filled(rect, CornerRadius::same(theme::RADIUS_MD), fill);

        if sel > 0.01 {
            let bar = Rect::from_min_size(
                pos2(rect.left(), rect.center().y - 9.0 * sel),
                vec2(3.0, 18.0 * sel),
            );
            painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
        }

        let icon_color = lerp_color(theme::TEXT_SECONDARY, theme::ACCENT_HOVER, sel);
        let text_color = lerp_color(
            lerp_color(theme::TEXT_SECONDARY, theme::TEXT, t),
            theme::TEXT,
            sel,
        );
        painter.text(
            pos2(rect.left() + 16.0, rect.center().y),
            Align2::LEFT_CENTER,
            icon,
            theme::regular(18.0),
            icon_color,
        );
        let font = if selected {
            theme::semibold(14.0)
        } else {
            theme::regular(14.0)
        };
        painter.text(
            pos2(rect.left() + 46.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            font,
            text_color,
        );

        if let Some(count) = count {
            let text = count.to_string();
            let galley = painter.layout_no_wrap(text, theme::semibold(11.5), theme::TEXT_SECONDARY);
            let w = (galley.size().x + 14.0).max(24.0);
            let badge = Rect::from_center_size(
                pos2(rect.right() - 12.0 - w / 2.0, rect.center().y),
                vec2(w, 20.0),
            );
            let badge_fill = lerp_color(theme::SURFACE, theme::ACCENT.gamma_multiply(0.35), sel);
            painter.rect_filled(badge, CornerRadius::same(10), badge_fill);
            let color = lerp_color(theme::TEXT_SECONDARY, theme::TEXT, sel);
            painter.galley_with_override_text_color(
                badge.center() - galley.size() / 2.0,
                galley,
                color,
            );
        }
    }
    response
}

/// Výrazné tlačítko v barvě akcentu.
pub fn accent_button(ui: &mut Ui, icon: &str, label: &str) -> Response {
    styled_button(
        ui,
        icon,
        label,
        theme::ACCENT,
        theme::ACCENT_HOVER,
        Color32::WHITE,
    )
}

/// Tlačítko pro nebezpečné akce (mazání).
pub fn danger_button(ui: &mut Ui, icon: &str, label: &str) -> Response {
    styled_button(
        ui,
        icon,
        label,
        Color32::from_rgb(0xD9, 0x4A, 0x62),
        theme::DANGER,
        Color32::WHITE,
    )
}

/// Neutrální tlačítko (sekundární akce).
pub fn ghost_button(ui: &mut Ui, icon: &str, label: &str) -> Response {
    styled_button(
        ui,
        icon,
        label,
        theme::SURFACE,
        theme::SURFACE_HOVER,
        theme::TEXT,
    )
}

fn styled_button(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    fill: Color32,
    hover_fill: Color32,
    text_color: Color32,
) -> Response {
    let text = if icon.is_empty() {
        label.to_owned()
    } else if label.is_empty() {
        icon.to_owned()
    } else {
        format!("{icon}  {label}")
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text, theme::semibold(14.0), text_color);
    let size = vec2(galley.size().x + 32.0, 38.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let t = hover_t(ui, response.id, response.hovered());

    if ui.is_rect_visible(rect) {
        let pressed = response.is_pointer_button_down_on();
        let rect = if pressed { rect.shrink(1.0) } else { rect };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(theme::RADIUS_MD),
            lerp_color(fill, hover_fill, t),
            Stroke::new(1.0, lerp_color(fill, hover_fill, 0.5 + t * 0.5)),
            StrokeKind::Inside,
        );
        painter.galley_with_override_text_color(
            rect.center() - galley.size() / 2.0,
            galley,
            text_color,
        );
    }
    response
}

/// Kulaté ikonové tlačítko s tooltipem.
pub fn icon_button(
    ui: &mut Ui,
    icon: &str,
    tooltip: &str,
    color: Color32,
    hover_bg: Color32,
    size: f32,
) -> Response {
    icon_button_font(
        ui,
        icon,
        theme::regular(size * 0.55),
        tooltip,
        color,
        hover_bg,
        size,
    )
}

/// Ikonové tlačítko s vlastním fontem (např. plné ikony).
pub fn icon_button_font(
    ui: &mut Ui,
    icon: &str,
    font: egui::FontId,
    tooltip: &str,
    color: Color32,
    hover_bg: Color32,
    size: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let t = hover_t(ui, response.id, response.hovered());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if t > 0.0 {
            painter.rect_filled(
                rect,
                CornerRadius::same((size / 2.0) as u8),
                hover_bg.gamma_multiply(t),
            );
        }
        painter.text(rect.center(), Align2::CENTER_CENTER, icon, font, color);
    }
    response
}

/// Karta se statistikou na přehledu.
pub fn stat_card(
    ui: &mut Ui,
    width: f32,
    icon: &str,
    icon_color: Color32,
    value: usize,
    label: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 104.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.add(theme::card_shadow(0.0).as_shape(rect, CornerRadius::same(theme::RADIUS_LG)));
        painter.rect(
            rect,
            CornerRadius::same(theme::RADIUS_LG),
            theme::SURFACE,
            Stroke::new(1.0, theme::BORDER),
            StrokeKind::Inside,
        );
        let icon_rect = Rect::from_min_size(rect.min + vec2(18.0, 18.0), Vec2::splat(36.0));
        painter.rect_filled(
            icon_rect,
            CornerRadius::same(theme::RADIUS_MD),
            icon_color.gamma_multiply(0.16),
        );
        painter.text(
            icon_rect.center(),
            Align2::CENTER_CENTER,
            icon,
            theme::regular(19.0),
            icon_color,
        );
        painter.text(
            pos2(rect.left() + 18.0, rect.bottom() - 18.0),
            Align2::LEFT_BOTTOM,
            label,
            theme::regular(13.0),
            theme::TEXT_SECONDARY,
        );
        painter.text(
            pos2(rect.right() - 20.0, rect.top() + 36.0),
            Align2::RIGHT_CENTER,
            value.to_string(),
            theme::bold(30.0),
            theme::TEXT,
        );
    }
    response
}

/// Nadpis sekce.
pub fn section_title(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .font(theme::semibold(16.0))
            .color(theme::TEXT),
    );
}

/// Drobný popisek velkými písmeny (např. "MENU" v sidebaru).
pub fn overline(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text.to_uppercase())
            .font(theme::semibold(11.0))
            .color(theme::TEXT_MUTED)
            .extra_letter_spacing(1.2),
    );
}

/// Animovaný přepínač ve stylu Windows 11.
pub fn toggle_switch(ui: &mut Ui, on: &mut bool) -> Response {
    let size = vec2(42.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    let response_hover = response.hovered();
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response = response.on_hover_cursor(CursorIcon::PointingHand);
    let t = ui.ctx().animate_bool_with_time(response.id, *on, 0.16);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let off_fill = if response_hover {
            theme::SURFACE_ACTIVE
        } else {
            theme::SURFACE_HOVER
        };
        let fill = lerp_color(off_fill, theme::ACCENT, t);
        painter.rect(
            rect,
            CornerRadius::same(11),
            fill,
            Stroke::new(1.0, lerp_color(theme::BORDER, theme::ACCENT, t)),
            StrokeKind::Inside,
        );
        let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
        let knob_r = if response_hover { 7.5 } else { 7.0 };
        painter.circle_filled(
            pos2(x, rect.center().y),
            knob_r,
            lerp_color(theme::TEXT_SECONDARY, Color32::WHITE, t),
        );
    }
    response
}

/// Barevné kolečko pro výběr barvy lístečku.
pub fn color_dot(ui: &mut Ui, fill: Color32, selected: bool, size: f32, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let response = response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let t = hover_t(ui, response.id, response.hovered());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let r = size / 2.0 - 3.0 + t;
        painter.circle_filled(rect.center(), r, fill);
        if selected {
            painter.circle_stroke(
                rect.center(),
                size / 2.0 - 0.5,
                Stroke::new(2.0, theme::ACCENT),
            );
            painter.circle_filled(rect.center(), 3.0, theme::NOTE_INK.gamma_multiply(0.7));
        } else {
            painter.circle_stroke(
                rect.center(),
                r,
                Stroke::new(1.0, Color32::from_black_alpha(40)),
            );
        }
    }
    response
}

/// Výběrový "chip" (např. filtr "Vše").
pub fn chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::semibold(12.5), theme::TEXT);
    let size = vec2(galley.size().x + 22.0, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let t = hover_t(ui, response.id, response.hovered());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let (fill, stroke, text) = if selected {
            (
                theme::ACCENT.gamma_multiply(0.25),
                theme::ACCENT,
                theme::TEXT,
            )
        } else {
            (
                lerp_color(theme::SURFACE, theme::SURFACE_HOVER, t),
                theme::BORDER,
                theme::TEXT_SECONDARY,
            )
        };
        painter.rect(
            rect,
            CornerRadius::same(14),
            fill,
            Stroke::new(1.0, stroke),
            StrokeKind::Inside,
        );
        painter.galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, text);
    }
    response
}

/// Malý štítek se stavem (např. "Na ploše").
pub fn status_pill(ui: &mut Ui, icon: &str, text: &str, fg: Color32, bg: Color32) {
    let label = if icon.is_empty() {
        text.to_owned()
    } else {
        format!("{icon} {text}")
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label, theme::semibold(11.0), fg);
    let size = vec2(galley.size().x + 12.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(10), bg);
        painter.galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, fg);
    }
}

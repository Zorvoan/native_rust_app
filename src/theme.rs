//! Vizuální styl aplikace: barevná paleta, písma a nastavení egui stylu.
//!
//! Všechny barvy a rozměry jsou na jednom místě, aby celé UI působilo konzistentně.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, Vec2,
};
use std::sync::Arc;

use crate::models::NoteColor;

// ---------------------------------------------------------------------------
// Paleta hlavního okna (dark mode)

pub const BACKGROUND: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x18, 0x1B, 0x22);
pub const SURFACE: Color32 = Color32::from_rgb(0x20, 0x24, 0x2D);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x28, 0x2D, 0x38);
pub const SURFACE_ACTIVE: Color32 = Color32::from_rgb(0x2F, 0x35, 0x42);
pub const INPUT: Color32 = Color32::from_rgb(0x16, 0x19, 0x1F);
pub const BORDER: Color32 = Color32::from_rgb(0x2B, 0x30, 0x3B);
pub const ACCENT: Color32 = Color32::from_rgb(0x8B, 0x7C, 0xFF);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x9E, 0x92, 0xFF);
pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(0x23, 0x1F, 0x40, 0x40);
pub const TEXT: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF7);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x92, 0x98, 0xA5);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x63, 0x69, 0x76);
pub const DANGER: Color32 = Color32::from_rgb(0xFF, 0x6B, 0x81);
pub const SUCCESS: Color32 = Color32::from_rgb(0x6B, 0xD4, 0x9A);
pub const WARNING: Color32 = Color32::from_rgb(0xFF, 0xC8, 0x6B);

// ---------------------------------------------------------------------------
// Barvy pro obsah lístečků (tmavý "inkoust" na pastelovém papíře)

pub const NOTE_INK: Color32 = Color32::from_rgb(0x2A, 0x27, 0x22);
pub const NOTE_INK_SECONDARY: Color32 = Color32::from_rgb(0x5E, 0x58, 0x4C);

/// Výplň lístečku podle jeho barvy.
pub fn note_fill(color: NoteColor) -> Color32 {
    let [r, g, b] = color.rgb();
    Color32::from_rgb(r, g, b)
}

/// Mírně tmavší odstín lístečku – pro hlavičku okna, okraje a hover stavy.
pub fn note_fill_dark(color: NoteColor, amount: f32) -> Color32 {
    let [r, g, b] = color.rgb();
    let k = 1.0 - amount.clamp(0.0, 1.0);
    Color32::from_rgb(
        (f32::from(r) * k) as u8,
        (f32::from(g) * k) as u8,
        (f32::from(b) * k) as u8,
    )
}

// ---------------------------------------------------------------------------
// Rozměry

pub const RADIUS_SM: u8 = 6;
pub const RADIUS_MD: u8 = 10;
pub const RADIUS_LG: u8 = 14;
pub const SIDEBAR_WIDTH: f32 = 252.0;

pub fn card_shadow(strength: f32) -> Shadow {
    let s = strength.clamp(0.0, 1.0);
    Shadow {
        offset: [0, (4.0 + 6.0 * s) as i8],
        blur: (14.0 + 14.0 * s) as u8,
        spread: 0,
        color: Color32::from_black_alpha((70.0 + 50.0 * s) as u8),
    }
}

pub fn soft_shadow() -> Shadow {
    Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(90),
    }
}

// ---------------------------------------------------------------------------
// Písma

/// Název rodiny písma pro polotučný řez (nadpisy, tlačítka).
pub const FAMILY_SEMIBOLD: &str = "lepik-semibold";
/// Název rodiny písma pro tučný řez (velké nadpisy, čísla ve statistikách).
pub const FAMILY_BOLD: &str = "lepik-bold";
/// Plné (vyplněné) ikony Phosphor.
pub const FAMILY_ICONS_FILL: &str = "phosphor-fill";

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_SEMIBOLD.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_BOLD.into()))
}

pub fn icon_fill(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_ICONS_FILL.into()))
}

/// Kandidáti systémových písem. Na Windows se použije Segoe UI (vzhled nativních
/// aplikací Windows 10/11), jinde běžná bezpatková písma. Pokud nic nenajdeme,
/// zůstane vestavěné písmo egui.
const REGULAR_CANDIDATES: &[&str] = &[
    "C:\\Windows\\Fonts\\segoeui.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/System/Library/Fonts/SFNS.ttf",
];
const SEMIBOLD_CANDIDATES: &[&str] = &[
    "C:\\Windows\\Fonts\\seguisb.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
];
const BOLD_CANDIDATES: &[&str] = &[
    "C:\\Windows\\Fonts\\segoeuib.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
];

fn load_first(candidates: &[&str]) -> Option<(String, Vec<u8>)> {
    candidates.iter().find_map(|path| {
        std::fs::read(path)
            .ok()
            .map(|bytes| ((*path).to_owned(), bytes))
    })
}

fn build_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    // Ikony Phosphor – běžný řez jako fallback proporcionálního písma,
    // plný řez jako samostatná rodina.
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    egui_phosphor::add_font_bytes_as_family(
        &mut fonts,
        FAMILY_ICONS_FILL,
        egui_phosphor::Variant::Fill.font_bytes(),
    );

    let default_stack = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut register = |name: &str, candidates: &[&str]| -> Vec<String> {
        let mut stack = Vec::new();
        if let Some((path, bytes)) = load_first(candidates) {
            tracing::debug!("Načteno písmo {name} z {path}");
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            stack.push(name.to_owned());
        }
        stack.extend(default_stack.iter().cloned());
        stack
    };

    let regular_stack = register("lepik-regular", REGULAR_CANDIDATES);
    let semibold_stack = register("lepik-semibold-data", SEMIBOLD_CANDIDATES);
    let bold_stack = register("lepik-bold-data", BOLD_CANDIDATES);

    // Ikony jsou dostupné i v polotučné a tučné rodině.
    let with_icons = |mut stack: Vec<String>| {
        if !stack.iter().any(|s| s == "phosphor") {
            stack.push("phosphor".to_owned());
        }
        stack
    };

    fonts
        .families
        .insert(FontFamily::Proportional, with_icons(regular_stack));
    fonts.families.insert(
        FontFamily::Name(FAMILY_SEMIBOLD.into()),
        with_icons(semibold_stack),
    );
    fonts
        .families
        .insert(FontFamily::Name(FAMILY_BOLD.into()), with_icons(bold_stack));

    fonts
}

/// Nastaví písma a vizuální styl pro celý egui kontext (všechna okna).
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(build_fonts());

    ctx.set_visuals_of(egui::Theme::Dark, dark_visuals());
    ctx.set_theme(egui::ThemePreference::Dark);

    ctx.all_styles_mut(|style| {
        use egui::TextStyle;
        style.text_styles = [
            (TextStyle::Heading, regular(24.0)),
            (TextStyle::Body, regular(14.5)),
            (TextStyle::Button, regular(14.0)),
            (TextStyle::Small, regular(12.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        let spacing = &mut style.spacing;
        spacing.item_spacing = Vec2::new(8.0, 8.0);
        spacing.button_padding = Vec2::new(12.0, 7.0);
        spacing.interact_size = Vec2::new(36.0, 30.0);
        spacing.menu_margin = Margin::same(8);
        spacing.window_margin = Margin::same(14);
        spacing.combo_width = 180.0;
        spacing.scroll.bar_width = 8.0;
        spacing.scroll.floating = true;
        style.animation_time = 0.14;
        style.interaction.selectable_labels = false;
    });
}

fn dark_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.override_text_color = None;
    v.panel_fill = BACKGROUND;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(RADIUS_LG);
    v.window_shadow = soft_shadow();
    v.popup_shadow = soft_shadow();
    v.menu_corner_radius = CornerRadius::same(RADIUS_MD);
    v.extreme_bg_color = INPUT;
    v.faint_bg_color = SURFACE;
    v.hyperlink_color = ACCENT_HOVER;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, ACCENT_HOVER);
    v.text_cursor.stroke = Stroke::new(2.0, ACCENT_HOVER);
    v.warn_fg_color = WARNING;
    v.error_fg_color = DANGER;

    let radius = CornerRadius::same(RADIUS_SM + 2);
    let w = &mut v.widgets;

    w.noninteractive.bg_fill = SURFACE;
    w.noninteractive.weak_bg_fill = SURFACE;
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SECONDARY);
    w.noninteractive.corner_radius = radius;

    w.inactive.bg_fill = SURFACE;
    w.inactive.weak_bg_fill = SURFACE;
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = radius;
    w.inactive.expansion = 0.0;

    w.hovered.bg_fill = SURFACE_HOVER;
    w.hovered.weak_bg_fill = SURFACE_HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x3A, 0x40, 0x4D));
    w.hovered.fg_stroke = Stroke::new(1.5, TEXT);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = SURFACE_ACTIVE;
    w.active.weak_bg_fill = SURFACE_ACTIVE;
    w.active.bg_stroke = Stroke::new(1.0, ACCENT);
    w.active.fg_stroke = Stroke::new(1.5, TEXT);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;

    w.open.bg_fill = SURFACE_ACTIVE;
    w.open.weak_bg_fill = SURFACE_ACTIVE;
    w.open.bg_stroke = Stroke::new(1.0, BORDER);
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = radius;

    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_colors_match_palette() {
        assert_eq!(
            note_fill(NoteColor::Yellow),
            Color32::from_rgb(0xFF, 0xF0, 0xA6)
        );
        assert_eq!(
            note_fill(NoteColor::Orange),
            Color32::from_rgb(0xFF, 0xD2, 0xA6)
        );
    }

    #[test]
    fn darker_shade_is_darker() {
        let base = note_fill(NoteColor::Blue);
        let dark = note_fill_dark(NoteColor::Blue, 0.1);
        assert!(dark.r() <= base.r() && dark.g() <= base.g() && dark.b() <= base.b());
    }
}

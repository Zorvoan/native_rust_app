//! Levý panel s logem a navigací.

use eframe::egui::{self, CornerRadius, Margin, RichText, TextureHandle, Ui, vec2};

use super::{Page, widgets};
use crate::theme;

/// Počty lístečků zobrazené u položek navigace.
#[derive(Debug, Clone, Copy, Default)]
pub struct SidebarCounts {
    pub all: usize,
    pub favorites: usize,
    pub archived: usize,
}

/// Vykreslí sidebar. Vrací stránku, na kterou uživatel klikl.
pub fn show(
    ui: &mut Ui,
    logo: Option<&TextureHandle>,
    current: Page,
    counts: SidebarCounts,
) -> Option<Page> {
    let mut clicked = None;

    egui::Panel::left("lepik-sidebar")
        .exact_size(theme::SIDEBAR_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(theme::SIDEBAR)
                .inner_margin(Margin::symmetric(14, 18)),
        )
        .show(ui, |ui| {
            // Logo
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                if let Some(logo) = logo {
                    ui.add(
                        egui::Image::new(logo)
                            .fit_to_exact_size(vec2(38.0, 38.0))
                            .corner_radius(CornerRadius::same(9)),
                    );
                }
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(
                        RichText::new("Lepík")
                            .font(theme::bold(21.0))
                            .color(theme::TEXT),
                    );
                    ui.label(
                        RichText::new("Sticky Notes")
                            .font(theme::regular(12.0))
                            .color(theme::TEXT_SECONDARY),
                    );
                });
            });

            ui.add_space(26.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                widgets::overline(ui, "Menu");
            });
            ui.add_space(2.0);
            ui.spacing_mut().item_spacing.y = 4.0;

            let items = [
                (Page::Overview, None),
                (Page::AllNotes, Some(counts.all)),
                (Page::Favorites, Some(counts.favorites)),
                (Page::Archived, Some(counts.archived)),
            ];
            for (page, count) in items {
                if widgets::nav_item(ui, page.icon(), page.title(), current == page, count)
                    .clicked()
                {
                    clicked = Some(page);
                }
            }

            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                widgets::overline(ui, "Aplikace");
            });
            ui.add_space(2.0);
            if widgets::nav_item(
                ui,
                Page::Settings.icon(),
                Page::Settings.title(),
                current == Page::Settings,
                None,
            )
            .clicked()
            {
                clicked = Some(Page::Settings);
            }

            // Patička
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(format!("Verze {}", env!("CARGO_PKG_VERSION")))
                            .font(theme::regular(11.5))
                            .color(theme::TEXT_MUTED),
                    );
                });
            });
        });

    clicked
}

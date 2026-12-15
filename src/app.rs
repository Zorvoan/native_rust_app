//! Hlavní struktura aplikace a implementace `eframe::App`.

use eframe::egui::{self, Margin, RichText, TextureHandle};

use crate::{
    state::{self, SharedState},
    theme,
    ui::{Page, sidebar},
};

pub struct LepikApp {
    shared: SharedState,
    page: Page,
    logo: Option<TextureHandle>,
}

impl LepikApp {
    pub fn new(cc: &eframe::CreationContext<'_>, shared: SharedState) -> Self {
        theme::install(&cc.egui_ctx);
        let logo = load_logo(&cc.egui_ctx);
        Self {
            shared,
            page: Page::default(),
            logo,
        }
    }
}

/// Načte logo (PNG z assets) jako texturu.
fn load_logo(ctx: &egui::Context) -> Option<TextureHandle> {
    let image = image::load_from_memory(crate::ICON_PNG).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture("lepik-logo", color, egui::TextureOptions::LINEAR))
}

impl eframe::App for LepikApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let stats = state::lock(&self.shared).notes.stats();
        let counts = sidebar::SidebarCounts {
            all: stats.total,
            favorites: stats.favorites,
            archived: stats.archived,
        };
        if let Some(page) = sidebar::show(ui, self.logo.as_ref(), self.page, counts) {
            self.page = page;
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::BACKGROUND)
                    .inner_margin(Margin::symmetric(32, 28)),
            )
            .show(ui, |ui| {
                ui.label(
                    RichText::new(self.page.title())
                        .font(theme::bold(28.0))
                        .color(theme::TEXT),
                );
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        state::lock(&self.shared).save_now();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(theme::BACKGROUND).to_array()
    }
}

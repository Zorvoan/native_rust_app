//! Hlavní struktura aplikace a implementace `eframe::App`.

use eframe::egui::{self, Margin, RichText, TextureHandle};
use egui_phosphor::regular as icons;
use uuid::Uuid;

use std::sync::Arc;

use crate::{
    models::{Note, NoteQuery, Scope},
    platform::window_manager::NoteWindows,
    state::{self, Notice, NoticeKind, SharedState},
    theme,
    ui::{Action, Page, dashboard, sidebar, toasts::Toasts, widgets},
};

pub struct LepikApp {
    shared: SharedState,
    page: Page,
    logo: Option<TextureHandle>,
    toasts: Toasts,
    /// Lísteček čekající na potvrzení smazání.
    pending_delete: Option<Uuid>,
    /// Samostatná okna lístečků na ploše.
    windows: NoteWindows,
}

impl LepikApp {
    pub fn new(cc: &eframe::CreationContext<'_>, shared: SharedState) -> Self {
        theme::install(&cc.egui_ctx);
        let logo = load_logo(&cc.egui_ctx);
        let icon = eframe::icon_data::from_png_bytes(crate::ICON_PNG)
            .ok()
            .map(Arc::new);
        Self {
            windows: NoteWindows::new(shared.clone(), icon),
            shared,
            page: Page::default(),
            logo,
            toasts: Toasts::default(),
            pending_delete: None,
        }
    }

    fn apply(&mut self, ctx: &egui::Context, action: Action) {
        let mut state = state::lock(&self.shared);
        match action {
            Action::NewNote => {
                let id = state.create_note();
                drop(state);
                self.toasts.success("Nový lísteček je na ploše.");
                tracing::debug!("Nový lísteček {id}");
            }
            Action::Open(id) => {
                drop(state);
                if self.windows.is_open(id) {
                    self.windows.focus(ctx, id);
                } else {
                    state::lock(&self.shared).update_note(id, |n| n.is_visible = true);
                }
            }
            Action::Hide(id) => {
                state.update_note(id, |n| n.is_visible = false);
            }
            Action::ToggleFavorite(id) => {
                state.update_note(id, |n| n.is_favorite = !n.is_favorite);
            }
            Action::ToggleCompleted(id) => {
                state.update_note(id, |n| n.set_completed(!n.is_completed));
            }
            Action::SetArchived(id, archived) => {
                state.update_note(id, |n| n.set_archived(archived));
                drop(state);
                self.toasts.info(if archived {
                    "Lísteček byl archivován."
                } else {
                    "Lísteček byl obnoven z archivu."
                });
            }
            Action::RequestDelete(id) => self.pending_delete = Some(id),
            Action::ConfirmDelete(id) => {
                self.pending_delete = None;
                if let Some(note) = state.delete_note(id) {
                    drop(state);
                    self.toasts.push(Notice {
                        kind: NoticeKind::Info,
                        text: format!("Lísteček „{}“ byl smazán.", note.display_title()),
                        undo: Some(note),
                    });
                }
            }
            Action::Undo(note) => {
                state.restore_note(*note);
                drop(state);
                self.toasts.success("Lísteček byl obnoven.");
            }
            Action::ShowAll => {
                let n = state.notes.show_all();
                state.mark_notes_dirty();
                drop(state);
                self.toasts.info(match n {
                    0 => "Všechny lístečky už jsou na ploše.".to_owned(),
                    n => format!("Zobrazeno lístečků: {n}"),
                });
            }
            Action::HideAll => {
                let n = state.notes.hide_all();
                state.mark_notes_dirty();
                drop(state);
                self.toasts.info(format!("Skryto lístečků: {n}"));
            }
            Action::Navigate(page) => self.page = page,
        }
        ctx.request_repaint();
    }

    fn delete_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let Some(id) = self.pending_delete else {
            return;
        };
        let title = state::lock(&self.shared)
            .notes
            .get(id)
            .map(|n| n.display_title().to_owned());
        let Some(title) = title else {
            self.pending_delete = None;
            return;
        };

        let modal = egui::Modal::new(egui::Id::unique("lepik-delete-modal"))
            .frame(
                egui::Frame::new()
                    .fill(theme::SURFACE)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER))
                    .corner_radius(egui::CornerRadius::same(theme::RADIUS_LG))
                    .shadow(theme::soft_shadow())
                    .inner_margin(Margin::same(24)),
            )
            .show(ctx, |ui| {
                ui.set_width(380.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(icons::TRASH)
                            .font(theme::regular(26.0))
                            .color(theme::DANGER),
                    );
                    ui.label(
                        RichText::new("Smazat lísteček?")
                            .font(theme::semibold(19.0))
                            .color(theme::TEXT),
                    );
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Lísteček „{title}“ bude trvale odstraněn. Pokud ho chcete jen schovat, použijte raději archiv."
                    ))
                    .font(theme::regular(14.0))
                    .color(theme::TEXT_SECONDARY),
                );
                ui.add_space(18.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::danger_button(ui, icons::TRASH, "Smazat").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Enter))
                    {
                        actions.push(Action::ConfirmDelete(id));
                    }
                    if widgets::ghost_button(ui, "", "Zrušit").clicked() {
                        self.pending_delete = None;
                    }
                });
            });
        if modal.should_close() {
            self.pending_delete = None;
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
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut state = state::lock(&self.shared);
        for notice in state.take_notices() {
            self.toasts.push(notice);
        }
        state.save_if_due(std::time::Instant::now());
        if state.is_dirty() {
            ctx.request_repaint_after(state::SAVE_DELAY);
        }

        // Okna lístečků otevírá/zavírá průchod UI hlavního okna. Když je hlavní
        // okno skryté, eframe volá jen `logic` – proto si o průchod UI řekneme.
        let wanted: std::collections::HashSet<Uuid> =
            state.notes.desktop_ids().into_iter().collect();
        drop(state);
        if wanted != self.windows.open_ids() {
            ctx.send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::RequestPaintWhileHidden,
            );
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut actions = Vec::new();

        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            actions.push(Action::NewNote);
        }

        // Data pro vykreslení si zkopírujeme, aby zámek nebyl držen během UI.
        let (stats, notes): (_, Vec<Note>) = {
            let state = state::lock(&self.shared);
            let stats = state.notes.stats();
            let notes = match self.page {
                Page::Overview => state.notes.recent(8).into_iter().cloned().collect(),
                Page::AllNotes | Page::Favorites | Page::Archived => {
                    let scope = match self.page {
                        Page::Favorites => Scope::Favorites,
                        Page::Archived => Scope::Archived,
                        _ => Scope::All,
                    };
                    state
                        .notes
                        .query(&NoteQuery {
                            scope,
                            ..Default::default()
                        })
                        .into_iter()
                        .cloned()
                        .collect()
                }
                Page::Settings => Vec::new(),
            };
            (stats, notes)
        };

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
                    .inner_margin(Margin {
                        left: 32,
                        right: 32,
                        top: 28,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                dashboard::header(ui, self.page, &mut actions);
                ui.add_space(22.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(4.0);
                        // Místo pro plovoucí scrollbar vpravo.
                        ui.set_max_width(ui.available_width() - 12.0);
                        match self.page {
                            Page::Overview => {
                                dashboard::overview(ui, &notes, &stats, &mut actions);
                            }
                            Page::AllNotes | Page::Favorites | Page::Archived => {
                                dashboard::note_list(ui, self.page, &notes, false, &mut actions);
                            }
                            Page::Settings => {
                                ui.label(
                                    RichText::new("Nastavení bude brzy k dispozici.")
                                        .color(theme::TEXT_SECONDARY),
                                );
                            }
                        }
                        ui.add_space(28.0);
                    });
            });

        self.windows.show(&ctx);
        self.delete_dialog(&ctx, &mut actions);
        self.toasts.show(&ctx, &mut actions);

        for action in actions {
            self.apply(&ctx, action);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        state::lock(&self.shared).save_now();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(theme::BACKGROUND).to_array()
    }
}

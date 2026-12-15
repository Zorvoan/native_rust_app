//! Hlavní struktura aplikace a implementace `eframe::App`.

use eframe::egui::{self, Margin, RichText, TextureHandle};
use egui_phosphor::regular as icons;
use uuid::Uuid;

use std::{collections::HashSet, sync::Arc, time::Instant};

#[cfg(windows)]
use crate::platform::tray::{Tray, TrayCommand};
use crate::{
    models::{Note, NoteQuery, Scope, WindowGeometry},
    platform::{
        autostart,
        window_manager::{self, NoteWindows},
    },
    state::{self, Notice, NoticeKind, SharedState},
    theme,
    ui::{
        Action, Page,
        dashboard::{self, Filters},
        settings as settings_ui, sidebar,
        toasts::Toasts,
        widgets,
    },
};

pub struct LepikApp {
    shared: SharedState,
    page: Page,
    /// Stránka a čas jejího zobrazení — pro jemný fade při přepnutí.
    page_fade: (Page, f64),
    logo: Option<TextureHandle>,
    toasts: Toasts,
    /// Lísteček čekající na potvrzení smazání.
    pending_delete: Option<Uuid>,
    /// Vyhledávání, filtr barvy a řazení.
    filters: Filters,
    /// Samostatná okna lístečků na ploše.
    windows: NoteWindows,
    /// Ikona v oznamovací oblasti (jen Windows).
    #[cfg(windows)]
    tray: Option<Tray>,
    /// Je hlavní okno zobrazené? (Lístečky zůstávají na ploše vždy.)
    main_visible: bool,
    /// Kolik prvních průchodů ještě vynutit skrytí hlavního okna (start do tray).
    hide_on_start: u8,
    /// Uživatel zvolil "Ukončit" – zavření okna už nepřesměrujeme do tray.
    quitting: bool,
}

/// Volby spuštění z příkazové řádky / nastavení.
#[derive(Debug, Clone, Copy, Default)]
pub struct LaunchOptions {
    /// Spustit se skrytým hlavním oknem (jen lístečky + ikona v tray).
    pub start_hidden: bool,
}

impl LepikApp {
    /// Průhlednost obsahu stránky (0 → 1) krátce po jejím přepnutí.
    fn page_fade(&mut self, ctx: &egui::Context) -> f32 {
        const DURATION: f64 = 0.16;
        let now = ctx.input(|i| i.time);
        if self.page_fade.0 != self.page {
            self.page_fade = (self.page, now);
        }
        let t = ((now - self.page_fade.1) / DURATION).clamp(0.0, 1.0) as f32;
        if t < 1.0 {
            ctx.request_repaint();
        }
        // ease-out
        1.0 - (1.0 - t).powi(3)
    }

    pub fn new(
        cc: &eframe::CreationContext<'_>,
        shared: SharedState,
        launch: LaunchOptions,
    ) -> Self {
        let ctx = &cc.egui_ctx;
        theme::install(ctx);
        // Tmavý systémový titulek hlavního okna (Windows 10/11).
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
        let logo = load_logo(ctx);
        let icon = eframe::icon_data::from_png_bytes(crate::ICON_PNG)
            .ok()
            .map(Arc::new);

        #[cfg(windows)]
        let tray = match Tray::new(ctx, crate::ICON_PNG) {
            Ok(tray) => Some(tray),
            Err(e) => {
                tracing::error!("Nelze vytvořit ikonu v oznamovací oblasti: {e}");
                state::lock(&shared).notify(Notice::new(
                    NoticeKind::Warning,
                    "Ikonu v oznamovací oblasti se nepodařilo vytvořit.",
                ));
                None
            }
        };

        sync_autostart(&shared);

        let mut app = Self {
            windows: NoteWindows::new(shared.clone(), icon),
            shared,
            page: Page::default(),
            page_fade: (Page::default(), f64::NEG_INFINITY),
            logo,
            toasts: Toasts::default(),
            pending_delete: None,
            filters: Filters::default(),
            #[cfg(windows)]
            tray,
            main_visible: true,
            hide_on_start: 0,
            quitting: false,
        };
        // Bez ikony v tray by nebylo jak hlavní okno znovu otevřít.
        if launch.start_hidden && app.has_tray() {
            app.hide_on_start = 3;
            app.main_visible = false;
        }
        app
    }

    /// Je k dispozici ikona v oznamovací oblasti?
    pub fn has_tray(&self) -> bool {
        #[cfg(windows)]
        {
            self.tray.is_some()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    fn show_main_window(&mut self, ctx: &egui::Context) {
        self.main_visible = true;
        self.hide_on_start = 0;
        let root = egui::ViewportId::ROOT;
        ctx.send_viewport_cmd_to(root, egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd_to(root, egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(root, egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn hide_main_window(&mut self, ctx: &egui::Context) {
        self.remember_main_geometry(ctx);
        self.main_visible = false;
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            egui::ViewportCommand::Visible(false),
        );
    }

    /// Zapamatuje si polohu a velikost hlavního okna pro příští spuštění.
    fn remember_main_geometry(&self, ctx: &egui::Context) {
        let info = ctx.input(|i| i.viewport().clone());
        if info.minimized == Some(true) || info.visible() == Some(false) {
            return;
        }
        let (Some(outer), Some(inner)) = (info.outer_rect, info.inner_rect) else {
            return;
        };
        let geometry = WindowGeometry {
            x: outer.min.x,
            y: outer.min.y,
            width: inner.width(),
            height: inner.height(),
        };
        if geometry.is_valid() {
            let mut state = state::lock(&self.shared);
            if state.settings.main_window != Some(geometry) {
                state.settings.main_window = Some(geometry);
                state.mark_settings_dirty();
            }
        }
    }

    /// Ukončí celou aplikaci (uloží data a zavře hlavní okno).
    #[cfg_attr(not(windows), allow(dead_code))]
    fn quit(&mut self, ctx: &egui::Context) {
        tracing::info!("Ukončuji aplikaci");
        self.quitting = true;
        self.remember_main_geometry(ctx);
        state::lock(&self.shared).save_now();
        ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
    }

    #[cfg(windows)]
    fn handle_tray(&mut self, ctx: &egui::Context) {
        let commands = self.tray.as_ref().map(Tray::poll).unwrap_or_default();
        for command in commands {
            tracing::debug!("Tray: {command:?}");
            match command {
                TrayCommand::ToggleMain => {
                    if self.main_visible {
                        self.hide_main_window(ctx);
                    } else {
                        self.show_main_window(ctx);
                    }
                }
                TrayCommand::ShowMain => self.show_main_window(ctx),
                TrayCommand::NewNote => {
                    state::lock(&self.shared).create_note();
                }
                TrayCommand::ShowAllNotes => {
                    let mut state = state::lock(&self.shared);
                    state.notes.show_all();
                    state.mark_notes_dirty();
                }
                TrayCommand::HideAllNotes => {
                    let mut state = state::lock(&self.shared);
                    state.notes.hide_all();
                    state.mark_notes_dirty();
                }
                TrayCommand::Quit => self.quit(ctx),
            }
        }
    }

    /// Zavření hlavního okna: s ikonou v tray jen schová okno, jinak ukončí aplikaci.
    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) || self.quitting {
            return;
        }
        let close_to_tray = state::lock(&self.shared).settings.close_to_tray;
        if close_to_tray && self.has_tray() {
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::CancelClose);
            self.hide_main_window(ctx);
            tracing::debug!("Hlavní okno schováno do oznamovací oblasti");
        } else {
            self.quitting = true;
            self.remember_main_geometry(ctx);
            state::lock(&self.shared).save_now();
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
            Action::ArrangeNotes => {
                let moved = state.notes.arrange_on_screen();
                state.mark_notes_dirty();
                drop(state);
                // Otevřená okna přesuneme hned (builder okna se po otevření nemění).
                for (id, x, y) in &moved {
                    ctx.send_viewport_cmd_to(
                        window_manager::viewport_id(*id),
                        egui::ViewportCommand::OuterPosition(egui::pos2(*x, *y)),
                    );
                }
                self.toasts
                    .info(format!("Srovnáno lístečků na obrazovce: {}", moved.len()));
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

/// Stav automatického spuštění čteme ze systému (registr / XDG autostart).
fn sync_autostart(shared: &SharedState) {
    let enabled = autostart::is_enabled();
    let mut state = state::lock(shared);
    if state.settings.launch_at_startup != enabled {
        state.settings.launch_at_startup = enabled;
        state.mark_settings_dirty();
    }
    if enabled {
        autostart::repair_if_moved();
    }
}

/// Vykreslí stránku nastavení a provede změny, které vyžadují systém.
fn settings_page(
    ui: &mut egui::Ui,
    shared: &SharedState,
    toasts: &mut Toasts,
    has_tray: bool,
    actions: &mut Vec<Action>,
) {
    let (mut settings, data_dir) = {
        let state = state::lock(shared);
        (
            state.settings.clone(),
            state.storage().map(|s| s.dir().to_path_buf()),
        )
    };
    let env = settings_ui::Environment {
        data_dir: data_dir.as_deref(),
        has_tray,
        autostart_supported: autostart::is_supported(),
    };
    let out = settings_ui::show(ui, &mut settings, &env, actions);

    let mut changed = out.changed;
    if let Some(enabled) = out.autostart {
        match autostart::set_enabled(enabled) {
            Ok(()) => {
                settings.launch_at_startup = enabled;
                changed = true;
                toasts.success(if enabled {
                    "Lepík se bude spouštět automaticky."
                } else {
                    "Automatické spouštění bylo vypnuto."
                });
            }
            Err(e) => toasts.push(Notice::new(
                NoticeKind::Error,
                format!("Automatické spuštění nelze změnit: {e}"),
            )),
        }
    }
    if changed {
        let mut state = state::lock(shared);
        state.settings = settings;
        state.mark_settings_dirty();
    }
    if out.open_data_dir
        && let Some(dir) = &data_dir
        && let Err(e) = settings_ui::open_folder(dir)
    {
        toasts.push(Notice::new(
            NoticeKind::Error,
            format!("Složku nelze otevřít: {e}"),
        ));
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
        #[cfg(windows)]
        self.handle_tray(ctx);
        self.handle_close_request(ctx);

        if self.hide_on_start > 0 {
            self.hide_on_start -= 1;
            ctx.send_viewport_cmd_to(
                egui::ViewportId::ROOT,
                egui::ViewportCommand::Visible(false),
            );
        }

        let mut state = state::lock(&self.shared);
        for notice in state.take_notices() {
            self.toasts.push(notice);
        }
        state.save_if_due(Instant::now());
        if state.is_dirty() {
            ctx.request_repaint_after(state::SAVE_DELAY);
        }

        // Okna lístečků otevírá/zavírá průchod UI hlavního okna. Když je hlavní
        // okno skryté, eframe volá jen `logic` – proto si o průchod UI řekneme.
        let wanted: HashSet<Uuid> = state.notes.desktop_ids().into_iter().collect();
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
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            if self.page == Page::Settings {
                self.page = Page::AllNotes;
            }
            ctx.memory_mut(|m| m.request_focus(dashboard::search_id()));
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
                            text: self.filters.search.clone(),
                            color: self.filters.color,
                            sort: self.filters.sort,
                        })
                        .into_iter()
                        .cloned()
                        .collect()
                }
                Page::Settings => Vec::new(),
            };
            (stats, notes)
        };

        let has_tray = self.has_tray();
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
                dashboard::header(ui, self.page, &mut self.filters, &mut actions);
                if matches!(self.page, Page::AllNotes | Page::Favorites | Page::Archived) {
                    ui.add_space(18.0);
                    dashboard::toolbar(ui, &mut self.filters, notes.len());
                }
                ui.add_space(22.0);
                let fade = self.page_fade(&ctx);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_opacity(fade);
                        ui.add_space(4.0 + (1.0 - fade) * 8.0);
                        // Místo pro plovoucí scrollbar vpravo.
                        ui.set_max_width(ui.available_width() - 12.0);
                        match self.page {
                            Page::Overview => {
                                dashboard::overview(ui, &notes, &stats, &mut actions);
                            }
                            Page::AllNotes | Page::Favorites | Page::Archived => {
                                dashboard::note_list(
                                    ui,
                                    self.page,
                                    &notes,
                                    self.filters.is_active(),
                                    &mut actions,
                                );
                            }
                            Page::Settings => {
                                settings_page(
                                    ui,
                                    &self.shared,
                                    &mut self.toasts,
                                    has_tray,
                                    &mut actions,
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
        tracing::info!("Data uložena, nashledanou");
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(theme::BACKGROUND).to_array()
    }
}

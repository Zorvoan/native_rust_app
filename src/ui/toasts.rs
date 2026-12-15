//! Krátké notifikace ("toasty") v pravém dolním rohu hlavního okna.

use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Align2, CornerRadius, Id, Layout, Margin, RichText, Stroke, vec2};
use egui_phosphor::regular as icons;

use super::{Action, widgets};
use crate::{
    state::{Notice, NoticeKind},
    theme,
};

const LIFETIME: Duration = Duration::from_secs(4);
const LIFETIME_WITH_UNDO: Duration = Duration::from_secs(7);
const FADE: f32 = 0.25;

struct Toast {
    id: u64,
    notice: Notice,
    created: Instant,
}

impl Toast {
    fn lifetime(&self) -> Duration {
        if self.notice.undo.is_some() {
            LIFETIME_WITH_UNDO
        } else if self.notice.kind == NoticeKind::Error || self.notice.kind == NoticeKind::Warning {
            LIFETIME * 3
        } else {
            LIFETIME
        }
    }
}

#[derive(Default)]
pub struct Toasts {
    items: Vec<Toast>,
    next_id: u64,
}

impl Toasts {
    pub fn push(&mut self, notice: Notice) {
        self.next_id += 1;
        self.items.push(Toast {
            id: self.next_id,
            notice,
            created: Instant::now(),
        });
        // Nezahlcujeme obrazovku.
        if self.items.len() > 4 {
            self.items.remove(0);
        }
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.push(Notice::new(NoticeKind::Info, text));
    }

    pub fn success(&mut self, text: impl Into<String>) {
        self.push(Notice::new(NoticeKind::Success, text));
    }

    pub fn show(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let now = Instant::now();
        self.items
            .retain(|t| now.duration_since(t.created) < t.lifetime());
        if self.items.is_empty() {
            return;
        }

        let mut dismissed = Vec::new();
        egui::Area::new(Id::unique("lepik-toasts"))
            .anchor(Align2::RIGHT_BOTTOM, vec2(-24.0, -24.0))
            .order(egui::Order::Foreground)
            .interactable(true)
            .show(ctx, |ui| {
                ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                    for toast in self.items.iter().rev() {
                        let age = now.duration_since(toast.created).as_secs_f32();
                        let remaining = toast.lifetime().as_secs_f32() - age;
                        let alpha = (age / FADE).min(remaining / FADE).clamp(0.0, 1.0);
                        ui.set_opacity(alpha);
                        if show_toast(ui, toast, actions) {
                            dismissed.push(toast.id);
                        }
                        ui.add_space(8.0);
                    }
                });
            });
        self.items.retain(|t| !dismissed.contains(&t.id));
        ctx.request_repaint_after(Duration::from_millis(50));
    }
}

/// Vrací `true`, pokud má být toast zavřen.
fn show_toast(ui: &mut egui::Ui, toast: &Toast, actions: &mut Vec<Action>) -> bool {
    let (icon, color) = match toast.notice.kind {
        NoticeKind::Info => (icons::INFO, theme::ACCENT_HOVER),
        NoticeKind::Success => (icons::CHECK_CIRCLE, theme::SUCCESS),
        NoticeKind::Warning => (icons::INFO, theme::WARNING),
        NoticeKind::Error => (icons::INFO, theme::DANGER),
    };
    let mut close = false;
    egui::Frame::new()
        .fill(theme::SURFACE)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(theme::RADIUS_MD))
        .shadow(theme::soft_shadow())
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_max_width(380.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon).font(theme::regular(18.0)).color(color));
                ui.add(
                    egui::Label::new(
                        RichText::new(&toast.notice.text)
                            .font(theme::regular(13.5))
                            .color(theme::TEXT),
                    )
                    .wrap(),
                );
                if let Some(note) = &toast.notice.undo {
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Vrátit zpět")
                                    .font(theme::semibold(13.0))
                                    .color(theme::ACCENT_HOVER),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        actions.push(Action::Undo(Box::new(note.clone())));
                        close = true;
                    }
                }
                if widgets::icon_button(
                    ui,
                    icons::X,
                    "Zavřít",
                    theme::TEXT_SECONDARY,
                    theme::SURFACE_HOVER,
                    24.0,
                )
                .clicked()
                {
                    close = true;
                }
            });
        });
    close
}

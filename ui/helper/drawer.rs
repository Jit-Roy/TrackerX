use eframe::egui::{self, Color32, CursorIcon, Frame, Margin, Pos2, Sense, Stroke, Ui, Vec2};

use crate::core::theme::{SIDEBAR_BOTTOM, SIDEBAR_TOP, TEXT_PRIMARY, pt_to_px};
use super::icons::paint_vertical_gradient;

pub struct SlideOutDrawer {
    pub title: String,
    pub drawer_width: f32,
    pub is_open: bool,
    current_width: f32,
    anim_start_width: f32,
    anim_target_width: f32,
    anim_start_time: Option<f64>,
    pub just_closed: bool,
}

impl SlideOutDrawer {
    pub fn new(title: impl Into<String>, width: f32) -> Self {
        Self {
            title: title.into(),
            drawer_width: width,
            is_open: false,
            current_width: 0.0,
            anim_start_width: 0.0,
            anim_target_width: 0.0,
            anim_start_time: None,
            just_closed: false,
        }
    }

    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    pub fn open_drawer(&mut self, ctx: &egui::Context) {
        if self.is_open {
            return;
        }
        self.is_open = true;
        self.anim_start_width = self.current_width;
        self.anim_target_width = self.drawer_width;
        self.anim_start_time = Some(ctx.input(|i| i.time));
        ctx.request_repaint();
    }

    pub fn close_drawer(&mut self, ctx: &egui::Context) {
        if !self.is_open {
            return;
        }
        self.is_open = false;
        self.anim_start_width = self.current_width;
        self.anim_target_width = 0.0;
        self.anim_start_time = Some(ctx.input(|i| i.time));
        ctx.request_repaint();
    }

    pub fn is_visible(&self) -> bool {
        self.is_open || self.current_width > 0.5
    }

    pub fn progress(&self) -> f32 {
        if self.drawer_width <= 0.0 {
            0.0
        } else {
            (self.current_width / self.drawer_width).clamp(0.0, 1.0)
        }
    }

    /// Snap animation immediately (useful for deterministic screenshot capture).
    pub fn snap_open(&mut self) {
        self.is_open = true;
        self.current_width = self.drawer_width;
        self.anim_target_width = self.drawer_width;
        self.anim_start_time = None;
    }

    pub fn snap_closed(&mut self) {
        self.is_open = false;
        self.current_width = 0.0;
        self.anim_target_width = 0.0;
        self.anim_start_time = None;
    }

    pub fn update_animation(&mut self, ctx: &egui::Context) {
        self.just_closed = false;
        if let Some(t0) = self.anim_start_time {
            let now = ctx.input(|i| i.time);
            let elapsed = (now - t0).max(0.0) as f32;
            let duration = 0.25_f32;
            if elapsed >= duration {
                self.current_width = self.anim_target_width;
                self.anim_start_time = None;
                if !self.is_open {
                    self.just_closed = true;
                }
            } else {
                let p = elapsed / duration;
                let eased = 1.0 - (1.0 - p).powi(3); // OutCubic
                self.current_width =
                    self.anim_start_width + (self.anim_target_width - self.anim_start_width) * eased;
                ctx.request_repaint();
            }
        }
    }

    /// Render the drawer panel on the right inside the current parent `ui`.
    pub fn show<R>(
        &mut self,
        ui: &mut Ui,
        id_salt: &str,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        self.update_animation(ui.ctx());
        let width = self.current_width;
        if width <= 0.5 {
            return None;
        }

        let mut close_clicked = false;
        let mut inner_ret = None;

        egui::Panel::right(id_salt)
            .exact_size(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let full_rect = ui.max_rect();
                paint_vertical_gradient(ui.painter(), full_rect, SIDEBAR_TOP, SIDEBAR_BOTTOM);
                // 1px left border rgba(255,255,255,0.055)
                ui.painter().line_segment(
                    [full_rect.left_top(), full_rect.left_bottom()],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14)),
                );

                // Clip contents inside drawer rect during animation, laid out at full drawer_width
                ui.set_clip_rect(full_rect);

                ui.allocate_ui_with_layout(
                    Vec2::new(self.drawer_width, full_rect.height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        // Header (60px height, 24px horizontal margins)
                        let (hdr_rect, _) = ui.allocate_exact_size(
                            Vec2::new(self.drawer_width, 60.0),
                            Sense::hover(),
                        );
                        ui.painter().text(
                            Pos2::new(hdr_rect.left() + 24.0, hdr_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            &self.title,
                            egui::FontId::new(pt_to_px(14.0), egui::FontFamily::Name("semibold".into())),
                            TEXT_PRIMARY,
                        );

                        // Close button 32x32 at right - 24
                        let btn_rect = egui::Rect::from_center_size(
                            Pos2::new(hdr_rect.right() - 24.0 - 16.0, hdr_rect.center().y),
                            Vec2::splat(32.0),
                        );
                        let resp = ui.interact(btn_rect, ui.scope_id().with("close_btn"), Sense::click());
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().circle_filled(
                                btn_rect.center(),
                                16.0,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                            );
                        }
                        // X glyph (6,6 -> 18,18 scaled in 24x24 centered in 32x32)
                        let c = btn_rect.center();
                        let stroke = Stroke::new(2.0, Color32::from_rgb(0xa0, 0xa0, 0xa5));
                        ui.painter().line_segment(
                            [Pos2::new(c.x - 5.0, c.y - 5.0), Pos2::new(c.x + 5.0, c.y + 5.0)],
                            stroke,
                        );
                        ui.painter().line_segment(
                            [Pos2::new(c.x + 5.0, c.y - 5.0), Pos2::new(c.x - 5.0, c.y + 5.0)],
                            stroke,
                        );
                        if resp.clicked() {
                            close_clicked = true;
                        }

                        // Content area: margins (24, 16, 24, 24), spacing 16
                        Frame::NONE
                            .inner_margin(Margin {
                                left: 24,
                                right: 24,
                                top: 16,
                                bottom: 24,
                            })
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(0.0, 16.0);
                                inner_ret = Some(add_contents(ui));
                            });
                    },
                );
            });

        if close_clicked {
            self.close_drawer(ui.ctx());
        }

        inner_ret
    }
}

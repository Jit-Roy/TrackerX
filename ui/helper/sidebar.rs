use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Frame, Pos2, Rect, Sense, Stroke, TextureHandle, Ui,
    Vec2,
};

use crate::core::theme::{SIDEBAR_BOTTOM, SIDEBAR_TOP};
use super::icons::{load_svg_texture, paint_vertical_gradient};

pub const _ICON_SUN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <circle cx="10" cy="10" r="3.4" stroke="white" stroke-width="1.55"/>
  <line x1="10" y1="1.8" x2="10" y2="3.8"  stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="10" y1="16.2" x2="10" y2="18.2" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="1.8" y1="10" x2="3.8"  y2="10"  stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="16.2" y1="10" x2="18.2" y2="10" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="4.05" y1="4.05" x2="5.47" y2="5.47" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="14.53" y1="14.53" x2="15.95" y2="15.95" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="15.95" y1="4.05" x2="14.53" y2="5.47" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="5.47" y1="14.53" x2="4.05" y2="15.95" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
</svg>"#;

pub const _ICON_HABITS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <path d="M16.5 10A6.5 6.5 0 1 1 10 3.5" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <polyline points="10,1 10,5 14,5" stroke="white" stroke-width="1.55"
            stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const _ICON_CALENDAR: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <rect x="2.5" y="4.5" width="15" height="13" rx="2.5"
        stroke="white" stroke-width="1.55"/>
  <line x1="2.5" y1="9"   x2="17.5" y2="9"   stroke="white" stroke-width="1.55"/>
  <line x1="7"   y1="2.2" x2="7"    y2="5.5"  stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <line x1="13"  y1="2.2" x2="13"   y2="5.5"  stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <circle cx="7"  cy="12.5" r="1.0" fill="white"/>
  <circle cx="10" cy="12.5" r="1.0" fill="white"/>
  <circle cx="13" cy="12.5" r="1.0" fill="white"/>
  <circle cx="7"  cy="15.5" r="1.0" fill="white"/>
  <circle cx="10" cy="15.5" r="1.0" fill="white"/>
</svg>"#;

pub const _ICON_PROJECTS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <path d="M4 7.5H16" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
  <rect x="3" y="7.5" width="14" height="9" rx="2" stroke="white" stroke-width="1.55"/>
  <path d="M7 7.5V5.5H13V7.5" stroke="white" stroke-width="1.55" stroke-linecap="round"/>
</svg>"#;

pub const _ICON_JOURNAL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <rect x="4" y="3" width="12" height="14" rx="2" stroke="white" stroke-width="1.55"/>
  <line x1="6" y1="7" x2="14" y2="7" stroke="white" stroke-width="1.4" stroke-linecap="round"/>
  <line x1="6" y1="10" x2="14" y2="10" stroke="white" stroke-width="1.4" stroke-linecap="round"/>
  <line x1="6" y1="13" x2="14" y2="13" stroke="white" stroke-width="1.4" stroke-linecap="round"/>
</svg>"#;

pub const _ICON_NOTES: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <rect x="3" y="3" width="11" height="14" rx="2" stroke="white" stroke-width="1.5"/>
  <line x1="5.5" y1="7"  x2="11.5" y2="7"  stroke="white" stroke-width="1.3" stroke-linecap="round"/>
  <line x1="5.5" y1="10" x2="11.5" y2="10" stroke="white" stroke-width="1.3" stroke-linecap="round"/>
  <line x1="5.5" y1="13" x2="9"    y2="13" stroke="white" stroke-width="1.3" stroke-linecap="round"/>
  <path d="M13.5 12.5 L16.5 9.5 L17.5 10.5 L14.5 13.5 Z" fill="white" opacity="0.9"/>
  <line x1="13.5" y1="12.5" x2="13" y2="14.5" stroke="white" stroke-width="1.2" stroke-linecap="round"/>
  <line x1="13" y1="14.5" x2="15" y2="14" stroke="white" stroke-width="1.2" stroke-linecap="round"/>
</svg>"#;

pub const _ICON_CHEVRONS_LEFT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <path d="M12 5.5L8 10L12 14.5" stroke="white" stroke-width="1.6"
        stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M16 5.5L12 10L16 14.5" stroke="white" stroke-width="1.6"
        stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const _ICON_CHEVRONS_RIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none">
  <path d="M8 5.5L12 10L8 14.5" stroke="white" stroke-width="1.6"
        stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M4 5.5L8 10L4 14.5" stroke="white" stroke-width="1.6"
        stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

pub const NAV_ITEMS: [(&[u8], &str); 6] = [
    (_ICON_SUN, "Recent"),
    (_ICON_HABITS, "Habits"),
    (_ICON_CALENDAR, "Planner"),
    (_ICON_JOURNAL, "Diary"),
    (_ICON_NOTES, "Notes"),
    (_ICON_PROJECTS, "Projects"),
];

pub struct Sidebar {
    pub collapsed: bool,
    pub current_row: usize,
    current_width: f32,
    anim_start_width: f32,
    anim_target_width: f32,
    anim_start_time: Option<f64>,
    nav_textures: Vec<Option<TextureHandle>>,
    chev_left_tex: Option<TextureHandle>,
    chev_right_tex: Option<TextureHandle>,
}

impl Sidebar {
    pub const EXPANDED_W: f32 = 220.0;
    pub const COLLAPSED_W: f32 = 64.0;

    pub fn new() -> Self {
        Self {
            collapsed: false,
            current_row: 0,
            current_width: Self::EXPANDED_W,
            anim_start_width: Self::EXPANDED_W,
            anim_target_width: Self::EXPANDED_W,
            anim_start_time: None,
            nav_textures: Vec::new(),
            chev_left_tex: None,
            chev_right_tex: None,
        }
    }

    pub fn setup_icons(&mut self, ctx: &egui::Context) {
        if !self.nav_textures.is_empty() {
            return;
        }
        // Render at 36px for crisp HiDPI downsampling into 18x18 logical pts
        for (i, (svg, _)) in NAV_ITEMS.iter().enumerate() {
            self.nav_textures
                .push(load_svg_texture(ctx, &format!("sidebar_nav_{i}"), svg, 36));
        }
        self.chev_left_tex = load_svg_texture(ctx, "sidebar_chev_l", _ICON_CHEVRONS_LEFT, 36);
        self.chev_right_tex = load_svg_texture(ctx, "sidebar_chev_r", _ICON_CHEVRONS_RIGHT, 36);
    }

    pub fn toggle_sidebar(&mut self, ctx: &egui::Context) {
        self.collapsed = !self.collapsed;
        self.anim_start_width = self.current_width;
        self.anim_target_width = if self.collapsed {
            Self::COLLAPSED_W
        } else {
            Self::EXPANDED_W
        };
        self.anim_start_time = Some(ctx.input(|i| i.time));
        ctx.request_repaint();
    }

    pub fn snap_collapsed(&mut self, collapsed: bool) {
        self.collapsed = collapsed;
        self.current_width = if collapsed {
            Self::COLLAPSED_W
        } else {
            Self::EXPANDED_W
        };
        self.anim_target_width = self.current_width;
        self.anim_start_time = None;
    }

    fn update_animation(&mut self, ctx: &egui::Context) {
        if let Some(t0) = self.anim_start_time {
            let now = ctx.input(|i| i.time);
            let elapsed = (now - t0).max(0.0) as f32;
            let duration = 0.24_f32;
            if elapsed >= duration {
                self.current_width = self.anim_target_width;
                self.anim_start_time = None;
            } else {
                let p = elapsed / duration;
                let eased = 1.0 - (1.0 - p).powi(3);
                self.current_width =
                    self.anim_start_width + (self.anim_target_width - self.anim_start_width) * eased;
                ctx.request_repaint();
            }
        }
    }

    /// Show sidebar and return `Some(new_row)` if navigation selection changed.
    pub fn show(&mut self, ui: &mut Ui) -> Option<usize> {
        self.setup_icons(ui.ctx());
        self.update_animation(ui.ctx());

        let mut nav_changed = None;
        let width = self.current_width;

        egui::Panel::left("SideBar")
            .exact_size(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let full_rect = ui.max_rect();
                paint_vertical_gradient(ui.painter(), full_rect, SIDEBAR_TOP, SIDEBAR_BOTTOM);
                // border-right: 1px solid rgba(255, 255, 255, 0.055)
                ui.painter().line_segment(
                    [full_rect.right_top(), full_rect.right_bottom()],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14)),
                );
                ui.set_clip_rect(full_rect);

                let inner = full_rect.shrink2(Vec2::new(12.0, 20.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
                child.spacing_mut().item_spacing = Vec2::ZERO;

                // ── Header: toggle button ─────────────────────────────────────
                let hdr_h = 32.0;
                let (hdr_rect, _) = child.allocate_exact_size(
                    Vec2::new(inner.width(), hdr_h),
                    Sense::hover(),
                );
                let btn_rect = Rect::from_min_size(
                    Pos2::new(hdr_rect.right() - 32.0, hdr_rect.top()),
                    Vec2::splat(32.0),
                );
                let toggle_resp = child.interact(
                    btn_rect,
                    child.scope_id().with("sidebar_toggle"),
                    Sense::click(),
                );
                let (bg, border) = if toggle_resp.is_pointer_button_down_on() {
                    (
                        Color32::from_rgba_unmultiplied(255, 255, 255, 36),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 33),
                    )
                } else if toggle_resp.hovered() {
                    (
                        Color32::from_rgba_unmultiplied(255, 255, 255, 23),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 33),
                    )
                } else {
                    (
                        Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                    )
                };
                if toggle_resp.hovered() {
                    child.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                child.painter().rect(
                    btn_rect,
                    CornerRadius::same(8),
                    bg,
                    Stroke::new(1.0, border),
                    egui::StrokeKind::Inside,
                );
                let chev_tex = if self.collapsed {
                    self.chev_right_tex.as_ref()
                } else {
                    self.chev_left_tex.as_ref()
                };
                if let Some(tex) = chev_tex {
                    let icon_rect = Rect::from_center_size(btn_rect.center(), Vec2::splat(18.0));
                    child.painter().image(
                        tex.id(),
                        icon_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                if toggle_resp.clicked() {
                    self.toggle_sidebar(child.ctx());
                }

                child.add_space(28.0);
                // Space for section_lbl + 6px spacing in sidebar.py
                if !self.collapsed {
                    child.add_space(16.0);
                }

                // ── Nav items ────────────────────────────────────────────────
                for (i, &(_, label)) in NAV_ITEMS.iter().enumerate() {
                    let row_h = 44.0;
                    let row_margin_x = if self.collapsed { 4.0 } else { 0.0 };
                    let (row_outer, _) = child.allocate_exact_size(
                        Vec2::new(inner.width(), row_h + 4.0),
                        Sense::hover(),
                    );
                    let row_rect = Rect::from_min_max(
                        Pos2::new(row_outer.left() + row_margin_x, row_outer.top() + 2.0),
                        Pos2::new(row_outer.right() - row_margin_x, row_outer.bottom() - 2.0),
                    );
                    let resp =
                        child.interact(row_rect, child.scope_id().with(("nav_item", i)), Sense::click());
                    if resp.hovered() {
                        child.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }

                    let is_selected = self.current_row == i;
                    let (item_bg, text_alpha, icon_alpha) = if is_selected {
                        (Color32::from_rgba_unmultiplied(255, 255, 255, 26), 242, 255)
                    } else if resp.hovered() {
                        (Color32::from_rgba_unmultiplied(255, 255, 255, 14), 199, 220)
                    } else {
                        (Color32::TRANSPARENT, 97, 130)
                    };

                    if item_bg != Color32::TRANSPARENT {
                        child.painter().rect_filled(row_rect, CornerRadius::same(10), item_bg);
                    }

                    let icon_center = if self.collapsed {
                        row_rect.center()
                    } else {
                        Pos2::new(row_rect.left() + 14.0 + 9.0, row_rect.center().y)
                    };
                    if let Some(Some(tex)) = self.nav_textures.get(i) {
                        let icon_rect = Rect::from_center_size(icon_center, Vec2::splat(18.0));
                        child.painter().image(
                            tex.id(),
                            icon_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::from_rgba_unmultiplied(255, 255, 255, icon_alpha),
                        );
                    }

                    if !self.collapsed && width > 130.0 {
                        let text_pos = Pos2::new(row_rect.left() + 14.0 + 18.0 + 11.0, row_rect.center().y);
                        child.painter().text(
                            text_pos,
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::new(13.0, egui::FontFamily::Name("semibold".into())),
                            Color32::from_rgba_unmultiplied(255, 255, 255, text_alpha),
                        );
                    }

                    if resp.clicked() && self.current_row != i {
                        self.current_row = i;
                        nav_changed = Some(i);
                    }
                }

                // ── Footer pinned at bottom ──────────────────────────────────
                let footer_h = if self.collapsed { 15.0 } else { 30.0 };
                let sep_y = inner.bottom() - footer_h;
                child.painter().line_segment(
                    [Pos2::new(inner.left(), sep_y), Pos2::new(inner.right(), sep_y)],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 17)),
                );
                if !self.collapsed && width > 130.0 {
                    child.painter().text(
                        Pos2::new(inner.left() + 6.0, sep_y + 18.0),
                        egui::Align2::LEFT_CENTER,
                        "v 1",
                        egui::FontId::proportional(9.0),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 43),
                    );
                }
            });

        nav_changed
    }
}

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Margin, Pos2, Rect,
    ResizeDirection, Sense, Stroke, TextureHandle, Vec2, ViewportCommand, pos2, vec2,
};

use crate::core::services::ProductivityService;
use crate::core::theme::SIDEBAR_TOP;
use super::diary::DiaryPage;
use super::habit::HabitPage;
use super::helper::icons::{ORBIT_LOGO_SVG, load_svg_texture};
use super::helper::sidebar::Sidebar;
use super::helper::win32_utils::{
    apply_dwm_titlebar, extract_hwnd_from_window, hide_titlebar_icon, set_taskbar_icon,
};
use super::notes::NotesPage;
use super::planner::PlannerPage;
use super::project::ProjectPage;
use super::recent::TasksPage;

const TITLEBAR_HEIGHT: f32 = 32.0;
const CAPTION_BTN_W: f32 = 46.0;
const CAPTION_BUTTONS_WIDTH: f32 = CAPTION_BTN_W * 3.0;
const CLOSE_HOVER_BG: Color32 = Color32::from_rgb(0xe8, 0x11, 0x23);

#[derive(Clone, Copy)]
enum CaptionKind {
    Minimize,
    Maximize,
    Restore,
    Close,
}

fn paint_codicon_caption(
    painter: &egui::Painter,
    rect: Rect,
    kind: CaptionKind,
    hovered: bool,
    bg_under: Color32,
) {
    let icon_col = if hovered {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xcc, 0xcc, 0xcc)
    };
    let stroke = Stroke::new(1.0, icon_col);
    let cx = rect.center().x.round() + 0.5;
    let cy = rect.center().y.round() + 0.5;

    match kind {
        CaptionKind::Minimize => {
            painter.line_segment([pos2(cx - 5.0, cy), pos2(cx + 5.0, cy)], stroke);
        }
        CaptionKind::Maximize => {
            let box_rect = Rect::from_min_max(pos2(cx - 5.0, cy - 5.0), pos2(cx + 4.0, cy + 4.0));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        CaptionKind::Restore => {
            let back_rect = Rect::from_min_max(pos2(cx - 3.0, cy - 5.0), pos2(cx + 4.0, cy + 2.0));
            painter.rect_stroke(
                back_rect,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Middle,
            );
            let front_rect =
                Rect::from_min_max(pos2(cx - 5.0, cy - 3.0), pos2(cx + 2.0, cy + 4.0));
            painter.rect_filled(front_rect, CornerRadius::same(1), bg_under);
            painter.rect_stroke(
                front_rect,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        CaptionKind::Close => {
            let stroke_x = Stroke::new(1.15, icon_col);
            painter.line_segment(
                [pos2(cx - 5.0, cy - 5.0), pos2(cx + 4.0, cy + 4.0)],
                stroke_x,
            );
            painter.line_segment(
                [pos2(cx + 4.0, cy - 5.0), pos2(cx - 5.0, cy + 4.0)],
                stroke_x,
            );
        }
    }
}

pub struct MainWindow {
    pub service: ProductivityService,
    pub sidebar: Sidebar,
    pub today: TasksPage,
    pub habits: HabitPage,
    pub planner: PlannerPage,
    pub diary: DiaryPage,
    pub notes: NotesPage,
    pub projects: ProjectPage,
    win32_applied: bool,
    is_maximized_state: bool,
    titlebar_logo_tex: Option<TextureHandle>,
}

impl MainWindow {
    pub fn new(service: ProductivityService) -> Self {
        // Mirrors _wire_services
        service.bootstrap();
        service.refresh_overdue_tasks();

        let today = TasksPage::new(service.clone());
        let habits = HabitPage::new(service.clone());
        let planner = PlannerPage::new(service.clone());
        let diary = DiaryPage::new(service.clone());
        let notes = NotesPage::new(service.clone());
        let projects = ProjectPage::new(service.clone());

        let mut sidebar = Sidebar::new();
        sidebar.current_row = 0;

        Self {
            service,
            sidebar,
            today,
            habits,
            planner,
            diary,
            notes,
            projects,
            win32_applied: false,
            is_maximized_state: false,
            titlebar_logo_tex: None,
        }
    }

    pub fn set_current_tab(&mut self, index: usize) {
        let clamped = index.min(5);
        if self.sidebar.current_row == 3 && clamped != 3 {
            self.diary.flush_pending_save();
        }
        if self.sidebar.current_row == 4 && clamped != 4 {
            self.notes.flush_pending();
        }
        self.sidebar.current_row = clamped;
        match clamped {
            0 => self.today.refresh(),
            1 => self.habits.refresh(),
            2 => self.planner.on_navigated_to(),
            3 => self.diary.on_navigated_to(),
            4 => self.notes.refresh(),
            5 => self.projects.refresh(),
            _ => {}
        }
    }

    pub fn refresh_all(&mut self) {
        self.today.refresh();
        self.habits.refresh();
        self.planner.refresh();
        self.diary.refresh();
        self.notes.refresh();
        self.projects.refresh();
    }

    fn show_titlebar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.titlebar_logo_tex.is_none() {
            // Render at 32px for sharp HiDPI downsampling into 16x16 logical px.
            self.titlebar_logo_tex = load_svg_texture(&ctx, "titlebar_orbit_logo", ORBIT_LOGO_SVG, 32);
        }

        let full_w = ui.available_width();
        let (bar_rect, bar_resp) =
            ui.allocate_exact_size(Vec2::new(full_w, TITLEBAR_HEIGHT), Sense::click_and_drag());

        ui.painter().rect_filled(bar_rect, 0.0, SIDEBAR_TOP);
        ui.painter().line_segment(
            [
                pos2(bar_rect.min.x, bar_rect.max.y),
                pos2(bar_rect.max.x, bar_rect.max.y),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14)),
        );

        let close_rect = Rect::from_min_size(
            pos2(bar_rect.max.x - CAPTION_BTN_W, bar_rect.min.y),
            vec2(CAPTION_BTN_W, TITLEBAR_HEIGHT),
        );
        let max_rect = Rect::from_min_size(
            pos2(bar_rect.max.x - CAPTION_BTN_W * 2.0, bar_rect.min.y),
            vec2(CAPTION_BTN_W, TITLEBAR_HEIGHT),
        );
        let min_rect = Rect::from_min_size(
            pos2(bar_rect.max.x - CAPTION_BTN_W * 3.0, bar_rect.min.y),
            vec2(CAPTION_BTN_W, TITLEBAR_HEIGHT),
        );

        let drag_zone = Rect::from_min_max(
            pos2(bar_rect.min.x + 6.0, bar_rect.min.y + 4.0),
            pos2(min_rect.min.x, bar_rect.max.y),
        );
        if bar_resp.drag_started()
            && let Some(pos) = ctx.input(|i| i.pointer.press_origin())
            && drag_zone.contains(pos)
        {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if bar_resp.double_clicked()
            && let Some(pos) = bar_resp.interact_pointer_pos()
            && drag_zone.contains(pos)
        {
            self.is_maximized_state = !self.is_maximized_state;
            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized_state));
        }

        // Non-interactive top-left logo (clicking it does not open a system menu).
        let icon_pos = pos2(bar_rect.min.x + 12.0, bar_rect.center().y - 8.0);
        if let Some(tex) = &self.titlebar_logo_tex {
            ui.painter().image(
                tex.id(),
                Rect::from_min_size(icon_pos, vec2(16.0, 16.0)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        ui.painter().text(
            pos2(bar_rect.min.x + 34.0, bar_rect.center().y),
            egui::Align2::LEFT_CENTER,
            "TrackerX",
            FontId::new(12.0, FontFamily::Proportional),
            Color32::from_rgb(0xc8, 0xc8, 0xcc),
        );

        let min_resp = ui.interact(min_rect, ui.scope_id().with("title_min_btn"), Sense::click());
        let max_resp = ui.interact(max_rect, ui.scope_id().with("title_max_btn"), Sense::click());
        let close_resp = ui.interact(close_rect, ui.scope_id().with("title_close_btn"), Sense::click());

        let paint_cap = |rect: Rect, kind: CaptionKind, hovered: bool, is_close: bool| {
            let bg = if hovered {
                if is_close {
                    CLOSE_HOVER_BG
                } else {
                    Color32::from_rgb(0x24, 0x24, 0x24)
                }
            } else {
                SIDEBAR_TOP
            };
            if hovered {
                ui.painter().rect_filled(rect, 0.0, bg);
            }
            paint_codicon_caption(ui.painter(), rect, kind, hovered, bg);
        };

        paint_cap(min_rect, CaptionKind::Minimize, min_resp.hovered(), false);
        paint_cap(
            max_rect,
            if self.is_maximized_state {
                CaptionKind::Restore
            } else {
                CaptionKind::Maximize
            },
            max_resp.hovered(),
            false,
        );
        paint_cap(close_rect, CaptionKind::Close, close_resp.hovered(), true);

        if min_resp.clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        if max_resp.clicked() {
            self.is_maximized_state = !self.is_maximized_state;
            ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized_state));
        }
        if close_resp.clicked() {
            self.diary.flush_pending_save();
            self.notes.flush_pending();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn handle_window_resize_edges(&self, ctx: &egui::Context, win_rect: Rect) {
        let edge = 5.0_f32;
        let corner = 12.0_f32;
        let (hover_pos, pressed) =
            ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
        let Some(p) = hover_pos else {
            return;
        };

        if p.x >= win_rect.max.x - CAPTION_BUTTONS_WIDTH
            && p.y <= win_rect.min.y + TITLEBAR_HEIGHT
        {
            return;
        }

        let detect = |pt: Pos2| -> Option<(ResizeDirection, CursorIcon)> {
            let near_left = pt.x <= win_rect.min.x + edge;
            let near_right = pt.x >= win_rect.max.x - edge;
            let near_top = pt.y <= win_rect.min.y + edge;
            let near_bottom = pt.y >= win_rect.max.y - edge;
            let in_left_c = pt.x <= win_rect.min.x + corner;
            let in_right_c = pt.x >= win_rect.max.x - corner;
            let in_top_c = pt.y <= win_rect.min.y + corner;
            let in_bottom_c = pt.y >= win_rect.max.y - corner;

            if (near_top && in_left_c) || (near_left && in_top_c) {
                Some((ResizeDirection::NorthWest, CursorIcon::ResizeNwSe))
            } else if (near_top && in_right_c) || (near_right && in_top_c) {
                Some((ResizeDirection::NorthEast, CursorIcon::ResizeNeSw))
            } else if (near_bottom && in_left_c) || (near_left && in_bottom_c) {
                Some((ResizeDirection::SouthWest, CursorIcon::ResizeNeSw))
            } else if (near_bottom && in_right_c) || (near_right && in_bottom_c) {
                Some((ResizeDirection::SouthEast, CursorIcon::ResizeNwSe))
            } else if near_top {
                Some((ResizeDirection::North, CursorIcon::ResizeNorth))
            } else if near_bottom {
                Some((ResizeDirection::South, CursorIcon::ResizeSouth))
            } else if near_left {
                Some((ResizeDirection::West, CursorIcon::ResizeWest))
            } else if near_right {
                Some((ResizeDirection::East, CursorIcon::ResizeEast))
            } else {
                None
            }
        };

        if let Some((dir, icon)) = detect(p) {
            ctx.set_cursor_icon(icon);
            if pressed {
                ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        #[cfg(windows)]
        if !self.win32_applied {
            if let Some(hwnd) = extract_hwnd_from_window(frame) {
                apply_dwm_titlebar(hwnd);
                set_taskbar_icon(hwnd);
                hide_titlebar_icon(hwnd);
                self.win32_applied = true;
            }
        }
        let _ = frame;

        let ctx = ui.ctx().clone();
        if let Some(mx) = ctx.input(|i| i.viewport().maximized) {
            self.is_maximized_state = mx;
        }
        let win_rect = ui.max_rect();
        if !self.is_maximized_state {
            self.handle_window_resize_edges(&ctx, win_rect);
        }

        egui::Panel::top("TrackerXTitleBar")
            .exact_size(TITLEBAR_HEIGHT)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.inner_margin(Margin::ZERO).fill(SIDEBAR_TOP))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                self.show_titlebar(ui);
            });

        if let Some(new_idx) = self.sidebar.show(ui) {
            self.set_current_tab(new_idx);
        }

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| match self.sidebar.current_row {
                0 => self.today.show(ui),
                1 => self.habits.show(ui),
                2 => self.planner.show(ui),
                3 => self.diary.show(ui),
                4 => self.notes.show(ui),
                5 => self.projects.show(ui),
                _ => {}
            });
    }
}

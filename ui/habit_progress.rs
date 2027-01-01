use std::collections::HashSet;

use chrono::{Datelike, Local, NaiveDate};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Stroke, Ui,
    Vec2,
};

use crate::core::models::Habit;
use crate::core::theme::pt_to_px;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProgressMode {
    Month,
    Year,
}

pub struct HabitProgressSection {
    pub habit_id: Option<i64>,
    pub created_date: NaiveDate,
    pub completions: HashSet<NaiveDate>,
    pub mode: ProgressMode,
    pub current_month_date: NaiveDate,
    pub current_year: i32,
}

impl HabitProgressSection {
    pub fn new(habit: &Habit, completions: HashSet<NaiveDate>) -> Self {
        let today = Local::now().date_naive();
        Self {
            habit_id: habit.id,
            created_date: habit.created_date.unwrap_or(today),
            completions,
            mode: ProgressMode::Month,
            current_month_date: NaiveDate::from_ymd_opt(today.year(), today.month(), 1)
                .unwrap_or(today),
            current_year: today.year(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 16.0);

        ui.label(
            egui::RichText::new("Progress")
                .color(Color32::from_rgb(0xe8, 0xe8, 0xed))
                .font(FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into()))),
        );

        // ── Segmented Toggle (Month / Year) ──────────────────────────────────
        let toggle_w = ui.available_width();
        let (toggle_rect, _) =
            ui.allocate_exact_size(Vec2::new(toggle_w, 34.0), Sense::hover());
        ui.painter().rect(
            toggle_rect,
            CornerRadius::same(6),
            Color32::from_rgb(0x11, 0x11, 0x13),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)),
            egui::StrokeKind::Inside,
        );

        let inner = toggle_rect.shrink(4.0);
        let btn_w = (inner.width() - 2.0) * 0.5;
        let month_rect = Rect::from_min_size(inner.min, Vec2::new(btn_w, inner.height()));
        let year_rect = Rect::from_min_size(
            Pos2::new(inner.min.x + btn_w + 2.0, inner.min.y),
            Vec2::new(btn_w, inner.height()),
        );

        for (rect, label, target_mode) in [
            (month_rect, "Month", ProgressMode::Month),
            (year_rect, "Year", ProgressMode::Year),
        ] {
            let resp = ui.interact(rect, ui.scope_id().with(("progress_tab", label)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let active = self.mode == target_mode;
            if active {
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x23, 0x23, 0x25),
                );
            }
            let fg = if active {
                Color32::from_rgb(0xe8, 0xe8, 0xed)
            } else {
                Color32::from_rgb(0x63, 0x63, 0x66)
            };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                FontId::new(pt_to_px(9.0), FontFamily::Name("semibold".into())),
                fg,
            );
            if resp.clicked() {
                self.mode = target_mode;
            }
        }

        // ── Navigator ────────────────────────────────────────────────────────
        let nav_w = ui.available_width();
        let (nav_rect, _) = ui.allocate_exact_size(Vec2::new(nav_w, 24.0), Sense::hover());
        let date_text = match self.mode {
            ProgressMode::Month => self.current_month_date.format("%B %Y").to_string(),
            ProgressMode::Year => self.current_year.to_string(),
        };
        let label_galley = ui.fonts_mut(|f| {
            f.layout_no_wrap(
                date_text.clone(),
                FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into())),
                Color32::from_rgb(0xe8, 0xe8, 0xed),
            )
        });
        let total_nav_w = 24.0 + 16.0 + label_galley.size().x + 16.0 + 24.0;
        let start_x = nav_rect.center().x - total_nav_w * 0.5;
        let prev_rect = Rect::from_min_size(Pos2::new(start_x, nav_rect.top()), Vec2::splat(24.0));
        let lbl_pos = Pos2::new(start_x + 24.0 + 16.0, nav_rect.center().y);
        let next_rect = Rect::from_min_size(
            Pos2::new(start_x + 24.0 + 16.0 + label_galley.size().x + 16.0, nav_rect.top()),
            Vec2::splat(24.0),
        );

        let prev_resp = ui.interact(prev_rect, ui.scope_id().with("prog_prev"), Sense::click());
        let next_resp = ui.interact(next_rect, ui.scope_id().with("prog_next"), Sense::click());
        for (resp, rect, glyph, dir) in [
            (&prev_resp, prev_rect, "‹", -1),
            (&next_resp, next_rect, "›", 1),
        ] {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let col = if resp.hovered() {
                Color32::from_rgb(0xe8, 0xe8, 0xed)
            } else {
                Color32::from_rgb(0x63, 0x63, 0x66)
            };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                FontId::proportional(pt_to_px(14.0)),
                col,
            );
            if resp.clicked() {
                self.navigate(dir);
            }
        }
        ui.painter().galley(
            Pos2::new(lbl_pos.x, lbl_pos.y - label_galley.size().y * 0.5),
            label_galley,
            Color32::from_rgb(0xe8, 0xe8, 0xed),
        );

        // ── Stacked Graph Area (212px height) ────────────────────────────────
        let (stack_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 212.0), Sense::hover());
        match self.mode {
            ProgressMode::Month => self.draw_month_graph(ui, stack_rect),
            ProgressMode::Year => self.draw_year_graph(ui, stack_rect),
        }

        // ── Legend ───────────────────────────────────────────────────────────
        ui.add_space(4.0);
        let (leg_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
        let leg_w = 10.0 + 6.0 + 60.0 + 16.0 + 10.0 + 6.0 + 42.0;
        let lx = leg_rect.center().x - leg_w * 0.5;
        let cy = leg_rect.center().y;
        ui.painter().circle_filled(
            Pos2::new(lx + 5.0, cy),
            5.0,
            Color32::from_rgb(0xe8, 0xe8, 0xed),
        );
        ui.painter().text(
            Pos2::new(lx + 16.0, cy),
            egui::Align2::LEFT_CENTER,
            "Completed",
            FontId::proportional(pt_to_px(8.0)),
            Color32::from_rgb(0x88, 0x88, 0x88),
        );
        let lx2 = lx + 16.0 + 60.0 + 16.0;
        ui.painter().circle_filled(
            Pos2::new(lx2 + 5.0, cy),
            5.0,
            Color32::from_rgb(0x32, 0x32, 0x34),
        );
        ui.painter().text(
            Pos2::new(lx2 + 16.0, cy),
            egui::Align2::LEFT_CENTER,
            "Missed",
            FontId::proportional(pt_to_px(8.0)),
            Color32::from_rgb(0x88, 0x88, 0x88),
        );
    }

    fn navigate(&mut self, direction: i32) {
        match self.mode {
            ProgressMode::Month => {
                let total_m =
                    self.current_month_date.year() * 12 + (self.current_month_date.month() as i32 - 1) + direction;
                let y = total_m.div_euclid(12);
                let m = (total_m.rem_euclid(12) + 1) as u32;
                if let Some(d) = NaiveDate::from_ymd_opt(y, m, 1) {
                    self.current_month_date = d;
                }
            }
            ProgressMode::Year => {
                self.current_year += direction;
            }
        }
    }

    fn draw_month_graph(&self, ui: &mut Ui, area: Rect) {
        let cell_w = 36.0_f32;
        let cell_h = 28.0_f32;
        let gap = 4.0_f32;
        let graph_w = 7.0 * cell_w + 6.0 * gap;
        let origin_x = area.center().x - graph_w * 0.5;
        let origin_y = area.top();

        let headers = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
        for (i, h) in headers.iter().enumerate() {
            let x = origin_x + i as f32 * (cell_w + gap);
            let r = Rect::from_min_size(Pos2::new(x, origin_y), Vec2::new(cell_w, 20.0));
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                *h,
                FontId::new(pt_to_px(7.0), FontFamily::Name("semibold".into())),
                Color32::from_rgb(0x63, 0x63, 0x66),
            );
        }

        let year = self.current_month_date.year();
        let month = self.current_month_date.month();
        let num_days = days_in_month(year, month);
        let first_day = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
        let start_weekday = first_day.weekday().num_days_from_monday();
        let today = Local::now().date_naive();

        for i in 0..42u32 {
            if i < start_weekday || i >= start_weekday + num_days {
                continue;
            }
            let day_num = i - start_weekday + 1;
            let d = NaiveDate::from_ymd_opt(year, month, day_num).unwrap();
            let col = (i % 7) as f32;
            let row = (i / 7) as f32;
            let x = origin_x + col * (cell_w + gap);
            let y = origin_y + 20.0 + row * (cell_h + gap);
            let r = Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell_w, cell_h));

            let is_completed = self.completions.contains(&d);
            let is_future = d > today;

            let (bg, fg, stroke) = if is_completed {
                (
                    Color32::from_rgb(0xe8, 0xe8, 0xed),
                    Color32::from_rgb(0x11, 0x11, 0x13),
                    Stroke::NONE,
                )
            } else if is_future {
                (
                    Color32::TRANSPARENT,
                    Color32::from_rgb(0x55, 0x55, 0x55),
                    Stroke::NONE,
                )
            } else {
                (
                    Color32::from_rgb(0x1a, 0x1a, 0x1c),
                    Color32::from_rgb(0x88, 0x88, 0x88),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 8)),
                )
            };

            ui.painter()
                .rect(r, CornerRadius::same(6), bg, stroke, egui::StrokeKind::Inside);
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                day_num.to_string(),
                FontId::new(pt_to_px(9.0), FontFamily::Name("semibold".into())),
                fg,
            );
        }
    }

    fn draw_year_graph(&self, ui: &mut Ui, area: Rect) {
        let month_w = 64.0_f32;
        let month_h = 60.0_f32;
        let gap_x = 12.0_f32;
        let gap_y = 16.0_f32;
        let total_w = 4.0 * month_w + 3.0 * gap_x;
        let origin_x = area.center().x - total_w * 0.5;
        let origin_y = area.top();
        let today = Local::now().date_naive();

        for m in 1..=12u32 {
            let col = ((m - 1) % 4) as f32;
            let row = ((m - 1) / 4) as f32;
            let x = origin_x + col * (month_w + gap_x);
            let y = origin_y + row * (month_h + gap_y);

            let num_days = days_in_month(self.current_year, m);
            let first_day = NaiveDate::from_ymd_opt(self.current_year, m, 1).unwrap();

            let mut completed_days = 0u32;
            let mut valid_days = 0u32;
            for day in 1..=num_days {
                let d = NaiveDate::from_ymd_opt(self.current_year, m, day).unwrap();
                if self.completions.contains(&d) {
                    completed_days += 1;
                }
                if d >= self.created_date && d <= today {
                    valid_days += 1;
                }
            }
            let pct = if valid_days > 0 {
                (completed_days * 100 / valid_days) as i32
            } else {
                0
            };

            let month_name = first_day.format("%b").to_string();
            ui.painter().text(
                Pos2::new(x, y + 7.5),
                egui::Align2::LEFT_CENTER,
                month_name,
                FontId::new(pt_to_px(9.0), FontFamily::Name("semibold".into())),
                Color32::from_rgb(0xe8, 0xe8, 0xed),
            );
            ui.painter().text(
                Pos2::new(x + 64.0, y + 7.5),
                egui::Align2::RIGHT_CENTER,
                format!("{pct}%"),
                FontId::proportional(pt_to_px(7.0)),
                Color32::from_rgb(0x63, 0x63, 0x66),
            );

            let dot_d = 6.0_f32;
            let dot_gap = 2.0_f32;
            if self.current_year == today.year() && m == today.month() {
                let br = Rect::from_min_size(
                    Pos2::new(x - 4.0, y + 16.0),
                    Vec2::new(
                        7.0 * (dot_d + dot_gap) + 8.0 - dot_gap,
                        5.0 * (dot_d + dot_gap) + 5.0 - dot_gap,
                    ),
                );
                ui.painter().rect_stroke(
                    br,
                    CornerRadius::same(4),
                    Stroke::new(1.0, Color32::from_rgb(0x44, 0x44, 0x44)),
                    egui::StrokeKind::Inside,
                );
            }

            for i in 0..num_days {
                let dc = (i % 7) as f32;
                let dr = (i / 7) as f32;
                let dx = x + dc * (dot_d + dot_gap);
                let dy = y + 20.0 + dr * (dot_d + dot_gap);
                let d = NaiveDate::from_ymd_opt(self.current_year, m, i + 1).unwrap();
                let color = if self.completions.contains(&d) {
                    Color32::from_rgb(0xe8, 0xe8, 0xed)
                } else if d > today {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 8)
                } else {
                    Color32::from_rgb(0x32, 0x32, 0x34)
                };
                ui.painter().circle_filled(
                    Pos2::new(dx + dot_d * 0.5, dy + dot_d * 0.5),
                    dot_d * 0.5,
                    color,
                );
            }
        }
    }
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    let cur = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    next.unwrap().signed_duration_since(cur).num_days() as u32
}

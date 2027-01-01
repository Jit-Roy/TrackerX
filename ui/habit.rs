use chrono::{Datelike, Duration, Local, NaiveDate};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Pos2, Rect, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};

use crate::core::models::Habit;
use crate::core::services::ProductivityService;
use crate::core::theme::{BG_PRIMARY, INPUT_BG, TEXT_MUTED, TEXT_PRIMARY, pt_to_px};
use super::habit_progress::HabitProgressSection;
use super::helper::drawer::SlideOutDrawer;
use super::helper::toolbar::ToolBar;

const COL_W: f32 = 76.0;
const LEFT_W: f32 = 256.0;
const HDR_H: f32 = 56.0;
const ROW_H: f32 = 70.0;
const CIRCLE_D: f32 = 30.0;
const AVATAR_D: f32 = 30.0;
const T_TER: Color32 = Color32::from_rgb(0x2e, 0x2e, 0x30);

pub struct HabitFormState {
    pub original_id: Option<i64>,
    pub title: String,
    pub description: String,
    pub progress: Option<HabitProgressSection>,
}

pub struct HabitPage {
    pub service: ProductivityService,
    pub week_offset: i64,
    pub drawer: SlideOutDrawer,
    pub form: Option<HabitFormState>,
    habits_cache: Vec<Habit>,
    completions_cache: Vec<(i64, std::collections::HashSet<NaiveDate>)>,
}

impl HabitPage {
    pub fn new(service: ProductivityService) -> Self {
        let mut page = Self {
            service,
            week_offset: 0,
            drawer: SlideOutDrawer::new("", 380.0),
            form: None,
            habits_cache: Vec::new(),
            completions_cache: Vec::new(),
        };
        page.refresh();
        page
    }

    pub fn refresh(&mut self) {
        self.habits_cache = self.service.habits.list();
        let days = self.week_days();
        let s = days[0].2;
        let e = days[6].2;
        self.completions_cache = self
            .habits_cache
            .iter()
            .filter_map(|h| {
                let id = h.id?;
                Some((id, self.service.habits.get_completions(id, s, e)))
            })
            .collect();
    }

    fn week_days(&self) -> Vec<(String, String, NaiveDate)> {
        let today = Local::now().date_naive();
        // Anchor on Wednesday (Monday=0 -> Wed=2)
        let delta = (today.weekday().num_days_from_monday() as i64 - 2).rem_euclid(7);
        let start = today - Duration::days(delta) + Duration::weeks(self.week_offset);
        (0..7)
            .map(|i| {
                let d = start + Duration::days(i);
                (
                    d.format("%a").to_string().to_uppercase(),
                    format!("{:02}", d.day()),
                    d,
                )
            })
            .collect()
    }

    pub fn add_habit(&mut self, ctx: &egui::Context) {
        self.form = Some(HabitFormState {
            original_id: None,
            title: String::new(),
            description: String::new(),
            progress: None,
        });
        self.drawer.set_title("Create Habit");
        self.drawer.open_drawer(ctx);
    }

    pub fn edit_habit(&mut self, ctx: &egui::Context, habit_id: i64) {
        let Some(habit) = self.service.habits.get(habit_id) else {
            return;
        };
        let today = Local::now().date_naive();
        let completions =
            self.service
                .habits
                .get_completions(habit_id, today - Duration::days(365), today);
        self.form = Some(HabitFormState {
            original_id: Some(habit_id),
            title: habit.title.clone(),
            description: habit.description.clone(),
            progress: Some(HabitProgressSection::new(&habit, completions)),
        });
        self.drawer.set_title("Edit Habit");
        self.drawer.open_drawer(ctx);
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let full_rect = ui.max_rect();
        ui.painter().rect_filled(full_rect, CornerRadius::ZERO, BG_PRIMARY);

        // Drawer on the right (rendered first so Panel::right reserves its width cleanly)
        let mut save_action: Option<(Option<i64>, String, String)> = None;
        let mut delete_action: Option<i64> = None;

        if self.drawer.is_visible() {
            let mut form = self.form.take();
            self.drawer.show(ui, "habit_drawer", |ui| {
                if let Some(f) = form.as_mut() {
                    let result = Self::show_form(ui, f);
                    save_action = result.0;
                    delete_action = result.1;
                }
            });
            self.form = form;
        }
        if self.drawer.just_closed {
            self.form = None;
        }

        if let Some((orig_id, title, desc)) = save_action {
            self.drawer.close_drawer(ui.ctx());
            let clean_title = if title.trim().is_empty() {
                "Untitled habit".to_string()
            } else {
                title.trim().to_string()
            };
            let h = Habit {
                id: orig_id,
                title: clean_title,
                description: desc.trim().to_string(),
                created_date: None,
            };
            if let Some(id) = orig_id {
                self.service.update_habit(id, &h);
            } else {
                self.service.create_habit(&h);
            }
            self.refresh();
        }
        if let Some(del_id) = delete_action {
            self.drawer.close_drawer(ui.ctx());
            self.service.delete_habit(del_id);
            self.refresh();
        }

        // Main content area
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG_PRIMARY))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;

                if ToolBar::show(ui, "habits_toolbar") {
                    self.add_habit(ui.ctx());
                }

                let days = self.week_days();
                let today = Local::now().date_naive();
                let today_i = days.iter().position(|(_, _, d)| *d == today);
                let s = days[0].2;
                let e = days[6].2;
                let s_str = if s.month() != e.month() {
                    format!("{} {}", s.day(), s.format("%b"))
                } else {
                    s.day().to_string()
                };
                let range_s = format!("{s_str} – {} {}", e.day(), e.format("%b"));

                // ── Navigation Bar (56px height) ─────────────────────────────
                let (nav_rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
                let rng_galley = ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        range_s.clone(),
                        FontId::new(pt_to_px(11.0), FontFamily::Name("semibold".into())),
                        TEXT_PRIMARY,
                    )
                });
                let today_color_base = if today_i.is_some() {
                    TEXT_PRIMARY
                } else {
                    TEXT_MUTED
                };
                let today_galley = ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        "Today".to_string(),
                        FontId::proportional(pt_to_px(9.5)),
                        today_color_base,
                    )
                });

                let block_w =
                    28.0 + 32.0 + rng_galley.size().x + 32.0 + 28.0 + 28.0 + today_galley.size().x;
                let bx = nav_rect.center().x - block_w * 0.5;
                let cy = nav_rect.center().y;

                let prev_rect = Rect::from_min_size(Pos2::new(bx, cy - 14.0), Vec2::splat(28.0));
                let rng_pos = Pos2::new(bx + 28.0 + 32.0, cy - rng_galley.size().y * 0.5);
                let next_rect = Rect::from_min_size(
                    Pos2::new(bx + 28.0 + 32.0 + rng_galley.size().x + 32.0, cy - 14.0),
                    Vec2::splat(28.0),
                );
                let today_rect = Rect::from_min_size(
                    Pos2::new(next_rect.right() + 28.0, cy - 14.0),
                    Vec2::new(today_galley.size().x, 28.0),
                );

                let prev_r = ui.interact(prev_rect, ui.scope_id().with("hab_prev"), Sense::click());
                let next_r = ui.interact(next_rect, ui.scope_id().with("hab_next"), Sense::click());
                let today_r = ui.interact(today_rect, ui.scope_id().with("hab_today"), Sense::click());

                for (resp, r, glyph) in [(&prev_r, prev_rect, "‹"), (&next_r, next_rect, "›")] {
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let col = if resp.hovered() {
                        TEXT_PRIMARY
                    } else {
                        TEXT_MUTED
                    };
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        FontId::proportional(pt_to_px(20.0)),
                        col,
                    );
                }
                ui.painter().galley(rng_pos, rng_galley, TEXT_PRIMARY);

                if today_r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let t_col = if today_r.hovered() {
                    TEXT_PRIMARY
                } else {
                    today_color_base
                };
                ui.painter().galley(
                    Pos2::new(today_rect.left(), cy - today_galley.size().y * 0.5),
                    today_galley,
                    t_col,
                );

                let mut need_refresh = false;
                if prev_r.clicked() {
                    self.week_offset -= 1;
                    need_refresh = true;
                }
                if next_r.clicked() {
                    self.week_offset += 1;
                    need_refresh = true;
                }
                if today_r.clicked() {
                    self.week_offset = 0;
                    need_refresh = true;
                }
                if need_refresh {
                    self.refresh();
                }

                // ── Scrollable Centered Habits Grid ───────────────────────────
                let mut toggle_req: Option<(i64, NaiveDate, bool)> = None;
                let mut edit_req: Option<i64> = None;

                let days_snap = self.week_days();
                let today_idx = days_snap.iter().position(|(_, _, d)| *d == today);

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let wrap_w = 28.0 + LEFT_W + 7.0 * COL_W + 28.0;
                        let avail_w = ui.available_width();
                        let left_pad = ((avail_w - wrap_w) * 0.5).max(0.0);

                        ui.horizontal(|ui| {
                            ui.add_space(left_pad);
                            ui.vertical(|ui| {
                                ui.set_width(wrap_w);
                                ui.spacing_mut().item_spacing = Vec2::ZERO;

                                // Day Header
                                let (hdr_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(wrap_w, HDR_H),
                                    Sense::hover(),
                                );
                                for (i, (abbr, num, _)) in days_snap.iter().enumerate() {
                                    let is_t = today_idx == Some(i);
                                    let col_x = hdr_rect.left() + 28.0 + LEFT_W + i as f32 * COL_W;
                                    ui.painter().text(
                                        Pos2::new(col_x + COL_W * 0.5, hdr_rect.top() + 18.0),
                                        egui::Align2::CENTER_CENTER,
                                        abbr,
                                        FontId::new(
                                            pt_to_px(7.5),
                                            if is_t {
                                                FontFamily::Name("semibold".into())
                                            } else {
                                                FontFamily::Proportional
                                            },
                                        ),
                                        if is_t { TEXT_PRIMARY } else { TEXT_MUTED },
                                    );
                                    ui.painter().text(
                                        Pos2::new(col_x + COL_W * 0.5, hdr_rect.top() + 38.0),
                                        egui::Align2::CENTER_CENTER,
                                        num,
                                        FontId::new(
                                            pt_to_px(9.5),
                                            if is_t {
                                                FontFamily::Name("semibold".into())
                                            } else {
                                                FontFamily::Proportional
                                            },
                                        ),
                                        if is_t { TEXT_PRIMARY } else { T_TER },
                                    );
                                }

                                // Habit Rows
                                for habit in &self.habits_cache {
                                    let Some(hid) = habit.id else { continue };
                                    let completions = self
                                        .completions_cache
                                        .iter()
                                        .find(|(id, _)| *id == hid)
                                        .map(|(_, s)| s);

                                    let (row_rect, row_resp) = ui.allocate_exact_size(
                                        Vec2::new(wrap_w, ROW_H),
                                        Sense::click(),
                                    );
                                    // Hover detection across the row including child dots
                                    let row_hovered = ui.rect_contains_pointer(row_rect);
                                    if row_hovered {
                                        ui.painter().rect_filled(
                                            row_rect,
                                            CornerRadius::ZERO,
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 6),
                                        );
                                    }
                                    if row_resp.double_clicked() {
                                        edit_req = Some(hid);
                                    }

                                    // Avatar + Name
                                    let av_center = Pos2::new(
                                        row_rect.left() + 28.0 + AVATAR_D * 0.5,
                                        row_rect.center().y,
                                    );
                                    ui.painter().circle_filled(
                                        av_center,
                                        (AVATAR_D - 2.0) * 0.5,
                                        Color32::from_rgb(0x24, 0x24, 0x26),
                                    );
                                    let initial: String = habit
                                        .title
                                        .chars()
                                        .next()
                                        .unwrap_or('?')
                                        .to_uppercase()
                                        .collect();
                                    ui.painter().text(
                                        av_center,
                                        egui::Align2::CENTER_CENTER,
                                        initial,
                                        FontId::new(pt_to_px(9.0), FontFamily::Name("semibold".into())),
                                        Color32::from_rgb(0x8e, 0x8e, 0x93),
                                    );

                                    ui.painter().text(
                                        Pos2::new(
                                            row_rect.left() + 28.0 + AVATAR_D + 12.0,
                                            row_rect.center().y,
                                        ),
                                        egui::Align2::LEFT_CENTER,
                                        &habit.title,
                                        FontId::new(pt_to_px(10.0), FontFamily::Proportional),
                                        TEXT_PRIMARY,
                                    );

                                    // 7 Day Dots
                                    for (i, (_, _, d)) in days_snap.iter().enumerate() {
                                        let active = completions.is_some_and(|c| c.contains(d));
                                        let is_today = today_idx == Some(i);
                                        let interactive = *d <= today;

                                        let cell_center = Pos2::new(
                                            row_rect.left() + 28.0 + LEFT_W + i as f32 * COL_W + COL_W * 0.5,
                                            row_rect.center().y,
                                        );
                                        let dot_rect = Rect::from_center_size(
                                            cell_center,
                                            Vec2::splat(CIRCLE_D),
                                        );
                                        let sense = if interactive {
                                            Sense::click()
                                        } else {
                                            Sense::hover()
                                        };
                                        let dot_resp = ui.interact(
                                            dot_rect,
                                            ui.scope_id().with(("hab_dot", hid, i)),
                                            sense,
                                        );
                                        let hovered = interactive && dot_resp.hovered();
                                        if hovered {
                                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        }

                                        let r = dot_rect.shrink(3.0);
                                        if active {
                                            let stroke = Stroke::new(
                                                if hovered { 3.0 } else { 2.0 },
                                                Color32::WHITE,
                                            );
                                            let x = r.left();
                                            let y = r.top();
                                            let w = r.width();
                                            let h = r.height();
                                            ui.painter().line_segment(
                                                [
                                                    Pos2::new(x + w * 0.34, y + h * 0.58),
                                                    Pos2::new(x + w * 0.50, y + h * 0.74),
                                                ],
                                                stroke,
                                            );
                                            ui.painter().line_segment(
                                                [
                                                    Pos2::new(x + w * 0.50, y + h * 0.74),
                                                    Pos2::new(x + w * 0.73, y + h * 0.38),
                                                ],
                                                stroke,
                                            );
                                        } else {
                                            let border = if hovered {
                                                TEXT_PRIMARY
                                            } else if is_today {
                                                Color32::from_rgb(0x48, 0x48, 0x48)
                                            } else {
                                                Color32::from_rgb(0x32, 0x32, 0x34)
                                            };
                                            let fill = if hovered {
                                                Color32::from_rgba_unmultiplied(255, 255, 255, 12)
                                            } else {
                                                Color32::from_rgba_unmultiplied(255, 255, 255, 5)
                                            };
                                            ui.painter().circle(
                                                r.center(),
                                                r.width() * 0.5,
                                                fill,
                                                Stroke::new(1.0, border),
                                            );
                                        }

                                        if interactive && dot_resp.clicked() {
                                            toggle_req = Some((hid, *d, !active));
                                        }
                                    }
                                }
                            });
                        });
                    });

                if let Some((hid, d, active)) = toggle_req {
                    if active {
                        self.service.habits.mark_completed(hid, Some(d));
                    } else {
                        self.service.habits.unmark_completed(hid, Some(d));
                    }
                    self.refresh();
                }
                if let Some(hid) = edit_req {
                    self.edit_habit(ui.ctx(), hid);
                }
            });
    }

    fn show_form(
        ui: &mut Ui,
        form: &mut HabitFormState,
    ) -> (Option<(Option<i64>, String, String)>, Option<i64>) {
        let mut save_action = None;
        let mut delete_action = None;

        egui::Panel::bottom("habit_drawer_btns")
            .exact_size(52.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.add_space(12.0);
                let avail_w = ui.available_width();
                let has_delete = form.original_id.is_some();
                let del_w = if has_delete { 80.0 } else { 0.0 };
                let gap = if has_delete { 12.0 } else { 0.0 };
                let save_w = avail_w - del_w - gap;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);
                    let (s_rect, s_resp) =
                        ui.allocate_exact_size(Vec2::new(save_w, 40.0), Sense::click());
                    if s_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    ui.painter().rect(
                        s_rect,
                        CornerRadius::same(8),
                        if s_resp.hovered() {
                            Color32::from_rgb(0x2a, 0x2a, 0x2c)
                        } else {
                            Color32::from_rgb(0x23, 0x23, 0x25)
                        },
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)),
                        egui::StrokeKind::Inside,
                    );
                    let btn_text = if form.original_id.is_some() {
                        "Save Habit"
                    } else {
                        "Create Habit"
                    };
                    ui.painter().text(
                        s_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        btn_text,
                        FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into())),
                        Color32::WHITE,
                    );
                    if s_resp.clicked() {
                        save_action = Some((
                            form.original_id,
                            form.title.clone(),
                            form.description.clone(),
                        ));
                    }

                    if let Some(orig_id) = form.original_id {
                        let (d_rect, d_resp) =
                            ui.allocate_exact_size(Vec2::new(del_w, 40.0), Sense::click());
                        if d_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        ui.painter().rect(
                            d_rect,
                            CornerRadius::same(8),
                            if d_resp.hovered() {
                                Color32::from_rgb(0x35, 0x15, 0x15)
                            } else {
                                Color32::from_rgb(0x25, 0x10, 0x10)
                            },
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 107, 107, 26)),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter().text(
                            d_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Delete",
                            FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into())),
                            Color32::from_rgb(0xff, 0x6b, 0x6b),
                        );
                        if d_resp.clicked() {
                            delete_action = Some(orig_id);
                        }
                    }
                });
            });

        ScrollArea::vertical()
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 24.0);

                // Title
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                    ui.label(
                        egui::RichText::new("Title")
                            .color(TEXT_PRIMARY)
                            .font(FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into()))),
                    );
                    let resp = Frame::NONE
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut form.title)
                                    .hint_text("Enter habit title")
                                    .frame(Frame::NONE)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::proportional(pt_to_px(10.0)))
                                    .text_color(Color32::WHITE),
                            )
                        })
                        .inner;
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        save_action = Some((
                            form.original_id,
                            form.title.clone(),
                            form.description.clone(),
                        ));
                    }
                });

                // Description
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                    ui.label(
                        egui::RichText::new("Description")
                            .color(TEXT_PRIMARY)
                            .font(FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into()))),
                    );
                    Frame::NONE
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ScrollArea::vertical()
                                .max_height(100.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(&mut form.description)
                                            .hint_text("Enter habit description")
                                            .frame(Frame::NONE)
                                            .desired_width(f32::INFINITY)
                                            .desired_rows(5)
                                            .font(FontId::proportional(pt_to_px(10.0)))
                                            .text_color(Color32::WHITE),
                                    );
                                });
                        });
                });

                if let Some(progress) = form.progress.as_mut() {
                    progress.show(ui);
                }
            });

        (save_action, delete_action)
    }
}

use chrono::{Datelike, Duration, Local, NaiveDate};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Pos2, Rect, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};

use crate::core::models::{WeeklyGoalEntry, WeeklyPlan};
use crate::core::services::ProductivityService;
use crate::core::theme::{BG_PLANNER, TEXT_PRIMARY, TEXT_SECONDARY, pt_to_px};

const CARD_BG: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const CARD_BG_TODAY: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1c);
const ACCENT: Color32 = Color32::from_rgb(0xd0, 0xd0, 0xd0);
const TEXT_MUT: Color32 = Color32::from_rgb(0x48, 0x48, 0x4a);
const DAY_WIDTH: f32 = 300.0;

pub struct PlannerPage {
    pub service: ProductivityService,
    pub week_offset: i64,
    plan_cache: Option<WeeklyPlan>,
    day_notes: [String; 7],
    pub active_inline_day: Option<usize>,
    pub inline_text: String,
    focus_inline: bool,
    pub editing_goal_id: Option<i64>,
    pub editing_goal_text: String,
    focus_edit: bool,
    pub scroll_x: f32,
    needs_center: bool,
}

impl PlannerPage {
    pub fn new(service: ProductivityService) -> Self {
        let mut page = Self {
            service,
            week_offset: 0,
            plan_cache: None,
            day_notes: Default::default(),
            active_inline_day: None,
            inline_text: String::new(),
            focus_inline: false,
            editing_goal_id: None,
            editing_goal_text: String::new(),
            focus_edit: false,
            scroll_x: 0.0,
            needs_center: true,
        };
        page.refresh();
        page
    }

    pub fn refresh(&mut self) {
        let days = self.week_days();
        let plan = self.service.get_or_create_weekly_plan(days[0].2);
        let notes = plan
            .id
            .map(|pid| self.service.get_weekly_plan_notes(pid))
            .unwrap_or_default();
        for i in 0..7 {
            self.day_notes[i] = notes.get(&(i as i32)).cloned().unwrap_or_default();
        }
        self.plan_cache = Some(plan);
    }

    pub fn on_navigated_to(&mut self) {
        self.week_offset = 0;
        self.needs_center = true;
        self.refresh();
    }

    pub fn show_inline_input(&mut self, day_idx: usize) {
        self.active_inline_day = Some(day_idx);
        self.inline_text.clear();
        self.focus_inline = true;
    }

    pub fn hide_inline_inputs(&mut self) {
        self.active_inline_day = None;
        self.inline_text.clear();
    }

    fn week_days(&self) -> Vec<(String, String, NaiveDate)> {
        let today = Local::now().date_naive();
        let start = today + Duration::days(7 * self.week_offset - today.weekday().num_days_from_monday() as i64);
        (0..7)
            .map(|i| {
                let d = start + Duration::days(i);
                (
                    d.format("%a").to_string().to_uppercase(),
                    d.format("%d %b").to_string(),
                    d,
                )
            })
            .collect()
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let full_rect = ui.max_rect();
        ui.painter().rect_filled(full_rect, CornerRadius::ZERO, BG_PLANNER);
        ui.spacing_mut().item_spacing = Vec2::ZERO;

        let days = self.week_days();
        let today = Local::now().date_naive();
        let today_index = days.iter().position(|(_, _, d)| *d == today);

        let plan_id = self.plan_cache.as_ref().and_then(|p| p.id).unwrap_or(0);
        let mut entries_by_day: [Vec<WeeklyGoalEntry>; 7] = Default::default();
        if let Some(plan) = &self.plan_cache {
            for ent in &plan.entries {
                if (0..7).contains(&ent.day_of_week) {
                    entries_by_day[ent.day_of_week as usize].push(ent.clone());
                }
            }
        }

        // Top 1px hairline
        let (sep_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(
            sep_r,
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(255, 255, 255, 15),
        );

        // ── Navigation Row (50px height) ─────────────────────────────────────
        let (nav_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 50.0), Sense::hover());
        let s = days[0].2;
        let e = days[6].2;
        let rng = format!("{} – {} {}", s.day(), e.day(), e.format("%b %Y"));
        let rng_galley = ui.fonts_mut(|f| {
            f.layout_no_wrap(
                rng.clone(),
                FontId::new(pt_to_px(12.0), FontFamily::Name("semibold".into())),
                TEXT_PRIMARY,
            )
        });
        let total_w = 28.0 + 16.0 + rng_galley.size().x + 16.0 + 28.0 + 18.0 + 42.0;
        let x0 = nav_rect.center().x - total_w * 0.5;
        let cy = nav_rect.center().y;

        let prev_rect = Rect::from_min_size(Pos2::new(x0, cy - 14.0), Vec2::splat(28.0));
        let next_rect = Rect::from_min_size(
            Pos2::new(x0 + 28.0 + 16.0 + rng_galley.size().x + 16.0, cy - 14.0),
            Vec2::splat(28.0),
        );
        let today_rect = Rect::from_min_size(
            Pos2::new(next_rect.right() + 18.0, cy - 14.0),
            Vec2::new(42.0, 28.0),
        );

        let prev_r = ui.interact(prev_rect, ui.scope_id().with("pln_prev"), Sense::click());
        let next_r = ui.interact(next_rect, ui.scope_id().with("pln_next"), Sense::click());
        let today_r = ui.interact(today_rect, ui.scope_id().with("pln_today"), Sense::click());

        for (resp, r, glyph) in [(&prev_r, prev_rect, "‹"), (&next_r, next_rect, "›")] {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                glyph,
                FontId::proportional(pt_to_px(16.0)),
                if resp.hovered() {
                    TEXT_PRIMARY
                } else {
                    TEXT_SECONDARY
                },
            );
        }
        ui.painter().galley(
            Pos2::new(x0 + 28.0 + 16.0, cy - rng_galley.size().y * 0.5),
            rng_galley,
            TEXT_PRIMARY,
        );

        // Today button highlight logic
        let viewport_w = ui.available_width();
        let total_content_w = 28.0 + 7.0 * DAY_WIDTH + 6.0 * 10.0 + 28.0;
        let max_scroll = (total_content_w - viewport_w).max(0.0);
        let today_centered = if let Some(idx) = today_index {
            let x_center = 28.0 + idx as f32 * 310.0 + 150.0;
            let ideal = (x_center - viewport_w * 0.5).clamp(0.0, max_scroll);
            (self.scroll_x - ideal).abs() < 150.0
        } else {
            false
        };
        if today_r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().text(
            today_rect.center(),
            egui::Align2::CENTER_CENTER,
            "Today",
            FontId::proportional(pt_to_px(9.5)),
            if today_r.hovered() || today_centered {
                TEXT_PRIMARY
            } else {
                TEXT_SECONDARY
            },
        );

        if prev_r.clicked() {
            self.week_offset -= 1;
            self.needs_center = true;
            self.refresh();
        }
        if next_r.clicked() {
            self.week_offset += 1;
            self.needs_center = true;
            self.refresh();
        }
        if today_r.clicked() {
            self.on_navigated_to();
        }

        // Compute centered scroll offset on Today
        if self.needs_center {
            if let Some(idx) = today_index {
                let x_center = 28.0 + idx as f32 * (DAY_WIDTH + 10.0) + DAY_WIDTH * 0.5;
                self.scroll_x = (x_center - viewport_w * 0.5).clamp(0.0, max_scroll);
            }
            self.needs_center = false;
        }

        // ── Day Cards Horizontal Scroll Area ─────────────────────────────────
        let mut toggle_goal: Option<(i64, bool)> = None;
        let mut delete_goal: Option<i64> = None;
        let mut commit_edit_goal: Option<(i64, String)> = None;
        let mut commit_new_goal: Option<(usize, String)> = None;
        let mut open_inline_day: Option<usize> = None;
        let mut note_changes: Vec<(usize, String)> = Vec::new();
        let mut clicked_any_inline = false;

        let card_area_h = ui.available_height();
        let mut scroll_area = ScrollArea::horizontal()
            .id_salt("planner_h_scroll")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        scroll_area = scroll_area.horizontal_scroll_offset(self.scroll_x);

        let out = scroll_area.show(ui, |ui| {
            let card_h = (card_area_h - 20.0).max(260.0);
            Frame::NONE
                .inner_margin(egui::Margin {
                    left: 28,
                    right: 28,
                    top: 8,
                    bottom: 12,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);

                        for (day_idx, (abbr, date_str, day_date)) in days.iter().enumerate() {
                            let is_today = *day_date == today;
                            let card_bg = if is_today { CARD_BG_TODAY } else { CARD_BG };
                            let border_col = if is_today {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 51)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 15)
                            };
                            let sub_col = if is_today { ACCENT } else { TEXT_SECONDARY };

                            let (card_rect, _) = ui.allocate_exact_size(
                                Vec2::new(DAY_WIDTH, card_h),
                                Sense::hover(),
                            );
                            ui.painter().rect(
                                card_rect,
                                CornerRadius::same(16),
                                card_bg,
                                Stroke::new(1.0, border_col),
                                egui::StrokeKind::Inside,
                            );

                            let inner = card_rect.shrink(14.0);
                            let mut card_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(inner)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                            );
                            card_ui.set_clip_rect(ui.clip_rect().intersect(inner));
                            card_ui.spacing_mut().item_spacing = Vec2::ZERO;

                            // Header row: ABBR + PlusButton
                            let (hdr_r, _) = card_ui.allocate_exact_size(
                                Vec2::new(inner.width(), 24.0),
                                Sense::hover(),
                            );
                            card_ui.painter().text(
                                Pos2::new(hdr_r.left(), hdr_r.center().y),
                                egui::Align2::LEFT_CENTER,
                                abbr,
                                FontId::new(pt_to_px(9.0), FontFamily::Name("bold".into())),
                                TEXT_PRIMARY,
                            );
                            let plus_rect = Rect::from_min_size(
                                Pos2::new(hdr_r.right() - 24.0, hdr_r.top()),
                                Vec2::splat(24.0),
                            );
                            let plus_resp = card_ui.interact(
                                plus_rect,
                                card_ui.scope_id().with(("pln_plus", day_idx)),
                                Sense::click(),
                            );
                            if plus_resp.hovered() {
                                card_ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            card_ui.painter().circle_filled(
                                plus_rect.center(),
                                12.0,
                                Color32::from_rgba_unmultiplied(
                                    255,
                                    255,
                                    255,
                                    if plus_resp.hovered() { 60 } else { 25 },
                                ),
                            );
                            let pc = plus_rect.center();
                            let pstroke =
                                Stroke::new(1.8, if plus_resp.hovered() { ACCENT } else { TEXT_PRIMARY });
                            card_ui.painter().line_segment(
                                [Pos2::new(pc.x - 5.0, pc.y), Pos2::new(pc.x + 5.0, pc.y)],
                                pstroke,
                            );
                            card_ui.painter().line_segment(
                                [Pos2::new(pc.x, pc.y - 5.0), Pos2::new(pc.x, pc.y + 5.0)],
                                pstroke,
                            );
                            if plus_resp.clicked() {
                                open_inline_day = Some(day_idx);
                                clicked_any_inline = true;
                            }

                            card_ui.add_space(2.0);
                            card_ui.label(
                                egui::RichText::new(date_str)
                                    .color(sub_col)
                                    .font(FontId::new(
                                        pt_to_px(10.0),
                                        if is_today {
                                            FontFamily::Name("semibold".into())
                                        } else {
                                            FontFamily::Proportional
                                        },
                                    )),
                            );
                            card_ui.add_space(10.0);
                            card_ui.label(
                                egui::RichText::new("Goals")
                                    .color(TEXT_MUT)
                                    .font(FontId::new(pt_to_px(8.0), FontFamily::Name("bold".into()))),
                            );
                            card_ui.add_space(5.0);

                            // Goals scroll area leaving 78px at bottom (10px + 68px notes)
                            let goals_h = (card_ui.available_height() - 78.0).max(40.0);
                            card_ui.allocate_ui_with_layout(
                                Vec2::new(inner.width(), goals_h),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ScrollArea::vertical()
                                        .id_salt(("day_goals_scroll", day_idx))
                                        .scroll_bar_visibility(
                                            egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                        )
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                                            for ent in &entries_by_day[day_idx] {
                                                let Some(eid) = ent.id else { continue };
                                                let row_w = ui.available_width();
                                                let (row_rect, row_resp) = ui.allocate_exact_size(
                                                    Vec2::new(row_w, 26.0),
                                                    Sense::click(),
                                                );
                                                let row_hovered = ui.rect_contains_pointer(row_rect);
                                                let is_editing = self.editing_goal_id == Some(eid);
                                                if is_editing || row_hovered {
                                                    let bg_rect = Rect::from_min_max(
                                                        Pos2::new(
                                                            row_rect.left() + 23.0,
                                                            row_rect.top() + 1.0,
                                                        ),
                                                        Pos2::new(
                                                            row_rect.right(),
                                                            row_rect.bottom() - 1.0,
                                                        ),
                                                    );
                                                    let stroke = if is_editing {
                                                        Stroke::new(1.0, Color32::WHITE)
                                                    } else {
                                                        Stroke::NONE
                                                    };
                                                    ui.painter().rect(
                                                        bg_rect,
                                                        CornerRadius::same(5),
                                                        Color32::from_rgba_unmultiplied(
                                                            255, 255, 255, 12,
                                                        ),
                                                        stroke,
                                                        egui::StrokeKind::Inside,
                                                    );
                                                }

                                                // Circle check (18x18)
                                                let cb_rect = Rect::from_center_size(
                                                    Pos2::new(
                                                        row_rect.left() + 9.0,
                                                        row_rect.center().y,
                                                    ),
                                                    Vec2::splat(18.0),
                                                );
                                                let cb_resp = ui.interact(
                                                    cb_rect,
                                                    ui.scope_id().with(("goal_cb", eid)),
                                                    Sense::click(),
                                                );
                                                if cb_resp.hovered() {
                                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                                }
                                                let ring_col = if cb_resp.hovered() || is_today {
                                                    ACCENT
                                                } else {
                                                    Color32::from_rgb(0x44, 0x44, 0x44)
                                                };
                                                let fill = if cb_resp.hovered() && !ent.completed {
                                                    Color32::from_rgba_unmultiplied(200, 200, 200, 40)
                                                } else {
                                                    Color32::TRANSPARENT
                                                };
                                                ui.painter().circle(
                                                    cb_rect.center(),
                                                    7.5,
                                                    fill,
                                                    Stroke::new(1.5, ring_col),
                                                );
                                                if ent.completed {
                                                    let tpen = Stroke::new(1.8, ACCENT);
                                                    let ox = cb_rect.left();
                                                    let oy = cb_rect.top();
                                                    ui.painter().line_segment(
                                                        [
                                                            Pos2::new(ox + 4.5, oy + 9.2),
                                                            Pos2::new(ox + 7.5, oy + 12.2),
                                                        ],
                                                        tpen,
                                                    );
                                                    ui.painter().line_segment(
                                                        [
                                                            Pos2::new(ox + 7.5, oy + 12.2),
                                                            Pos2::new(ox + 13.0, oy + 5.8),
                                                        ],
                                                        tpen,
                                                    );
                                                }
                                                if cb_resp.clicked() {
                                                    toggle_goal = Some((eid, !ent.completed));
                                                }

                                                // Delete button (24x24, inset from right edge for clean hover card padding)
                                                let del_rect = Rect::from_center_size(
                                                    Pos2::new(
                                                        row_rect.right() - 16.0,
                                                        row_rect.center().y,
                                                    ),
                                                    Vec2::splat(24.0),
                                                );
                                                let del_resp = ui.interact(
                                                    del_rect,
                                                    ui.scope_id().with(("goal_del", eid)),
                                                    Sense::click(),
                                                );
                                                if del_resp.hovered() {
                                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                                    ui.painter().circle_filled(
                                                        del_rect.center(),
                                                        10.0,
                                                        Color32::from_rgba_unmultiplied(
                                                            255, 255, 255, 20,
                                                        ),
                                                    );
                                                }
                                                let dc = del_rect.center();
                                                let xstroke = Stroke::new(1.8, Color32::WHITE);
                                                ui.painter().line_segment(
                                                    [
                                                        Pos2::new(dc.x - 4.0, dc.y - 4.0),
                                                        Pos2::new(dc.x + 4.0, dc.y + 4.0),
                                                    ],
                                                    xstroke,
                                                );
                                                ui.painter().line_segment(
                                                    [
                                                        Pos2::new(dc.x + 4.0, dc.y - 4.0),
                                                        Pos2::new(dc.x - 4.0, dc.y + 4.0),
                                                    ],
                                                    xstroke,
                                                );
                                                if del_resp.clicked() {
                                                    delete_goal = Some(eid);
                                                }

                                                // Edit button (24x24, pure bright white, same circular hover effect as X)
                                                let edit_rect = Rect::from_center_size(
                                                    Pos2::new(
                                                        del_rect.left() - 12.0,
                                                        row_rect.center().y,
                                                    ),
                                                    Vec2::splat(24.0),
                                                );
                                                let edit_resp = ui.interact(
                                                    edit_rect,
                                                    ui.scope_id().with(("goal_edit", eid)),
                                                    Sense::click(),
                                                );
                                                if edit_resp.hovered() {
                                                    ui.ctx().set_cursor_icon(
                                                        CursorIcon::PointingHand,
                                                    );
                                                    ui.painter().circle_filled(
                                                        edit_rect.center(),
                                                        10.0,
                                                        Color32::from_rgba_unmultiplied(
                                                            255, 255, 255, 20,
                                                        ),
                                                    );
                                                }
                                                let ec = edit_rect.center();
                                                let pstroke = Stroke::new(1.6, Color32::WHITE);
                                                // Pencil diagonal body + tip + top cap
                                                ui.painter().line_segment(
                                                    [
                                                        Pos2::new(ec.x - 2.6, ec.y + 2.6),
                                                        Pos2::new(ec.x + 3.2, ec.y - 3.2),
                                                    ],
                                                    pstroke,
                                                );
                                                ui.painter().line_segment(
                                                    [
                                                        Pos2::new(ec.x + 2.0, ec.y - 4.4),
                                                        Pos2::new(ec.x + 4.4, ec.y - 2.0),
                                                    ],
                                                    pstroke,
                                                );
                                                ui.painter().line_segment(
                                                    [
                                                        Pos2::new(ec.x - 2.6, ec.y + 2.6),
                                                        Pos2::new(ec.x - 4.2, ec.y + 4.2),
                                                    ],
                                                    Stroke::new(1.3, Color32::WHITE),
                                                );

                                                // Goal text or inline editor (9px inner left padding from hover card edge)
                                                let txt_rect = Rect::from_min_max(
                                                    Pos2::new(
                                                        row_rect.left() + 32.0,
                                                        row_rect.top() + 2.0,
                                                    ),
                                                    Pos2::new(
                                                        edit_rect.left() - 6.0,
                                                        row_rect.bottom() - 2.0,
                                                    ),
                                                );
                                                if self.editing_goal_id == Some(eid) {
                                                    let mut edit_ui = ui.new_child(
                                                        egui::UiBuilder::new()
                                                            .max_rect(txt_rect)
                                                            .layout(egui::Layout::left_to_right(
                                                                egui::Align::Center,
                                                            )),
                                                    );
                                                    let er = edit_ui.add(
                                                        egui::TextEdit::singleline(
                                                            &mut self.editing_goal_text,
                                                        )
                                                        .frame(Frame::NONE)
                                                        .desired_width(txt_rect.width())
                                                        .min_size(txt_rect.size())
                                                        .align(egui::Align2::LEFT_CENTER)
                                                        .font(FontId::proportional(pt_to_px(10.0)))
                                                        .text_color(TEXT_PRIMARY),
                                                    );
                                                    if self.focus_edit {
                                                        er.request_focus();
                                                        self.focus_edit = false;
                                                    }
                                                    if (er.lost_focus()
                                                        && ui.input(|i| {
                                                            i.key_pressed(egui::Key::Enter)
                                                        }))
                                                        || (er.lost_focus() && !er.has_focus())
                                                    {
                                                        commit_edit_goal =
                                                            Some((eid, self.editing_goal_text.clone()));
                                                    }
                                                } else {
                                                    let fg = if ent.completed {
                                                        TEXT_MUT
                                                    } else {
                                                        TEXT_PRIMARY
                                                    };
                                                    let title_str = if ent.title.is_empty() {
                                                        "New goal"
                                                    } else {
                                                        &ent.title
                                                    };
                                                    let g = super::helper::icons::layout_elided_galley(
                                                        ui,
                                                        title_str,
                                                        FontId::proportional(pt_to_px(10.0)),
                                                        fg,
                                                        txt_rect.width(),
                                                    );
                                                    let gw = g.size().x;
                                                    let gh = g.size().y;
                                                    let gp = Pos2::new(
                                                        txt_rect.left(),
                                                        txt_rect.center().y - gh * 0.5,
                                                    );
                                                    ui.painter().galley(gp, g, fg);
                                                    if ent.completed {
                                                        let sy = gp.y + gh * 0.55;
                                                        ui.painter().line_segment(
                                                            [
                                                                Pos2::new(gp.x, sy),
                                                                Pos2::new(gp.x + gw, sy),
                                                            ],
                                                            Stroke::new(1.0, fg),
                                                        );
                                                    }
                                                    if edit_resp.clicked() || row_resp.double_clicked() {
                                                        self.editing_goal_id = Some(eid);
                                                        self.editing_goal_text = ent.title.clone();
                                                        self.focus_edit = true;
                                                    }
                                                }
                                            }

                                            // Inline new goal input row
                                            if self.active_inline_day == Some(day_idx) {
                                                let row_w = ui.available_width();
                                                let (in_rect, _) = ui.allocate_exact_size(
                                                    Vec2::new(row_w, 28.0),
                                                    Sense::hover(),
                                                );
                                                let cb_center = Pos2::new(
                                                    in_rect.left() + 9.0,
                                                    in_rect.center().y,
                                                );
                                                ui.painter().circle_stroke(
                                                    cb_center,
                                                    7.5,
                                                    Stroke::new(
                                                        1.5,
                                                        if is_today {
                                                            ACCENT
                                                        } else {
                                                            Color32::from_rgb(0x44, 0x44, 0x44)
                                                        },
                                                    ),
                                                );
                                                let box_rect = Rect::from_min_max(
                                                    Pos2::new(
                                                        in_rect.left() + 23.0,
                                                        in_rect.top() + 2.0,
                                                    ),
                                                    Pos2::new(
                                                        in_rect.right(),
                                                        in_rect.bottom() - 2.0,
                                                    ),
                                                );
                                                ui.painter().rect(
                                                    box_rect,
                                                    CornerRadius::same(4),
                                                    Color32::from_rgb(0x22, 0x22, 0x22),
                                                    Stroke::new(
                                                        1.0,
                                                        Color32::from_rgba_unmultiplied(
                                                            255, 255, 255, 51,
                                                        ),
                                                    ),
                                                    egui::StrokeKind::Inside,
                                                );
                                                let in_inner = box_rect.shrink2(Vec2::new(9.0, 2.0));
                                                let mut in_ui = ui.new_child(
                                                    egui::UiBuilder::new()
                                                        .max_rect(in_inner)
                                                        .layout(egui::Layout::left_to_right(
                                                            egui::Align::Center,
                                                        )),
                                                );
                                                let ir = in_ui.add(
                                                    egui::TextEdit::singleline(&mut self.inline_text)
                                                        .hint_text("Enter goal...")
                                                        .frame(Frame::NONE)
                                                        .desired_width(in_inner.width())
                                                        .min_size(in_inner.size())
                                                        .align(egui::Align2::LEFT_CENTER)
                                                        .font(FontId::proportional(pt_to_px(10.0)))
                                                        .text_color(TEXT_PRIMARY),
                                                );
                                                if self.focus_inline {
                                                    ir.request_focus();
                                                    self.focus_inline = false;
                                                }
                                                if ir.has_focus() || ir.clicked() {
                                                    clicked_any_inline = true;
                                                }
                                                if ir.lost_focus()
                                                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                                {
                                                    commit_new_goal =
                                                        Some((day_idx, self.inline_text.clone()));
                                                }
                                            }
                                        });
                                },
                            );

                            card_ui.add_space(10.0);

                            // Bottom 68px notes box
                            let note_rect = Rect::from_min_size(
                                Pos2::new(inner.left(), inner.bottom() - 68.0),
                                Vec2::new(inner.width(), 68.0),
                            );
                            let mut note_ui =
                                card_ui.new_child(egui::UiBuilder::new().max_rect(note_rect));
                            let note_has_focus = note_ui.memory(|m| {
                                m.focused() == Some(note_ui.scope_id().with(("pln_note", day_idx)))
                            });
                            note_ui.painter().rect(
                                note_rect,
                                CornerRadius::same(8),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(
                                        255,
                                        255,
                                        255,
                                        if note_has_focus { 46 } else { 26 },
                                    ),
                                ),
                                egui::StrokeKind::Inside,
                            );
                            let mut note_inner = note_ui.new_child(
                                egui::UiBuilder::new().max_rect(note_rect.shrink2(Vec2::new(8.0, 6.0))),
                            );
                            let nr = note_inner.add(
                                egui::TextEdit::multiline(&mut self.day_notes[day_idx])
                                    .id(note_ui.scope_id().with(("pln_note", day_idx)))
                                    .hint_text("Add notes…")
                                    .frame(Frame::NONE)
                                    .desired_width(inner.width() - 16.0)
                                    .desired_rows(3)
                                    .font(FontId::proportional(pt_to_px(9.0)))
                                    .text_color(TEXT_SECONDARY),
                            );
                            if nr.changed() {
                                note_changes.push((day_idx, self.day_notes[day_idx].clone()));
                            }
                        }
                    });
                });
        });

        self.scroll_x = out.state.clamped_offset().x;

        if ui.input(|i| i.pointer.any_pressed()) && !clicked_any_inline && open_inline_day.is_none()
        {
            if self.active_inline_day.is_some() && self.inline_text.trim().is_empty() {
                self.hide_inline_inputs();
            }
        }
        if let Some(d) = open_inline_day {
            self.show_inline_input(d);
        }
        if let Some((day_idx, text)) = commit_new_goal {
            let clean = text.trim();
            if !clean.is_empty() && plan_id > 0 {
                let entry = WeeklyGoalEntry {
                    id: None,
                    planner_id: Some(plan_id),
                    title: clean.to_string(),
                    day_of_week: day_idx as i32,
                    completed: false,
                };
                self.service.create_weekly_goal_entry(plan_id, &entry);
            }
            self.hide_inline_inputs();
            self.refresh();
        }
        if let Some((eid, title)) = commit_edit_goal {
            if let Some(mut ent) = self.service.get_weekly_goal_entry(eid) {
                let clean = title.trim();
                ent.title = if clean.is_empty() {
                    "Untitled goal".to_string()
                } else {
                    clean.to_string()
                };
                self.service.update_weekly_goal_entry(eid, &ent);
            }
            self.editing_goal_id = None;
            self.refresh();
        }
        if let Some((eid, done)) = toggle_goal {
            if let Some(mut ent) = self.service.get_weekly_goal_entry(eid) {
                ent.completed = done;
                self.service.update_weekly_goal_entry(eid, &ent);
            }
            self.refresh();
        }
        if let Some(eid) = delete_goal {
            self.service.delete_weekly_goal_entry(eid);
            self.refresh();
        }
        for (day_idx, note_txt) in note_changes {
            if plan_id > 0 {
                self.service
                    .save_weekly_plan_note(plan_id, day_idx as i32, &note_txt);
            }
        }
    }
}

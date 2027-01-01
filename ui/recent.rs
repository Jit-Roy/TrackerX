use std::collections::HashMap;

use chrono::{Datelike, DateTime, Local, NaiveDate};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Pos2, Rect, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};

use crate::core::models::{Task, TaskStatus};
use crate::core::services::ProductivityService;
use crate::core::theme::{BG_PRIMARY, INPUT_BG, TEXT_PRIMARY, pt_to_px};
use super::helper::drawer::SlideOutDrawer;
use super::helper::icons::layout_elided_galley;
use super::helper::toolbar::ToolBar;

pub struct TaskFormState {
    pub original: Option<Task>,
    pub title: String,
    pub description: String,
    pub due_enabled: bool,
    pub due_date_str: String,
    pub due_date: NaiveDate,
}

pub struct TasksPage {
    pub service: ProductivityService,
    pub selected_task_id: Option<i64>,
    pub active_tracker_start_times: HashMap<i64, DateTime<Local>>,
    pub overdue_collapsed: bool,
    pub completed_collapsed: bool,
    pub drawer: SlideOutDrawer,
    pub form: Option<TaskFormState>,
    tasks_cache: Vec<Task>,
}

impl TasksPage {
    pub fn new(service: ProductivityService) -> Self {
        let mut page = Self {
            service,
            selected_task_id: None,
            active_tracker_start_times: HashMap::new(),
            overdue_collapsed: false,
            completed_collapsed: false,
            drawer: SlideOutDrawer::new("", 380.0),
            form: None,
            tasks_cache: Vec::new(),
        };
        page.refresh();
        page
    }

    pub fn refresh(&mut self) {
        self.tasks_cache = self.service.tasks.list();
    }

    pub fn add_task(&mut self, ctx: &egui::Context) {
        let today = Local::now().date_naive();
        self.form = Some(TaskFormState {
            original: None,
            title: String::new(),
            description: String::new(),
            due_enabled: false,
            due_date_str: today.format("%d/%m/%Y").to_string(),
            due_date: today,
        });
        self.drawer.set_title("Create Task");
        self.drawer.open_drawer(ctx);
    }

    pub fn edit_task(&mut self, ctx: &egui::Context, task_id: i64) {
        let Some(task) = self.service.tasks.get(task_id) else {
            return;
        };
        let today = Local::now().date_naive();
        let d = task.due_date.unwrap_or(today);
        self.form = Some(TaskFormState {
            title: task.title.clone(),
            description: task.description.clone(),
            due_enabled: task.due_date.is_some(),
            due_date_str: format!("{}/{}/{}", d.month(), d.day(), d.year()),
            due_date: d,
            original: Some(task),
        });
        self.drawer.set_title("Edit Task");
        self.drawer.open_drawer(ctx);
    }

    pub fn start_tracker_for_id(&mut self, task_id: i64) {
        if self.active_tracker_start_times.contains_key(&task_id) {
            return;
        }
        if let Some(mut task) = self.service.tasks.get(task_id) {
            if task.status == TaskStatus::Completed {
                return;
            }
            if task.status == TaskStatus::Todo {
                task.status = TaskStatus::InProgress;
                self.service.update_task(task_id, &task);
            }
            self.active_tracker_start_times.insert(task_id, Local::now());
            self.refresh();
        }
    }

    pub fn pause_tracker_for_id(&mut self, task_id: i64) {
        if let Some(start) = self.active_tracker_start_times.remove(&task_id) {
            let elapsed = (Local::now() - start).num_seconds().max(0);
            if let Some(mut task) = self.service.tasks.get(task_id) {
                task.total_tracked_seconds += elapsed;
                self.service.update_task(task_id, &task);
            }
            self.refresh();
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let full_rect = ui.max_rect();
        ui.painter().rect_filled(full_rect, CornerRadius::ZERO, BG_PRIMARY);

        if !self.active_tracker_start_times.is_empty() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));
        }

        // Drawer on the right
        let mut saved_task: Option<Task> = None;
        if self.drawer.is_visible() {
            let mut form = self.form.take();
            self.drawer.show(ui, "tasks_drawer", |ui| {
                if let Some(f) = form.as_mut() {
                    saved_task = Self::show_form(ui, f);
                }
            });
            self.form = form;
        }
        if self.drawer.just_closed {
            self.form = None;
        }
        if let Some(task) = saved_task {
            self.drawer.close_drawer(ui.ctx());
            let task_id = if let Some(id) = task.id {
                self.service.update_task(id, &task);
                id
            } else {
                self.service.create_task(&task)
            };
            self.selected_task_id = Some(task_id);
            self.refresh();
        }

        // Body
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG_PRIMARY))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;

                if ToolBar::show(ui, "tasks_toolbar") {
                    self.add_task(ui.ctx());
                }

                let today = Local::now().date_naive();
                let active_tasks: Vec<Task> = self
                    .tasks_cache
                    .iter()
                    .filter(|t| {
                        t.status != TaskStatus::Completed
                            && t.due_date.is_none_or(|d| d >= today)
                    })
                    .cloned()
                    .collect();
                let overdue_tasks: Vec<Task> = self
                    .tasks_cache
                    .iter()
                    .filter(|t| {
                        t.status != TaskStatus::Completed && t.due_date.is_some_and(|d| d < today)
                    })
                    .cloned()
                    .collect();
                let completed_tasks: Vec<Task> = self
                    .tasks_cache
                    .iter()
                    .filter(|t| t.status == TaskStatus::Completed)
                    .cloned()
                    .collect();

                let avail_w = ui.available_width();
                // Center layout: stretch 1, container 4 (capped at 960), stretch 1
                let container_w = (avail_w * (4.0 / 6.0)).min(960.0).max(320.0);
                let side_pad = ((avail_w - container_w) * 0.5).max(0.0);
                let avail_h = ui.available_height();

                let mut toggle_comp: Option<(i64, bool)> = None;
                let mut toggle_track: Option<(i64, bool)> = None;
                let mut add_today_id: Option<i64> = None;
                let mut edit_id: Option<i64> = None;
                let mut archive_req = false;

                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    ui.allocate_ui_with_layout(
                        Vec2::new(container_w, avail_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;

                            let sections_count = 1
                                + usize::from(!overdue_tasks.is_empty() && !self.overdue_collapsed)
                                + usize::from(
                                    !completed_tasks.is_empty() && !self.completed_collapsed,
                                );
                            let fixed_chrome_h = if overdue_tasks.is_empty() { 0.0 } else { 40.0 }
                                + if completed_tasks.is_empty() {
                                    0.0
                                } else if self.completed_collapsed {
                                    41.0
                                } else {
                                    41.0 + 58.0
                                };
                            let list_h = ((avail_h - fixed_chrome_h).max(120.0))
                                / (sections_count.max(1) as f32);

                            // ── Active Tasks ─────────────────────────────────
                            if active_tasks.is_empty() {
                                let (empty_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(container_w, list_h),
                                    Sense::hover(),
                                );
                                ui.painter().text(
                                    empty_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "No tasks available",
                                    FontId::proportional(pt_to_px(11.0)),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 128),
                                );
                            } else {
                                ScrollArea::vertical()
                                    .id_salt("active_tasks_scroll")
                                    .max_height(list_h)
                                    .min_scrolled_height(list_h)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                                        for task in &active_tasks {
                                            self.render_task_card(
                                                ui,
                                                task,
                                                false,
                                                &mut toggle_comp,
                                                &mut toggle_track,
                                                &mut add_today_id,
                                                &mut edit_id,
                                            );
                                        }
                                    });
                            }

                            // ── Overdue Tasks Section ────────────────────────
                            if !overdue_tasks.is_empty() {
                                if self.render_section_header(
                                    ui,
                                    "overdue_hdr",
                                    self.overdue_collapsed,
                                    "Overdue",
                                    overdue_tasks.len(),
                                    Color32::from_rgb(0xc8, 0xc8, 0xcc),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 102),
                                ) {
                                    self.overdue_collapsed = !self.overdue_collapsed;
                                }
                                if !self.overdue_collapsed {
                                    ScrollArea::vertical()
                                        .id_salt("overdue_tasks_scroll")
                                        .max_height(list_h)
                                        .min_scrolled_height(list_h)
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                                            for task in &overdue_tasks {
                                                self.render_task_card(
                                                    ui,
                                                    task,
                                                    true,
                                                    &mut toggle_comp,
                                                    &mut toggle_track,
                                                    &mut add_today_id,
                                                    &mut edit_id,
                                                );
                                            }
                                        });
                                }
                            }

                            // ── Completed Tasks Section ──────────────────────
                            if !completed_tasks.is_empty() {
                                let (div_r, _) = ui.allocate_exact_size(
                                    Vec2::new(container_w, 1.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    div_r,
                                    CornerRadius::ZERO,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                                );
                                if self.render_section_header(
                                    ui,
                                    "completed_hdr",
                                    self.completed_collapsed,
                                    "Completed Tasks",
                                    completed_tasks.len(),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 230),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 153),
                                ) {
                                    self.completed_collapsed = !self.completed_collapsed;
                                }
                                if !self.completed_collapsed {
                                    ScrollArea::vertical()
                                        .id_salt("completed_tasks_scroll")
                                        .max_height(list_h)
                                        .min_scrolled_height(list_h)
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                                            for task in &completed_tasks {
                                                self.render_task_card(
                                                    ui,
                                                    task,
                                                    false,
                                                    &mut toggle_comp,
                                                    &mut toggle_track,
                                                    &mut add_today_id,
                                                    &mut edit_id,
                                                );
                                            }
                                        });

                                    // Archive button
                                    let (arch_row, _) = ui.allocate_exact_size(
                                        Vec2::new(container_w, 58.0),
                                        Sense::hover(),
                                    );
                                    let label = "✓ Move completed tasks to archive";
                                    let g = ui.fonts_mut(|f| {
                                        f.layout_no_wrap(
                                            label.to_string(),
                                            FontId::proportional(pt_to_px(10.0)),
                                            Color32::from_rgb(0xc8, 0xc8, 0xcc),
                                        )
                                    });
                                    let btn_rect = Rect::from_center_size(
                                        arch_row.center(),
                                        Vec2::new(g.size().x + 24.0, 34.0),
                                    );
                                    let r = ui.interact(
                                        btn_rect,
                                        ui.scope_id().with("archive_btn"),
                                        Sense::click(),
                                    );
                                    if r.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                    let bg = if r.is_pointer_button_down_on() {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 15)
                                    } else if r.hovered() {
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 8)
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    if bg != Color32::TRANSPARENT {
                                        ui.painter().rect_filled(
                                            btn_rect,
                                            CornerRadius::same(8),
                                            bg,
                                        );
                                    }
                                    ui.painter().text(
                                        btn_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        label,
                                        FontId::proportional(pt_to_px(10.0)),
                                        if r.hovered() {
                                            Color32::from_rgb(0xe8, 0xe8, 0xed)
                                        } else {
                                            Color32::from_rgb(0xc8, 0xc8, 0xcc)
                                        },
                                    );
                                    if r.clicked() {
                                        archive_req = true;
                                    }
                                }
                            }
                        },
                    );
                });

                // Apply deferred actions
                if let Some((tid, checked)) = toggle_comp {
                    self.pause_tracker_for_id(tid);
                    if checked {
                        self.service.tasks.mark_completed(tid);
                    } else if let Some(mut t) = self.service.tasks.get(tid) {
                        t.status = TaskStatus::Todo;
                        self.service.update_task(tid, &t);
                    }
                    self.refresh();
                }
                if let Some((tid, start)) = toggle_track {
                    if start {
                        self.start_tracker_for_id(tid);
                    } else {
                        self.pause_tracker_for_id(tid);
                    }
                }
                if let Some(tid) = add_today_id {
                    if let Some(mut t) = self.service.tasks.get(tid) {
                        t.due_date = Some(Local::now().date_naive());
                        self.service.update_task(tid, &t);
                    }
                    self.refresh();
                }
                if let Some(tid) = edit_id {
                    self.edit_task(ui.ctx(), tid);
                }
                if archive_req {
                    for t in self.service.tasks.list() {
                        if t.status == TaskStatus::Completed {
                            if let Some(id) = t.id {
                                self.service.delete_task(id);
                            }
                        }
                    }
                    self.refresh();
                }
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_section_header(
        &self,
        ui: &mut Ui,
        id_salt: &str,
        collapsed: bool,
        title: &str,
        count: usize,
        title_col: Color32,
        count_col: Color32,
    ) -> bool {
        let avail_w = ui.available_width();
        let (hdr_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 40.0), Sense::hover());

        let tg = ui.fonts_mut(|f| {
            f.layout_no_wrap(
                title.to_string(),
                FontId::new(pt_to_px(11.0), FontFamily::Name("bold".into())),
                title_col,
            )
        });
        let cg = ui.fonts_mut(|f| {
            f.layout_no_wrap(
                format!("({count})"),
                FontId::proportional(pt_to_px(10.0)),
                count_col,
            )
        });

        let total_w = 20.0 + 6.0 + tg.size().x + 5.0 + cg.size().x;
        let x0 = hdr_rect.center().x - total_w * 0.5;
        let cy = hdr_rect.center().y;

        let btn_rect = Rect::from_min_size(Pos2::new(x0, cy - 10.0), Vec2::splat(20.0));
        let resp = ui.interact(btn_rect, ui.scope_id().with(id_salt), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().text(
            btn_rect.center(),
            egui::Align2::CENTER_CENTER,
            if collapsed { "▶" } else { "▼" },
            FontId::proportional(12.0),
            if resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xc8, 0xc8, 0xcc)
            },
        );
        ui.painter()
            .galley(Pos2::new(x0 + 26.0, cy - tg.size().y * 0.5), tg, title_col);
        ui.painter().galley(
            Pos2::new(x0 + 26.0 + tg_w_helper(ui, title) + 5.0, cy - cg.size().y * 0.5),
            cg,
            count_col,
        );

        resp.clicked()
    }

    #[allow(clippy::too_many_arguments)]
    fn render_task_card(
        &self,
        ui: &mut Ui,
        task: &Task,
        is_overdue: bool,
        toggle_comp: &mut Option<(i64, bool)>,
        toggle_track: &mut Option<(i64, bool)>,
        add_today_id: &mut Option<i64>,
        edit_id: &mut Option<i64>,
    ) {
        let Some(tid) = task.id else { return };
        let is_completed = task.status == TaskStatus::Completed;
        let is_tracking = self.active_tracker_start_times.contains_key(&tid);

        let avail_w = ui.available_width();
        let card_h = if is_tracking { 78.0 } else { 64.0 };
        let (outer_rect, _) =
            ui.allocate_exact_size(Vec2::new(avail_w, card_h + 8.0), Sense::hover());
        let card_rect = Rect::from_min_max(
            Pos2::new(outer_rect.left() + 16.0, outer_rect.top() + 4.0),
            Pos2::new(outer_rect.right() - 16.0, outer_rect.bottom() - 4.0),
        );

        let card_resp = ui.interact(card_rect, ui.scope_id().with(("task_card", tid)), Sense::click());
        let card_hovered = ui.rect_contains_pointer(card_rect);

        let (bg, border) = if is_completed {
            (
                if card_hovered {
                    Color32::from_rgb(0x1c, 0x1c, 0x1e)
                } else {
                    Color32::from_rgb(0x16, 0x16, 0x18)
                },
                Color32::from_rgba_unmultiplied(255, 255, 255, if card_hovered { 18 } else { 10 }),
            )
        } else if is_overdue {
            (
                if card_hovered {
                    Color32::from_rgb(0x25, 0x22, 0x23)
                } else {
                    Color32::from_rgb(0x1e, 0x1c, 0x1c)
                },
                Color32::from_rgba_unmultiplied(255, 255, 255, if card_hovered { 43 } else { 23 }),
            )
        } else {
            (
                if card_hovered {
                    Color32::from_rgb(0x24, 0x24, 0x27)
                } else {
                    Color32::from_rgb(0x1c, 0x1c, 0x1e)
                },
                Color32::from_rgba_unmultiplied(255, 255, 255, if card_hovered { 41 } else { 20 }),
            )
        };

        ui.painter().rect(
            card_rect,
            CornerRadius::same(10),
            bg,
            Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );

        if card_resp.double_clicked() && !is_completed {
            *edit_id = Some(tid);
        }

        // CircleCheck (20x20) — aligned with Python where the 0px accent strip takes no visible bar
        let inner = card_rect.shrink2(Vec2::new(16.0, 12.0));
        let cb_rect = Rect::from_center_size(
            Pos2::new(inner.left() + 14.0, inner.center().y),
            Vec2::splat(20.0),
        );
        let cb_resp = ui.interact(cb_rect, ui.scope_id().with(("task_cb", tid)), Sense::click());
        if cb_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        ui.painter().circle_stroke(
            cb_rect.center(),
            9.0,
            Stroke::new(2.0, Color32::from_rgb(0x3a, 0x3a, 0x3c)),
        );
        if is_completed {
            let w = cb_rect.width();
            let h = cb_rect.height();
            let p1 = Pos2::new(cb_rect.left() + w * 0.28, cb_rect.top() + h * 0.55);
            let p2 = Pos2::new(cb_rect.left() + w * 0.45, cb_rect.top() + h * 0.72);
            let p3 = Pos2::new(cb_rect.left() + w * 0.75, cb_rect.top() + h * 0.32);
            let tick = Stroke::new(2.0, Color32::WHITE);
            ui.painter().line_segment([p1, p2], tick);
            ui.painter().line_segment([p2, p3], tick);
        }
        if cb_resp.clicked() {
            *toggle_comp = Some((tid, !is_completed));
        }

        // Right controls calculation (right-to-left)
        let mut right_x = inner.right();

        // Optional "Add to today" button on overdue cards
        if is_overdue {
            let text = "↺  Add to today";
            let g = ui.fonts_mut(|f| {
                f.layout_no_wrap(
                    text.to_string(),
                    FontId::proportional(pt_to_px(8.0)),
                    Color32::from_rgb(0xc8, 0xc8, 0xcc),
                )
            });
            let bw = g.size().x + 20.0;
            let b_rect = Rect::from_min_size(
                Pos2::new(right_x - bw, inner.center().y - 12.0),
                Vec2::new(bw, 24.0),
            );
            let b_resp = ui.interact(b_rect, ui.scope_id().with(("add_today", tid)), Sense::click());
            if b_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let (bbg, bbd, bfg) = if b_resp.is_pointer_button_down_on() {
                (
                    Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 36),
                    Color32::WHITE,
                )
            } else if b_resp.hovered() {
                (
                    Color32::from_rgba_unmultiplied(255, 255, 255, 33),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 66),
                    Color32::WHITE,
                )
            } else {
                (
                    Color32::from_rgba_unmultiplied(255, 255, 255, 15),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 36),
                    Color32::from_rgb(0xc8, 0xc8, 0xcc),
                )
            };
            ui.painter().rect(
                b_rect,
                CornerRadius::same(8),
                bbg,
                Stroke::new(1.0, bbd),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                b_rect.center(),
                egui::Align2::CENTER_CENTER,
                text,
                FontId::proportional(pt_to_px(8.0)),
                bfg,
            );
            if b_resp.clicked() {
                *add_today_id = Some(tid);
            }
            right_x = b_rect.left() - 8.0;
            ui.painter().line_segment(
                [
                    Pos2::new(right_x, inner.center().y - 9.0),
                    Pos2::new(right_x, inner.center().y + 9.0),
                ],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
            );
            right_x -= 9.0;
        }

        // Optional due date chip
        if let Some(due) = task.due_date {
            let today = Local::now().date_naive();
            let today_flag = due == today;
            let overdue_flag = due < today;
            let (chip_col, chip_bg, chip_bd, icon, d_str) = if today_flag || overdue_flag {
                (
                    TEXT_PRIMARY,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 51),
                    "⚑",
                    if today_flag {
                        "Today".to_string()
                    } else {
                        due.format("%d %b").to_string().trim_start_matches('0').to_string()
                    },
                )
            } else {
                (
                    Color32::from_rgb(0x63, 0x63, 0x66),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                    "◷",
                    due.format("%d %b").to_string().trim_start_matches('0').to_string(),
                )
            };
            let chip_txt = format!("{icon}  {d_str}");
            let cg = ui.fonts_mut(|f| {
                f.layout_no_wrap(
                    chip_txt.clone(),
                    FontId::proportional(pt_to_px(8.5)),
                    chip_col,
                )
            });
            let cw = cg.size().x + 18.0;
            let c_rect = Rect::from_min_size(
                Pos2::new(right_x - cw, inner.center().y - 11.0),
                Vec2::new(cw, 22.0),
            );
            ui.painter().rect(
                c_rect,
                CornerRadius::same(8),
                chip_bg,
                Stroke::new(1.0, chip_bd),
                egui::StrokeKind::Inside,
            );
            ui.painter().galley(
                Pos2::new(c_rect.left() + 8.0, c_rect.center().y - cg.size().y * 0.5),
                cg,
                chip_col,
            );
            right_x = c_rect.left() - 8.0;
            ui.painter().line_segment(
                [
                    Pos2::new(right_x, inner.center().y - 9.0),
                    Pos2::new(right_x, inner.center().y + 9.0),
                ],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
            );
            right_x -= 9.0;
        }

        // Tracker play/pause button (28x28)
        let trk_rect = Rect::from_min_size(
            Pos2::new(right_x - 28.0, inner.center().y - 14.0),
            Vec2::splat(28.0),
        );
        let trk_enabled = !is_completed && !is_overdue;
        let trk_resp = ui.interact(
            trk_rect,
            ui.scope_id().with(("task_trk", tid)),
            if trk_enabled { Sense::click() } else { Sense::hover() },
        );
        if trk_enabled && trk_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let (tbg, tfg) = if is_tracking {
            (
                Color32::from_rgba_unmultiplied(
                    255,
                    255,
                    255,
                    if trk_resp.hovered() { 41 } else { 26 },
                ),
                Color32::WHITE,
            )
        } else {
            (
                Color32::from_rgba_unmultiplied(
                    255,
                    255,
                    255,
                    if trk_enabled && trk_resp.hovered() { 31 } else { 15 },
                ),
                if trk_enabled && trk_resp.hovered() {
                    TEXT_PRIMARY
                } else {
                    Color32::from_rgb(0x63, 0x63, 0x66)
                },
            )
        };
        ui.painter().circle_filled(trk_rect.center(), 14.0, tbg);
        let tc = trk_rect.center();
        if is_tracking {
            // Pause two bars
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(tc.x - 3.5, tc.y - 4.0), Vec2::new(2.2, 8.0)),
                CornerRadius::ZERO,
                tfg,
            );
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(tc.x + 1.3, tc.y - 4.0), Vec2::new(2.2, 8.0)),
                CornerRadius::ZERO,
                tfg,
            );
        } else {
            // Play triangle
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(tc.x - 3.0, tc.y - 4.5),
                    Pos2::new(tc.x + 4.5, tc.y),
                    Pos2::new(tc.x - 3.0, tc.y + 4.5),
                ],
                tfg,
                Stroke::NONE,
            ));
        }
        if trk_enabled && trk_resp.clicked() {
            *toggle_track = Some((tid, !is_tracking));
        }
        right_x = trk_rect.left() - 8.0;

        // Tracked duration label
        let mut total_sec = task.total_tracked_seconds;
        if let Some(start) = self.active_tracker_start_times.get(&tid) {
            total_sec += (Local::now() - *start).num_seconds().max(0);
        }
        let dur_txt = if is_tracking {
            format!("● {}", Self::format_duration(total_sec))
        } else {
            Self::format_duration(total_sec)
        };
        let dur_col = if is_tracking {
            Color32::WHITE
        } else {
            Color32::from_rgb(0x63, 0x63, 0x66)
        };
        let dg = ui.fonts_mut(|f| {
            f.layout_no_wrap(dur_txt, FontId::proportional(pt_to_px(8.5)), dur_col)
        });
        let dur_w = dg.size().x.max(52.0);
        ui.painter().galley(
            Pos2::new(right_x - dg.size().x, inner.center().y - dg.size().y * 0.5),
            dg,
            dur_col,
        );
        right_x -= dur_w + 12.0;

        // Text column (Title + Description + optional Tracking badge)
        let text_x = cb_rect.right() + 18.0;
        let text_max_w = (right_x - text_x).max(20.0);

        let title_col = if is_completed {
            Color32::from_rgb(0x48, 0x48, 0x48)
        } else if is_overdue {
            Color32::from_rgb(0xc8, 0xc8, 0xcc)
        } else {
            TEXT_PRIMARY
        };
        let title_font = FontId::new(pt_to_px(10.5), FontFamily::Proportional);
        let title_g = layout_elided_galley(ui, &task.title, title_font, title_col, text_max_w);
        let title_pos = Pos2::new(text_x, inner.top());
        let title_w = title_g.size().x;
        let title_h = title_g.size().y;
        ui.painter().galley(title_pos, title_g, title_col);
        if is_completed {
            let sy = title_pos.y + title_h * 0.55;
            ui.painter().line_segment(
                [Pos2::new(title_pos.x, sy), Pos2::new(title_pos.x + title_w, sy)],
                Stroke::new(1.0, title_col),
            );
        }

        let desc_str = if task.description.trim().is_empty() {
            "No description"
        } else {
            task.description.trim()
        };
        let desc_col = if is_completed {
            Color32::from_rgb(0x48, 0x48, 0x48)
        } else {
            Color32::from_rgb(0x70, 0x70, 0x75)
        };
        let desc_g = layout_elided_galley(
            ui,
            desc_str,
            FontId::proportional(pt_to_px(8.5)),
            desc_col,
            text_max_w,
        );
        let desc_y = title_pos.y + title_h + 3.0;
        let desc_h = desc_g.size().y;
        ui.painter()
            .galley(Pos2::new(text_x, desc_y), desc_g, desc_col);

        if is_tracking {
            ui.painter().text(
                Pos2::new(text_x, desc_y + desc_h + 4.0),
                egui::Align2::LEFT_TOP,
                "● Tracking",
                FontId::proportional(pt_to_px(7.5)),
                Color32::from_rgb(0x8e, 0x8e, 0x93),
            );
        }
    }

    fn format_duration(seconds: i64) -> String {
        if seconds <= 0 {
            return "0s".to_string();
        }
        let h = seconds / 3600;
        let m = (seconds % 3600) / 60;
        let s = seconds % 60;
        if h > 0 {
            format!("{h}h {m}m")
        } else if m > 0 {
            format!("{m}m {s}s")
        } else {
            format!("{s}s")
        }
    }

    fn show_form(ui: &mut Ui, form: &mut TaskFormState) -> Option<Task> {
        let mut out = None;

        egui::Panel::bottom("task_drawer_btns")
            .exact_size(56.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.add_space(12.0);
                let (b_rect, b_resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
                if b_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                ui.painter().rect_filled(
                    b_rect,
                    CornerRadius::same(6),
                    if b_resp.hovered() {
                        Color32::from_rgb(0x35, 0x35, 0x38)
                    } else {
                        Color32::from_rgb(0x2a, 0x2a, 0x2c)
                    },
                );
                ui.painter().text(
                    b_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    if form.original.is_some() {
                        "Save Task"
                    } else {
                        "Create Task"
                    },
                    FontId::new(pt_to_px(10.0), FontFamily::Name("semibold".into())),
                    Color32::WHITE,
                );
                if b_resp.clicked() {
                    out = Some(Self::build_task_from_form(form));
                }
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
                    let r = Frame::NONE
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut form.title)
                                    .hint_text("Enter task title")
                                    .frame(Frame::NONE)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::proportional(pt_to_px(10.0)))
                                    .text_color(Color32::WHITE),
                            )
                        })
                        .inner;
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        out = Some(Self::build_task_from_form(form));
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
                            ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::multiline(&mut form.description)
                                        .hint_text("Enter task description")
                                        .frame(Frame::NONE)
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(5)
                                        .font(FontId::proportional(pt_to_px(10.0)))
                                        .text_color(Color32::WHITE),
                                );
                            });
                        });
                });

                // Due Date
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                        let (cb_r, cb_resp) =
                            ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                        if cb_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        ui.painter().rect(
                            cb_r,
                            CornerRadius::same(3),
                            if form.due_enabled {
                                Color32::from_rgb(0x4a, 0x4a, 0x4e)
                            } else {
                                INPUT_BG
                            },
                            Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 60),
                            ),
                            egui::StrokeKind::Inside,
                        );
                        if form.due_enabled {
                            let tick = Stroke::new(1.8, Color32::WHITE);
                            ui.painter().line_segment(
                                [
                                    Pos2::new(cb_r.left() + 3.5, cb_r.top() + 8.5),
                                    Pos2::new(cb_r.left() + 6.5, cb_r.top() + 11.5),
                                ],
                                tick,
                            );
                            ui.painter().line_segment(
                                [
                                    Pos2::new(cb_r.left() + 6.5, cb_r.top() + 11.5),
                                    Pos2::new(cb_r.left() + 12.5, cb_r.top() + 4.5),
                                ],
                                tick,
                            );
                        }
                        if cb_resp.clicked() {
                            form.due_enabled = !form.due_enabled;
                        }
                        ui.label(
                            egui::RichText::new("Has due date")
                                .color(TEXT_PRIMARY)
                                .font(FontId::proportional(pt_to_px(9.5))),
                        );
                    });

                    Frame::NONE
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut form.due_date_str)
                                    .hint_text("M/D/YYYY or YYYY-MM-DD")
                                    .frame(Frame::NONE)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::proportional(pt_to_px(10.0)))
                                    .text_color(Color32::WHITE),
                            );
                            if resp.changed() {
                                if let Some(d) = parse_flexible_date(&form.due_date_str) {
                                    form.due_date = d;
                                }
                            }
                        });
                });
            });

        out
    }

    fn build_task_from_form(form: &TaskFormState) -> Task {
        let due_date = if form.due_enabled {
            Some(parse_flexible_date(&form.due_date_str).unwrap_or(form.due_date))
        } else {
            None
        };
        let title = form.title.trim();
        Task {
            id: form.original.as_ref().and_then(|t| t.id),
            title: if title.is_empty() {
                "Untitled task".to_string()
            } else {
                title.to_string()
            },
            description: form.description.trim().to_string(),
            due_date,
            status: form
                .original
                .as_ref()
                .map_or(TaskStatus::Todo, |t| t.status),
            total_tracked_seconds: form
                .original
                .as_ref()
                .map_or(0, |t| t.total_tracked_seconds),
        }
    }
}

fn parse_flexible_date(s: &str) -> Option<NaiveDate> {
    let s = s.trim();
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(s, "%m/%d/%Y"))
        .or_else(|_| NaiveDate::parse_from_str(s, "%d/%m/%Y"))
        .ok()
}

fn tg_w_helper(ui: &Ui, text: &str) -> f32 {
    ui.fonts_mut(|f| {
        f.layout_no_wrap(
            text.to_string(),
            FontId::new(pt_to_px(11.0), FontFamily::Name("bold".into())),
            Color32::WHITE,
        )
        .size()
        .x
    })
}

use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, Duration, Local, NaiveDate};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Margin, Pos2, Rect,
    ScrollArea, Sense, Stroke, TextureHandle, Ui, Vec2,
};

use crate::core::models::DiaryEntry;
use crate::core::services::ProductivityService;
use crate::core::theme::pt_to_px;
use super::helper::icons::{layout_elided_galley, load_svg_texture};
use super::helper::sidebar::{_ICON_CHEVRONS_LEFT, _ICON_CHEVRONS_RIGHT};

const BG: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const RIGHT_BG: Color32 = Color32::from_rgb(0x0a, 0x0a, 0x0a);
const CARD_HOV: Color32 = Color32::from_rgba_premultiplied(6, 6, 6, 6);
const CARD_SEL: Color32 = Color32::from_rgba_premultiplied(13, 13, 13, 13);
const BORDER_SEL: Color32 = Color32::from_rgba_premultiplied(56, 56, 56, 56);
const DIVIDER: Color32 = Color32::from_rgba_premultiplied(13, 13, 13, 13);
const T_PRI: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xed);
const T_SEC: Color32 = Color32::from_rgb(0x8e, 0x8e, 0x93);
const T_TER: Color32 = Color32::from_rgb(0x48, 0x48, 0x4a);
const T_DIM: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2c);

const SIDEBAR_W: f32 = 280.0;
const AUTOSAVE_SECS: f64 = 0.85;

pub struct DiaryPage {
    pub service: ProductivityService,
    pub current_date: NaiveDate,
    pub content: String,
    pub sidebar_visible: bool,
    loaded_entry: Option<DiaryEntry>,
    entries_cache: Vec<DiaryEntry>,
    dirty_since: Option<f64>,
    chev_left_tex: Option<TextureHandle>,
    chev_right_tex: Option<TextureHandle>,
}

impl DiaryPage {
    pub fn new(service: ProductivityService) -> Self {
        let today = Local::now().date_naive();
        let mut page = Self {
            service,
            current_date: today,
            content: String::new(),
            sidebar_visible: true,
            loaded_entry: None,
            entries_cache: Vec::new(),
            dirty_since: None,
            chev_left_tex: None,
            chev_right_tex: None,
        };
        page.nav_to(today);
        page
    }

    fn setup_icons(&mut self, ctx: &egui::Context) {
        if self.chev_left_tex.is_none() {
            self.chev_left_tex = load_svg_texture(ctx, "diary_chev_l", _ICON_CHEVRONS_LEFT, 28);
            self.chev_right_tex = load_svg_texture(ctx, "diary_chev_r", _ICON_CHEVRONS_RIGHT, 28);
        }
    }

    pub fn on_navigated_to(&mut self) {
        self.refresh();
    }

    pub fn refresh(&mut self) {
        self.refresh_sidebar();
    }

    pub fn nav_to(&mut self, d: NaiveDate) {
        if self.dirty_since.is_some() {
            self.dirty_since = None;
            self.do_save();
        }
        self.current_date = d;
        let entry = self.service.get_diary_entry(d);
        self.content = entry.as_ref().map(|e| e.content.clone()).unwrap_or_default();
        self.loaded_entry = entry;
        self.dirty_since = None;
        self.refresh_sidebar();
    }

    pub fn set_sidebar_visible(&mut self, visible: bool) {
        self.sidebar_visible = visible;
    }

    fn refresh_sidebar(&mut self) {
        self.entries_cache = self.service.list_diary_entries();
    }

    fn do_save(&mut self) {
        if self.content.trim().is_empty() {
            if let Some(entry) = self.loaded_entry.take()
                && let Some(id) = entry.id
            {
                self.service.delete_diary_entry(id);
                self.refresh_sidebar();
            }
            return;
        }
        if let Some(mut existing) = self.loaded_entry.clone() {
            existing.content = self.content.clone();
            self.service.update_diary_entry(&existing);
            self.loaded_entry = Some(existing);
        } else {
            let mut new_entry = DiaryEntry {
                id: None,
                entry_date: self.current_date,
                content: self.content.clone(),
            };
            let new_id = self.service.create_diary_entry(&new_entry);
            new_entry.id = Some(new_id);
            self.loaded_entry = Some(new_entry);
        }
        self.refresh_sidebar();
    }

    fn delete_current_entry(&mut self) {
        self.dirty_since = None;
        if let Some(entry) = self.loaded_entry.take()
            && let Some(id) = entry.id
        {
            self.service.delete_diary_entry(id);
        }
        self.content.clear();
        self.refresh_sidebar();
    }

    pub fn flush_pending_save(&mut self) {
        if self.dirty_since.take().is_some() {
            self.do_save();
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.setup_icons(ui.ctx());

        // Check debounce auto-save timer
        if let Some(t0) = self.dirty_since {
            let now = ui.ctx().input(|i| i.time);
            if now - t0 >= AUTOSAVE_SECS {
                self.dirty_since = None;
                self.do_save();
            } else {
                let rem = (AUTOSAVE_SECS - (now - t0)).max(0.02);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(rem));
            }
        }

        let full_rect = ui.max_rect();
        ui.painter().rect_filled(full_rect, 0.0, RIGHT_BG);

        let mut clicked_date: Option<NaiveDate> = None;
        let mut toggle_sidebar = false;

        if self.sidebar_visible {
            egui::Panel::left("diary_sidebar")
                .exact_size(SIDEBAR_W)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::NONE.fill(BG))
                .show(ui, |ui| {
                    let s_rect = ui.max_rect();
                    ui.painter().rect_filled(s_rect, 0.0, BG);
                    ui.painter().line_segment(
                        [s_rect.right_top(), s_rect.right_bottom()],
                        Stroke::new(1.0, DIVIDER),
                    );
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    // Sidebar header (50px height, 14px horizontal margins)
                    let (hdr_rect, _) =
                        ui.allocate_exact_size(Vec2::new(SIDEBAR_W, 50.0), Sense::hover());
                    ui.painter().text(
                        Pos2::new(hdr_rect.left() + 14.0, hdr_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Journal",
                        FontId::new(pt_to_px(16.0), FontFamily::Name("bold".into())),
                        T_PRI,
                    );

                    let btn_rect = Rect::from_center_size(
                        Pos2::new(hdr_rect.right() - 14.0 - 13.0, hdr_rect.center().y),
                        Vec2::splat(26.0),
                    );
                    let btn_resp = ui.interact(
                        btn_rect,
                        ui.scope_id().with("diary_sb_collapse"),
                        Sense::click(),
                    );
                    if btn_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            btn_rect,
                            CornerRadius::same(5),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                        );
                    }
                    if let Some(tex) = &self.chev_left_tex {
                        ui.painter().image(
                            tex.id(),
                            Rect::from_center_size(btn_rect.center(), Vec2::splat(14.0)),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if btn_resp.on_hover_text("Toggle sidebar").clicked() {
                        toggle_sidebar = true;
                    }

                    // Entries list grouped newest-first by month
                    let today = Local::now().date_naive();
                    let mut date_map: HashMap<NaiveDate, Option<&DiaryEntry>> = HashMap::new();
                    for e in &self.entries_cache {
                        date_map.insert(e.entry_date, Some(e));
                    }
                    date_map.entry(today).or_insert(None);

                    let mut sorted_dates: Vec<NaiveDate> = date_map.keys().copied().collect();
                    sorted_dates.sort_by(|a, b| b.cmp(a));

                    // Group by (year, month) preserving descending order
                    let mut months: BTreeMap<(i32, u32), Vec<NaiveDate>> = BTreeMap::new();
                    for d in sorted_dates {
                        months.entry((-d.year(), 13 - d.month())).or_default().push(d);
                    }

                    ScrollArea::vertical()
                        .id_salt("diary_entries_scroll")
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            ui.add_space(6.0);

                            for (_k, dates_in_month) in months {
                                if let Some(first_d) = dates_in_month.first() {
                                    let month_title =
                                        first_d.format("%B %Y").to_string().to_uppercase();
                                    let (m_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(SIDEBAR_W - 1.0, 30.0),
                                        Sense::hover(),
                                    );
                                    // padding: 14px 14px 4px 14px
                                    ui.painter().text(
                                        Pos2::new(m_rect.left() + 14.0, m_rect.bottom() - 4.0),
                                        egui::Align2::LEFT_BOTTOM,
                                        month_title,
                                        FontId::new(
                                            pt_to_px(6.5),
                                            FontFamily::Name("bold".into()),
                                        ),
                                        T_DIM,
                                    );
                                }

                                for d in dates_in_month {
                                    let is_sel = d == self.current_date;
                                    let is_today = d == today;
                                    let snippet = if is_sel {
                                        self.content.as_str()
                                    } else {
                                        date_map
                                            .get(&d)
                                            .and_then(|e| e.map(|x| x.content.as_str()))
                                            .unwrap_or("")
                                    };
                                    if self.show_entry_item(ui, d, snippet, is_sel, is_today) {
                                        clicked_date = Some(d);
                                    }
                                }
                            }
                            ui.add_space(14.0);
                        });
                });
        }

        // Right writing pane
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(RIGHT_BG))
            .show(ui, |ui| {
                let pane_rect = ui.max_rect();
                ui.painter().rect_filled(pane_rect, 0.0, RIGHT_BG);
                ui.spacing_mut().item_spacing = Vec2::ZERO;

                let today = Local::now().date_naive();

                // ── Bottom footer (36px) + 1px divider above it ───────────────
                egui::Panel::bottom("diary_footer")
                    .exact_size(37.0)
                    .resizable(false)
                    .show_separator_line(false)
                    .frame(Frame::NONE)
                    .show(ui, |ui| {
                        let f_top = ui.max_rect().top();
                        ui.painter().line_segment(
                            [
                                Pos2::new(ui.max_rect().left(), f_top),
                                Pos2::new(ui.max_rect().right(), f_top),
                            ],
                            Stroke::new(1.0, DIVIDER),
                        );
                        let foot_rect = Rect::from_min_max(
                            Pos2::new(ui.max_rect().left(), f_top + 1.0),
                            ui.max_rect().right_bottom(),
                        );
                        ui.painter().rect_filled(foot_rect, 0.0, BG);

                        let words = if self.content.trim().is_empty() {
                            0
                        } else {
                            self.content.split_whitespace().count()
                        };
                        let word_txt = if words == 1 {
                            "1 word".to_string()
                        } else {
                            format!("{words} words")
                        };
                        ui.painter().text(
                            Pos2::new(foot_rect.left() + 56.0, foot_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            word_txt,
                            FontId::new(pt_to_px(7.5), FontFamily::Monospace),
                            T_TER,
                        );

                        // Right-side status & Delete entry
                        let (status_txt, status_col) = if self.dirty_since.is_some() {
                            ("Unsaved", T_SEC)
                        } else if self.loaded_entry.is_some() {
                            ("Saved", T_TER)
                        } else {
                            ("", T_TER)
                        };

                        let status_galley = ui.fonts_mut(|f| {
                            f.layout_no_wrap(
                                status_txt.to_string(),
                                FontId::new(pt_to_px(7.5), FontFamily::Monospace),
                                status_col,
                            )
                        });
                        let status_x = foot_rect.right() - 56.0 - status_galley.size().x;
                        if !status_txt.is_empty() {
                            ui.painter().galley(
                                Pos2::new(
                                    status_x,
                                    foot_rect.center().y - status_galley.size().y * 0.5,
                                ),
                                status_galley,
                                status_col,
                            );
                        }

                        if self.loaded_entry.is_some() {
                            let del_galley = ui.fonts_mut(|f| {
                                f.layout_no_wrap(
                                    "Delete entry".to_string(),
                                    FontId::new(pt_to_px(7.5), FontFamily::Monospace),
                                    T_TER,
                                )
                            });
                            let del_w = del_galley.size().x;
                            let del_rect = Rect::from_min_size(
                                Pos2::new(status_x - 18.0 - del_w, foot_rect.top()),
                                Vec2::new(del_w, foot_rect.height()),
                            );
                            let del_resp = ui.interact(
                                del_rect,
                                ui.scope_id().with("diary_delete_entry"),
                                Sense::click(),
                            );
                            let del_col = if del_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                Color32::from_rgb(0x7a, 0x35, 0x35)
                            } else {
                                T_TER
                            };
                            ui.painter().text(
                                del_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "Delete entry",
                                FontId::new(pt_to_px(7.5), FontFamily::Monospace),
                                del_col,
                            );
                            if del_resp.clicked() {
                                self.delete_current_entry();
                            }
                        }
                    });

                // ── Top navigation bar (56px) ──────────────────────────────────
                let (nav_rect, _) = ui.allocate_exact_size(
                    Vec2::new(pane_rect.width(), 56.0),
                    Sense::hover(),
                );
                let inner_left = nav_rect.left() + 56.0;
                let inner_right = nav_rect.right() - 56.0;

                // Prev arrow '‹' (28x28)
                let prev_rect = Rect::from_center_size(
                    Pos2::new(inner_left + 14.0, nav_rect.center().y),
                    Vec2::splat(28.0),
                );
                let prev_resp =
                    ui.interact(prev_rect, ui.scope_id().with("diary_prev_day"), Sense::click());
                let prev_col = if prev_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    T_PRI
                } else {
                    T_TER
                };
                ui.painter().text(
                    prev_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "‹",
                    FontId::new(pt_to_px(18.0), FontFamily::Proportional),
                    prev_col,
                );
                if prev_resp.clicked() {
                    clicked_date = Some(self.current_date - Duration::days(1));
                }

                // Next arrow '›' (28x28)
                let can_next = self.current_date < today;
                let next_rect = Rect::from_center_size(
                    Pos2::new(inner_right - 14.0, nav_rect.center().y),
                    Vec2::splat(28.0),
                );
                let next_resp = ui.interact(
                    next_rect,
                    ui.scope_id().with("diary_next_day"),
                    if can_next { Sense::click() } else { Sense::hover() },
                );
                let next_col = if !can_next {
                    T_DIM
                } else if next_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    T_PRI
                } else {
                    T_TER
                };
                ui.painter().text(
                    next_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "›",
                    FontId::new(pt_to_px(18.0), FontFamily::Proportional),
                    next_col,
                );
                if can_next && next_resp.clicked() {
                    clicked_date = Some(self.current_date + Duration::days(1));
                }

                // "Today" button immediately left of next_arrow - 16px
                let today_galley = ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        "Today".to_string(),
                        FontId::new(pt_to_px(8.0), FontFamily::Proportional),
                        T_PRI,
                    )
                });
                let today_w = today_galley.size().x + 8.0;
                let today_btn_rect = Rect::from_center_size(
                    Pos2::new(next_rect.left() - 16.0 - today_w * 0.5, nav_rect.center().y),
                    Vec2::new(today_w, 26.0),
                );
                let today_resp =
                    ui.interact(today_btn_rect, ui.scope_id().with("diary_today_btn"), Sense::click());
                if today_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let today_col = if self.current_date == today {
                    T_PRI
                } else if today_resp.hovered() {
                    T_SEC
                } else {
                    T_TER
                };
                ui.painter().text(
                    today_btn_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Today",
                    FontId::new(pt_to_px(8.0), FontFamily::Proportional),
                    today_col,
                );
                if today_resp.clicked() {
                    clicked_date = Some(today);
                }

                // Centered date label between prev_arrow+16 and today_btn
                let center_area = Rect::from_min_max(
                    Pos2::new(prev_rect.right() + 16.0, nav_rect.top()),
                    Pos2::new(today_btn_rect.left(), nav_rect.bottom()),
                );
                let date_str = self.current_date.format("%A, %d %B %Y").to_string();
                ui.painter().text(
                    center_area.center(),
                    egui::Align2::CENTER_CENTER,
                    date_str,
                    FontId::new(pt_to_px(11.0), FontFamily::Name("semibold".into())),
                    T_PRI,
                );

                // Floating expand toggle at (16, 15) when sidebar is hidden
                if !self.sidebar_visible {
                    let float_rect = Rect::from_min_size(
                        Pos2::new(pane_rect.left() + 16.0, pane_rect.top() + 15.0),
                        Vec2::splat(26.0),
                    );
                    let float_resp = ui.interact(
                        float_rect,
                        ui.scope_id().with("diary_sb_expand"),
                        Sense::click(),
                    );
                    if float_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            float_rect,
                            CornerRadius::same(5),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                        );
                    }
                    if let Some(tex) = &self.chev_right_tex {
                        ui.painter().image(
                            tex.id(),
                            Rect::from_center_size(float_rect.center(), Vec2::splat(14.0)),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if float_resp.on_hover_text("Show sidebar").clicked() {
                        toggle_sidebar = true;
                    }
                }

                // ── Editor area: margins (56, 28, 56, 16) ──────────────────────
                Frame::NONE
                    .inner_margin(Margin {
                        left: 56,
                        right: 56,
                        top: 28,
                        bottom: 16,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;

                        let delta = (today - self.current_date).num_days();
                        let sub_text = if self.current_date == today {
                            "TODAY".to_string()
                        } else if delta == 1 {
                            "YESTERDAY".to_string()
                        } else if (2..=6).contains(&delta) {
                            format!("{delta} DAYS AGO")
                        } else if self.current_date < today {
                            self.current_date.format("%B %Y").to_string().to_uppercase()
                        } else {
                            String::new()
                        };

                        ui.label(
                            egui::RichText::new(sub_text)
                                .font(FontId::new(pt_to_px(7.0), FontFamily::Name("bold".into())))
                                .color(T_TER),
                        );
                        ui.add_space(22.0);

                        ScrollArea::vertical()
                            .id_salt("diary_editor_scroll")
                            .auto_shrink([false, false])
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                            )
                            .show(ui, |ui| {
                                let font_sz = pt_to_px(12.0);
                                let avail = ui.available_size();
                                let resp = crate::core::theme::show_lined_multiline_editor(
                                    ui,
                                    ui.scope_id().with(("diary_editor", self.current_date)),
                                    &mut self.content,
                                    FontId::new(font_sz, FontFamily::Name("georgia".into())),
                                    1.8,
                                    T_PRI,
                                    "What's on your mind?\n\nCapture today's thoughts, wins, reflections, gratitude…",
                                    Color32::from_rgb(0x48, 0x48, 0x4a),
                                    Vec2::new(avail.x, avail.y.max(200.0)),
                                );
                                if resp.changed() {
                                    self.dirty_since = Some(ui.ctx().input(|i| i.time));
                                    ui.ctx().request_repaint();
                                }
                            });
                    });
            });

        if toggle_sidebar {
            self.sidebar_visible = !self.sidebar_visible;
        }
        if let Some(d) = clicked_date {
            self.nav_to(d);
        }
    }

    fn show_entry_item(
        &self,
        ui: &mut Ui,
        entry_date: NaiveDate,
        snippet: &str,
        selected: bool,
        is_today: bool,
    ) -> bool {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(SIDEBAR_W - 1.0, 56.0), Sense::click());
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        if selected {
            ui.painter().rect_filled(rect, 0.0, CARD_SEL);
            let bar = Rect::from_min_size(rect.left_top(), Vec2::new(2.0, rect.height()));
            ui.painter().rect_filled(bar, 0.0, BORDER_SEL);
        } else if hovered {
            ui.painter().rect_filled(rect, 0.0, CARD_HOV);
        }

        let pri_color = if selected || hovered { T_PRI } else { T_SEC };
        let inner = rect.shrink2(Vec2::new(14.0, 0.0));

        // Date column (34px wide)
        let date_box = Rect::from_min_size(
            Pos2::new(inner.left(), inner.center().y - 16.0),
            Vec2::new(34.0, 32.0),
        );
        ui.painter().text(
            Pos2::new(date_box.center().x, date_box.top() + 10.0),
            egui::Align2::CENTER_CENTER,
            format!("{:02}", entry_date.day()),
            FontId::new(
                pt_to_px(11.0),
                if is_today {
                    FontFamily::Name("bold".into())
                } else {
                    FontFamily::Monospace
                },
            ),
            pri_color,
        );
        ui.painter().text(
            Pos2::new(date_box.center().x, date_box.top() + 26.0),
            egui::Align2::CENTER_CENTER,
            entry_date.format("%b").to_string().to_uppercase(),
            FontId::new(pt_to_px(5.8), FontFamily::Proportional),
            T_DIM,
        );

        // Vertical hairline 1x22 centered
        let vsep_x = date_box.right() + 10.0;
        ui.painter().line_segment(
            [
                Pos2::new(vsep_x, rect.center().y - 11.0),
                Pos2::new(vsep_x, rect.center().y + 11.0),
            ],
            Stroke::new(1.0, DIVIDER),
        );

        // Info column
        let info_left = vsep_x + 11.0;
        let info_w = (inner.right() - info_left).max(10.0);

        let weekday_text = if is_today {
            "TODAY".to_string()
        } else {
            entry_date.format("%A").to_string()
        };
        let wday_font = FontId::new(
            pt_to_px(if is_today { 7.5 } else { 8.0 }),
            if is_today {
                FontFamily::Name("bold".into())
            } else {
                FontFamily::Proportional
            },
        );
        ui.painter().text(
            Pos2::new(info_left, rect.center().y - 8.0),
            egui::Align2::LEFT_CENTER,
            weekday_text,
            wday_font,
            pri_color,
        );

        let first_line = snippet
            .trim()
            .lines()
            .next()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("—");
        let snip_galley = layout_elided_galley(
            ui,
            first_line,
            FontId::new(pt_to_px(7.5), FontFamily::Proportional),
            T_TER,
            info_w,
        );
        ui.painter().galley(
            Pos2::new(info_left, rect.center().y + 2.0),
            snip_galley,
            T_TER,
        );

        resp.clicked()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::database::Database;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_service(name: &str) -> (ProductivityService, std::path::PathBuf) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("trackerx_{name}_{nanos}.sqlite3"));
        let db = Database::new(&path).unwrap();
        (ProductivityService::new(db), path)
    }

    #[test]
    fn diary_partial_and_full_removal_persists_on_navigation() {
        let (svc, path) = temp_service("diary_removal");
        let d1 = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();

        svc.create_diary_entry(&DiaryEntry {
            id: None,
            entry_date: d1,
            content: "Another day in paradise".into(),
        });

        let mut page = DiaryPage::new(svc.clone());
        page.nav_to(d1);
        assert_eq!(page.content, "Another day in paradise");

        // Partial deletion followed by immediate navigation before debounce expires
        page.content = "Another day".into();
        page.dirty_since = Some(1.0);
        page.nav_to(d2);
        assert_eq!(page.content, "");

        page.nav_to(d1);
        assert_eq!(page.content, "Another day");

        // Full removal (clearing to empty) must remove the persisted entry cleanly
        page.content.clear();
        page.dirty_since = Some(2.0);
        page.nav_to(d2);

        page.nav_to(d1);
        assert_eq!(page.content, "");
        assert!(svc.get_diary_entry(d1).is_none());

        let _ = std::fs::remove_file(path);
    }
}

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Margin, Pos2, Rect,
    ScrollArea, Sense, Shadow, Stroke, Ui, Vec2,
};

use crate::core::models::{Project, ProjectIdea};
use crate::core::services::ProductivityService;
use crate::core::theme::{INPUT_BG, TEXT_PRIMARY, pt_to_px};
use super::helper::drawer::SlideOutDrawer;
use super::helper::flow_layout::show_interpolated_centered_flow_grid;
use super::helper::icons::layout_elided_galley;
use super::helper::toolbar::ToolBar;

const BG: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const CARD_BG: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1e);
const CARD_HOV: Color32 = Color32::from_rgb(0x24, 0x24, 0x27);
const SURFACE_IN: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1c);
const BORDER: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x1e);
const BORDER_MID: Color32 = Color32::from_rgb(0x2c, 0x2c, 0x2c);
const BORDER_HOV: Color32 = Color32::from_rgb(0x3d, 0x3d, 0x3d);
const DIVIDER: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1a);
const T_PRI: Color32 = Color32::from_rgb(0xef, 0xef, 0xef);
const T_SEC: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);
const T_TER: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
const T_DIM: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);

const CARD_W: f32 = 250.0;
const CARD_GAP: f32 = 18.0;
const CARD_H: f32 = 264.0;

pub struct ProjectFormState {
    pub original: Option<Project>,
    pub title: String,
    pub description: String,
}

pub struct ProjectPage {
    pub service: ProductivityService,
    all_projects: Vec<Project>,
    pub search_query: String,
    pub drawer: SlideOutDrawer,
    pub form: Option<ProjectFormState>,
    pub active_idea_project: Option<i64>,
    pub idea_input_text: String,
    focus_idea_input: bool,
}

impl ProjectPage {
    pub fn new(service: ProductivityService) -> Self {
        let mut page = Self {
            service,
            all_projects: Vec::new(),
            search_query: String::new(),
            drawer: SlideOutDrawer::new("", 380.0),
            form: None,
            active_idea_project: None,
            idea_input_text: String::new(),
            focus_idea_input: false,
        };
        page.refresh();
        page
    }

    pub fn refresh(&mut self) {
        self.all_projects = self.service.list_projects();
    }

    pub fn add_project(&mut self, ctx: &egui::Context) {
        self.form = Some(ProjectFormState {
            original: None,
            title: String::new(),
            description: String::new(),
        });
        self.drawer.set_title("New Project");
        self.drawer.open_drawer(ctx);
    }

    pub fn edit_project(&mut self, project_id: i64, ctx: &egui::Context) {
        let Some(proj) = self.service.get_project(project_id) else {
            return;
        };
        self.form = Some(ProjectFormState {
            title: proj.title.clone(),
            description: proj.description.clone(),
            original: Some(proj),
        });
        self.drawer.set_title("Edit Project");
        self.drawer.open_drawer(ctx);
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let full_rect = ui.max_rect();
        ui.painter().rect_filled(full_rect, 0.0, BG);
        ui.spacing_mut().item_spacing = Vec2::ZERO;

        enum FormAction {
            Save,
            Delete,
        }
        let mut form_action: Option<FormAction> = None;

        // Drawer first so egui::Panel::right claims space from the body smoothly
        if self.drawer.is_visible() {
            let mut close_clicked = false;
            self.drawer.show(ui, "project_drawer", |ui| {
                let Some(form) = self.form.as_mut() else {
                    return;
                };
                let is_edit = form.original.is_some();

                let field_frame = |focused: bool| {
                    Frame::NONE
                        .fill(INPUT_BG)
                        .stroke(Stroke::new(
                            1.0,
                            if focused {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 51)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 13)
                            },
                        ))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(10))
                };

                egui::Panel::bottom("project_drawer_btns")
                    .exact_size(44.0)
                    .resizable(false)
                    .show_separator_line(false)
                    .frame(Frame::NONE)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            let avail_w = ui.available_width();
                            let del_w = if is_edit { 96.0 } else { 0.0 };
                            let save_w = if is_edit { avail_w - del_w - 12.0 } else { avail_w };

                            let save_label = if is_edit {
                                "Save Project"
                            } else {
                                "Create Project"
                            };
                            let (s_rect, s_resp) = ui.allocate_exact_size(
                                Vec2::new(save_w, 44.0),
                                Sense::click(),
                            );
                            if s_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(
                                s_rect,
                                CornerRadius::same(6),
                                if s_resp.hovered() {
                                    Color32::from_rgb(0x35, 0x35, 0x38)
                                } else {
                                    Color32::from_rgb(0x2a, 0x2a, 0x2c)
                                },
                            );
                            ui.painter().text(
                                s_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                save_label,
                                FontId::new(pt_to_px(10.0), FontFamily::Name("semibold".into())),
                                Color32::WHITE,
                            );
                            if s_resp.clicked() {
                                form_action = Some(FormAction::Save);
                            }

                            if is_edit {
                                let (d_rect, d_resp) = ui.allocate_exact_size(
                                    Vec2::new(del_w, 44.0),
                                    Sense::click(),
                                );
                                if d_resp.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                ui.painter().rect_filled(
                                    d_rect,
                                    CornerRadius::same(6),
                                    if d_resp.hovered() {
                                        Color32::from_rgb(0x4a, 0x2a, 0x2c)
                                    } else {
                                        Color32::from_rgb(0x3a, 0x1a, 0x1c)
                                    },
                                );
                                ui.painter().text(
                                    d_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "Delete",
                                    FontId::new(pt_to_px(10.0), FontFamily::Name("semibold".into())),
                                    Color32::from_rgb(0xff, 0x6b, 0x6b),
                                );
                                if d_resp.clicked() {
                                    form_action = Some(FormAction::Delete);
                                }
                            }
                        });
                    });

                ScrollArea::vertical()
                    .id_salt("project_drawer_scroll")
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 24.0);

                        // Name field
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                            ui.label(
                                egui::RichText::new("Name")
                                    .font(FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into())))
                                    .color(TEXT_PRIMARY),
                            );
                            let id = ui.scope_id().with("proj_name_edit");
                            let focused = ui.memory(|m| m.has_focus(id));
                            field_frame(focused).show(ui, |ui| {
                                let resp = ui.add_sized(
                                    Vec2::new(ui.available_width(), 20.0),
                                    egui::TextEdit::singleline(&mut form.title)
                                        .id(id)
                                        .frame(Frame::NONE)
                                        .background_color(Color32::TRANSPARENT)
                                        .font(FontId::new(pt_to_px(10.0), FontFamily::Proportional))
                                        .text_color(Color32::WHITE)
                                        .hint_text("Project name"),
                                );
                                if resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    form_action = Some(FormAction::Save);
                                }
                            });
                        });

                        // About field
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                            ui.label(
                                egui::RichText::new("About")
                                    .font(FontId::new(pt_to_px(9.5), FontFamily::Name("semibold".into())))
                                    .color(TEXT_PRIMARY),
                            );
                            let id = ui.scope_id().with("proj_desc_edit");
                            let focused = ui.memory(|m| m.has_focus(id));
                            field_frame(focused).show(ui, |ui| {
                                ui.add_sized(
                                    Vec2::new(ui.available_width(), 96.0),
                                    egui::TextEdit::multiline(&mut form.description)
                                        .id(id)
                                        .frame(Frame::NONE)
                                        .background_color(Color32::TRANSPARENT)
                                        .font(FontId::new(pt_to_px(10.0), FontFamily::Proportional))
                                        .text_color(Color32::WHITE)
                                        .hint_text("Short description (optional)"),
                                );
                            });
                        });
                    });

                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    close_clicked = true;
                }
            });
            if close_clicked {
                self.drawer.close_drawer(ui.ctx());
            }
        }

        if let Some(act) = form_action {
            match act {
                FormAction::Save => {
                    if let Some(form) = self.form.take() {
                        let title = {
                            let t = form.title.trim();
                            if t.is_empty() {
                                "Untitled".to_string()
                            } else {
                                t.to_string()
                            }
                        };
                        let desc = form.description.trim().to_string();
                        if let Some(mut orig) = form.original {
                            if let Some(pid) = orig.id {
                                orig.title = title;
                                orig.description = desc;
                                self.service.update_project(pid, &orig);
                            }
                        } else {
                            self.service.create_project(&Project {
                                id: None,
                                title,
                                description: desc,
                                ideas: Vec::new(),
                            });
                        }
                        self.drawer.close_drawer(ui.ctx());
                        self.refresh();
                    }
                }
                FormAction::Delete => {
                    if let Some(form) = self.form.take() {
                        if let Some(orig) = form.original
                            && let Some(pid) = orig.id
                        {
                            self.service.delete_project(pid);
                        }
                        self.drawer.close_drawer(ui.ctx());
                        self.refresh();
                    }
                }
            }
        }

        let drawer_t = self.drawer.progress();
        let full_body_grid_w = (full_rect.width() - 72.0).max(CARD_W);
        let open_body_grid_w = (full_rect.width() - self.drawer.drawer_width - 72.0).max(CARD_W);

        // Main body container
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ui, |ui| {
                let body_rect = ui.max_rect();
                ui.painter().rect_filled(body_rect, 0.0, BG);
                ui.spacing_mut().item_spacing = Vec2::ZERO;

                // Toolbar (+)
                if ToolBar::show(ui, "projects_toolbar") {
                    self.add_project(ui.ctx());
                }

                // Header strip (margins 36, 22, 36, 10)
                let n_projects = self.all_projects.len();
                let n_ideas: usize = self.all_projects.iter().map(|p| p.ideas.len()).sum();
                let stats_text = format!(
                    "{n_projects} PROJECT{}  ·  {n_ideas} IDEA{}",
                    if n_projects == 1 { "" } else { "S" },
                    if n_ideas == 1 { "" } else { "S" }
                );

                Frame::NONE
                    .inner_margin(Margin {
                        left: 36,
                        right: 36,
                        top: 22,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        let avail_w = ui.available_width();
                        let (hdr_r, _) =
                            ui.allocate_exact_size(Vec2::new(avail_w, 32.0), Sense::hover());

                        ui.painter().text(
                            Pos2::new(hdr_r.left(), hdr_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            stats_text,
                            FontId::new(pt_to_px(10.0), FontFamily::Proportional),
                            T_PRI,
                        );

                        let search_r = Rect::from_min_size(
                            Pos2::new(hdr_r.right() - 200.0, hdr_r.top()),
                            Vec2::new(200.0, 32.0),
                        );
                        let search_id = ui.scope_id().with("proj_search_input");
                        let focused = ui.memory(|m| m.has_focus(search_id));
                        ui.painter().rect(
                            search_r,
                            CornerRadius::same(6),
                            if focused {
                                Color32::from_rgb(0x1f, 0x1f, 0x1f)
                            } else {
                                SURFACE_IN
                            },
                            Stroke::new(1.0, if focused { BORDER_HOV } else { BORDER_MID }),
                            egui::StrokeKind::Inside,
                        );
                        let s_inner = search_r.shrink2(Vec2::new(10.0, 0.0));
                        if self.search_query.is_empty() {
                            ui.painter().text(
                                Pos2::new(s_inner.left() + 2.0, s_inner.center().y),
                                egui::Align2::LEFT_CENTER,
                                "Search…",
                                FontId::new(pt_to_px(8.5), FontFamily::Proportional),
                                Color32::from_rgb(0x55, 0x55, 0x55),
                            );
                        }
                        let mut s_child = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(s_inner)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        s_child.add(
                            egui::TextEdit::singleline(&mut self.search_query)
                                .id(search_id)
                                .frame(Frame::NONE)
                                .background_color(Color32::TRANSPARENT)
                                .desired_width(s_inner.width())
                                .min_size(s_inner.size())
                                .align(egui::Align2::LEFT_CENTER)
                                .font(FontId::new(pt_to_px(8.5), FontFamily::Proportional))
                                .text_color(T_PRI),
                        );
                    });

                // Filter visible projects
                let q = self.search_query.trim().to_lowercase();
                let is_filtered = !q.is_empty();
                let visible: Vec<Project> = if is_filtered {
                    self.all_projects
                        .iter()
                        .filter(|p| {
                            p.title.to_lowercase().contains(&q)
                                || p.description.to_lowercase().contains(&q)
                        })
                        .cloned()
                        .collect()
                } else {
                    self.all_projects.clone()
                };

                enum CardAction {
                    Edit(i64),
                    DeleteIdea(i64),
                    StartAddIdea(i64),
                    CommitIdea(i64, String),
                    CancelIdea,
                }
                let mut card_action: Option<CardAction> = None;

                ScrollArea::vertical()
                    .id_salt("projects_grid_scroll")
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        Frame::NONE
                            .inner_margin(Margin {
                                left: 36,
                                right: 36,
                                top: 26,
                                bottom: 36,
                            })
                            .show(ui, |ui| {
                                if visible.is_empty() {
                                    ui.add_space(120.0);
                                    ui.vertical_centered(|ui| {
                                        if is_filtered {
                                            ui.label(
                                                egui::RichText::new("○")
                                                    .font(FontId::new(
                                                        pt_to_px(20.0),
                                                        FontFamily::Name("symbol".into()),
                                                    ))
                                                    .color(T_DIM),
                                            );
                                            ui.add_space(10.0);
                                            ui.label(
                                                egui::RichText::new("No projects match your search.")
                                                    .font(FontId::new(
                                                        pt_to_px(9.5),
                                                        FontFamily::Proportional,
                                                    ))
                                                    .color(T_TER),
                                            );
                                        } else {
                                            ui.label(
                                                egui::RichText::new("□")
                                                    .font(FontId::new(
                                                        pt_to_px(26.0),
                                                        FontFamily::Name("symbol".into()),
                                                    ))
                                                    .color(T_DIM),
                                            );
                                            ui.add_space(12.0);
                                            ui.label(
                                                egui::RichText::new(
                                                    "No projects yet.\nPress  +  in the toolbar to create your first project.",
                                                )
                                                .font(FontId::new(
                                                    pt_to_px(9.5),
                                                    FontFamily::Proportional,
                                                ))
                                                .color(T_TER),
                                            );
                                        }
                                    });
                                    return;
                                }

                                let active_pid = self.active_idea_project;
                                let focus_idea = self.focus_idea_input;
                                let mut idea_buf = std::mem::take(&mut self.idea_input_text);
                                let mut clear_focus_flag = false;

                                show_interpolated_centered_flow_grid(
                                    ui,
                                    &visible,
                                    Vec2::new(CARD_W, CARD_H),
                                    CARD_GAP,
                                    full_body_grid_w,
                                    open_body_grid_w,
                                    drawer_t,
                                    |ui, _idx, proj, card_rect| {
                                        let pid = proj.id.unwrap_or(-1);
                                        let hovered = ui.rect_contains_pointer(card_rect);

                                        // Subtle drop shadow matching QGraphicsDropShadowEffect(blur=24, offset=(0,3), alpha=80)
                                        let shadow = Shadow {
                                            offset: [0, 3],
                                            blur: 16,
                                            spread: 0,
                                            color: Color32::from_rgba_unmultiplied(0, 0, 0, 80),
                                        };
                                        ui.painter().add(shadow.as_shape(
                                            card_rect,
                                            CornerRadius::same(10),
                                        ));

                                        ui.painter().rect(
                                            card_rect,
                                            CornerRadius::same(10),
                                            if hovered { CARD_HOV } else { CARD_BG },
                                            Stroke::new(
                                                1.0,
                                                if hovered { BORDER_MID } else { BORDER },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );

                                        let dbl_resp = ui.interact(
                                            card_rect,
                                            ui.scope_id().with(("proj_card_dbl", pid)),
                                            Sense::click(),
                                        );
                                        if dbl_resp.double_clicked() {
                                            card_action = Some(CardAction::Edit(pid));
                                        }

                                        // Card content margins: (14, 12, 14, 10)
                                        let inner_r = Rect::from_min_max(
                                            Pos2::new(card_rect.left() + 14.0, card_rect.top() + 12.0),
                                            Pos2::new(card_rect.right() - 14.0, card_rect.bottom() - 10.0),
                                        );
                                        let mut c_ui = ui.new_child(
                                            egui::UiBuilder::new().max_rect(inner_r),
                                        );
                                        c_ui.set_clip_rect(ui.clip_rect().intersect(inner_r));
                                        c_ui.spacing_mut().item_spacing = Vec2::ZERO;

                                        // Header row (avatar 24x24, title, idea count badge)
                                        let (h_r, _) = c_ui.allocate_exact_size(
                                            Vec2::new(inner_r.width(), 24.0),
                                            Sense::hover(),
                                        );
                                        let av_center = Pos2::new(h_r.left() + 12.0, h_r.center().y);
                                        c_ui.painter().circle_filled(
                                            av_center,
                                            11.0,
                                            Color32::from_rgb(0x23, 0x23, 0x25),
                                        );
                                        c_ui.painter().circle_stroke(
                                            av_center,
                                            11.5,
                                            Stroke::new(1.0, Color32::from_rgb(0x3a, 0x3a, 0x3a)),
                                        );
                                        let initial = proj
                                            .title
                                            .chars()
                                            .next()
                                            .unwrap_or('P')
                                            .to_uppercase()
                                            .to_string();
                                        c_ui.painter().text(
                                            av_center,
                                            egui::Align2::CENTER_CENTER,
                                            initial,
                                            FontId::new(
                                                24.0 * 0.36,
                                                FontFamily::Name("semibold".into()),
                                            ),
                                            Color32::from_rgb(0xd4, 0xd4, 0xd4),
                                        );

                                        let n_ideas_card = proj.ideas.len();
                                        let badge_space = if n_ideas_card > 0 { 25.0 } else { 0.0 };
                                        let title_left = h_r.left() + 24.0 + 7.0;
                                        let title_max_w =
                                            (h_r.right() - badge_space - title_left).max(10.0);
                                        let t_galley = layout_elided_galley(
                                            &c_ui,
                                            &proj.title,
                                            FontId::new(
                                                pt_to_px(9.5),
                                                FontFamily::Name("semibold".into()),
                                            ),
                                            T_PRI,
                                            title_max_w,
                                        );
                                        c_ui.painter().galley(
                                            Pos2::new(
                                                title_left,
                                                h_r.center().y - t_galley.size().y * 0.5,
                                            ),
                                            t_galley,
                                            T_PRI,
                                        );

                                        if n_ideas_card > 0 {
                                            let b_r = Rect::from_center_size(
                                                Pos2::new(h_r.right() - 9.0, h_r.center().y),
                                                Vec2::new(18.0, 14.0),
                                            );
                                            c_ui.painter().rect_stroke(
                                                b_r,
                                                CornerRadius::same(3),
                                                Stroke::new(1.0, BORDER_MID),
                                                egui::StrokeKind::Inside,
                                            );
                                            c_ui.painter().text(
                                                b_r.center(),
                                                egui::Align2::CENTER_CENTER,
                                                n_ideas_card.to_string(),
                                                FontId::new(
                                                    pt_to_px(7.0),
                                                    FontFamily::Name("semibold".into()),
                                                ),
                                                T_PRI,
                                            );
                                        }

                                        // Description
                                        if !proj.description.is_empty() {
                                            c_ui.add_space(6.0);
                                            c_ui.label(
                                                egui::RichText::new(&proj.description)
                                                    .font(FontId::new(
                                                        pt_to_px(8.0),
                                                        FontFamily::Proportional,
                                                    ))
                                                    .color(T_SEC),
                                            );
                                        }

                                        // Divider (margin-top 14, margin-bottom 6)
                                        c_ui.add_space(14.0);
                                        let (div_r, _) = c_ui.allocate_exact_size(
                                            Vec2::new(inner_r.width(), 1.0),
                                            Sense::hover(),
                                        );
                                        c_ui.painter().line_segment(
                                            [div_r.left_center(), div_r.right_center()],
                                            Stroke::new(1.0, DIVIDER),
                                        );
                                        c_ui.add_space(6.0);

                                        // Bottom "+ Capture idea" reserved height = 24px (4px gap + 20px button)
                                        let scroll_h = (c_ui.available_height() - 24.0).max(40.0);
                                        c_ui.allocate_ui_with_layout(
                                            Vec2::new(inner_r.width(), scroll_h),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                ScrollArea::vertical()
                                                    .id_salt(("proj_ideas_scroll", pid))
                                                    .auto_shrink([false, false])
                                                    .scroll_bar_visibility(
                                                        egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                                    )
                                                    .show(ui, |ui| {
                                                        ui.spacing_mut().item_spacing =
                                                            Vec2::new(0.0, 3.0);

                                                        for idea in &proj.ideas {
                                                            let iid = idea.id.unwrap_or(-1);
                                                            let row_w = ui.available_width();
                                                            let text_w = (row_w - 36.0).max(40.0);
                                                            let font_sz = pt_to_px(9.0);
                                                            let g = ui.fonts_mut(|f| {
                                                                let mut job = egui::text::LayoutJob::simple(
                                                                    idea.title.clone(),
                                                                    FontId::new(
                                                                        font_sz,
                                                                        FontFamily::Proportional,
                                                                    ),
                                                                    T_SEC,
                                                                    text_w,
                                                                );
                                                                if let Some(sec) = job.sections.first_mut() {
                                                                    sec.format.line_height =
                                                                        Some(font_sz * 1.4);
                                                                }
                                                                f.layout_job(job)
                                                            });
                                                            let row_h = g.size().y.max(18.0) + 2.0;
                                                            let (ir, _) = ui.allocate_exact_size(
                                                                Vec2::new(row_w, row_h),
                                                                Sense::hover(),
                                                            );
                                                            let row_hov = ui.rect_contains_pointer(ir);

                                                            ui.painter().text(
                                                                Pos2::new(ir.left() + 4.0, ir.top() + 2.0),
                                                                egui::Align2::CENTER_TOP,
                                                                "·",
                                                                FontId::new(
                                                                    pt_to_px(11.0),
                                                                    FontFamily::Proportional,
                                                                ),
                                                                T_DIM,
                                                            );

                                                            let txt_col = if row_hov { T_PRI } else { T_SEC };
                                                            let g_col = if row_hov {
                                                                ui.fonts_mut(|f| {
                                                                    let mut job = egui::text::LayoutJob::simple(
                                                                        idea.title.clone(),
                                                                        FontId::new(
                                                                            font_sz,
                                                                            FontFamily::Proportional,
                                                                        ),
                                                                        txt_col,
                                                                        text_w,
                                                                    );
                                                                    if let Some(sec) =
                                                                        job.sections.first_mut()
                                                                    {
                                                                        sec.format.line_height =
                                                                            Some(font_sz * 1.4);
                                                                    }
                                                                    f.layout_job(job)
                                                                })
                                                            } else {
                                                                g
                                                            };
                                                            ui.painter().galley(
                                                                Pos2::new(
                                                                    ir.left() + 15.0,
                                                                    ir.top() + 1.0,
                                                                ),
                                                                g_col,
                                                                txt_col,
                                                            );

                                                            if row_hov {
                                                                let x_r = Rect::from_center_size(
                                                                    Pos2::new(
                                                                        ir.right() - 9.0,
                                                                        ir.center().y,
                                                                    ),
                                                                    Vec2::splat(18.0),
                                                                );
                                                                let x_resp = ui.interact(
                                                                    x_r,
                                                                    ui.scope_id().with((
                                                                        "proj_idea_del",
                                                                        iid,
                                                                    )),
                                                                    Sense::click(),
                                                                );
                                                                if x_resp.hovered() {
                                                                    ui.ctx().set_cursor_icon(
                                                                        CursorIcon::PointingHand,
                                                                    );
                                                                    ui.painter().rect_filled(
                                                                        x_r,
                                                                        CornerRadius::same(4),
                                                                        SURFACE_IN,
                                                                    );
                                                                }
                                                                let c = x_r.center();
                                                                let st = Stroke::new(1.4, T_TER);
                                                                ui.painter().line_segment(
                                                                    [
                                                                        Pos2::new(c.x - 4.0, c.y - 4.0),
                                                                        Pos2::new(c.x + 4.0, c.y + 4.0),
                                                                    ],
                                                                    st,
                                                                );
                                                                ui.painter().line_segment(
                                                                    [
                                                                        Pos2::new(c.x + 4.0, c.y - 4.0),
                                                                        Pos2::new(c.x - 4.0, c.y + 4.0),
                                                                    ],
                                                                    st,
                                                                );
                                                                if x_resp.clicked() {
                                                                    card_action = Some(
                                                                        CardAction::DeleteIdea(iid),
                                                                    );
                                                                }
                                                            }
                                                        }

                                                        // Inline idea input
                                                        if active_pid == Some(pid) {
                                                            let (in_r, _) = ui.allocate_exact_size(
                                                                Vec2::new(ui.available_width(), 22.0),
                                                                Sense::hover(),
                                                            );
                                                            let eid = ui.scope_id().with(("proj_idea_in", pid));
                                                            let in_foc = ui.memory(|m| m.has_focus(eid));
                                                            ui.painter().rect(
                                                                in_r,
                                                                CornerRadius::same(6),
                                                                Color32::TRANSPARENT,
                                                                Stroke::new(
                                                                    1.0,
                                                                    if in_foc {
                                                                        BORDER_HOV
                                                                    } else {
                                                                        BORDER_MID
                                                                    },
                                                                ),
                                                                egui::StrokeKind::Inside,
                                                            );
                                                            let mut i_ui = ui.new_child(
                                                                egui::UiBuilder::new().max_rect(
                                                                    in_r.shrink2(Vec2::new(9.0, 0.0)),
                                                                ),
                                                            );
                                                            i_ui.centered_and_justified(|ui| {
                                                                let ir = ui.add(
                                                                    egui::TextEdit::singleline(
                                                                        &mut idea_buf,
                                                                    )
                                                                    .id(eid)
                                                                    .frame(Frame::NONE)
                                                                    .background_color(
                                                                        Color32::TRANSPARENT,
                                                                    )
                                                                    .font(FontId::new(
                                                                        pt_to_px(8.5),
                                                                        FontFamily::Proportional,
                                                                    ))
                                                                    .text_color(T_PRI)
                                                                    .hint_text("New idea…"),
                                                                );
                                                                if focus_idea {
                                                                    ir.request_focus();
                                                                    clear_focus_flag = true;
                                                                }
                                                                if ui.input(|i| {
                                                                    i.key_pressed(egui::Key::Escape)
                                                                }) {
                                                                    card_action =
                                                                        Some(CardAction::CancelIdea);
                                                                } else if ir.lost_focus() {
                                                                    let t = idea_buf.trim().to_string();
                                                                    if t.is_empty() {
                                                                        card_action = Some(
                                                                            CardAction::CancelIdea,
                                                                        );
                                                                    } else {
                                                                        card_action = Some(
                                                                            CardAction::CommitIdea(
                                                                                pid, t,
                                                                            ),
                                                                        );
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    });
                                            },
                                        );

                                        c_ui.add_space(4.0);
                                        let (add_r, add_resp) = c_ui.allocate_exact_size(
                                            Vec2::new(inner_r.width(), 20.0),
                                            Sense::click(),
                                        );
                                        if add_resp.hovered() {
                                            c_ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        }
                                        c_ui.painter().text(
                                            Pos2::new(add_r.left(), add_r.center().y),
                                            egui::Align2::LEFT_CENTER,
                                            "＋  Capture idea",
                                            FontId::new(pt_to_px(9.0), FontFamily::Proportional),
                                            if add_resp.hovered() { T_PRI } else { T_SEC },
                                        );
                                        if add_resp.clicked() {
                                            card_action = Some(CardAction::StartAddIdea(pid));
                                        }
                                    },
                                );

                                self.idea_input_text = idea_buf;
                                if clear_focus_flag {
                                    self.focus_idea_input = false;
                                }
                            });
                    });

                if let Some(act) = card_action {
                    match act {
                        CardAction::Edit(pid) => self.edit_project(pid, ui.ctx()),
                        CardAction::DeleteIdea(iid) => {
                            self.service.delete_project_idea(iid);
                            self.refresh();
                        }
                        CardAction::StartAddIdea(pid) => {
                            self.active_idea_project = Some(pid);
                            self.idea_input_text.clear();
                            self.focus_idea_input = true;
                        }
                        CardAction::CommitIdea(pid, text) => {
                            self.active_idea_project = None;
                            self.idea_input_text.clear();
                            self.service.add_project_idea(
                                pid,
                                &ProjectIdea {
                                    id: None,
                                    project_id: Some(pid),
                                    title: text,
                                },
                            );
                            self.refresh();
                        }
                        CardAction::CancelIdea => {
                            self.active_idea_project = None;
                            self.idea_input_text.clear();
                        }
                    }
                }
            });
    }
}

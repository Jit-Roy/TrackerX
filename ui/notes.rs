use std::collections::{HashMap, HashSet};

use chrono::{Local, NaiveDateTime};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Margin, Pos2, Rect,
    ScrollArea, Sense, Stroke, TextureHandle, Ui, Vec2,
    epaint::CubicBezierShape,
};

use crate::core::models::NoteNode;
use crate::core::services::ProductivityService;
use crate::core::theme::pt_to_px;
use super::helper::icons::{layout_elided_galley, load_svg_texture};
use super::helper::sidebar::{_ICON_CHEVRONS_LEFT, _ICON_CHEVRONS_RIGHT};

const LEFT_BG: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
const RIGHT_BG: Color32 = Color32::from_rgb(0x0a, 0x0a, 0x0a);
const SEARCH_BG: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1a);
const LINE_COL: Color32 = Color32::from_rgb(65, 65, 65);
const HIGHLIGHT_LINE_COL: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xed);
const DIVIDER: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);
const RIGHT_DIVIDER: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);
const TITLE_DIVIDER: Color32 = Color32::from_rgba_premultiplied(26, 26, 26, 26);
const T_PRI: Color32 = Color32::WHITE;
const T_TER: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
const T_DIM: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);
const SEL_TEXT: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xed);
const BORDER: Color32 = Color32::from_rgba_premultiplied(20, 20, 20, 20);

const LEFT_W: f32 = 280.0;
const AUTOSAVE_SECS: f64 = 0.85;
const UNDO_SECS: f64 = 6.0;
const INDENT_PX: f32 = 24.0;
const TREE_LEFT: f32 = 10.0;
const CHV_W: f32 = 16.0;
const CHV_GAP: f32 = 5.0;
const HOVER_PAD: f32 = 4.0;

const _SVG_CHEVRON_RIGHT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
    <polyline points="3,2 7,5 3,8" fill="none" stroke="#e8e8ed"
                        stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" opacity="0.75"/>
</svg>"##;

const _SVG_CHEVRON_DOWN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
    <polyline points="2,3.5 5,7 8,3.5" fill="none" stroke="#e8e8ed"
                        stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" opacity="0.75"/>
</svg>"##;

const _SVG_CHEVRON_RIGHT_DEFAULT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
    <polyline points="3,2 7,5 3,8" fill="none" stroke="white"
                        stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" opacity="0.45"/>
</svg>"#;

const _SVG_CHEVRON_DOWN_DEFAULT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
    <polyline points="2,3.5 5,7 8,3.5" fill="none" stroke="white"
                        stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" opacity="0.45"/>
</svg>"#;

const _SVG_SEARCH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none">
  <circle cx="6.5" cy="6.5" r="4.5" stroke="white" stroke-width="1.3" opacity="0.4"/>
  <line x1="10" y1="10" x2="14" y2="14" stroke="white" stroke-width="1.3"
        stroke-linecap="round" opacity="0.4"/>
</svg>"#;

const _SVG_PLUS: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14" fill="none">
  <line x1="7" y1="2" x2="7" y2="12" stroke="white" stroke-width="1.5" stroke-linecap="round" opacity="0.7"/>
  <line x1="2" y1="7" x2="12" y2="7" stroke="white" stroke-width="1.5" stroke-linecap="round" opacity="0.7"/>
</svg>"#;

const _SVG_TRASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14" fill="none">
  <path d="M4.5,3 L9.5,3 M2,4.5 L12,4.5 M3.5,4.5 L4.5,12 C4.5,12.5 5,13 5.5,13 L8.5,13 C9,13 9.5,12.5 9.5,12 L10.5,4.5 M6,6.5 L6,10.5 M8,6.5 L8,10.5" stroke="white" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" opacity="0.7"/>
</svg>"#;

#[derive(Clone)]
struct TreeDisplayRow {
    node_id: i64,
    title: String,
    depth: usize,
    has_children: bool,
    is_expanded: bool,
    is_selected: bool,
    continues: Vec<bool>,
    is_selected_path_node: bool,
    highlighted_connector_levels: HashSet<usize>,
    is_creating: bool,
}

pub struct NotesPage {
    pub service: ProductivityService,
    pub expanded: HashSet<i64>,
    pub hidden: HashSet<i64>,
    pub selected_id: Option<i64>,
    pub sidebar_visible: bool,
    pub search_query: String,

    title_buf: String,
    body_buf: String,
    updated_at: String,
    dirty_since: Option<f64>,

    // Inline node creation
    pub creating_parent: Option<Option<i64>>,
    pub creating_text: String,
    focus_creating: bool,

    // Inline rename
    pub renaming_node: Option<i64>,
    pub renaming_text: String,
    focus_renaming: bool,

    // Undo delete toast (soft-hide for 6 seconds)
    pub pending_delete: Option<(i64, f64)>,

    // Cached tree snapshot rebuilt when mutated
    roots_cache: Vec<NoteNode>,
    children_cache: HashMap<i64, Vec<NoteNode>>,
    node_map: HashMap<i64, NoteNode>,
    search_results: Vec<NoteNode>,

    // Icons
    chev_right_sel: Option<TextureHandle>,
    chev_down_sel: Option<TextureHandle>,
    chev_right_def: Option<TextureHandle>,
    chev_down_def: Option<TextureHandle>,
    search_tex: Option<TextureHandle>,
    plus_tex: Option<TextureHandle>,
    trash_tex: Option<TextureHandle>,
    sb_left_tex: Option<TextureHandle>,
    sb_right_tex: Option<TextureHandle>,
}

impl NotesPage {
    pub fn new(service: ProductivityService) -> Self {
        let mut page = Self {
            service,
            expanded: HashSet::new(),
            hidden: HashSet::new(),
            selected_id: None,
            sidebar_visible: true,
            search_query: String::new(),
            title_buf: String::new(),
            body_buf: String::new(),
            updated_at: String::new(),
            dirty_since: None,
            creating_parent: None,
            creating_text: String::new(),
            focus_creating: false,
            renaming_node: None,
            renaming_text: String::new(),
            focus_renaming: false,
            pending_delete: None,
            roots_cache: Vec::new(),
            children_cache: HashMap::new(),
            node_map: HashMap::new(),
            search_results: Vec::new(),
            chev_right_sel: None,
            chev_down_sel: None,
            chev_right_def: None,
            chev_down_def: None,
            search_tex: None,
            plus_tex: None,
            trash_tex: None,
            sb_left_tex: None,
            sb_right_tex: None,
        };
        page.refresh();
        page
    }

    fn setup_icons(&mut self, ctx: &egui::Context) {
        if self.plus_tex.is_some() {
            return;
        }
        self.chev_right_sel = load_svg_texture(ctx, "notes_chv_r_s", _SVG_CHEVRON_RIGHT, 20);
        self.chev_down_sel = load_svg_texture(ctx, "notes_chv_d_s", _SVG_CHEVRON_DOWN, 20);
        self.chev_right_def =
            load_svg_texture(ctx, "notes_chv_r_d", _SVG_CHEVRON_RIGHT_DEFAULT, 20);
        self.chev_down_def =
            load_svg_texture(ctx, "notes_chv_d_d", _SVG_CHEVRON_DOWN_DEFAULT, 20);
        self.search_tex = load_svg_texture(ctx, "notes_search", _SVG_SEARCH, 26);
        self.plus_tex = load_svg_texture(ctx, "notes_plus", _SVG_PLUS, 26);
        self.trash_tex = load_svg_texture(ctx, "notes_trash", _SVG_TRASH, 24);
        self.sb_left_tex = load_svg_texture(ctx, "notes_sb_l", _ICON_CHEVRONS_LEFT, 28);
        self.sb_right_tex = load_svg_texture(ctx, "notes_sb_r", _ICON_CHEVRONS_RIGHT, 28);
    }

    pub fn on_navigated_to(&mut self) {
        self.refresh();
    }

    pub fn refresh(&mut self) {
        self.rebuild_tree_cache();
        if !self.search_query.trim().is_empty() {
            self.search_results = self.service.search_nodes(self.search_query.trim());
        }
        if let Some(sel) = self.selected_id
            && let Some(node) = self.node_map.get(&sel).cloned()
        {
            if self.dirty_since.is_none() {
                self.title_buf = node.title;
                self.body_buf = node.content;
                self.updated_at = node.updated_at;
            }
        }
    }

    pub fn set_sidebar_visible(&mut self, visible: bool) {
        self.sidebar_visible = visible;
    }

    pub fn flush_pending(&mut self) {
        self.commit_delete();
        if self.dirty_since.take().is_some() {
            self.do_save();
        }
    }

    fn rebuild_tree_cache(&mut self) {
        self.roots_cache = self.service.get_root_nodes();
        self.children_cache.clear();
        self.node_map.clear();

        let mut stack: Vec<NoteNode> = self.roots_cache.clone();
        while let Some(node) = stack.pop() {
            if let Some(nid) = node.id {
                self.node_map.insert(nid, node.clone());
                let ch = self.service.get_node_children(nid);
                if !ch.is_empty() {
                    self.children_cache.insert(nid, ch.clone());
                    for c in ch {
                        stack.push(c);
                    }
                }
            }
        }
    }

    pub fn select_node(&mut self, node_id: Option<i64>) {
        if self.dirty_since.take().is_some() {
            self.do_save();
        }
        self.selected_id = node_id;
        if let Some(nid) = node_id {
            if let Some(node) = self.service.get_node(nid) {
                self.title_buf = node.title;
                self.body_buf = node.content;
                self.updated_at = node.updated_at;
            }
        } else {
            self.title_buf.clear();
            self.body_buf.clear();
            self.updated_at.clear();
        }
    }

    fn do_save(&mut self) {
        let Some(nid) = self.selected_id else {
            return;
        };
        let title = {
            let trimmed = self.title_buf.trim();
            if trimmed.is_empty() {
                "Untitled"
            } else {
                trimmed
            }
        };
        self.service.update_node(nid, &self.body_buf, title);
        if let Some(updated) = self.service.get_node(nid) {
            self.updated_at = updated.updated_at.clone();
            self.node_map.insert(nid, updated);
        }
        self.rebuild_tree_cache();
    }

    pub fn request_delete(&mut self, node_id: i64, now: f64) {
        self.commit_delete();
        self.pending_delete = Some((node_id, now));
        self.hidden.insert(node_id);

        if let Some(mut curr_id) = self.selected_id {
            loop {
                if self.hidden.contains(&curr_id) {
                    self.select_node(None);
                    break;
                }
                if let Some(pid) = self.node_map.get(&curr_id).and_then(|n| n.parent_id) {
                    curr_id = pid;
                } else {
                    break;
                }
            }
        }
    }

    fn undo_delete(&mut self) {
        if let Some((nid, _)) = self.pending_delete.take() {
            self.hidden.remove(&nid);
        }
    }

    fn commit_delete(&mut self) {
        if let Some((nid, _)) = self.pending_delete.take() {
            self.hidden.remove(&nid);
            self.service.delete_node(nid);
            self.rebuild_tree_cache();
        }
    }

    fn build_display_rows(&self) -> Vec<TreeDisplayRow> {
        let mut selected_path: HashSet<i64> = HashSet::new();
        let mut cur = self.selected_id;
        let mut selected_depth = 0usize;
        while let Some(cid) = cur {
            selected_path.insert(cid);
            if let Some(n) = self.node_map.get(&cid) {
                if n.parent_id.is_some() {
                    selected_depth += 1;
                }
                cur = n.parent_id;
            } else {
                break;
            }
        }
        let selected_connector_level = if selected_depth > 0 {
            Some(selected_depth - 1)
        } else {
            None
        };

        let mut rows = Vec::new();
        let empty_hl = HashSet::new();
        self.collect_level(
            &self.roots_cache,
            0,
            &[],
            &selected_path,
            &empty_hl,
            selected_connector_level,
            &mut rows,
        );

        if matches!(self.creating_parent, Some(None)) {
            rows.push(TreeDisplayRow {
                node_id: -1,
                title: String::new(),
                depth: 0,
                has_children: false,
                is_expanded: false,
                is_selected: false,
                continues: vec![false],
                is_selected_path_node: false,
                highlighted_connector_levels: HashSet::new(),
                is_creating: true,
            });
        }
        rows
    }

    fn collect_level(
        &self,
        nodes: &[NoteNode],
        depth: usize,
        continues: &[bool],
        selected_path: &HashSet<i64>,
        highlighted_connector_levels: &HashSet<usize>,
        selected_connector_level: Option<usize>,
        out: &mut Vec<TreeDisplayRow>,
    ) {
        let visible: Vec<&NoteNode> = nodes
            .iter()
            .filter(|n| n.id.is_some_and(|id| !self.hidden.contains(&id)))
            .collect();

        let selected_branch_idx = visible
            .iter()
            .position(|n| n.id.is_some_and(|id| selected_path.contains(&id)));

        for (idx, node) in visible.iter().enumerate() {
            let nid = node.id.unwrap_or(-1);
            let is_last = idx + 1 == visible.len();
            let children = self.children_cache.get(&nid);
            let has_children = children.is_some_and(|c| {
                c.iter()
                    .any(|ch| ch.id.is_some_and(|cid| !self.hidden.contains(&cid)))
            });
            let is_expanded = self.expanded.contains(&nid);
            let is_selected = self.selected_id == Some(nid);

            let mut node_continues = continues.to_vec();
            node_continues.push(!is_last);

            let mut row_hl = highlighted_connector_levels.clone();
            let mut child_hl = highlighted_connector_levels.clone();

            if let Some(sbi) = selected_branch_idx
                && idx <= sbi
                && depth > 0
            {
                if selected_connector_level == Some(depth - 1) {
                    row_hl.insert(depth - 1);
                    if idx < sbi {
                        child_hl.insert(depth - 1);
                    }
                } else if selected_path.contains(&nid) {
                    row_hl.insert(depth - 1);
                }
            }

            out.push(TreeDisplayRow {
                node_id: nid,
                title: node.title.clone(),
                depth,
                has_children,
                is_expanded,
                is_selected,
                continues: node_continues.clone(),
                is_selected_path_node: selected_path.contains(&nid),
                highlighted_connector_levels: row_hl,
                is_creating: false,
            });

            if is_expanded
                && let Some(ch) = children
            {
                self.collect_level(
                    ch,
                    depth + 1,
                    &node_continues,
                    selected_path,
                    &child_hl,
                    selected_connector_level,
                    out,
                );
            }

            if self.creating_parent == Some(Some(nid)) {
                let mut c_cont = node_continues;
                c_cont.push(false);
                out.push(TreeDisplayRow {
                    node_id: -1,
                    title: String::new(),
                    depth: depth + 1,
                    has_children: false,
                    is_expanded: false,
                    is_selected: false,
                    continues: c_cont,
                    is_selected_path_node: false,
                    highlighted_connector_levels: HashSet::new(),
                    is_creating: true,
                });
            }
        }
    }

    fn fmt_timestamp(updated_at: &str) -> String {
        if updated_at.is_empty() {
            return String::new();
        }
        let parsed = NaiveDateTime::parse_from_str(updated_at, "%Y-%m-%dT%H:%M:%S%.f")
            .or_else(|_| NaiveDateTime::parse_from_str(updated_at, "%Y-%m-%d %H:%M:%S"))
            .or_else(|_| NaiveDateTime::parse_from_str(updated_at, "%Y-%m-%dT%H:%M:%S"));
        match parsed {
            Ok(dt) => {
                let today = Local::now().date_naive();
                let time_str = dt.format("%I:%M %p").to_string();
                let time_trimmed = time_str.strip_prefix('0').unwrap_or(&time_str);
                if dt.date() == today {
                    format!("Last edited: Today, {time_trimmed}")
                } else {
                    format!("Last edited: {}, {time_trimmed}", dt.format("%b %d"))
                }
            }
            Err(_) => String::new(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.setup_icons(ui.ctx());
        let now = ui.ctx().input(|i| i.time);

        // Debounced auto-save
        if let Some(t0) = self.dirty_since {
            if now - t0 >= AUTOSAVE_SECS {
                self.dirty_since = None;
                self.do_save();
            } else {
                let rem = (AUTOSAVE_SECS - (now - t0)).max(0.02);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(rem));
            }
        }

        // Undo toast 6-second expiration
        if let Some((_del_id, del_t0)) = self.pending_delete {
            if now - del_t0 >= UNDO_SECS {
                self.commit_delete();
            } else {
                let rem = (UNDO_SECS - (now - del_t0)).max(0.05);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(rem));
            }
        }

        let page_rect = ui.max_rect();
        ui.painter().rect_filled(page_rect, 0.0, RIGHT_BG);

        enum Action {
            Select(i64),
            ToggleExpand(i64),
            AddRoot,
            AddChild(i64),
            StartRename(i64, String),
            CommitCreate(String),
            CancelCreate,
            CommitRename(i64, String),
            CancelRename,
            Delete(i64),
            ToggleSidebar,
            UndoDelete,
        }
        let mut action: Option<Action> = None;

        if self.sidebar_visible {
            egui::Panel::left("notes_left_panel")
                .exact_size(LEFT_W)
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::NONE.fill(LEFT_BG))
                .show(ui, |ui| {
                    let s_rect = ui.max_rect();
                    ui.painter().rect_filled(s_rect, 0.0, LEFT_BG);
                    ui.painter().line_segment(
                        [s_rect.right_top(), s_rect.right_bottom()],
                        Stroke::new(1.0, RIGHT_DIVIDER),
                    );
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    let inner_w = LEFT_W - 1.0;

                    // ── Header (54px, margins 16,0,12,0) ───────────────────────
                    let (hdr_rect, _) =
                        ui.allocate_exact_size(Vec2::new(inner_w, 54.0), Sense::hover());
                    ui.painter().text(
                        Pos2::new(hdr_rect.left() + 16.0, hdr_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Notebook",
                        FontId::new(pt_to_px(16.0), FontFamily::Name("bold".into())),
                        T_PRI,
                    );

                    // Collapse button (26x26) at right - 12
                    let col_rect = Rect::from_center_size(
                        Pos2::new(hdr_rect.right() - 12.0 - 13.0, hdr_rect.center().y),
                        Vec2::splat(26.0),
                    );
                    let col_resp = ui.interact(
                        col_rect,
                        ui.scope_id().with("notes_sb_collapse"),
                        Sense::click(),
                    );
                    if col_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            col_rect,
                            CornerRadius::same(5),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                        );
                    }
                    if let Some(tex) = &self.sb_left_tex {
                        ui.painter().image(
                            tex.id(),
                            Rect::from_center_size(col_rect.center(), Vec2::splat(14.0)),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if col_resp.on_hover_text("Toggle sidebar").clicked() {
                        action = Some(Action::ToggleSidebar);
                    }

                    // New root page '+' button (26x26) left of collapse with 8px gap
                    let plus_rect = Rect::from_center_size(
                        Pos2::new(col_rect.left() - 8.0 - 13.0, hdr_rect.center().y),
                        Vec2::splat(26.0),
                    );
                    let plus_resp =
                        ui.interact(plus_rect, ui.scope_id().with("notes_new_root"), Sense::click());
                    if plus_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            plus_rect,
                            CornerRadius::same(5),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                        );
                    }
                    if let Some(tex) = &self.plus_tex {
                        ui.painter().image(
                            tex.id(),
                            Rect::from_center_size(plus_rect.center(), Vec2::splat(13.0)),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if plus_resp.on_hover_text("New root page").clicked() {
                        action = Some(Action::AddRoot);
                    }

                    // ── Search bar (46px, margins 12,6,12,6) ───────────────────
                    let (sw_rect, _) =
                        ui.allocate_exact_size(Vec2::new(inner_w, 46.0), Sense::hover());
                    let sb_rect = Rect::from_center_size(
                        sw_rect.center(),
                        Vec2::new(inner_w - 24.0, 30.0),
                    );
                    let search_focused = ui.memory(|m| m.has_focus(ui.scope_id().with("notes_search_input")));
                    ui.painter().rect(
                        sb_rect,
                        CornerRadius::same(7),
                        SEARCH_BG,
                        Stroke::new(
                            1.0,
                            if search_focused {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 46)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 20)
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    if let Some(tex) = &self.search_tex {
                        let ic_r = Rect::from_center_size(
                            Pos2::new(sb_rect.left() + 14.0, sb_rect.center().y),
                            Vec2::splat(13.0),
                        );
                        ui.painter().image(
                            tex.id(),
                            ic_r,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    let edit_box = Rect::from_min_max(
                        Pos2::new(sb_rect.left() + 26.0, sb_rect.top()),
                        Pos2::new(sb_rect.right() - 8.0, sb_rect.bottom()),
                    );
                    if self.search_query.is_empty() {
                        ui.painter().text(
                            Pos2::new(edit_box.left() + 2.0, edit_box.center().y),
                            egui::Align2::LEFT_CENTER,
                            "Search notes",
                            FontId::new(pt_to_px(8.5), FontFamily::Proportional),
                            Color32::from_rgb(0x63, 0x63, 0x66),
                        );
                    }
                    let mut search_child = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(edit_box)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    let resp = search_child.add(
                        egui::TextEdit::singleline(&mut self.search_query)
                            .id(ui.scope_id().with("notes_search_input"))
                            .frame(Frame::NONE)
                            .background_color(Color32::TRANSPARENT)
                            .desired_width(edit_box.width())
                            .min_size(edit_box.size())
                            .align(egui::Align2::LEFT_CENTER)
                            .font(FontId::new(pt_to_px(8.5), FontFamily::Proportional))
                            .text_color(T_PRI),
                    );
                    if resp.changed() {
                        let q = self.search_query.trim();
                        if !q.is_empty() {
                            self.search_results = self.service.search_nodes(q);
                        }
                    }

                    // 1px horizontal divider
                    let (div_r, _) =
                        ui.allocate_exact_size(Vec2::new(inner_w, 1.0), Sense::hover());
                    ui.painter().line_segment(
                        [div_r.left_center(), div_r.right_center()],
                        Stroke::new(1.0, DIVIDER),
                    );

                    // ── Scrollable tree body (margins 4,6,4,12, spacing 1) ──────
                    ScrollArea::vertical()
                        .id_salt("notes_tree_scroll")
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            Frame::NONE
                                .inner_margin(Margin {
                                    left: 4,
                                    right: 4,
                                    top: 6,
                                    bottom: 12,
                                })
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                                    let searching = !self.search_query.trim().is_empty();
                                    if searching {
                                        let visible: Vec<&NoteNode> = self
                                            .search_results
                                            .iter()
                                            .filter(|n| {
                                                n.id.is_some_and(|id| !self.hidden.contains(&id))
                                            })
                                            .collect();
                                        if visible.is_empty() {
                                            ui.add_space(20.0);
                                            ui.vertical_centered(|ui| {
                                                ui.label(
                                                    egui::RichText::new("No results")
                                                        .font(FontId::new(
                                                            pt_to_px(8.0),
                                                            FontFamily::Proportional,
                                                        ))
                                                        .color(T_DIM),
                                                );
                                            });
                                        } else {
                                            for node in visible {
                                                let nid = node.id.unwrap_or(-1);
                                                let (r, resp) = ui.allocate_exact_size(
                                                    Vec2::new(ui.available_width(), 30.0),
                                                    Sense::click(),
                                                );
                                                if resp.hovered() {
                                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                                    ui.painter().rect_filled(
                                                        Rect::from_min_max(
                                                            Pos2::new(r.left() + 2.0, r.top() + 1.0),
                                                            Pos2::new(r.right() - 2.0, r.bottom() - 1.0),
                                                        ),
                                                        CornerRadius::same(5),
                                                        Color32::from_rgba_unmultiplied(
                                                            255, 255, 255, 12,
                                                        ),
                                                    );
                                                }
                                                let g = layout_elided_galley(
                                                    ui,
                                                    &node.title,
                                                    FontId::new(
                                                        pt_to_px(8.5),
                                                        FontFamily::Proportional,
                                                    ),
                                                    T_PRI,
                                                    r.width() - 20.0,
                                                );
                                                ui.painter().galley(
                                                    Pos2::new(
                                                        r.left() + 12.0,
                                                        r.center().y - g.size().y * 0.5,
                                                    ),
                                                    g,
                                                    T_PRI,
                                                );
                                                if resp.clicked() {
                                                    action = Some(Action::Select(nid));
                                                }
                                            }
                                        }
                                    } else {
                                        let rows = self.build_display_rows();
                                        if rows.is_empty() {
                                            ui.add_space(30.0);
                                            ui.vertical_centered(|ui| {
                                                ui.label(
                                                    egui::RichText::new(
                                                        "Press  +  to create your first page",
                                                    )
                                                    .font(FontId::new(
                                                        pt_to_px(8.0),
                                                        FontFamily::Proportional,
                                                    ))
                                                    .color(T_DIM),
                                                );
                                            });
                                        } else {
                                            for row in rows {
                                                let (row_rect, resp) = ui.allocate_exact_size(
                                                    Vec2::new(ui.available_width(), 28.0),
                                                    Sense::click(),
                                                );
                                                let tree_origin_x = row_rect.left();
                                                let content_x =
                                                    tree_origin_x + TREE_LEFT + row.depth as f32 * INDENT_PX;
                                                let title_x = content_x + CHV_W + 6.0;
                                                let pointer_in_row = ui.rect_contains_pointer(row_rect);

                                                // Hover background
                                                if pointer_in_row && !row.is_creating {
                                                    let bg_l = (title_x - HOVER_PAD).max(row_rect.left());
                                                    let bg_r = (row_rect.right() - 2.0).max(bg_l);
                                                    ui.painter().rect_filled(
                                                        Rect::from_min_max(
                                                            Pos2::new(bg_l, row_rect.top() + 1.0),
                                                            Pos2::new(bg_r, row_rect.bottom() - 1.0),
                                                        ),
                                                        CornerRadius::same(5),
                                                        Color32::from_rgba_unmultiplied(
                                                            255, 255, 255, 12,
                                                        ),
                                                    );
                                                }

                                                // Tree connector lines + cubic Bezier curves
                                                if row.depth > 0 {
                                                    let mid = row_rect.center().y;
                                                    for i in 0..row.depth {
                                                        let x = tree_origin_x
                                                            + TREE_LEFT
                                                            + (i as f32) * INDENT_PX
                                                            + INDENT_PX * 0.5;
                                                        let red_line = row
                                                            .highlighted_connector_levels
                                                            .contains(&i);
                                                        let stroke = Stroke::new(
                                                            1.6,
                                                            if red_line {
                                                                HIGHLIGHT_LINE_COL
                                                            } else {
                                                                LINE_COL
                                                            },
                                                        );
                                                        if i < row.depth - 1 {
                                                            if red_line
                                                                || row.continues.get(i).copied().unwrap_or(false)
                                                            {
                                                                ui.painter().line_segment(
                                                                    [
                                                                        Pos2::new(x, row_rect.top()),
                                                                        Pos2::new(x, row_rect.bottom()),
                                                                    ],
                                                                    stroke,
                                                                );
                                                            }
                                                        } else {
                                                            let curve = 8.0_f32;
                                                            if red_line && !row.is_selected_path_node {
                                                                ui.painter().line_segment(
                                                                    [
                                                                        Pos2::new(x, row_rect.top()),
                                                                        Pos2::new(x, row_rect.bottom()),
                                                                    ],
                                                                    stroke,
                                                                );
                                                            }
                                                            if !red_line || row.is_selected_path_node {
                                                                ui.painter().line_segment(
                                                                    [
                                                                        Pos2::new(x, row_rect.top()),
                                                                        Pos2::new(x, mid - curve),
                                                                    ],
                                                                    stroke,
                                                                );
                                                                ui.painter().add(
                                                                    CubicBezierShape::from_points_stroke(
                                                                        [
                                                                            Pos2::new(x, mid - curve),
                                                                            Pos2::new(x, mid - curve * 0.5),
                                                                            Pos2::new(x + curve * 0.5, mid),
                                                                            Pos2::new(x + curve, mid),
                                                                        ],
                                                                        false,
                                                                        Color32::TRANSPARENT,
                                                                        stroke,
                                                                    ),
                                                                );
                                                                let child_arrow_left = tree_origin_x
                                                                    + TREE_LEFT
                                                                    + ((i + 1) as f32) * INDENT_PX;
                                                                ui.painter().line_segment(
                                                                    [
                                                                        Pos2::new(x + curve, mid),
                                                                        Pos2::new(
                                                                            child_arrow_left - CHV_GAP,
                                                                            mid,
                                                                        ),
                                                                    ],
                                                                    stroke,
                                                                );
                                                            }
                                                        }
                                                    }
                                                }

                                                // Chevron expand/collapse button (16x16)
                                                if row.has_children {
                                                    let chv_rect = Rect::from_center_size(
                                                        Pos2::new(content_x + CHV_W * 0.5, row_rect.center().y),
                                                        Vec2::splat(CHV_W),
                                                    );
                                                    let chv_resp = ui.interact(
                                                        chv_rect,
                                                        ui.scope_id().with(("notes_chv", row.node_id)),
                                                        Sense::click(),
                                                    );
                                                    if chv_resp.hovered() {
                                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                                    }
                                                    let tex = match (row.is_selected, row.is_expanded) {
                                                        (true, true) => self.chev_down_sel.as_ref(),
                                                        (true, false) => self.chev_right_sel.as_ref(),
                                                        (false, true) => self.chev_down_def.as_ref(),
                                                        (false, false) => self.chev_right_def.as_ref(),
                                                    };
                                                    if let Some(t) = tex {
                                                        ui.painter().image(
                                                            t.id(),
                                                            Rect::from_center_size(
                                                                chv_rect.center(),
                                                                Vec2::splat(10.0),
                                                            ),
                                                            Rect::from_min_max(
                                                                Pos2::ZERO,
                                                                Pos2::new(1.0, 1.0),
                                                            ),
                                                            Color32::WHITE,
                                                        );
                                                    }
                                                    if chv_resp.clicked() {
                                                        action = Some(Action::ToggleExpand(row.node_id));
                                                    }
                                                }

                                                if row.is_creating {
                                                    let e_rect = Rect::from_min_max(
                                                        Pos2::new(title_x, row_rect.top()),
                                                        Pos2::new(row_rect.right() - 6.0, row_rect.bottom()),
                                                    );
                                                    let mut c_ui =
                                                        ui.new_child(egui::UiBuilder::new().max_rect(e_rect));
                                                    c_ui.centered_and_justified(|ui| {
                                                        let er = ui.add(
                                                            egui::TextEdit::singleline(
                                                                &mut self.creating_text,
                                                            )
                                                            .id(ui.scope_id().with("notes_create_edit"))
                                                            .frame(Frame::NONE)
                                                            .background_color(Color32::TRANSPARENT)
                                                            .font(FontId::new(
                                                                pt_to_px(9.0),
                                                                FontFamily::Proportional,
                                                            ))
                                                            .text_color(T_PRI)
                                                            .hint_text("Page name..."),
                                                        );
                                                        if self.focus_creating {
                                                            er.request_focus();
                                                            self.focus_creating = false;
                                                        }
                                                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                                            action = Some(Action::CancelCreate);
                                                        } else if (er.lost_focus()
                                                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                                                            || er.lost_focus()
                                                        {
                                                            let t = self.creating_text.trim().to_string();
                                                            if t.is_empty() {
                                                                action = Some(Action::CancelCreate);
                                                            } else {
                                                                action = Some(Action::CommitCreate(t));
                                                            }
                                                        }
                                                    });
                                                } else if self.renaming_node == Some(row.node_id) {
                                                    let e_rect = Rect::from_min_max(
                                                        Pos2::new(title_x, row_rect.top()),
                                                        Pos2::new(row_rect.right() - 6.0, row_rect.bottom()),
                                                    );
                                                    let mut r_ui =
                                                        ui.new_child(egui::UiBuilder::new().max_rect(e_rect));
                                                    r_ui.centered_and_justified(|ui| {
                                                        let er = ui.add(
                                                            egui::TextEdit::singleline(
                                                                &mut self.renaming_text,
                                                            )
                                                            .id(ui.scope_id().with((
                                                                "notes_rename_edit",
                                                                row.node_id,
                                                            )))
                                                            .frame(Frame::NONE)
                                                            .background_color(Color32::TRANSPARENT)
                                                            .font(FontId::new(
                                                                pt_to_px(9.0),
                                                                FontFamily::Proportional,
                                                            ))
                                                            .text_color(T_PRI),
                                                        );
                                                        if self.focus_renaming {
                                                            er.request_focus();
                                                            self.focus_renaming = false;
                                                        }
                                                        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                                            action = Some(Action::CancelRename);
                                                        } else if (er.lost_focus()
                                                            && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                                                            || er.lost_focus()
                                                        {
                                                            let t = self.renaming_text.trim().to_string();
                                                            if t.is_empty() || t == row.title {
                                                                action = Some(Action::CancelRename);
                                                            } else {
                                                                action = Some(Action::CommitRename(
                                                                    row.node_id,
                                                                    t,
                                                                ));
                                                            }
                                                        }
                                                    });
                                                } else {
                                                    // Actions wrap (+ and Trash) shown on hover
                                                    let actions_w = if pointer_in_row { 42.0 } else { 0.0 };
                                                    let title_max_w =
                                                        (row_rect.right() - 6.0 - actions_w - title_x)
                                                            .max(12.0);
                                                    let text_col =
                                                        if row.is_selected { SEL_TEXT } else { T_PRI };
                                                    let galley = layout_elided_galley(
                                                        ui,
                                                        &row.title,
                                                        FontId::new(
                                                            pt_to_px(9.0),
                                                            FontFamily::Proportional,
                                                        ),
                                                        text_col,
                                                        title_max_w,
                                                    );
                                                    ui.painter().galley(
                                                        Pos2::new(
                                                            title_x,
                                                            row_rect.center().y - galley.size().y * 0.5,
                                                        ),
                                                        galley,
                                                        text_col,
                                                    );

                                                    if pointer_in_row {
                                                        let del_rect = Rect::from_center_size(
                                                            Pos2::new(
                                                                row_rect.right() - 6.0 - 10.0,
                                                                row_rect.center().y,
                                                            ),
                                                            Vec2::splat(20.0),
                                                        );
                                                        let add_rect = Rect::from_center_size(
                                                            Pos2::new(
                                                                del_rect.left() - 2.0 - 10.0,
                                                                row_rect.center().y,
                                                            ),
                                                            Vec2::splat(20.0),
                                                        );

                                                        let add_r = ui.interact(
                                                            add_rect,
                                                            ui.scope_id().with(("notes_add_ch", row.node_id)),
                                                            Sense::click(),
                                                        );
                                                        if add_r.hovered() {
                                                            ui.ctx().set_cursor_icon(
                                                                CursorIcon::PointingHand,
                                                            );
                                                            ui.painter().rect_filled(
                                                                add_rect,
                                                                CornerRadius::same(3),
                                                                Color32::from_rgba_unmultiplied(
                                                                    255, 255, 255, 31,
                                                                ),
                                                            );
                                                        }
                                                        if let Some(t) = &self.plus_tex {
                                                            ui.painter().image(
                                                                t.id(),
                                                                Rect::from_center_size(
                                                                    add_rect.center(),
                                                                    Vec2::splat(11.0),
                                                                ),
                                                                Rect::from_min_max(
                                                                    Pos2::ZERO,
                                                                    Pos2::new(1.0, 1.0),
                                                                ),
                                                                Color32::WHITE,
                                                            );
                                                        }
                                                        if add_r.clicked() {
                                                            action = Some(Action::AddChild(row.node_id));
                                                        }

                                                        let del_r = ui.interact(
                                                            del_rect,
                                                            ui.scope_id().with(("notes_del_row", row.node_id)),
                                                            Sense::click(),
                                                        );
                                                        if del_r.hovered() {
                                                            ui.ctx().set_cursor_icon(
                                                                CursorIcon::PointingHand,
                                                            );
                                                            ui.painter().rect_filled(
                                                                del_rect,
                                                                CornerRadius::same(3),
                                                                Color32::from_rgba_unmultiplied(
                                                                    255, 0, 0, 51,
                                                                ),
                                                            );
                                                        }
                                                        if let Some(t) = &self.trash_tex {
                                                            ui.painter().image(
                                                                t.id(),
                                                                Rect::from_center_size(
                                                                    del_rect.center(),
                                                                    Vec2::splat(12.0),
                                                                ),
                                                                Rect::from_min_max(
                                                                    Pos2::ZERO,
                                                                    Pos2::new(1.0, 1.0),
                                                                ),
                                                                Color32::WHITE,
                                                            );
                                                        }
                                                        if del_r.clicked() {
                                                            action = Some(Action::Delete(row.node_id));
                                                        }
                                                    }

                                                    if resp.hovered() {
                                                        ui.ctx().set_cursor_icon(
                                                            CursorIcon::PointingHand,
                                                        );
                                                    }
                                                    if resp.double_clicked() {
                                                        action = Some(Action::StartRename(
                                                            row.node_id,
                                                            row.title.clone(),
                                                        ));
                                                    } else if resp.clicked() && action.is_none() {
                                                        action = Some(Action::Select(row.node_id));
                                                    }

                                                    resp.context_menu(|ui| {
                                                        ui.style_mut().visuals.widgets.inactive.bg_fill =
                                                            Color32::from_rgb(0x1c, 0x1c, 0x1c);
                                                        if ui.button("Add sub-page").clicked() {
                                                            action = Some(Action::AddChild(row.node_id));
                                                            ui.close();
                                                        }
                                                        ui.separator();
                                                        if ui.button("Rename").clicked() {
                                                            action = Some(Action::StartRename(
                                                                row.node_id,
                                                                row.title.clone(),
                                                            ));
                                                            ui.close();
                                                        }
                                                        ui.separator();
                                                        if ui.button("Delete").clicked() {
                                                            action = Some(Action::Delete(row.node_id));
                                                            ui.close();
                                                        }
                                                    });
                                                }
                                            }
                                        }
                                    }
                                });
                        });
                });
        }

        // ── Right Editor Panel ───────────────────────────────────────────────────
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(RIGHT_BG))
            .show(ui, |ui| {
                let pane_rect = ui.max_rect();
                ui.painter().rect_filled(pane_rect, 0.0, RIGHT_BG);
                ui.spacing_mut().item_spacing = Vec2::ZERO;

                if !self.sidebar_visible {
                    let float_rect = Rect::from_min_size(
                        Pos2::new(pane_rect.left() + 16.0, pane_rect.top() + 14.0),
                        Vec2::splat(26.0),
                    );
                    let f_resp = ui.interact(
                        float_rect,
                        ui.scope_id().with("notes_sb_expand"),
                        Sense::click(),
                    );
                    if f_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            float_rect,
                            CornerRadius::same(5),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                        );
                    }
                    if let Some(t) = &self.sb_right_tex {
                        ui.painter().image(
                            t.id(),
                            Rect::from_center_size(float_rect.center(), Vec2::splat(14.0)),
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if f_resp.on_hover_text("Show sidebar").clicked() {
                        action = Some(Action::ToggleSidebar);
                    }
                }

                if self.selected_id.is_none() {
                    ui.allocate_ui_with_layout(
                        pane_rect.size(),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            ui.add_space((pane_rect.height() * 0.44).max(40.0));
                            ui.label(
                                egui::RichText::new("No page selected")
                                    .font(FontId::new(pt_to_px(11.0), FontFamily::Proportional))
                                    .color(T_TER),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(
                                    "Select a page from the tree, or press + to create one",
                                )
                                .font(FontId::new(pt_to_px(8.5), FontFamily::Proportional))
                                .color(T_DIM),
                            );
                        },
                    );
                } else {
                    // Title + Last edited bar (margins 40, 12, 40, 8, spacing 2)
                    // When left sidebar is hidden, shift left margin to clear the floating '»' toggle at (16, 14)
                    let left_pad: i8 = if self.sidebar_visible { 40 } else { 58 };
                    Frame::NONE
                        .inner_margin(Margin {
                            left: left_pad,
                            right: 40,
                            top: 12,
                            bottom: 8,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                            let ts_str = Self::fmt_timestamp(&self.updated_at);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                                ui.label(
                                    egui::RichText::new(ts_str)
                                        .font(FontId::new(pt_to_px(7.5), FontFamily::Monospace))
                                        .color(T_TER),
                                );
                            });

                            let title_resp = ui.add(
                                egui::TextEdit::multiline(&mut self.title_buf)
                                    .id(ui.scope_id().with(("notes_title_edit", self.selected_id)))
                                    .frame(Frame::NONE)
                                    .background_color(Color32::TRANSPARENT)
                                    .desired_rows(1)
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::new(
                                        pt_to_px(20.0),
                                        FontFamily::Name("bold".into()),
                                    ))
                                    .text_color(T_PRI),
                            );
                            if title_resp.changed() {
                                self.dirty_since = Some(now);
                                ui.ctx().request_repaint();
                            }
                        });

                    // 1px horizontal divider
                    let (div_r, _) =
                        ui.allocate_exact_size(Vec2::new(pane_rect.width(), 1.0), Sense::hover());
                    ui.painter().line_segment(
                        [div_r.left_center(), div_r.right_center()],
                        Stroke::new(1.0, TITLE_DIVIDER),
                    );

                    // Body editor (padding: 20px 40px 20px 40px)
                    ScrollArea::vertical()
                        .id_salt("notes_body_scroll")
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            Frame::NONE
                                .inner_margin(Margin {
                                    left: left_pad,
                                    right: 40,
                                    top: 20,
                                    bottom: 20,
                                })
                                .show(ui, |ui| {
                                    let font_sz = pt_to_px(10.0);
                                    let avail = ui.available_size();
                                    let body_resp = crate::core::theme::show_lined_multiline_editor(
                                        ui,
                                        ui.scope_id().with(("notes_body_edit", self.selected_id)),
                                        &mut self.body_buf,
                                        FontId::new(font_sz, FontFamily::Name("georgia".into())),
                                        1.8,
                                        T_PRI,
                                        "Start writing your note…",
                                        T_TER,
                                        Vec2::new(avail.x, avail.y.max(240.0)),
                                    );
                                    if body_resp.changed() {
                                        self.dirty_since = Some(now);
                                        ui.ctx().request_repaint();
                                    }
                                });
                        });
                }
            });

        // ── Undo Delete Toast (centered bottom - 32px) ───────────────────────────
        if self.pending_delete.is_some() {
            egui::Area::new(ui.scope_id().with("notes_undo_toast"))
                .order(egui::Order::Foreground)
                .fade_in(false)
                .pivot(egui::Align2::CENTER_BOTTOM)
                .fixed_pos(Pos2::new(
                    page_rect.center().x,
                    page_rect.bottom() - 32.0,
                ))
                .show(ui.ctx(), |ui| {
                    Frame::NONE
                        .fill(Color32::from_rgb(0x1e, 0x1e, 0x1e))
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin {
                            left: 16,
                            right: 16,
                            top: 0,
                            bottom: 0,
                        })
                        .show(ui, |ui| {
                            ui.set_height(44.0);
                            ui.horizontal_centered(|ui| {
                                ui.spacing_mut().item_spacing.x = 16.0;
                                ui.label(
                                    egui::RichText::new("Note deleted.")
                                        .font(FontId::new(
                                            pt_to_px(9.0),
                                            FontFamily::Proportional,
                                        ))
                                        .color(T_PRI),
                                );
                                let undo_lbl = ui.add(
                                    egui::Button::new(
                                        egui::RichText::new("Undo")
                                            .font(FontId::new(
                                                pt_to_px(9.0),
                                                FontFamily::Name("bold".into()),
                                            ))
                                            .color(Color32::from_rgb(0x4d, 0xaa, 0xfb)),
                                    )
                                    .frame(false),
                                );
                                if undo_lbl.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                if undo_lbl.clicked() {
                                    action = Some(Action::UndoDelete);
                                }
                            });
                        });
                });
        }

        if let Some(act) = action {
            match act {
                Action::Select(nid) => self.select_node(Some(nid)),
                Action::ToggleExpand(nid) => {
                    if self.expanded.contains(&nid) {
                        self.expanded.remove(&nid);
                    } else {
                        self.expanded.insert(nid);
                    }
                }
                Action::AddRoot => {
                    self.creating_parent = Some(None);
                    self.creating_text.clear();
                    self.focus_creating = true;
                }
                Action::AddChild(pid) => {
                    self.expanded.insert(pid);
                    self.creating_parent = Some(Some(pid));
                    self.creating_text.clear();
                    self.focus_creating = true;
                }
                Action::CommitCreate(title) => {
                    let parent_id = self.creating_parent.take().flatten();
                    self.creating_text.clear();
                    let new_node = NoteNode {
                        id: None,
                        parent_id,
                        title,
                        content: String::new(),
                        sort_order: 0,
                        updated_at: String::new(),
                    };
                    let new_id = self.service.create_node(&new_node);
                    self.rebuild_tree_cache();
                    self.select_node(Some(new_id));
                }
                Action::CancelCreate => {
                    self.creating_parent = None;
                    self.creating_text.clear();
                }
                Action::StartRename(nid, old_title) => {
                    self.renaming_node = Some(nid);
                    self.renaming_text = old_title;
                    self.focus_renaming = true;
                }
                Action::CommitRename(nid, new_title) => {
                    self.renaming_node = None;
                    self.renaming_text.clear();
                    self.service.rename_node(nid, &new_title);
                    self.rebuild_tree_cache();
                    if self.selected_id == Some(nid) {
                        self.title_buf = new_title;
                    }
                }
                Action::CancelRename => {
                    self.renaming_node = None;
                    self.renaming_text.clear();
                }
                Action::Delete(nid) => self.request_delete(nid, now),
                Action::ToggleSidebar => self.sidebar_visible = !self.sidebar_visible,
                Action::UndoDelete => self.undo_delete(),
            }
        }
    }
}

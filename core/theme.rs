use std::fs;
use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};

pub const BG_PRIMARY: Color32 = Color32::from_rgb(0x11, 0x11, 0x11);
pub const BG_PLANNER: Color32 = Color32::from_rgb(0x0d, 0x0d, 0x0d);
pub const BG_EDITOR: Color32 = Color32::from_rgb(0x0a, 0x0a, 0x0a);
pub const SIDEBAR_TOP: Color32 = Color32::from_rgb(0x12, 0x12, 0x16);
pub const SIDEBAR_BOTTOM: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0e);
pub const CARD_BG: Color32 = Color32::from_rgb(0x1c, 0x1c, 0x1e);
pub const CARD_HOV: Color32 = Color32::from_rgb(0x24, 0x24, 0x27);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xed);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x8e, 0x8e, 0x93);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x63, 0x63, 0x66);
pub const INPUT_BG: Color32 = Color32::from_rgb(0x1a, 0x1a, 0x1c);

pub fn pt_to_px(pt: f32) -> f32 {
    // Qt on Windows converts 1pt = 96/72 px (= 4/3 px).
    pt * (96.0 / 72.0)
}

pub fn apply_theme(ctx: &egui::Context, mode: &str) {
    let mut visuals = if mode == "light" {
        let mut v = Visuals::light();
        v.panel_fill = Color32::WHITE;
        v.window_fill = Color32::WHITE;
        v.override_text_color = Some(Color32::from_rgb(0x11, 0x11, 0x11));
        v
    } else {
        let mut v = Visuals::dark();
        v.panel_fill = BG_PRIMARY;
        v.window_fill = BG_PRIMARY;
        v.extreme_bg_color = INPUT_BG;
        v.faint_bg_color = Color32::from_rgb(0x16, 0x16, 0x18);
        v.override_text_color = Some(TEXT_PRIMARY);
        v.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 30);
        v.selection.stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 51));
        v.widgets.noninteractive.bg_fill = BG_PRIMARY;
        v.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 15));
        v.widgets.noninteractive.corner_radius = CornerRadius::same(6);
        v.widgets.inactive.bg_fill = INPUT_BG;
        v.widgets.inactive.bg_stroke =
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 13));
        v.widgets.inactive.corner_radius = CornerRadius::same(6);
        v.widgets.hovered.bg_fill = Color32::from_rgb(0x24, 0x24, 0x27);
        v.widgets.hovered.bg_stroke =
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 35));
        v.widgets.hovered.corner_radius = CornerRadius::same(6);
        v.widgets.active.bg_fill = Color32::from_rgb(0x2a, 0x2a, 0x2c);
        v.widgets.active.bg_stroke =
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 51));
        v.widgets.active.corner_radius = CornerRadius::same(6);
        v
    };
    visuals.window_corner_radius = CornerRadius::same(10);
    ctx.set_visuals(visuals);

    ctx.global_style_mut(|style| {
        style.spacing.scroll = egui::style::ScrollStyle::floating();
        style.spacing.scroll.bar_width = 5.0;
        style.spacing.scroll.bar_inner_margin = 2.0;
        style.spacing.scroll.bar_outer_margin = 2.0;
    });
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let load = |path: &str| -> Option<Arc<FontData>> {
        fs::read(path).ok().map(|b| Arc::new(FontData::from_owned(b)))
    };

    if let Some(segoe) = load(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts.font_data.insert("segoe_ui".into(), segoe);
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
            fam.insert(0, "segoe_ui".into());
        }
    }
    if let Some(segoe_sb) = load(r"C:\Windows\Fonts\seguisb.ttf") {
        fonts.font_data.insert("segoe_sb".into(), segoe_sb);
        fonts.families.insert(
            FontFamily::Name("semibold".into()),
            vec!["segoe_sb".into(), "segoe_ui".into()],
        );
    }
    if let Some(segoe_b) = load(r"C:\Windows\Fonts\segoeuib.ttf") {
        fonts.font_data.insert("segoe_bold".into(), segoe_b);
        fonts.families.insert(
            FontFamily::Name("bold".into()),
            vec!["segoe_bold".into(), "segoe_ui".into()],
        );
    }
    if let Some(sym) = load(r"C:\Windows\Fonts\seguisym.ttf") {
        fonts.font_data.insert("segoe_sym".into(), sym);
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
            fam.push("segoe_sym".into());
        }
        fonts.families.insert(
            FontFamily::Name("symbol".into()),
            vec!["segoe_sym".into(), "segoe_ui".into()],
        );
    }
    if let Some(georgia) = load(r"C:\Windows\Fonts\georgia.ttf") {
        fonts.font_data.insert("georgia".into(), georgia);
        fonts.families.insert(
            FontFamily::Name("georgia".into()),
            vec!["georgia".into(), "segoe_ui".into()],
        );
    }
    if let Some(cour) = load(r"C:\Windows\Fonts\cour.ttf") {
        fonts.font_data.insert("courier_new".into(), cour);
        if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
            fam.insert(0, "courier_new".into());
        }
    }

    ctx.set_fonts(fonts);
}

#[allow(clippy::too_many_arguments)]
pub fn show_lined_multiline_editor(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    font_id: egui::FontId,
    line_height_mul: f32,
    text_color: Color32,
    hint_text: &str,
    hint_color: Color32,
    min_size: egui::Vec2,
) -> egui::Response {
    let font_sz = font_id.size;
    let line_h = font_sz * line_height_mul;
    let row_h = ui.fonts_mut(|f| f.row_height(&font_id));
    let fid_for_layout = font_id.clone();

    let mut layouter = move |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
        let mut job = egui::text::LayoutJob::simple(
            buf.as_str().to_string(),
            fid_for_layout.clone(),
            text_color,
            wrap_width,
        );
        job.keep_trailing_whitespace = true;
        if let Some(sec) = job.sections.first_mut() {
            sec.format.line_height = Some(line_h);
        }
        ui.fonts_mut(|f| f.layout_job(job))
    };

    let saved_cursor_stroke = ui.visuals().text_cursor.stroke;
    ui.visuals_mut().text_cursor.stroke = Stroke::NONE;

    let output = egui::TextEdit::multiline(text)
        .id(id)
        .frame(egui::Frame::NONE)
        .background_color(Color32::TRANSPARENT)
        .min_size(min_size)
        .desired_width(min_size.x)
        .hint_text(
            egui::RichText::new(hint_text)
                .font(font_id.clone())
                .color(hint_color),
        )
        .layouter(&mut layouter)
        .show(ui);
    let output_resp = output.response.response;
    let galley = output.galley;
    let galley_pos = output.galley_pos;
    let cursor_range = output.cursor_range;

    let now = ui.ctx().input(|i| i.time);
    let time_id = id.with("cursor_last_edit");
    if output_resp.changed() || output_resp.clicked() || ui.input(|i| !i.events.is_empty()) && output_resp.has_focus() {
        ui.ctx().data_mut(|d| d.insert_temp(time_id, now));
    }

    ui.visuals_mut().text_cursor.stroke = saved_cursor_stroke;

    if output_resp.has_focus()
        && ui.input(|i| i.focused)
        && let Some(range) = cursor_range
    {
        let raw_rect = galley
            .pos_from_cursor(range.primary)
            .translate(galley_pos.to_vec2() - egui::vec2(galley.rect.left(), 0.0));
        let cx = raw_rect.center().x;
        let (cy_top, cy_bot) = if text.is_empty() {
            (galley_pos.y, galley_pos.y + row_h)
        } else {
            let cy = raw_rect.center().y;
            (cy - row_h * 0.5, cy + row_h * 0.5)
        };
        let cursor_rect = egui::Rect::from_min_max(
            egui::pos2(cx - 1.0, cy_top),
            egui::pos2(cx + 1.0, cy_bot),
        );
        let last_t: f64 = ui
            .ctx()
            .data(|d| d.get_temp(time_id))
            .unwrap_or(now);
        egui::text_selection::visuals::paint_text_cursor(
            ui,
            ui.painter(),
            cursor_rect,
            (now - last_t).max(0.0),
        );
    }

    output_resp
}

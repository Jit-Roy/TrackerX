use eframe::egui::{Color32, CursorIcon, Pos2, Rect, Sense, Stroke, Ui, Vec2};

pub struct ToolBar;

impl ToolBar {
    /// Draw the 50px tall centered `+` toolbar; returns `true` when clicked.
    pub fn show(ui: &mut Ui, id_salt: &str) -> bool {
        let avail_w = ui.available_width();
        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 50.0), Sense::hover());

        let btn_rect = Rect::from_center_size(bar_rect.center(), Vec2::splat(44.0));
        let resp = ui.interact(btn_rect, ui.scope_id().with(id_salt), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let bg = if resp.is_pointer_button_down_on() {
            Color32::from_rgba_unmultiplied(255, 255, 255, 38)
        } else if resp.hovered() {
            Color32::from_rgba_unmultiplied(255, 255, 255, 20)
        } else {
            Color32::TRANSPARENT
        };
        if bg != Color32::TRANSPARENT {
            ui.painter().circle_filled(btn_rect.center(), 22.0, bg);
        }

        // Crisp 16x16 white '+' matching toolbar.py (2.5 -> 13.5, stroke-width 1.75, opacity 0.9)
        let c = btn_rect.center();
        let arm = 5.5;
        let stroke = Stroke::new(1.75, Color32::from_rgba_unmultiplied(255, 255, 255, 230));
        ui.painter()
            .line_segment([Pos2::new(c.x, c.y - arm), Pos2::new(c.x, c.y + arm)], stroke);
        ui.painter()
            .line_segment([Pos2::new(c.x - arm, c.y), Pos2::new(c.x + arm, c.y)], stroke);

        resp.clicked()
    }
}

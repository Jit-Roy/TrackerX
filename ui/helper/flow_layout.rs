use eframe::egui::{self, Pos2, Rect, Ui, Vec2};

/// Centered block-grid flow layout matching PySide6 `FlowLayout`.
pub fn show_centered_flow_grid<T>(
    ui: &mut Ui,
    items: &[T],
    item_size: Vec2,
    spacing: f32,
    render_item: impl FnMut(&mut Ui, usize, &T, Rect),
) {
    let available_w = ui.available_width().max(item_size.x);
    show_interpolated_centered_flow_grid(
        ui,
        items,
        item_size,
        spacing,
        available_w,
        available_w,
        0.0,
        render_item,
    );
}

fn grid_metrics(count: usize, item_size: Vec2, spacing: f32, width: f32) -> (usize, f32, f32) {
    let w = width.max(item_size.x);
    let cols = (((w + spacing) / (item_size.x + spacing)).floor() as usize).max(1);
    let block_w = cols as f32 * item_size.x + (cols - 1) as f32 * spacing;
    let start_offset = ((w - block_w) * 0.5).max(0.0);
    let rows = count.div_ceil(cols);
    let total_h = rows as f32 * item_size.y + (rows.saturating_sub(1)) as f32 * spacing;
    (cols, start_offset, total_h)
}

/// Interpolates card positions directly between `closed_w` and `open_w` at `t` (`0.0..=1.0`)
/// so opening/closing a side drawer smoothly slides cards without snapping column counts mid-frame.
#[allow(clippy::too_many_arguments)]
pub fn show_interpolated_centered_flow_grid<T>(
    ui: &mut Ui,
    items: &[T],
    item_size: Vec2,
    spacing: f32,
    closed_w: f32,
    open_w: f32,
    t: f32,
    mut render_item: impl FnMut(&mut Ui, usize, &T, Rect),
) {
    if items.is_empty() {
        return;
    }

    let t = t.clamp(0.0, 1.0);
    let (cols0, start0, h0) = grid_metrics(items.len(), item_size, spacing, closed_w);
    let (cols1, start1, h1) = grid_metrics(items.len(), item_size, spacing, open_w);

    let alloc_w = ui.available_width().max(item_size.x);
    let total_h = h0 + (h1 - h0) * t;
    let (grid_rect, _) = ui.allocate_exact_size(Vec2::new(alloc_w, total_h), egui::Sense::hover());

    for (idx, item) in items.iter().enumerate() {
        let r0 = idx / cols0;
        let c0 = idx % cols0;
        let x0 = start0 + c0 as f32 * (item_size.x + spacing);
        let y0 = r0 as f32 * (item_size.y + spacing);

        let r1 = idx / cols1;
        let c1 = idx % cols1;
        let x1 = start1 + c1 as f32 * (item_size.x + spacing);
        let y1 = r1 as f32 * (item_size.y + spacing);

        let x = grid_rect.left() + x0 + (x1 - x0) * t;
        let y = grid_rect.top() + y0 + (y1 - y0) * t;
        let item_rect = Rect::from_min_size(Pos2::new(x, y), item_size);
        let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(item_rect));
        render_item(&mut child_ui, idx, item, item_rect);
    }
}

use std::sync::Arc;

use eframe::egui::{self, Color32, ColorImage, FontId, Galley, Mesh, Painter, Rect, TextureHandle, TextureOptions};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;

pub const ORBIT_LOGO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="84 95 344 344" role="img">
  <title>Week ring: seven day segments, today highlighted</title>
  <path d="M268.3 106.5A150 150 0 0 1 365.2 153.2L327.3 188.8A98 98 0 0 0 264.1 158.3Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M380.6 172.4A150 150 0 0 1 404.5 277.2L353.0 269.9A98 98 0 0 0 337.4 201.4Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M399.0 301.3A150 150 0 0 1 332.0 385.3L305.6 340.5A98 98 0 0 0 349.4 285.6Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M317.6 416.6A172 172 0 0 1 194.4 416.6L223.0 341.9A92 92 0 0 0 289.0 341.9Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M180.0 385.3A150 150 0 0 1 113.0 301.3L162.6 285.6A98 98 0 0 0 206.4 340.5Z" fill="#FFC933" stroke="#D62839" stroke-width="12" stroke-linejoin="round"/>
  <path d="M107.5 277.2A150 150 0 0 1 131.4 172.4L174.6 201.4A98 98 0 0 0 159.0 269.9Z" fill="#FFC933" stroke="#D62839" stroke-width="12" stroke-linejoin="round"/>
  <path d="M146.8 153.2A150 150 0 0 1 243.7 106.5L247.9 158.3A98 98 0 0 0 184.7 188.8Z" fill="#FFC933" stroke="#D62839" stroke-width="12" stroke-linejoin="round"/>
  <path d="M256 256L256.0 312.0" stroke="#D62839" stroke-width="16" stroke-linecap="round"/>
  <circle cx="256" cy="256" r="20" fill="#D62839"/>
</svg>"##;

/// Render SVG bytes to un-premultiplied RGBA8 pixels at `size x size`.
pub fn render_svg_rgba(svg_bytes: &[u8], size: u32) -> Option<Vec<u8>> {
    let opts = usvg::Options::default();
    let resolvers = usvg::Resolvers::default();
    let tree = usvg::Tree::from_data(svg_bytes, &opts, &resolvers).ok()?;
    let mut pixmap = Pixmap::new(size, size)?;
    let tree_size = tree.size();
    let sx = size as f32 / tree_size.width();
    let sy = size as f32 / tree_size.height();
    let transform = Transform::from_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    // Convert tiny_skia premultiplied RGBA -> straight RGBA
    let mut rgba = pixmap.take();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = a as f32 / 255.0;
            px[0] = ((px[0] as f32 / af).min(255.0)) as u8;
            px[1] = ((px[1] as f32 / af).min(255.0)) as u8;
            px[2] = ((px[2] as f32 / af).min(255.0)) as u8;
        }
    }
    Some(rgba)
}

pub fn render_logo_rgba(size: u32) -> Vec<u8> {
    render_svg_rgba(ORBIT_LOGO_SVG, size).unwrap_or_else(|| vec![0; (size * size * 4) as usize])
}

pub fn build_orbit_icon(size: u32) -> egui::IconData {
    let rgba = render_logo_rgba(size);
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

pub fn load_svg_texture(
    ctx: &egui::Context,
    name: &str,
    svg_bytes: &[u8],
    size: u32,
) -> Option<TextureHandle> {
    let rgba = render_svg_rgba(svg_bytes, size)?;
    let img = ColorImage::from_rgba_unmultiplied([size as usize, size as usize], &rgba);
    Some(ctx.load_texture(name, img, TextureOptions::LINEAR))
}

pub fn paint_vertical_gradient(
    painter: &Painter,
    rect: Rect,
    top: Color32,
    bottom: Color32,
) {
    let mut mesh = Mesh::default();
    let idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(idx, idx + 1, idx + 2);
    mesh.add_triangle(idx, idx + 2, idx + 3);
    painter.add(mesh);
}

/// Lay out single-line text elided with `...` when wider than `max_width`.
pub fn layout_elided_galley(
    ui: &egui::Ui,
    text: &str,
    font_id: FontId,
    color: Color32,
    max_width: f32,
) -> Arc<Galley> {
    let max_w = max_width.max(1.0);
    let full = ui.fonts_mut(|f| {
        f.layout_no_wrap(text.to_string(), font_id.clone(), color)
    });
    if full.size().x <= max_w {
        return full;
    }

    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return full;
    }

    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        let g = ui.fonts_mut(|f| f.layout_no_wrap(candidate, font_id.clone(), color));
        if g.size().x <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let final_str = if lo == 0 {
        "…".to_string()
    } else {
        chars[..lo].iter().collect::<String>() + "…"
    };
    ui.fonts_mut(|f| f.layout_no_wrap(final_str, font_id, color))
}

use egui::{Color32, CornerRadius, IconData, Pos2, Rect, Ui, Vec2};

/// 16x16 authentic 1990s Windows 98 pixel-art icon:
/// A beveled retro rectangle containing a crisp pixel circle.
/// Palette:
///   '.' = transparent
///   'K' = #000000 (crisp pixel outline)
///   'W' = #FFFFFF (top-left bevel highlight)
///   'S' = #DFDFDF (inner light gray)
///   'G' = #C0C0C0 (Win98 silver face)
///   'D' = #808080 (bottom-right bevel shadow)
///   'T' = #008080 (classic Win98 teal interior)
///   'N' = #000080 (classic Win98 navy shadow)
///   'C' = #00FFFF (retro cyan highlight on circle)
///   'Y' = #FFFF80 (warm retro CRT cream/gold circle body)
pub const ICON_16X16: [&str; 16] = [
    "................",
    "................",
    "KKKKKKKKKKKKKKKK",
    "KWWWWWWWWWWWWWWD",
    "KWTTTTTTTTTTTTDK",
    "KWTTTTKKKKTTTTDK",
    "KWTTTKWWWWKTTTDK",
    "KWTTKWWCCWWKTTDK",
    "KWTTKWWWWSSKTTDK",
    "KWTTTKWSSSKTTTDK",
    "KWTTTTKKKKTTTTDK",
    "KWTTTTTTTTTTTTDK",
    "KDDDDDDDDDDDDDDK",
    "KKKKKKKKKKKKKKKK",
    "................",
    "................",
];

fn palette_color(ch: u8) -> Color32 {
    match ch {
        b'K' => Color32::from_rgb(0, 0, 0),
        b'W' => Color32::from_rgb(255, 255, 255),
        b'S' => Color32::from_rgb(223, 223, 223),
        b'G' => Color32::from_rgb(192, 192, 192),
        b'D' => Color32::from_rgb(128, 128, 128),
        b'T' => Color32::from_rgb(0, 128, 128),
        b'N' => Color32::from_rgb(0, 0, 128),
        b'C' => Color32::from_rgb(0, 224, 224),
        b'Y' => Color32::from_rgb(255, 255, 160),
        _ => Color32::TRANSPARENT,
    }
}

/// Renders the 16x16 retro pixel-art icon sharply inside `rect` (1px per pixel).
pub fn paint_pixel_icon(ui: &Ui, top_left: Pos2, scale: f32) {
    let p = ui.painter();
    let origin = Pos2::new(top_left.x.round(), top_left.y.round());
    for (row_idx, row) in ICON_16X16.iter().enumerate() {
        for (col_idx, &b) in row.as_bytes().iter().enumerate() {
            let col = palette_color(b);
            if col == Color32::TRANSPARENT {
                continue;
            }
            let min = Pos2::new(
                origin.x + col_idx as f32 * scale,
                origin.y + row_idx as f32 * scale,
            );
            let px = Rect::from_min_size(min, Vec2::splat(scale));
            p.rect_filled(px, CornerRadius::ZERO, col);
        }
    }
}

/// Builds a crisp 32x32 RGBA IconData (2x nearest-neighbor upscale of the 16x16 pixel art)
/// for the native Windows taskbar / Alt-Tab / window icon.
pub fn build_window_icon() -> IconData {
    let scale = 2usize;
    let width = 16 * scale;
    let height = 16 * scale;
    let mut rgba = vec![0u8; width * height * 4];

    for (ry, row) in ICON_16X16.iter().enumerate() {
        for (rx, &b) in row.as_bytes().iter().enumerate() {
            let col = palette_color(b);
            for dy in 0..scale {
                for dx in 0..scale {
                    let x = rx * scale + dx;
                    let y = ry * scale + dy;
                    let idx = (y * width + x) * 4;
                    rgba[idx] = col.r();
                    rgba[idx + 1] = col.g();
                    rgba[idx + 2] = col.b();
                    rgba[idx + 3] = col.a();
                }
            }
        }
    }

    IconData {
        rgba,
        width: width as u32,
        height: height as u32,
    }
}

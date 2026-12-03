use egui::{
    Color32, Context, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, Frame, Id,
    Margin, Mesh, Pos2, Rect, ResizeDirection, Response, RichText, Sense, Shape, Stroke, Style, Ui,
    Vec2, ViewportCommand, Visuals,
};
use std::path::Path;
use std::sync::Arc;

// Authentic Windows 98 / 98.css / Classic.Avalonia exact palette
pub const WIN_BG: Color32 = Color32::from_rgb(192, 192, 192);        // #c0c0c0
pub const WIN_LIGHT: Color32 = Color32::from_rgb(223, 223, 223);     // #dfdfdf
pub const WIN_WHITE: Color32 = Color32::WHITE;                       // #ffffff
pub const WIN_DARK: Color32 = Color32::from_rgb(128, 128, 128);      // #808080
pub const WIN_DEEP: Color32 = Color32::from_rgb(10, 10, 10);         // #0a0a0a
pub const WIN_BLACK: Color32 = Color32::BLACK;                       // #000000
pub const WIN_NAVY: Color32 = Color32::from_rgb(0, 0, 128);          // #000080
pub const WIN_NAVY_END: Color32 = Color32::from_rgb(16, 132, 208);   // #1084d0
pub const WIN_INACTIVE: Color32 = Color32::from_rgb(128, 128, 128);  // #808080
pub const WIN_INACTIVE_END: Color32 = Color32::from_rgb(181, 181, 181); // #b5b5b5
pub const WIN_TOOL_BG: Color32 = Color32::from_rgb(244, 244, 240);
pub const WIN_WARN_BG: Color32 = Color32::from_rgb(255, 248, 220);
pub const WIN_WARN_BORDER: Color32 = Color32::from_rgb(138, 109, 0);
pub const WIN_ERR_BG: Color32 = Color32::from_rgb(255, 234, 234);
pub const WIN_ERR_BORDER: Color32 = Color32::from_rgb(160, 0, 0);
pub const WIN_OK: Color32 = Color32::from_rgb(0, 112, 0);
pub const WIN_YELLOW: Color32 = Color32::from_rgb(255, 255, 225);
pub const WIN_MUTED: Color32 = Color32::from_rgb(90, 90, 90);

pub fn configure_win98_style(ctx: &Context) {
    install_windows_simsun_fonts(ctx);

    let mut visuals = Visuals::light();
    visuals.window_fill = WIN_BG;
    visuals.panel_fill = WIN_BG;
    visuals.faint_bg_color = WIN_LIGHT;
    visuals.extreme_bg_color = WIN_WHITE;
    visuals.code_bg_color = Color32::from_rgb(245, 245, 245);
    visuals.override_text_color = Some(WIN_BLACK);

    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_stroke = Stroke::new(1.0_f32, WIN_DEEP);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;

    visuals.selection.bg_fill = WIN_NAVY;
    visuals.selection.stroke = Stroke::new(1.0_f32, WIN_WHITE);

    visuals.widgets.noninteractive.bg_fill = WIN_LIGHT;
    visuals.widgets.noninteractive.weak_bg_fill = WIN_LIGHT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, WIN_DARK);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, WIN_BLACK);

    visuals.widgets.inactive.bg_fill = WIN_BG;
    visuals.widgets.inactive.weak_bg_fill = WIN_BG;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, WIN_DARK);
    visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, WIN_BLACK);

    // Classic Win98 widgets do not tint bright on hover
    visuals.widgets.hovered.bg_fill = WIN_BG;
    visuals.widgets.hovered.weak_bg_fill = WIN_BG;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, WIN_DEEP);
    visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, WIN_BLACK);

    visuals.widgets.active.bg_fill = WIN_BG;
    visuals.widgets.active.weak_bg_fill = WIN_BG;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, WIN_DEEP);
    visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, WIN_BLACK);

    visuals.widgets.open.bg_fill = WIN_NAVY;
    visuals.widgets.open.weak_bg_fill = WIN_NAVY;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, WIN_DEEP);
    visuals.widgets.open.corner_radius = CornerRadius::ZERO;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, WIN_WHITE);

    let mut style = Style {
        visuals,
        ..Style::default()
    };
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(7.0, 2.0);
    style.spacing.window_margin = Margin::same(0);

    // Classic Win98 solid square scrollbar
    let mut scroll = egui::style::ScrollStyle::solid();
    scroll.bar_width = 14.0;
    scroll.handle_min_length = 24.0;
    scroll.bar_inner_margin = 0.0;
    scroll.bar_outer_margin = 0.0;
    scroll.floating = false;
    scroll.dormant_background_opacity = 1.0;
    scroll.active_background_opacity = 1.0;
    scroll.interact_background_opacity = 1.0;
    scroll.dormant_handle_opacity = 1.0;
    scroll.active_handle_opacity = 1.0;
    scroll.interact_handle_opacity = 1.0;
    style.spacing.scroll = scroll;

    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.5));
    style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(12.5));
    style.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
    style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.0));
    style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(15.5));
    ctx.set_theme(egui::Theme::Light);
    ctx.set_style_of(egui::Theme::Light, style.clone());
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style(style);
}

/// Prioritize classic Windows 98 SimSun (宋体) for authentic 1998 Chinese typography
fn install_windows_simsun_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    let cjk_candidates = [
        r"C:\Windows\Fonts\simsun.ttc",
        r"C:\Windows\Fonts\simsunb.ttf",
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
    ];
    for path in cjk_candidates {
        if Path::new(path).exists() {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert("win98_cjk".to_owned(), Arc::new(FontData::from_owned(bytes)));
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "win98_cjk".to_owned());
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .push("win98_cjk".to_owned());
                break;
            }
        }
    }

    let mono_candidates = [
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\cour.ttf",
    ];
    for path in mono_candidates {
        if Path::new(path).exists() {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert("win98_mono".to_owned(), Arc::new(FontData::from_owned(bytes)));
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, "win98_mono".to_owned());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}

/// Pixel-snapped 1px rectangle helper (zero anti-aliasing blur!)
fn px_rect(r: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(r.min.x.round(), r.min.y.round()),
        Pos2::new(r.max.x.round(), r.max.y.round()),
    )
}

fn draw_1px_frame(ui: &Ui, rect: Rect, tl: Color32, br: Color32) {
    let r = px_rect(rect);
    if r.width() < 2.0 || r.height() < 2.0 {
        return;
    }
    let p = ui.painter();
    // Top 1px
    p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.max.x - 1.0, r.min.y + 1.0)), CornerRadius::ZERO, tl);
    // Left 1px
    p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.min.x + 1.0, r.max.y - 1.0)), CornerRadius::ZERO, tl);
    // Bottom 1px
    p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.max.y - 1.0), r.max), CornerRadius::ZERO, br);
    // Right 1px
    p.rect_filled(Rect::from_min_max(Pos2::new(r.max.x - 1.0, r.min.y), r.max), CornerRadius::ZERO, br);
}

/// Exact 98.css `.window` outer 2px bevel:
/// outer: top/left #dfdfdf, bottom/right #0a0a0a
/// inner: top/left #ffffff, bottom/right #808080
pub fn draw_window_bevel(ui: &Ui, rect: Rect) {
    let r = px_rect(rect);
    draw_1px_frame(ui, r, WIN_LIGHT, WIN_DEEP);
    draw_1px_frame(ui, r.shrink(1.0), WIN_WHITE, WIN_DARK);
}

/// Exact 98.css 2px 3D chisel bevel for buttons/popups (raised) and inputs/viewports (sunken)
pub fn draw_bevel(ui: &Ui, rect: Rect, sunken: bool) {
    let r = px_rect(rect);
    if sunken {
        // 98.css sunken: outer #808080 / #ffffff, inner #0a0a0a / #dfdfdf
        draw_1px_frame(ui, r, WIN_DARK, WIN_WHITE);
        draw_1px_frame(ui, r.shrink(1.0), WIN_DEEP, WIN_LIGHT);
    } else {
        // 98.css raised button: outer #ffffff / #0a0a0a, inner #dfdfdf / #808080
        draw_1px_frame(ui, r, WIN_WHITE, WIN_DEEP);
        draw_1px_frame(ui, r.shrink(1.0), WIN_LIGHT, WIN_DARK);
    }
}

/// Classic 1px sunken border (used for status bar fields)
pub fn draw_thin_sunken(ui: &Ui, rect: Rect) {
    draw_1px_frame(ui, rect, WIN_DARK, WIN_WHITE);
}

/// Classic 2px horizontal etched groove (used below menu bar)
pub fn draw_etched_groove(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let r = px_rect(rect);
        let p = ui.painter();
        p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.max.x, r.min.y + 1.0)), CornerRadius::ZERO, WIN_DARK);
        p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.min.y + 1.0), Pos2::new(r.max.x, r.min.y + 2.0)), CornerRadius::ZERO, WIN_WHITE);
    }
}

pub fn draw_gradient_bar(ui: &Ui, rect: Rect, left_col: Color32, right_col: Color32) {
    let r = px_rect(rect);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(r.left_top(), left_col);
    mesh.colored_vertex(r.right_top(), right_col);
    mesh.colored_vertex(r.right_bottom(), right_col);
    mesh.colored_vertex(r.left_bottom(), left_col);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

#[derive(Clone, Copy)]
enum TitleBtnGlyph {
    Minimize,
    Maximize,
    Close,
}

/// Authentic Windows 98 Main Window Title Bar (compact 20px, pixel-art icon, project path only, 16x14 pixel buttons)
pub fn render_main_titlebar(ui: &mut Ui, ctx: &Context, title: &str) {
    let focused = ctx.input(|i| i.focused);
    let (left_col, right_col) = if focused {
        (WIN_NAVY, WIN_NAVY_END)
    } else {
        (WIN_INACTIVE, WIN_INACTIVE_END)
    };

    let title_h = 20.0;
    let (tb_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), title_h), Sense::hover());
    let tb_rect = px_rect(tb_rect);
    draw_gradient_bar(ui, tb_rect, left_col, right_col);

    // Drag region (left of the 3 window buttons)
    let drag_rect = Rect::from_min_max(tb_rect.min, Pos2::new(tb_rect.max.x - 58.0, tb_rect.max.y));
    let drag_resp = ui.interact(drag_rect, Id::new("main_titlebar_drag"), Sense::click_and_drag());
    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag_resp.double_clicked() {
        let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }

    // 16x16 retro 90s pixel-art icon (rectangle containing a circle)
    let icon_pos = Pos2::new(tb_rect.min.x + 3.0, tb_rect.min.y + 2.0);
    crate::icon::paint_pixel_icon(ui, icon_pos, 1.0);

    // Crisp white title text (project path only)
    if !title.is_empty() {
        let text_col = if focused { WIN_WHITE } else { WIN_LIGHT };
        let title_galley = ui.painter().layout_no_wrap(
            title.to_string(),
            egui::FontId::proportional(12.5),
            text_col,
        );
        let text_pos = Pos2::new(
            (icon_pos.x + 20.0).round(),
            (tb_rect.center().y - title_galley.size().y * 0.5).round(),
        );
        ui.painter().galley(text_pos, title_galley, text_col);
    }

    // Classic 98.css 16x14 [_] [□] [×] buttons with 2px gap between min/max and 4px before close
    let btn_size = Vec2::new(16.0, 14.0);
    let y = tb_rect.min.y + 3.0;
    let close_rect = Rect::from_min_size(Pos2::new(tb_rect.max.x - 18.0, y), btn_size);
    let max_rect = Rect::from_min_size(Pos2::new(close_rect.min.x - 18.0, y), btn_size);
    let min_rect = Rect::from_min_size(Pos2::new(max_rect.min.x - 17.0, y), btn_size);

    if titlebar_ctrl_btn(ui, min_rect, "win_min_btn", TitleBtnGlyph::Minimize).clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }
    if titlebar_ctrl_btn(ui, max_rect, "win_max_btn", TitleBtnGlyph::Maximize).clicked() {
        let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }
    if titlebar_ctrl_btn(ui, close_rect, "win_close_btn", TitleBtnGlyph::Close).clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn titlebar_ctrl_btn(ui: &Ui, rect: Rect, id_str: &str, glyph: TitleBtnGlyph) -> Response {
    let r = px_rect(rect);
    let resp = ui.interact(r, Id::new(id_str), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::ZERO, WIN_BG);
    draw_bevel(ui, r, pressed);

    let ox = if pressed { 1.0 } else { 0.0 };
    let oy = if pressed { 1.0 } else { 0.0 };
    let px = |x: f32, y: f32, w: f32, h: f32| {
        p.rect_filled(
            Rect::from_min_size(Pos2::new(r.min.x + x + ox, r.min.y + y + oy), Vec2::new(w, h)),
            CornerRadius::ZERO,
            WIN_BLACK,
        );
    };

    // Authentic pixel-exact Win98 titlebar glyphs (matching 98.css SVG bitmaps)
    match glyph {
        TitleBtnGlyph::Minimize => {
            px(4.0, 9.0, 6.0, 2.0);
        }
        TitleBtnGlyph::Maximize => {
            // 9x8 classic maximize window outline with 2px thick top bar
            px(3.0, 2.0, 9.0, 2.0);
            px(3.0, 4.0, 1.0, 6.0);
            px(11.0, 4.0, 1.0, 6.0);
            px(3.0, 10.0, 9.0, 1.0);
        }
        TitleBtnGlyph::Close => {
            // 8x7 crisp pixel cross (2px wide diagonal strokes)
            for i in 0..7 {
                let f = i as f32;
                px(4.0 + f, 3.0 + f, 2.0, 1.0);
                px(10.0 - f, 3.0 + f, 2.0, 1.0);
            }
        }
    }
    resp
}

/// Enables smooth resizing from all 8 edges/corners on our borderless Win98 native window
pub fn handle_window_resize(ctx: &Context) {
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if is_max {
        return;
    }
    let rect = ctx.screen_rect();
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let margin = 5.0;
    let left = pos.x <= rect.min.x + margin;
    let right = pos.x >= rect.max.x - margin;
    let top = pos.y <= rect.min.y + margin;
    let bottom = pos.y >= rect.max.y - margin;

    let dir = match (left, right, top, bottom) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (_, true, true, _) => Some(ResizeDirection::NorthEast),
        (true, _, _, true) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, _, _, _) => Some(ResizeDirection::West),
        (_, true, _, _) => Some(ResizeDirection::East),
        (_, _, true, _) => Some(ResizeDirection::North),
        (_, _, _, true) => Some(ResizeDirection::South),
        _ => None,
    };

    if let Some(d) = dir {
        let cursor = match d {
            ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
            ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
            ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
            ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
        };
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
        }
    }
}

pub fn sunken_panel(fill: Color32) -> Frame {
    Frame::NONE
        .fill(fill)
        .inner_margin(Margin::same(4))
}

pub fn sunken_box<R>(ui: &mut Ui, fill: Color32, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let resp = sunken_panel(fill).show(ui, add_contents);
    draw_bevel(ui, resp.response.rect, true);
    resp.inner
}

/// Classic Windows 98 3D raised button (exact 98.css: pure #c0c0c0 face, no hover tint, depresses on click)
pub fn button(ui: &mut Ui, label: impl Into<String>) -> Response {
    button_impl(ui, label.into(), false, false, true, None)
}

pub fn primary_button(ui: &mut Ui, label: impl Into<String>) -> Response {
    button_impl(ui, label.into(), true, false, true, None)
}

pub fn small_button(ui: &mut Ui, label: impl Into<String>) -> Response {
    button_impl(ui, label.into(), false, true, true, None)
}

pub fn small_button_enabled(ui: &mut Ui, enabled: bool, label: impl Into<String>) -> Response {
    button_impl(ui, label.into(), false, true, enabled, None)
}

pub fn button_enabled(ui: &mut Ui, enabled: bool, label: impl Into<String>, primary: bool) -> Response {
    button_impl(ui, label.into(), primary, false, enabled, None)
}

pub fn sized_button(ui: &mut Ui, enabled: bool, label: impl Into<String>, size: Vec2, primary: bool) -> Response {
    button_impl(ui, label.into(), primary, false, enabled, Some(size))
}

fn button_impl(
    ui: &mut Ui,
    label: String,
    primary: bool,
    small: bool,
    enabled: bool,
    fixed_size: Option<Vec2>,
) -> Response {
    let font = if small {
        egui::FontId::proportional(12.0)
    } else {
        egui::FontId::proportional(12.5)
    };
    let text_col = if enabled { WIN_BLACK } else { WIN_DARK };
    let galley = ui.painter().layout_no_wrap(label.clone(), font.clone(), text_col);
    let pad = if small { Vec2::new(6.0, 2.0) } else { Vec2::new(12.0, 4.0) };
    let desired = fixed_size.unwrap_or_else(|| {
        let s = galley.size() + pad * 2.0;
        Vec2::new(
            s.x.max(if small { 30.0 } else { 75.0 }),
            s.y.max(if small { 20.0 } else { 23.0 }),
        )
    });
    let (rect, resp) = ui.allocate_exact_size(desired, if enabled { Sense::click() } else { Sense::hover() });

    if ui.is_rect_visible(rect) {
        let r = px_rect(rect);
        let pressed = enabled && resp.is_pointer_button_down_on();
        ui.painter().rect_filled(r, CornerRadius::ZERO, WIN_BG);
        if primary && enabled {
            // Classic Win98 default button: 1px outer black ring + inner 3D bevel
            draw_1px_frame(ui, r, WIN_BLACK, WIN_BLACK);
            draw_bevel(ui, r.shrink(1.0), pressed);
        } else {
            draw_bevel(ui, r, pressed);
        }

        let offset = if pressed { Vec2::new(1.0, 1.0) } else { Vec2::ZERO };
        let text_pos = Pos2::new(
            (r.center().x - galley.size().x * 0.5 + offset.x).round(),
            (r.center().y - galley.size().y * 0.5 + offset.y).round(),
        );
        if !enabled {
            let shadow = ui.painter().layout_no_wrap(label, font, WIN_WHITE);
            ui.painter().galley(text_pos + Vec2::new(1.0, 1.0), shadow, WIN_WHITE);
        }
        ui.painter().galley(text_pos, galley, text_col);
    }
    resp
}

/// Classic Windows 98 Etched GroupBox (crisp 1px etched groove)
pub fn group_box<R>(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let inner_margin = Margin { left: 10, right: 10, top: 18, bottom: 9 };
    let resp = Frame::NONE
        .fill(WIN_BG)
        .inner_margin(inner_margin)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        });

    let outer = px_rect(resp.response.rect);
    let box_rect = Rect::from_min_max(Pos2::new(outer.min.x, outer.min.y + 7.0), outer.max);
    // Etched groove: outer white shifted (+1,+1), inner dark
    draw_1px_frame(ui, box_rect.translate(Vec2::new(1.0, 1.0)), WIN_WHITE, WIN_WHITE);
    draw_1px_frame(ui, box_rect, WIN_DARK, WIN_DARK);

    let painter = ui.painter();
    let galley = painter.layout_no_wrap(title.to_string(), egui::FontId::proportional(12.5), WIN_BLACK);
    let label_pos = Pos2::new(outer.min.x + 10.0, outer.min.y);
    let label_bg = Rect::from_min_size(label_pos - Vec2::new(3.0, 0.0), galley.size() + Vec2::new(6.0, 2.0));
    painter.rect_filled(label_bg, CornerRadius::ZERO, WIN_BG);
    painter.galley(label_pos, galley, WIN_BLACK);

    resp.inner
}

/// Authentic Windows 98 Property Sheet Tab Bar (classic chamfered top corners & raised active tab)
pub fn property_sheet_tabs<T: PartialEq + Copy>(ui: &mut Ui, tabs: &[(T, &str)], active: &mut T) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        for &(val, label) in tabs {
            let is_active = *active == val;
            let font = egui::FontId::proportional(12.5);
            let galley = ui.painter().layout_no_wrap(label.to_string(), font, WIN_BLACK);
            let h = if is_active { 24.0 } else { 21.0 };
            let w = (galley.size().x + 18.0).round();
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
            let r = px_rect(Rect::from_min_max(Pos2::new(rect.min.x, rect.max.y - h), rect.max));

            if ui.is_rect_visible(rect) {
                let p = ui.painter();
                // Fill body with 1px top-corner chamfer
                p.rect_filled(
                    Rect::from_min_max(Pos2::new(r.min.x, r.min.y + 2.0), r.max),
                    CornerRadius::ZERO,
                    WIN_BG,
                );
                p.rect_filled(
                    Rect::from_min_max(Pos2::new(r.min.x + 2.0, r.min.y), Pos2::new(r.max.x - 2.0, r.min.y + 2.0)),
                    CornerRadius::ZERO,
                    WIN_BG,
                );
                // Top white highlight (chamfered)
                p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x + 2.0, r.min.y), Pos2::new(r.max.x - 2.0, r.min.y + 1.0)), CornerRadius::ZERO, WIN_WHITE);
                p.rect_filled(Rect::from_min_size(Pos2::new(r.min.x + 1.0, r.min.y + 1.0), Vec2::splat(1.0)), CornerRadius::ZERO, WIN_WHITE);
                // Left white highlight
                p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.min.y + 2.0), Pos2::new(r.min.x + 1.0, r.max.y)), CornerRadius::ZERO, WIN_WHITE);
                // Inner light highlight
                p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x + 2.0, r.min.y + 1.0), Pos2::new(r.max.x - 2.0, r.min.y + 2.0)), CornerRadius::ZERO, WIN_LIGHT);
                // Right dark + black shadow (chamfered)
                p.rect_filled(Rect::from_min_size(Pos2::new(r.max.x - 2.0, r.min.y + 1.0), Vec2::splat(1.0)), CornerRadius::ZERO, WIN_DEEP);
                p.rect_filled(Rect::from_min_max(Pos2::new(r.max.x - 1.0, r.min.y + 2.0), Pos2::new(r.max.x, r.max.y)), CornerRadius::ZERO, WIN_DEEP);
                p.rect_filled(Rect::from_min_max(Pos2::new(r.max.x - 2.0, r.min.y + 2.0), Pos2::new(r.max.x - 1.0, r.max.y)), CornerRadius::ZERO, WIN_DARK);

                if !is_active {
                    p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.max.y - 1.0), r.max), CornerRadius::ZERO, WIN_WHITE);
                }

                let text_pos = Pos2::new(
                    (r.center().x - galley.size().x * 0.5).round(),
                    (r.center().y - galley.size().y * 0.5).round(),
                );
                p.galley(text_pos, galley, WIN_BLACK);
            }

            if resp.clicked() && !is_active {
                *active = val;
                changed = true;
            }
        }
    });
    changed
}

pub fn chat_bg_color(preset: &str) -> Color32 {
    match preset {
        "yellow" => Color32::from_rgb(250, 246, 232), // 淡黄
        "green" => Color32::from_rgb(238, 246, 238),  // 淡绿
        "blue" => Color32::from_rgb(238, 244, 250),   // 淡蓝
        "gray" => Color32::from_rgb(242, 242, 242),   // 淡灰
        _ => WIN_WHITE,                               // 纯白
    }
}

pub const CHAT_BG_PRESETS: &[(&str, &str)] = &[
    ("white", "纯白"),
    ("yellow", "淡黄"),
    ("green", "淡绿"),
    ("blue", "淡蓝"),
    ("gray", "淡灰"),
];

/// Crisp pixel-art 8x8 status indicator dot (avoids missing Unicode font glyphs)
pub fn paint_status_led(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 12.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter();
    let cx = rect.center().x.round() - 3.0;
    let cy = rect.center().y.round() - 3.0;
    // 6x6 octagon pixel dot
    p.rect_filled(Rect::from_min_size(Pos2::new(cx + 1.0, cy), Vec2::new(4.0, 6.0)), CornerRadius::ZERO, color);
    p.rect_filled(Rect::from_min_size(Pos2::new(cx, cy + 1.0), Vec2::new(6.0, 4.0)), CornerRadius::ZERO, color);
}

/// Authentic Windows 98 13x13 3D sunken checkbox with crisp pixel checkmark
pub fn checkbox(ui: &mut Ui, checked: &mut bool, label: impl Into<String>) -> Response {
    let label_str = label.into();
    let font = egui::FontId::proportional(12.5);
    let galley = if label_str.is_empty() {
        None
    } else {
        Some(ui.painter().layout_no_wrap(label_str, font, WIN_BLACK))
    };
    let box_sz = 13.0;
    let total_w = if let Some(ref g) = galley {
        box_sz + 5.0 + g.size().x
    } else {
        box_sz
    };
    let total_h = galley.as_ref().map(|g| g.size().y.max(box_sz)).unwrap_or(box_sz);
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let box_rect = px_rect(Rect::from_min_size(
            Pos2::new(rect.min.x, rect.center().y - box_sz * 0.5),
            Vec2::splat(box_sz),
        ));
        let p = ui.painter();
        let bg = if resp.is_pointer_button_down_on() { WIN_BG } else { WIN_WHITE };
        p.rect_filled(box_rect, CornerRadius::ZERO, bg);
        draw_bevel(ui, box_rect, true);

        if *checked {
            // Classic 7x7 pixel checkmark inside 13x13 box
            let ox = box_rect.min.x + 3.0;
            let oy = box_rect.min.y + 3.0;
            let px = |x: f32, y: f32| {
                p.rect_filled(Rect::from_min_size(Pos2::new(ox + x, oy + y), Vec2::splat(1.0)), CornerRadius::ZERO, WIN_BLACK);
            };
            // Left stroke going down-right
            px(0.0, 2.0); px(0.0, 3.0); px(0.0, 4.0);
            px(1.0, 3.0); px(1.0, 4.0); px(1.0, 5.0);
            px(2.0, 4.0); px(2.0, 5.0); px(2.0, 6.0);
            // Right stroke going up-right
            px(3.0, 3.0); px(3.0, 4.0); px(3.0, 5.0);
            px(4.0, 2.0); px(4.0, 3.0); px(4.0, 4.0);
            px(5.0, 1.0); px(5.0, 2.0); px(5.0, 3.0);
            px(6.0, 0.0); px(6.0, 1.0); px(6.0, 2.0);
        }

        if let Some(g) = galley {
            let text_pos = Pos2::new(
                (box_rect.max.x + 5.0).round(),
                (rect.center().y - g.size().y * 0.5).round(),
            );
            p.galley(text_pos, g, WIN_BLACK);
        }
    }
    resp
}

/// Authentic Windows 98 ComboBox (2px sunken white box + 16px 3D raised pixel arrow button + 1px bordered popup)
pub fn combo_box(
    ui: &mut Ui,
    id_str: &str,
    selected_value: &mut String,
    options: &[(&str, &str)],
    width: f32,
) -> bool {
    let mut changed = false;
    let id = Id::new(("win98_combo", id_str));
    let open_id = Id::new(("win98_combo_open", id_str));
    let mut is_open: bool = ui.ctx().data(|d| d.get_temp(open_id).unwrap_or(false));

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 21.0), Sense::click());
    let r = px_rect(rect);

    if resp.clicked() {
        is_open = !is_open;
    }

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::ZERO, WIN_WHITE);
        draw_bevel(ui, r, true);

        // Right-side 16x17 3D raised arrow button
        let btn_rect = Rect::from_min_max(
            Pos2::new(r.max.x - 18.0, r.min.y + 2.0),
            Pos2::new(r.max.x - 2.0, r.max.y - 2.0),
        );
        let pressed = resp.is_pointer_button_down_on();
        p.rect_filled(btn_rect, CornerRadius::ZERO, WIN_BG);
        draw_bevel(ui, btn_rect, pressed);

        // Crisp 7x4 pixel downward triangle
        let ax = btn_rect.center().x.round() - 3.0 + if pressed { 1.0 } else { 0.0 };
        let ay = btn_rect.center().y.round() - 1.0 + if pressed { 1.0 } else { 0.0 };
        p.rect_filled(Rect::from_min_size(Pos2::new(ax, ay), Vec2::new(7.0, 1.0)), CornerRadius::ZERO, WIN_BLACK);
        p.rect_filled(Rect::from_min_size(Pos2::new(ax + 1.0, ay + 1.0), Vec2::new(5.0, 1.0)), CornerRadius::ZERO, WIN_BLACK);
        p.rect_filled(Rect::from_min_size(Pos2::new(ax + 2.0, ay + 2.0), Vec2::new(3.0, 1.0)), CornerRadius::ZERO, WIN_BLACK);
        p.rect_filled(Rect::from_min_size(Pos2::new(ax + 3.0, ay + 3.0), Vec2::new(1.0, 1.0)), CornerRadius::ZERO, WIN_BLACK);

        // Selected label clipped to left area
        let label = options
            .iter()
            .find(|(k, _)| *k == selected_value.as_str())
            .map(|(_, v)| *v)
            .unwrap_or(selected_value.as_str());
        let g = p.layout_no_wrap(label.to_string(), egui::FontId::proportional(12.5), WIN_BLACK);
        let clip = Rect::from_min_max(Pos2::new(r.min.x + 3.0, r.min.y + 2.0), Pos2::new(btn_rect.min.x - 2.0, r.max.y - 2.0));
        p.with_clip_rect(clip).galley(
            Pos2::new((r.min.x + 5.0).round(), (r.center().y - g.size().y * 0.5).round()),
            g,
            WIN_BLACK,
        );
    }

    if is_open {
        let popup_pos = Pos2::new(r.min.x, r.max.y);
        let mut close_popup = false;
        let area_resp = egui::Area::new(id)
            .fixed_pos(popup_pos)
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                let frame_resp = Frame::NONE
                    .fill(WIN_WHITE)
                    .inner_margin(Margin::same(1))
                    .show(ui, |ui| {
                        ui.set_min_width(width - 2.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for &(k, v) in options {
                            let is_sel = selected_value.as_str() == k;
                            let (item_rect, item_resp) = ui.allocate_exact_size(Vec2::new(width - 2.0, 20.0), Sense::click());
                            let ir = px_rect(item_rect);
                            let active = item_resp.hovered() || is_sel;
                            let p = ui.painter();
                            if active {
                                p.rect_filled(ir, CornerRadius::ZERO, WIN_NAVY);
                            }
                            let col = if active { WIN_WHITE } else { WIN_BLACK };
                            let g = p.layout_no_wrap(v.to_string(), egui::FontId::proportional(12.5), col);
                            p.galley(
                                Pos2::new((ir.min.x + 5.0).round(), (ir.center().y - g.size().y * 0.5).round()),
                                g,
                                col,
                            );
                            if item_resp.clicked() {
                                if selected_value.as_str() != k {
                                    *selected_value = k.to_string();
                                    changed = true;
                                }
                                close_popup = true;
                            }
                        }
                    });
                draw_1px_frame(ui, frame_resp.response.rect, WIN_BLACK, WIN_BLACK);
            });

        if close_popup || ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
            is_open = false;
        } else if ui.ctx().input(|i| i.pointer.primary_pressed()) && !resp.clicked() {
            if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                if !r.contains(pos) && !area_resp.response.rect.contains(pos) {
                    is_open = false;
                }
            }
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(open_id, is_open));
    changed
}

/// Authentic Windows 98 Modal Dialog with Navy Gradient Titlebar & 98.css 3D Outer Frame
pub fn dialog_window(
    ctx: &Context,
    id_str: &str,
    title: &str,
    open: &mut bool,
    default_size: Vec2,
    min_size: Vec2,
    resizable: bool,
    add_body: impl FnOnce(&mut Ui, &mut bool),
) {
    if !*open {
        return;
    }
    let mut keep_open = *open;

    egui::Window::new(title)
        .id(Id::new(id_str))
        .title_bar(false)
        .collapsible(false)
        .resizable(resizable)
        .movable(true)
        .default_size(default_size)
        .min_size(min_size)
        .frame(Frame::NONE.fill(WIN_BG).inner_margin(Margin::same(3)))
        .show(ctx, |ui| {
            ui.set_min_size(ui.available_size());

            let title_h = 20.0;
            let (tb_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), title_h), Sense::hover());
            let tb_rect = px_rect(tb_rect);
            draw_gradient_bar(ui, tb_rect, WIN_NAVY, WIN_NAVY_END);

            let title_galley = ui.painter().layout_no_wrap(
                title.to_string(),
                egui::FontId::proportional(12.5),
                WIN_WHITE,
            );
            ui.painter().galley(
                Pos2::new((tb_rect.min.x + 6.0).round(), (tb_rect.center().y - title_galley.size().y * 0.5).round()),
                title_galley,
                WIN_WHITE,
            );

            let close_rect = Rect::from_min_size(
                Pos2::new(tb_rect.max.x - 18.0, tb_rect.min.y + 3.0),
                Vec2::new(16.0, 14.0),
            );
            if titlebar_ctrl_btn(ui, close_rect, &format!("{id_str}_close_btn"), TitleBtnGlyph::Close).clicked() {
                keep_open = false;
            }

            Frame::NONE
                .fill(WIN_BG)
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    add_body(ui, &mut keep_open);
                });

            let full_rect = ui.min_rect().union(ui.max_rect()).expand(3.0);
            draw_window_bevel(ui, full_rect);
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        keep_open = false;
    }
    *open = keep_open;
}

pub fn status_pane(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) -> Response {
    let resp = Frame::NONE
        .fill(WIN_BG)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, add_contents)
        .response;
    draw_thin_sunken(ui, resp.rect);
    resp
}

/// Iconic Windows 98 bottom-right diagonal 3-line resize grip
pub fn draw_resize_grip(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(13.0, 15.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let r = px_rect(rect);
    let p = ui.painter();
    for line in 0..3 {
        let span = 3 + line * 4;
        for step in 0..span {
            let x = r.max.x - 2.0 - step as f32;
            let y = r.max.y - 2.0 - (span - 1 - step) as f32;
            if x >= r.min.x && y >= r.min.y {
                p.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::splat(1.0)), CornerRadius::ZERO, WIN_DARK);
                p.rect_filled(Rect::from_min_size(Pos2::new(x + 1.0, y + 1.0), Vec2::splat(1.0)), CornerRadius::ZERO, WIN_WHITE);
            }
        }
    }
}

pub fn info_banner(ui: &mut Ui, text: &str) {
    let resp = Frame::NONE
        .fill(WIN_YELLOW)
        .inner_margin(Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).size(12.5).color(WIN_BLACK));
        });
    draw_thin_sunken(ui, resp.response.rect);
}

/// Classic Windows 98 Menu Bar & Dropdowns (zero rounded corners, no drop shadow, 3D bevel, navy hover)
pub struct Win98Menu<'a> {
    pub open_menu: &'a mut Option<String>,
    pub any_clicked: bool,
}

impl<'a> Win98Menu<'a> {
    pub fn show(ui: &mut Ui, open_menu: &'a mut Option<String>, add_menus: impl FnOnce(&mut Ui, &mut Win98Menu<'a>)) {
        let mut state = Win98Menu {
            open_menu,
            any_clicked: false,
        };
        let bar_resp = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            add_menus(ui, &mut state);
        });

        if state.open_menu.is_some() {
            if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                *state.open_menu = None;
            } else if ui.ctx().input(|i| i.pointer.primary_pressed()) {
                if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                    if !bar_resp.response.rect.contains(pos) && !state.any_clicked {
                        let popup_rect: Option<Rect> = ui.ctx().data(|d| d.get_temp(Id::new("win98_active_popup_rect")));
                        let in_popup = popup_rect.map(|r| r.contains(pos)).unwrap_or(false);
                        if !in_popup {
                            *state.open_menu = None;
                        }
                    }
                }
            }
        }
    }

    pub fn menu(&mut self, ui: &mut Ui, id: &str, label: &str, add_items: impl FnOnce(&mut Ui, &mut bool)) {
        let is_open = self.open_menu.as_deref() == Some(id);
        let font = egui::FontId::proportional(12.5);
        let text_col = if is_open { WIN_WHITE } else { WIN_BLACK };
        let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_col);
        let desired = Vec2::new((galley.size().x + 12.0).round(), 19.0);
        let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

        if ui.is_rect_visible(rect) {
            let r = px_rect(rect);
            let p = ui.painter();
            if is_open {
                p.rect_filled(r, CornerRadius::ZERO, WIN_NAVY);
            } else if resp.hovered() {
                p.rect_filled(r, CornerRadius::ZERO, WIN_BG);
                draw_1px_frame(ui, r, WIN_WHITE, WIN_DARK);
            }
            let text_pos = Pos2::new(
                (r.center().x - galley.size().x * 0.5).round(),
                (r.center().y - galley.size().y * 0.5).round(),
            );
            p.galley(text_pos, galley, text_col);
        }

        if resp.clicked() {
            if is_open {
                *self.open_menu = None;
            } else {
                *self.open_menu = Some(id.to_string());
            }
        } else if resp.hovered() && self.open_menu.is_some() && !is_open {
            *self.open_menu = Some(id.to_string());
        }

        if self.open_menu.as_deref() == Some(id) {
            let popup_pos = Pos2::new(rect.min.x.round(), rect.max.y.round());
            let mut close_now = false;
            let area_resp = egui::Area::new(Id::new(("win98_menu_popup", id)))
                .fixed_pos(popup_pos)
                .order(egui::Order::Foreground)
                .show(ui.ctx(), |ui| {
                    let frame_resp = Frame::NONE
                        .fill(WIN_BG)
                        .inner_margin(Margin::same(3))
                        .show(ui, |ui| {
                            ui.set_min_width(185.0);
                            ui.set_max_width(320.0);
                            ui.spacing_mut().item_spacing.y = 1.0;
                            add_items(ui, &mut close_now);
                        });
                    draw_window_bevel(ui, frame_resp.response.rect);
                });
            ui.ctx().data_mut(|d| d.insert_temp(Id::new("win98_active_popup_rect"), area_resp.response.rect));
            if close_now {
                *self.open_menu = None;
                self.any_clicked = true;
            }
        }
    }
}

pub fn menu_item(ui: &mut Ui, label: &str, enabled: bool) -> bool {
    let font = egui::FontId::proportional(12.5);
    let galley_measure = ui.painter().layout_no_wrap(label.to_string(), font.clone(), WIN_BLACK);
    let width = ui.available_width().max(galley_measure.size().x + 22.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 20.0), if enabled { Sense::click() } else { Sense::hover() });

    if ui.is_rect_visible(rect) {
        let r = px_rect(rect);
        let hovered = enabled && resp.hovered();
        let p = ui.painter();
        if hovered {
            p.rect_filled(r, CornerRadius::ZERO, WIN_NAVY);
        }
        let text_col = if !enabled {
            WIN_DARK
        } else if hovered {
            WIN_WHITE
        } else {
            WIN_BLACK
        };
        let galley = p.layout_no_wrap(label.to_string(), font.clone(), text_col);
        let text_pos = Pos2::new((r.min.x + 10.0).round(), (r.center().y - galley.size().y * 0.5).round());
        if !enabled {
            let shadow = p.layout_no_wrap(label.to_string(), font, WIN_WHITE);
            p.galley(text_pos + Vec2::new(1.0, 1.0), shadow, WIN_WHITE);
        }
        p.galley(text_pos, galley, text_col);
    }

    enabled && resp.clicked()
}

pub fn menu_separator(ui: &mut Ui) {
    let width = ui.available_width().max(160.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
    if ui.is_rect_visible(rect) {
        let r = px_rect(rect);
        let y = r.center().y.round();
        let p = ui.painter();
        p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x + 2.0, y), Pos2::new(r.max.x - 2.0, y + 1.0)), CornerRadius::ZERO, WIN_DARK);
        p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x + 2.0, y + 1.0), Pos2::new(r.max.x - 2.0, y + 2.0)), CornerRadius::ZERO, WIN_WHITE);
    }
}

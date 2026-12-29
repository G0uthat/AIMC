use egui::{
    Color32, CornerRadius, FontFamily, FontId, Frame, Margin, RichText, Stroke, TextStyle, Vec2,
};

pub const BG: Color32 = Color32::from_rgb(14, 17, 15);
pub const SURFACE: Color32 = Color32::from_rgb(22, 26, 23);
pub const ELEVATED: Color32 = Color32::from_rgb(31, 37, 32);
pub const BORDER: Color32 = Color32::from_rgb(42, 50, 44);
pub const TEXT: Color32 = Color32::from_rgb(236, 241, 237);
pub const MUTED: Color32 = Color32::from_rgb(152, 164, 155);
pub const ACCENT: Color32 = Color32::from_rgb(47, 191, 113);
pub const ERROR: Color32 = Color32::from_rgb(229, 96, 94);
pub const GAP: f32 = 8.0;
pub const PADDING: i8 = 16;
pub const SIDEBAR: f32 = 220.0;
pub const SIDEBAR_COLLAPSED: f32 = 64.0;
pub const BOTTOM: f32 = 64.0;
pub const BREAKPOINT: f32 = 900.0;
pub const RADIUS: u8 = 8;
pub const TRANSITION_SECONDS: f32 = 0.12;

pub fn apply(ctx: &egui::Context, system_font: Option<Vec<u8>>) {
    if let Some(bytes) = system_font {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("Segoe UI".into(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "Segoe UI".into());
        ctx.set_fonts(fonts);
    }
    let mut style = (*ctx.style()).clone();
    style.animation_time = TRANSITION_SECONDS;
    style.spacing.item_spacing = Vec2::splat(GAP);
    style.spacing.button_padding = Vec2::new(16.0, 8.0);
    style.spacing.interact_size.y = 32.0;
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(24.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(14.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(12.0));
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = BG;
    visuals.faint_bg_color = ELEVATED;
    visuals.error_fg_color = ERROR;
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0, BG);
    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = ELEVATED;
        widget.weak_bg_fill = ELEVATED;
        widget.bg_stroke = Stroke::new(1.0, BORDER);
        widget.fg_stroke = Stroke::new(1.0, TEXT);
        widget.corner_radius = CornerRadius::same(RADIUS);
        widget.expansion = 0.0;
    }
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, MUTED);
    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn panel() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(RADIUS)
        .inner_margin(Margin::same(PADDING))
}

pub fn primary(label: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(label).color(BG).strong())
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS)
}

pub fn secondary(text: &str) -> RichText {
    RichText::new(text).color(MUTED)
}

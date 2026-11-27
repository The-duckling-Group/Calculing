use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin,
    RichText, Stroke, Style, TextStyle, Visuals,
};
use std::sync::Arc;

/// Professional GeoGebra/Desmos-inspired curve color palette (high contrast on both dark & light canvases)
pub const PLOT_PALETTE: [Color32; 8] = [
    Color32::from_rgb(59, 130, 246),  // Cobalt Blue
    Color32::from_rgb(16, 185, 129),  // Emerald Green
    Color32::from_rgb(239, 68, 68),   // Crimson Red
    Color32::from_rgb(245, 158, 11),  // Warm Amber
    Color32::from_rgb(14, 165, 233),  // Cyan Sky
    Color32::from_rgb(249, 115, 22),  // Deep Orange
    Color32::from_rgb(20, 184, 166),  // Teal
    Color32::from_rgb(236, 72, 153),  // Rose Magenta
];

pub fn accent_primary(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(56, 189, 248) // Clean Studio Sky-Blue
    } else {
        Color32::from_rgb(37, 99, 235) // GeoGebra Cobalt Blue
    }
}

pub fn accent_fill(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(37, 99, 235)
    } else {
        Color32::from_rgb(37, 99, 235)
    }
}

pub fn text_primary(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(235, 239, 245)
    } else {
        Color32::from_rgb(23, 31, 46)
    }
}

pub fn text_muted(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(140, 150, 168)
    } else {
        Color32::from_rgb(100, 112, 132)
    }
}

pub fn border_hairline(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(43, 49, 62)
    } else {
        Color32::from_rgb(218, 224, 234)
    }
}

pub fn install_embedded_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    let sans_bytes = include_bytes!("../../../assets/fonts/DejaVuSans.ttf");
    let mono_bytes = include_bytes!("../../../assets/fonts/DejaVuSansMono.ttf");

    fonts.font_data.insert(
        "dejavu_sans".into(),
        Arc::new(FontData::from_static(sans_bytes)),
    );
    fonts.font_data.insert(
        "dejavu_mono".into(),
        Arc::new(FontData::from_static(mono_bytes)),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "dejavu_sans".into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "dejavu_mono".into());

    ctx.set_fonts(fonts);
}

pub fn apply_duckling_theme(ctx: &Context, dark_mode: bool) {
    let mut style: Style = (*ctx.global_style()).clone();

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(16.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.5, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );

    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.5);
    style.spacing.window_margin = Margin::same(12);

    let mut visuals = if dark_mode {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    let acc = accent_primary(dark_mode);
    let border = border_hairline(dark_mode);
    let fg = text_primary(dark_mode);

    if dark_mode {
        let bg_canvas = Color32::from_rgb(18, 20, 26);
        let bg_panel = Color32::from_rgb(24, 27, 35);
        let bg_widget = Color32::from_rgb(31, 35, 45);
        let bg_hover = Color32::from_rgb(40, 46, 59);

        visuals.panel_fill = bg_panel;
        visuals.window_fill = bg_panel;
        visuals.extreme_bg_color = bg_canvas;
        visuals.faint_bg_color = bg_widget;
        visuals.code_bg_color = Color32::from_rgb(15, 17, 23);
        visuals.override_text_color = Some(fg);

        visuals.widgets.noninteractive.bg_fill = bg_widget;
        visuals.widgets.noninteractive.weak_bg_fill = bg_widget;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, fg);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

        visuals.widgets.inactive.bg_fill = bg_widget;
        visuals.widgets.inactive.weak_bg_fill = bg_widget;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, fg);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

        visuals.widgets.hovered.bg_fill = bg_hover;
        visuals.widgets.hovered.weak_bg_fill = bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, acc);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, Color32::WHITE);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

        visuals.widgets.active.bg_fill = Color32::from_rgb(30, 58, 95);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(30, 58, 95);
        visuals.widgets.active.bg_stroke = Stroke::new(1.2, acc);
        visuals.widgets.active.fg_stroke = Stroke::new(1.3, Color32::WHITE);
        visuals.widgets.active.corner_radius = CornerRadius::same(6);

        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(59, 130, 246, 55);
        visuals.selection.stroke = Stroke::new(1.2, acc);
    } else {
        let bg_canvas = Color32::from_rgb(255, 255, 255);
        let bg_panel = Color32::from_rgb(246, 248, 251);
        let bg_widget = Color32::from_rgb(255, 255, 255);
        let bg_hover = Color32::from_rgb(238, 242, 249);

        visuals.panel_fill = bg_panel;
        visuals.window_fill = bg_widget;
        visuals.extreme_bg_color = bg_canvas;
        visuals.faint_bg_color = Color32::from_rgb(239, 243, 248);
        visuals.override_text_color = Some(fg);

        visuals.widgets.noninteractive.bg_fill = bg_widget;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

        visuals.widgets.inactive.bg_fill = bg_widget;
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(238, 242, 248);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

        visuals.widgets.hovered.bg_fill = bg_hover;
        visuals.widgets.hovered.weak_bg_fill = bg_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.1, acc);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

        visuals.widgets.active.corner_radius = CornerRadius::same(6);
        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(37, 99, 235, 36);
        visuals.selection.stroke = Stroke::new(1.2, acc);
    }

    style.visuals = visuals;
    ctx.set_global_style(style);
}

pub fn card_frame(dark_mode: bool) -> Frame {
    let fill = if dark_mode {
        Color32::from_rgb(29, 33, 43)
    } else {
        Color32::from_rgb(255, 255, 255)
    };
    Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::same(10))
}

pub fn algebra_row_frame(dark_mode: bool, active: bool, accent: Color32) -> Frame {
    let fill = if dark_mode {
        if active {
            Color32::from_rgb(31, 36, 48)
        } else {
            Color32::from_rgb(26, 30, 39)
        }
    } else if active {
        Color32::from_rgb(255, 255, 255)
    } else {
        Color32::from_rgb(252, 253, 255)
    };
    let stroke = if active {
        Stroke::new(1.2, accent)
    } else {
        Stroke::new(1.0, border_hairline(dark_mode))
    };
    Frame::NONE
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(8, 7))
}

pub fn section_heading(text: &str, dark_mode: bool) -> RichText {
    RichText::new(text)
        .strong()
        .size(12.0)
        .color(text_muted(dark_mode))
}

use egui::{Color32, Context, CornerRadius, FontFamily, FontId, Margin, Stroke, Style, TextStyle, Visuals};

/// Curated plot palette (no purple-on-dark cliché — warm Duckling Gold, Teal, Coral, Sky, Emerald, Amber-Orange, Rose, Mint)
pub const PLOT_PALETTE: [Color32; 8] = [
    Color32::from_rgb(245, 183, 49),  // Duckling Gold
    Color32::from_rgb(45, 212, 191),  // Precision Teal
    Color32::from_rgb(251, 113, 133), // Coral Red
    Color32::from_rgb(56, 189, 248),  // Sky Cyan
    Color32::from_rgb(74, 222, 128),  // Signal Green
    Color32::from_rgb(251, 146, 60),  // Warm Tangerine
    Color32::from_rgb(234, 210, 115), // Champagne Amber
    Color32::from_rgb(148, 226, 213), // Soft Aqua
];

pub const ACCENT_GOLD: Color32 = Color32::from_rgb(245, 183, 49);
pub const ACCENT_TEAL: Color32 = Color32::from_rgb(45, 212, 191);
pub const ACCENT_SKY: Color32 = Color32::from_rgb(56, 189, 248);
pub const ACCENT_CORAL: Color32 = Color32::from_rgb(244, 93, 108);

pub fn apply_duckling_theme(ctx: &Context, dark_mode: bool) {
    let mut style: Style = (*ctx.global_style()).clone();

    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(18.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.5, FontFamily::Monospace),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );

    style.spacing.item_spacing = egui::vec2(7.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.window_margin = Margin::same(12);

    let mut visuals = if dark_mode {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    if dark_mode {
        // DucklingOS 1 Obsidian Dark Aesthetic
        let bg_deep = Color32::from_rgb(13, 16, 23);
        let panel_surface = Color32::from_rgb(19, 23, 32);
        let card_surface = Color32::from_rgb(26, 31, 44);
        let hover_surface = Color32::from_rgb(35, 42, 58);
        let border_subtle = Color32::from_rgb(44, 52, 70);
        let text_primary = Color32::from_rgb(232, 237, 245);

        visuals.panel_fill = panel_surface;
        visuals.window_fill = panel_surface;
        visuals.extreme_bg_color = bg_deep;
        visuals.faint_bg_color = card_surface;
        visuals.code_bg_color = Color32::from_rgb(15, 19, 27);
        visuals.override_text_color = Some(text_primary);

        visuals.widgets.noninteractive.bg_fill = card_surface;
        visuals.widgets.noninteractive.weak_bg_fill = card_surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border_subtle);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text_primary);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(7);

        visuals.widgets.inactive.bg_fill = card_surface;
        visuals.widgets.inactive.weak_bg_fill = card_surface;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border_subtle);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, text_primary);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

        visuals.widgets.hovered.bg_fill = hover_surface;
        visuals.widgets.hovered.weak_bg_fill = hover_surface;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_GOLD);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, Color32::WHITE);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

        visuals.widgets.active.bg_fill = Color32::from_rgb(56, 47, 26);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(56, 47, 26);
        visuals.widgets.active.bg_stroke = Stroke::new(1.4, ACCENT_GOLD);
        visuals.widgets.active.fg_stroke = Stroke::new(1.4, ACCENT_GOLD);
        visuals.widgets.active.corner_radius = CornerRadius::same(7);

        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(245, 183, 49, 48);
        visuals.selection.stroke = Stroke::new(1.3, ACCENT_GOLD);
    } else {
        // Crisp Paper Light Aesthetic
        let bg_deep = Color32::from_rgb(255, 255, 255);
        let panel_surface = Color32::from_rgb(245, 247, 250);
        let card_surface = Color32::from_rgb(255, 255, 255);
        let border_subtle = Color32::from_rgb(214, 220, 230);
        let text_primary = Color32::from_rgb(20, 28, 42);
        let teal_strong = Color32::from_rgb(13, 148, 136);

        visuals.panel_fill = panel_surface;
        visuals.window_fill = card_surface;
        visuals.extreme_bg_color = bg_deep;
        visuals.faint_bg_color = Color32::from_rgb(238, 242, 247);
        visuals.override_text_color = Some(text_primary);

        visuals.widgets.noninteractive.bg_fill = card_surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border_subtle);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(7);

        visuals.widgets.inactive.bg_fill = card_surface;
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(237, 241, 247);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border_subtle);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2, teal_strong);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

        visuals.widgets.active.corner_radius = CornerRadius::same(7);
        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(13, 148, 136, 38);
        visuals.selection.stroke = Stroke::new(1.3, teal_strong);
    }

    style.visuals = visuals;
    ctx.set_global_style(style);
}

pub fn card_frame(dark_mode: bool) -> egui::Frame {
    let fill = if dark_mode {
        Color32::from_rgb(24, 29, 41)
    } else {
        Color32::from_rgb(255, 255, 255)
    };
    let border = if dark_mode {
        Color32::from_rgb(42, 50, 68)
    } else {
        Color32::from_rgb(216, 222, 233)
    };
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::same(10))
}

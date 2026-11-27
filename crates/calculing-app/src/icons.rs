use crate::theme::{accent_primary, text_muted, text_primary};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavIcon {
    Calculator,
    Graph2D,
    Space3D,
    Cas,
    VectorsMatrix,
    Stats,
    Keyboard,
}

pub fn paint_nav_icon(painter: &Painter, rect: Rect, icon: NavIcon, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.42;
    let st = Stroke::new(1.5, color);

    match icon {
        NavIcon::Calculator => {
            let b = Rect::from_center_size(c, Vec2::new(r * 1.65, r * 1.95));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            let disp_y = b.top() + b.height() * 0.34;
            painter.line_segment([Pos2::new(b.left() + 2.0, disp_y), Pos2::new(b.right() - 2.0, disp_y)], st);
            for gx in [-0.24, 0.24] {
                for gy in [0.56, 0.78] {
                    painter.circle_filled(
                        Pos2::new(c.x + b.width() * gx, b.top() + b.height() * gy),
                        1.1,
                        color,
                    );
                }
            }
        }
        NavIcon::Graph2D => {
            let left = c.x - r;
            let right = c.x + r;
            let top = c.y - r;
            let bot = c.y + r;
            painter.line_segment(
                [Pos2::new(left, bot - 2.0), Pos2::new(right, bot - 2.0)],
                Stroke::new(1.2, color.gamma_multiply(0.65)),
            );
            painter.line_segment(
                [Pos2::new(left + 2.0, top), Pos2::new(left + 2.0, bot)],
                Stroke::new(1.2, color.gamma_multiply(0.65)),
            );
            let mut pts = Vec::with_capacity(14);
            for i in 0..=12 {
                let u = (i as f32) / 12.0;
                let x = left + 2.0 + u * (2.0 * r - 2.0);
                let y = c.y - ((u * std::f32::consts::TAU).sin()) * (r * 0.65);
                pts.push(Pos2::new(x, y));
            }
            painter.add(egui::Shape::line(pts, st));
        }
        NavIcon::Space3D => {
            let top = Pos2::new(c.x, c.y - r);
            let bot = Pos2::new(c.x, c.y + r);
            let tl = Pos2::new(c.x - r * 0.88, c.y - r * 0.45);
            let tr = Pos2::new(c.x + r * 0.88, c.y - r * 0.45);
            let bl = Pos2::new(c.x - r * 0.88, c.y + r * 0.45);
            let br = Pos2::new(c.x + r * 0.88, c.y + r * 0.45);
            for (a, b) in [
                (top, tr),
                (tr, br),
                (br, bot),
                (bot, bl),
                (bl, tl),
                (tl, top),
                (tl, c),
                (tr, c),
                (bot, c),
            ] {
                painter.line_segment([a, b], st);
            }
        }
        NavIcon::Cas => {
            // Crisp integral sign ∫
            let pts = vec![
                Pos2::new(c.x + r * 0.35, c.y - r * 0.88),
                Pos2::new(c.x + r * 0.12, c.y - r * 0.95),
                Pos2::new(c.x, c.y - r * 0.55),
                Pos2::new(c.x, c.y + r * 0.55),
                Pos2::new(c.x - r * 0.12, c.y + r * 0.95),
                Pos2::new(c.x - r * 0.35, c.y + r * 0.88),
            ];
            painter.add(egui::Shape::line(pts, Stroke::new(1.7, color)));
        }
        NavIcon::VectorsMatrix => {
            let orig = Pos2::new(c.x - r * 0.75, c.y + r * 0.75);
            let tip1 = Pos2::new(c.x + r * 0.85, c.y - r * 0.65);
            let tip2 = Pos2::new(c.x - r * 0.65, c.y - r * 0.75);
            painter.line_segment([orig, tip1], st);
            painter.line_segment([orig, tip2], Stroke::new(1.2, color.gamma_multiply(0.75)));
            painter.line_segment([tip1, Pos2::new(tip1.x - 4.2, tip1.y + 0.8)], st);
            painter.line_segment([tip1, Pos2::new(tip1.x - 0.8, tip1.y + 4.2)], st);
        }
        NavIcon::Stats => {
            let bot = c.y + r * 0.85;
            let w = r * 0.42;
            for (k, h) in [(-0.72_f32, 0.75_f32), (0.0, 1.35), (0.72, 1.05)] {
                let x = c.x + k * r;
                let bar = Rect::from_min_max(
                    Pos2::new(x - w * 0.5, bot - h * r),
                    Pos2::new(x + w * 0.5, bot),
                );
                painter.rect_filled(bar, CornerRadius::same(1), color);
            }
        }
        NavIcon::Keyboard => {
            let b = Rect::from_center_size(c, Vec2::new(r * 2.05, r * 1.45));
            painter.rect_stroke(b, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            for gx in [-0.55, 0.0, 0.55] {
                painter.circle_filled(Pos2::new(c.x + gx * r, c.y - r * 0.22), 1.0, color);
            }
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.55, c.y + r * 0.28),
                    Pos2::new(c.x + r * 0.55, c.y + r * 0.28),
                ],
                st,
            );
        }
    }
}

/// Renders a sleek GeoGebra/Studio top navigation tab with a vector icon and active bottom indicator bar.
pub fn studio_tab_button(
    ui: &mut Ui,
    icon: NavIcon,
    label: &str,
    active: bool,
    dark_mode: bool,
) -> Response {
    let font = egui::FontId::proportional(13.0);
    let fg = if active {
        text_primary(dark_mode)
    } else {
        text_muted(dark_mode)
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let desired = Vec2::new(galley.size().x + 36.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());

    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let painter = ui.painter();

        if active || hovered {
            let bg = if dark_mode {
                Color32::from_rgba_unmultiplied(255, 255, 255, if active { 18 } else { 10 })
            } else {
                Color32::from_rgba_unmultiplied(15, 23, 42, if active { 16 } else { 8 })
            };
            painter.rect_filled(rect, CornerRadius::same(6), bg);
        }

        let icon_col = if active {
            accent_primary(dark_mode)
        } else if hovered {
            text_primary(dark_mode)
        } else {
            fg
        };
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 15.0, rect.center().y),
            Vec2::splat(15.0),
        );
        paint_nav_icon(painter, icon_rect, icon, icon_col);

        let text_pos = Pos2::new(
            rect.left() + 27.0,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.galley(
            text_pos,
            galley,
            if hovered && !active {
                text_primary(dark_mode)
            } else {
                fg
            },
        );

        if active {
            let bar = Rect::from_min_max(
                Pos2::new(rect.left() + 8.0, rect.bottom() - 2.5),
                Pos2::new(rect.right() - 8.0, rect.bottom()),
            );
            painter.rect_filled(bar, CornerRadius::same(1), accent_primary(dark_mode));
        }
    }

    resp
}

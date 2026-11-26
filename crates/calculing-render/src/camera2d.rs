use egui::{Color32, FontId, Painter, Pos2, Rect, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Camera2D {
    pub center_x: f64,
    pub center_y: f64,
    /// Pixels per 1 world unit
    pub scale: f64,
    pub show_grid: bool,
    pub polar_grid: bool,
    pub pi_ticks_x: bool,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            scale: 56.0,
            show_grid: true,
            polar_grid: false,
            pi_ticks_x: false,
        }
    }
}

impl Camera2D {
    pub fn reset_home(&mut self) {
        self.center_x = 0.0;
        self.center_y = 0.0;
        self.scale = 56.0;
    }

    pub fn world_to_screen(&self, rect: Rect, wx: f64, wy: f64) -> Pos2 {
        let c = rect.center();
        Pos2::new(
            c.x + ((wx - self.center_x) * self.scale) as f32,
            c.y - ((wy - self.center_y) * self.scale) as f32,
        )
    }

    pub fn screen_to_world(&self, rect: Rect, pos: Pos2) -> (f64, f64) {
        let c = rect.center();
        let wx = self.center_x + ((pos.x - c.x) as f64) / self.scale;
        let wy = self.center_y - ((pos.y - c.y) as f64) / self.scale;
        (wx, wy)
    }

    pub fn world_bounds(&self, rect: Rect) -> (f64, f64, f64, f64) {
        let (x_min, y_max) = self.screen_to_world(rect, rect.left_top());
        let (x_max, y_min) = self.screen_to_world(rect, rect.right_bottom());
        (x_min, x_max, y_min, y_max)
    }

    pub fn zoom_at(&mut self, rect: Rect, anchor: Pos2, factor: f64) {
        let (wx, wy) = self.screen_to_world(rect, anchor);
        self.scale = (self.scale * factor).clamp(1e-3, 1e6);
        let c = rect.center();
        self.center_x = wx - ((anchor.x - c.x) as f64) / self.scale;
        self.center_y = wy + ((anchor.y - c.y) as f64) / self.scale;
    }

    pub fn pan_pixels(&mut self, delta: Vec2) {
        self.center_x -= (delta.x as f64) / self.scale;
        self.center_y += (delta.y as f64) / self.scale;
    }

    pub fn draw_axes_and_grid(&self, painter: &Painter, rect: Rect, dark_mode: bool) {
        let bg = if dark_mode {
            Color32::from_rgb(13, 16, 23)
        } else {
            Color32::from_rgb(250, 251, 253)
        };
        painter.rect_filled(rect, 0.0, bg);

        let minor_col = if dark_mode {
            Color32::from_rgba_unmultiplied(255, 255, 255, 11)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 14)
        };
        let major_col = if dark_mode {
            Color32::from_rgba_unmultiplied(255, 255, 255, 26)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 32)
        };
        let axis_col = if dark_mode {
            Color32::from_rgb(168, 180, 202)
        } else {
            Color32::from_rgb(51, 65, 85)
        };
        let label_col = if dark_mode {
            Color32::from_rgb(142, 155, 178)
        } else {
            Color32::from_rgb(71, 85, 105)
        };

        let (x_min, x_max, y_min, y_max) = self.world_bounds(rect);
        let target_px = 85.0;
        let raw_step = target_px / self.scale;
        let step_y = nice_step(raw_step);
        let step_x = if self.pi_ticks_x {
            nice_pi_step(raw_step)
        } else {
            step_y
        };

        if self.show_grid {
            if self.polar_grid {
                let origin = self.world_to_screen(rect, 0.0, 0.0);
                let max_r = x_min
                    .abs()
                    .max(x_max.abs())
                    .hypot(y_min.abs().max(y_max.abs()));
                let mut r = step_y;
                let mut guard = 0;
                while r <= max_r && guard < 120 {
                    let px_r = (r * self.scale) as f32;
                    painter.circle_stroke(origin, px_r, Stroke::new(1.0, major_col));
                    r += step_y;
                    guard += 1;
                }
                for deg in (0..360).step_by(30) {
                    let ang = (deg as f64).to_radians();
                    let far = self.world_to_screen(rect, max_r * ang.cos(), max_r * ang.sin());
                    painter.line_segment([origin, far], Stroke::new(1.0, minor_col));
                }
            } else {
                // Minor grid lines (5 subdivisions)
                let sub_x = step_x / 5.0;
                if sub_x * self.scale >= 12.0 {
                    let mut x = (x_min / sub_x).floor() * sub_x;
                    let mut guard = 0;
                    while x <= x_max && guard < 400 {
                        let sx = self.world_to_screen(rect, x, 0.0).x;
                        painter.line_segment(
                            [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                            Stroke::new(1.0, minor_col),
                        );
                        x += sub_x;
                        guard += 1;
                    }
                }
                let sub_y = step_y / 5.0;
                if sub_y * self.scale >= 12.0 {
                    let mut y = (y_min / sub_y).floor() * sub_y;
                    let mut guard = 0;
                    while y <= y_max && guard < 400 {
                        let sy = self.world_to_screen(rect, 0.0, y).y;
                        painter.line_segment(
                            [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                            Stroke::new(1.0, minor_col),
                        );
                        y += sub_y;
                        guard += 1;
                    }
                }

                // Major grid lines
                let mut x = (x_min / step_x).floor() * step_x;
                let mut guard = 0;
                while x <= x_max && guard < 120 {
                    let sx = self.world_to_screen(rect, x, 0.0).x;
                    painter.line_segment(
                        [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                        Stroke::new(1.0, major_col),
                    );
                    x += step_x;
                    guard += 1;
                }

                let mut y = (y_min / step_y).floor() * step_y;
                let mut guard = 0;
                while y <= y_max && guard < 120 {
                    let sy = self.world_to_screen(rect, 0.0, y).y;
                    painter.line_segment(
                        [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                        Stroke::new(1.0, major_col),
                    );
                    y += step_y;
                    guard += 1;
                }
            }
        }

        // Principal X and Y Axes
        let origin = self.world_to_screen(rect, 0.0, 0.0);
        let axis_y_screen = origin.y.clamp(rect.top() + 18.0, rect.bottom() - 20.0);
        let axis_x_screen = origin.x.clamp(rect.left() + 28.0, rect.right() - 20.0);

        if origin.y >= rect.top() && origin.y <= rect.bottom() {
            painter.line_segment(
                [Pos2::new(rect.left(), origin.y), Pos2::new(rect.right(), origin.y)],
                Stroke::new(1.6, axis_col),
            );
        }
        if origin.x >= rect.left() && origin.x <= rect.right() {
            painter.line_segment(
                [Pos2::new(origin.x, rect.top()), Pos2::new(origin.x, rect.bottom())],
                Stroke::new(1.6, axis_col),
            );
        }

        // Tick labels
        let font = FontId::monospace(11.0);
        let mut x = (x_min / step_x).floor() * step_x;
        let mut guard = 0;
        while x <= x_max && guard < 100 {
            if x.abs() > step_x * 1e-4 {
                let sx = self.world_to_screen(rect, x, 0.0).x;
                if sx > rect.left() + 20.0 && sx < rect.right() - 20.0 {
                    let txt = if self.pi_ticks_x {
                        format_pi_tick(x)
                    } else {
                        format_tick(x)
                    };
                    painter.text(
                        Pos2::new(sx, axis_y_screen + 10.0),
                        egui::Align2::CENTER_TOP,
                        txt,
                        font.clone(),
                        label_col,
                    );
                }
            }
            x += step_x;
            guard += 1;
        }

        let mut y = (y_min / step_y).floor() * step_y;
        let mut guard = 0;
        while y <= y_max && guard < 100 {
            if y.abs() > step_y * 1e-4 {
                let sy = self.world_to_screen(rect, 0.0, y).y;
                if sy > rect.top() + 14.0 && sy < rect.bottom() - 14.0 {
                    painter.text(
                        Pos2::new(axis_x_screen - 6.0, sy),
                        egui::Align2::RIGHT_CENTER,
                        format_tick(y),
                        font.clone(),
                        label_col,
                    );
                }
            }
            y += step_y;
            guard += 1;
        }

        if origin.x > rect.left() + 16.0
            && origin.x < rect.right() - 16.0
            && origin.y > rect.top() + 16.0
            && origin.y < rect.bottom() - 16.0
        {
            painter.text(
                Pos2::new(origin.x - 6.0, origin.y + 8.0),
                egui::Align2::RIGHT_TOP,
                "0",
                font,
                label_col,
            );
        }

        let _ = TAU;
    }
}

pub fn nice_step(raw: f64) -> f64 {
    let exp = raw.abs().max(1e-12).log10().floor();
    let pow10 = 10.0_f64.powf(exp);
    let frac = raw / pow10;
    let nice = if frac < 1.5 {
        1.0
    } else if frac < 3.5 {
        2.0
    } else if frac < 7.5 {
        5.0
    } else {
        10.0
    };
    nice * pow10
}

fn nice_pi_step(raw: f64) -> f64 {
    let units = raw / PI;
    if units < 0.35 {
        0.25 * PI
    } else if units < 0.75 {
        0.5 * PI
    } else {
        nice_step(units) * PI
    }
}

fn format_tick(v: f64) -> String {
    if v.abs() >= 1e5 || (v.abs() < 1e-3 && v != 0.0) {
        format!("{:.1e}", v)
    } else {
        let s = format!("{:.4}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn format_pi_tick(v: f64) -> String {
    let q = (v / (0.25 * PI)).round() as i64;
    if q == 0 {
        return "0".into();
    }
    let g = calculing_core::eval::gcd_u64(q.unsigned_abs(), 4) as i64;
    let num = q / g;
    let den = 4 / g;
    let n_str = match num {
        1 => "π".into(),
        -1 => "-π".into(),
        k => format!("{}π", k),
    };
    if den == 1 {
        n_str
    } else {
        format!("{}/{}", n_str, den)
    }
}

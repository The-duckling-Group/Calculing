use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

const MIN_SCALE: f64 = 1e-290;
const MAX_SCALE: f64 = 1e+290;
const SCREEN_CLAMP: f64 = 200_000.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Camera2D {
    pub center_x: f64,
    pub center_y: f64,
    /// Pixels per 1 world X unit (unbounded across IEEE-754 f64 range)
    pub scale_x: f64,
    /// Pixels per 1 world Y unit (unbounded across IEEE-754 f64 range)
    pub scale_y: f64,
    pub lock_aspect: bool,
    pub show_grid: bool,
    pub show_minor_grid: bool,
    pub show_axes: bool,
    pub polar_grid: bool,
    pub pi_ticks_x: bool,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            scale_x: 60.0,
            scale_y: 60.0,
            lock_aspect: true,
            show_grid: true,
            show_minor_grid: true,
            show_axes: true,
            polar_grid: false,
            pi_ticks_x: false,
        }
    }
}

impl Camera2D {
    pub fn reset_home(&mut self) {
        self.center_x = 0.0;
        self.center_y = 0.0;
        self.scale_x = 60.0;
        self.scale_y = 60.0;
        self.lock_aspect = true;
    }

    pub fn equalize_axes(&mut self) {
        self.scale_y = self.scale_x;
        self.lock_aspect = true;
    }

    pub fn world_to_screen(&self, rect: Rect, wx: f64, wy: f64) -> Pos2 {
        let c = rect.center();
        let dx = ((wx - self.center_x) * self.scale_x).clamp(-SCREEN_CLAMP, SCREEN_CLAMP);
        let dy = ((wy - self.center_y) * self.scale_y).clamp(-SCREEN_CLAMP, SCREEN_CLAMP);
        Pos2::new(c.x + (dx as f32), c.y - (dy as f32))
    }

    pub fn screen_to_world(&self, rect: Rect, pos: Pos2) -> (f64, f64) {
        let c = rect.center();
        let wx = self.center_x + ((pos.x - c.x) as f64) / self.scale_x;
        let wy = self.center_y - ((pos.y - c.y) as f64) / self.scale_y;
        (wx, wy)
    }

    pub fn world_bounds(&self, rect: Rect) -> (f64, f64, f64, f64) {
        let (x_min, y_max) = self.screen_to_world(rect, rect.left_top());
        let (x_max, y_min) = self.screen_to_world(rect, rect.right_bottom());
        (x_min, x_max, y_min, y_max)
    }

    /// Infinite zoom in & out centered on `anchor` across full IEEE-754 double precision (`10^-290` .. `10^+290`).
    pub fn zoom_at(&mut self, rect: Rect, anchor: Pos2, factor_x: f64, factor_y: f64) {
        let (wx, wy) = self.screen_to_world(rect, anchor);
        let next_sx = self.scale_x * factor_x;
        if next_sx.is_finite() {
            self.scale_x = next_sx.clamp(MIN_SCALE, MAX_SCALE);
        }
        if self.lock_aspect && (factor_x - factor_y).abs() < 1e-9 {
            self.scale_y = self.scale_x;
        } else {
            let next_sy = self.scale_y * factor_y;
            if next_sy.is_finite() {
                self.scale_y = next_sy.clamp(MIN_SCALE, MAX_SCALE);
            }
        }
        let c = rect.center();
        let new_cx = wx - ((anchor.x - c.x) as f64) / self.scale_x;
        let new_cy = wy + ((anchor.y - c.y) as f64) / self.scale_y;
        if new_cx.is_finite() {
            self.center_x = new_cx;
        }
        if new_cy.is_finite() {
            self.center_y = new_cy;
        }
    }

    pub fn pan_pixels(&mut self, delta: Vec2) {
        let nx = self.center_x - (delta.x as f64) / self.scale_x;
        let ny = self.center_y + (delta.y as f64) / self.scale_y;
        if nx.is_finite() {
            self.center_x = nx;
        }
        if ny.is_finite() {
            self.center_y = ny;
        }
    }

    pub fn draw_axes_and_grid(&self, painter: &Painter, rect: Rect, dark_mode: bool) {
        let bg = if dark_mode {
            Color32::from_rgb(18, 20, 26)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        painter.rect_filled(rect, 0.0, bg);

        let minor_col = if dark_mode {
            Color32::from_rgba_unmultiplied(255, 255, 255, 9)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 11)
        };
        let major_col = if dark_mode {
            Color32::from_rgba_unmultiplied(255, 255, 255, 22)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 26)
        };
        let axis_col = if dark_mode {
            Color32::from_rgb(176, 186, 204)
        } else {
            Color32::from_rgb(38, 46, 62)
        };
        let label_col = if dark_mode {
            Color32::from_rgb(154, 165, 184)
        } else {
            Color32::from_rgb(71, 85, 105)
        };
        let label_bg = if dark_mode {
            Color32::from_rgba_unmultiplied(18, 20, 26, 210)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 220)
        };

        let (x_min, x_max, y_min, y_max) = self.world_bounds(rect);
        let target_px = 88.0;
        let raw_step_x = (target_px / self.scale_x).max(1e-300);
        let raw_step_y = (target_px / self.scale_y).max(1e-300);

        let step_x = if self.pi_ticks_x {
            nice_pi_step(raw_step_x)
        } else {
            nice_step(raw_step_x)
        };
        let step_y = nice_step(raw_step_y);

        // Ensure step exceeds ULP around non-zero camera center when zoomed >10^16x into an offset point
        let ulp_x = self.center_x.abs() * f64::EPSILON * 8.0;
        let ulp_y = self.center_y.abs() * f64::EPSILON * 8.0;
        let eff_step_x = step_x.max(ulp_x).max(1e-300);
        let eff_step_y = step_y.max(ulp_y).max(1e-300);

        if self.show_grid {
            if self.polar_grid {
                let origin = self.world_to_screen(rect, 0.0, 0.0);
                let max_r = x_min
                    .abs()
                    .max(x_max.abs())
                    .hypot(y_min.abs().max(y_max.abs()));
                let min_r = {
                    let near_x = if x_min <= 0.0 && x_max >= 0.0 {
                        0.0
                    } else {
                        x_min.abs().min(x_max.abs())
                    };
                    let near_y = if y_min <= 0.0 && y_max >= 0.0 {
                        0.0
                    } else {
                        y_min.abs().min(y_max.abs())
                    };
                    near_x.hypot(near_y)
                };
                let start_k = (min_r / eff_step_y).floor().max(1.0);
                for k in 0..140 {
                    let r = (start_k + k as f64) * eff_step_y;
                    if r > max_r {
                        break;
                    }
                    let px_rx = (r * self.scale_x).clamp(0.0, SCREEN_CLAMP) as f32;
                    painter.circle_stroke(origin, px_rx, Stroke::new(1.0, major_col));
                }
                for deg in (0..360).step_by(30) {
                    let ang = (deg as f64).to_radians();
                    let far = self.world_to_screen(rect, max_r * ang.cos(), max_r * ang.sin());
                    painter.line_segment([origin, far], Stroke::new(1.0, minor_col));
                }
            } else {
                if self.show_minor_grid {
                    let sub_x = (eff_step_x / 5.0).max(ulp_x);
                    if sub_x > 0.0 && sub_x * self.scale_x >= 13.0 {
                        let start_x = (x_min / sub_x).floor() * sub_x;
                        for k in 0..450 {
                            let x = start_x + (k as f64) * sub_x;
                            if x > x_max {
                                break;
                            }
                            let sx = self.world_to_screen(rect, x, self.center_y).x;
                            painter.line_segment(
                                [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                                Stroke::new(1.0, minor_col),
                            );
                        }
                    }
                    let sub_y = (eff_step_y / 5.0).max(ulp_y);
                    if sub_y > 0.0 && sub_y * self.scale_y >= 13.0 {
                        let start_y = (y_min / sub_y).floor() * sub_y;
                        for k in 0..450 {
                            let y = start_y + (k as f64) * sub_y;
                            if y > y_max {
                                break;
                            }
                            let sy = self.world_to_screen(rect, self.center_x, y).y;
                            painter.line_segment(
                                [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                                Stroke::new(1.0, minor_col),
                            );
                        }
                    }
                }

                let start_x = (x_min / eff_step_x).floor() * eff_step_x;
                for k in 0..140 {
                    let x = start_x + (k as f64) * eff_step_x;
                    if x > x_max {
                        break;
                    }
                    let sx = self.world_to_screen(rect, x, self.center_y).x;
                    painter.line_segment(
                        [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
                        Stroke::new(1.0, major_col),
                    );
                }

                let start_y = (y_min / eff_step_y).floor() * eff_step_y;
                for k in 0..140 {
                    let y = start_y + (k as f64) * eff_step_y;
                    if y > y_max {
                        break;
                    }
                    let sy = self.world_to_screen(rect, self.center_x, y).y;
                    painter.line_segment(
                        [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
                        Stroke::new(1.0, major_col),
                    );
                }
            }
        }

        if !self.show_axes {
            return;
        }

        let origin = self.world_to_screen(rect, 0.0, 0.0);
        let axis_y_screen = origin.y.clamp(rect.top() + 18.0, rect.bottom() - 22.0);
        let axis_x_screen = origin.x.clamp(rect.left() + 44.0, rect.right() - 22.0);

        // X Axis + Positive Arrowhead
        if origin.y >= rect.top() && origin.y <= rect.bottom() {
            let right_tip = Pos2::new(rect.right() - 4.0, origin.y);
            painter.line_segment(
                [Pos2::new(rect.left(), origin.y), right_tip],
                Stroke::new(1.5, axis_col),
            );
            painter.add(Shape::convex_polygon(
                vec![
                    right_tip,
                    Pos2::new(right_tip.x - 8.5, right_tip.y - 4.0),
                    Pos2::new(right_tip.x - 8.5, right_tip.y + 4.0),
                ],
                axis_col,
                Stroke::NONE,
            ));
            painter.text(
                Pos2::new(right_tip.x - 10.0, right_tip.y - 8.0),
                Align2::RIGHT_BOTTOM,
                "x",
                FontId::proportional(12.5),
                axis_col,
            );
        }

        // Y Axis + Positive Arrowhead
        if origin.x >= rect.left() && origin.x <= rect.right() {
            let top_tip = Pos2::new(origin.x, rect.top() + 4.0);
            painter.line_segment(
                [Pos2::new(origin.x, rect.bottom()), top_tip],
                Stroke::new(1.5, axis_col),
            );
            painter.add(Shape::convex_polygon(
                vec![
                    top_tip,
                    Pos2::new(top_tip.x - 4.0, top_tip.y + 8.5),
                    Pos2::new(top_tip.x + 4.0, top_tip.y + 8.5),
                ],
                axis_col,
                Stroke::NONE,
            ));
            painter.text(
                Pos2::new(top_tip.x + 8.0, top_tip.y + 4.0),
                Align2::LEFT_TOP,
                "y",
                FontId::proportional(12.5),
                axis_col,
            );
        }

        let font = FontId::proportional(11.5);
        let start_x = (x_min / eff_step_x).floor() * eff_step_x;
        let mut last_label_right = f32::NEG_INFINITY;
        for k in 0..110 {
            let x = start_x + (k as f64) * eff_step_x;
            if x > x_max {
                break;
            }
            if x.abs() > eff_step_x * 1e-4 {
                let sx = self.world_to_screen(rect, x, self.center_y).x;
                if sx > rect.left() + 24.0 && sx < rect.right() - 24.0 {
                    if origin.y >= rect.top() && origin.y <= rect.bottom() {
                        painter.line_segment(
                            [Pos2::new(sx, origin.y - 3.0), Pos2::new(sx, origin.y + 3.0)],
                            Stroke::new(1.2, axis_col),
                        );
                    }
                    let txt = if self.pi_ticks_x && eff_step_x >= 0.05 && eff_step_x <= 1e6 {
                        format_pi_tick(x)
                    } else {
                        format_tick_adaptive(x, eff_step_x)
                    };
                    let galley = painter.layout_no_wrap(txt, font.clone(), label_col);
                    let pos = Pos2::new(sx - galley.size().x * 0.5, axis_y_screen + 6.0);
                    if pos.x > last_label_right + 6.0 {
                        last_label_right = pos.x + galley.size().x;
                        painter.rect_filled(
                            Rect::from_min_size(
                                pos - Vec2::new(2.0, 1.0),
                                galley.size() + Vec2::new(4.0, 2.0),
                            ),
                            CornerRadius::same(2),
                            label_bg,
                        );
                        painter.galley(pos, galley, label_col);
                    }
                }
            }
        }

        let start_y = (y_min / eff_step_y).floor() * eff_step_y;
        for k in 0..110 {
            let y = start_y + (k as f64) * eff_step_y;
            if y > y_max {
                break;
            }
            if y.abs() > eff_step_y * 1e-4 {
                let sy = self.world_to_screen(rect, self.center_x, y).y;
                if sy > rect.top() + 18.0 && sy < rect.bottom() - 18.0 {
                    if origin.x >= rect.left() && origin.x <= rect.right() {
                        painter.line_segment(
                            [Pos2::new(origin.x - 3.0, sy), Pos2::new(origin.x + 3.0, sy)],
                            Stroke::new(1.2, axis_col),
                        );
                    }
                    let txt = format_tick_adaptive(y, eff_step_y);
                    let galley = painter.layout_no_wrap(txt, font.clone(), label_col);
                    let pos = Pos2::new(
                        (axis_x_screen - galley.size().x - 6.0).max(rect.left() + 4.0),
                        sy - galley.size().y * 0.5,
                    );
                    painter.rect_filled(
                        Rect::from_min_size(
                            pos - Vec2::new(2.0, 1.0),
                            galley.size() + Vec2::new(4.0, 2.0),
                        ),
                        CornerRadius::same(2),
                        label_bg,
                    );
                    painter.galley(pos, galley, label_col);
                }
            }
        }

        if origin.x > rect.left() + 16.0
            && origin.x < rect.right() - 16.0
            && origin.y > rect.top() + 16.0
            && origin.y < rect.bottom() - 16.0
        {
            painter.text(
                Pos2::new(origin.x - 6.0, origin.y + 6.0),
                Align2::RIGHT_TOP,
                "0",
                font,
                label_col,
            );
        }
    }
}

pub fn nice_step(raw: f64) -> f64 {
    if !raw.is_finite() || raw <= 0.0 {
        return 1.0;
    }
    let exp = raw.log10().floor();
    let pow10 = 10.0_f64.powf(exp);
    if !pow10.is_finite() || pow10 == 0.0 {
        return raw;
    }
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
        nice_step(units) * PI
    } else if units < 0.75 {
        0.5 * PI
    } else {
        nice_step(units) * PI
    }
}

pub fn format_tick_adaptive(v: f64, step: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v.abs() <= step * 1e-9 {
        return "0".into();
    }
    let abs_v = v.abs();
    if abs_v >= 1e6 || (abs_v < 1e-4 && step < 1e-4) {
        let exp = abs_v.log10().floor() as i32;
        let mant = v / 10.0_f64.powi(exp);
        let step_exp = step.abs().max(1e-300).log10().floor() as i32;
        let dec = (exp - step_exp).clamp(0, 6) as usize;
        let m_str = format!("{:.*}", dec, mant);
        let clean_m = if m_str.contains('.') {
            m_str.trim_end_matches('0').trim_end_matches('.')
        } else {
            &m_str
        };
        return format!("{}e{}", clean_m, exp);
    }

    let step_dec = (-step.abs().max(1e-300).log10().floor()).clamp(0.0, 14.0) as usize;
    let s = format!("{:.*}", step_dec.max(4), v);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

pub fn format_coord_adaptive(v: f64, px_world_unit: f64) -> String {
    format_tick_adaptive(v, px_world_unit.abs().max(1e-300) * 10.0)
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
        -1 => "−π".into(),
        k => format!("{}π", k),
    };
    if den == 1 {
        n_str
    } else {
        format!("{}/{}", n_str, den)
    }
}

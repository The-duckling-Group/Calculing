use crate::keypad::KeypadAction;
use crate::theme::{card_frame, ACCENT_GOLD, ACCENT_TEAL, PLOT_PALETTE};
use calculing_core::ast::{format_clean_f64, Expr};
use calculing_core::cas::{differentiate_nth, integrate_simpson};
use calculing_core::eval::EvalEnv;
use calculing_render::camera2d::Camera2D;
use calculing_render::plot2d::{
    classify_and_register_2d, detect_unbound_sliders, draw_2d_vector_or_point, draw_explicit_x,
    draw_explicit_y, draw_implicit_or_inequality, draw_integral_shade, draw_parametric_2d,
    draw_polar, find_curve_intersections, ClassifiedPlot2D, SpecialPoint,
};
use egui::{
    Align2, CentralPanel, Color32, ComboBox, CornerRadius, DragValue, FontId, Frame,
    Margin, Panel, Pos2, RichText, ScrollArea, Sense, Slider, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphRow2D {
    pub expr: String,
    pub visible: bool,
    pub color_idx: usize,
    pub as_vector: bool,
    pub t_min: f64,
    pub t_max: f64,
}

impl GraphRow2D {
    pub fn new(expr: impl Into<String>, color_idx: usize) -> Self {
        Self {
            expr: expr.into(),
            visible: true,
            color_idx,
            as_vector: false,
            t_min: 0.0,
            t_max: std::f64::consts::TAU,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamSlider {
    pub name: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub animating: bool,
    pub speed: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Graph2DState {
    pub rows: Vec<GraphRow2D>,
    pub sliders: Vec<ParamSlider>,
    pub cam: Camera2D,
    pub active_row: usize,
    pub show_special_points: bool,
    pub enable_integral: bool,
    pub integral_row: usize,
    pub integral_a: f64,
    pub integral_b: f64,
    pub enable_tangent: bool,
    pub tangent_row: usize,
    pub tangent_x0: f64,
}

impl Default for Graph2DState {
    fn default() -> Self {
        Self {
            rows: vec![
                GraphRow2D::new("y = a * sin(x) + 0.25 * cos(3x)", 0),
                GraphRow2D::new("y = 0.22 * x^2 - 2.2", 1),
                GraphRow2D::new("x^2 + y^2 = 16", 2),
            ],
            sliders: vec![ParamSlider {
                name: "a".into(),
                value: 1.8,
                min: -4.0,
                max: 4.0,
                animating: false,
                speed: 1.2,
            }],
            cam: Camera2D::default(),
            active_row: 0,
            show_special_points: true,
            enable_integral: false,
            integral_row: 0,
            integral_a: 0.0,
            integral_b: 3.14159,
            enable_tangent: false,
            tangent_row: 0,
            tangent_x0: 1.0,
        }
    }
}

impl Graph2DState {
    pub fn push_expression(&mut self, expr: String) {
        let color_idx = self.rows.len() % PLOT_PALETTE.len();
        self.rows.push(GraphRow2D::new(expr, color_idx));
        self.active_row = self.rows.len().saturating_sub(1);
    }

    pub fn apply_keypad(&mut self, action: &KeypadAction) {
        if self.rows.is_empty() {
            self.rows.push(GraphRow2D::new("", 0));
        }
        let idx = self.active_row.min(self.rows.len() - 1);
        match action {
            KeypadAction::None => {}
            KeypadAction::Insert(s) => self.rows[idx].expr.push_str(s),
            KeypadAction::Backspace => {
                self.rows[idx].expr.pop();
            }
            KeypadAction::Clear => self.rows[idx].expr.clear(),
            KeypadAction::Submit => {
                let next_col = self.rows.len() % PLOT_PALETTE.len();
                self.rows.push(GraphRow2D::new("", next_col));
                self.active_row = self.rows.len() - 1;
            }
        }
    }

    pub fn load_preset(&mut self, preset_idx: usize) {
        self.sliders.clear();
        self.enable_integral = false;
        self.enable_tangent = false;
        self.cam.reset_home();
        self.cam.polar_grid = false;
        self.cam.pi_ticks_x = false;

        match preset_idx {
            0 => {
                *self = Self::default();
            }
            1 => {
                // Implizite Herz-Kurve & Kreis
                self.rows = vec![
                    GraphRow2D::new("(x^2 + y^2 - 2)^3 = 3 * x^2 * y^3", 2),
                    GraphRow2D::new("y >= 0.4 * x^2 - 3.5", 1),
                ];
                self.cam.scale = 75.0;
            }
            2 => {
                // Polar-Rose & Spirale
                self.cam.polar_grid = true;
                self.rows = vec![
                    GraphRow2D::new("r = 3.5 * cos(k * θ)", 0),
                    GraphRow2D::new("r = 0.22 * θ", 3),
                ];
                self.sliders.push(ParamSlider {
                    name: "k".into(),
                    value: 5.0,
                    min: 1.0,
                    max: 9.0,
                    animating: false,
                    speed: 0.8,
                });
            }
            3 => {
                // Lissajous Parameterkurve & 2D-Vektoren
                self.rows = vec![
                    GraphRow2D::new("(4 * sin(3t), 3 * sin(2t))", 1),
                    {
                        let mut v1 = GraphRow2D::new("(3, 2)", 0);
                        v1.as_vector = true;
                        v1
                    },
                    {
                        let mut v2 = GraphRow2D::new("(-2, 2.5)", 4);
                        v2.as_vector = true;
                        v2
                    },
                ];
            }
            4 => {
                // Taylor-Approximation von sin(x)
                self.cam.pi_ticks_x = true;
                self.rows = vec![
                    GraphRow2D::new("f(x) = sin(x)", 0),
                    GraphRow2D::new("x - x^3/3! + x^5/5! - x^7/7!", 3),
                ];
                self.enable_integral = true;
                self.integral_row = 0;
                self.integral_a = 0.0;
                self.integral_b = std::f64::consts::PI;
            }
            _ => {}
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, base_env: &EvalEnv, dark_mode: bool, dt: f32) {
        // Animate active sliders smoothly
        let mut any_anim = false;
        for s in &mut self.sliders {
            if s.animating {
                any_anim = true;
                s.value += (dt as f64) * s.speed;
                if s.value > s.max {
                    s.value = s.max;
                    s.speed = -s.speed.abs();
                } else if s.value < s.min {
                    s.value = s.min;
                    s.speed = s.speed.abs();
                }
            }
        }
        if any_anim {
            ui.ctx().request_repaint();
        }

        // Build local evaluation environment combining global CAS vars + 2D sliders
        let mut env = base_env.clone();
        for s in &self.sliders {
            env.set_var(s.name.clone(), s.value);
        }

        // Classify all rows in top-to-bottom order so `f(x) = ...` can be referenced in row below!
        let mut classified: Vec<ClassifiedPlot2D> = Vec::with_capacity(self.rows.len());
        for row in &self.rows {
            classified.push(classify_and_register_2d(&row.expr, &mut env, row.as_vector));
        }

        // Left Desmos/GeoGebra Expression & Slider Sidebar
        Panel::left("graph2d_sidebar")
            .default_size(375.0)
            .min_size(295.0)
            .max_size(520.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new("+ Funktion / Gleichung").strong())
                        .clicked()
                    {
                        let next_col = self.rows.len() % PLOT_PALETTE.len();
                        self.rows.push(GraphRow2D::new("", next_col));
                        self.active_row = self.rows.len() - 1;
                    }

                    ComboBox::from_id_salt("graph2d_presets")
                        .selected_text("Beispiele")
                        .width(125.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(false, "Wellen, Parabel & Kreis").clicked() {
                                self.load_preset(0);
                            }
                            if ui.selectable_label(false, "Implizite Herzkurve & Ungleichung").clicked() {
                                self.load_preset(1);
                            }
                            if ui.selectable_label(false, "Polar-Rose & Spirale").clicked() {
                                self.load_preset(2);
                            }
                            if ui.selectable_label(false, "Lissajous & 2D-Vektoren").clicked() {
                                self.load_preset(3);
                            }
                            if ui.selectable_label(false, "Taylor-Reihe & π-Integral").clicked() {
                                self.load_preset(4);
                            }
                        });
                });

                ui.add_space(4.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut remove_idx: Option<usize> = None;
                        let mut add_slider_name: Option<String> = None;

                        for i in 0..self.rows.len() {
                            let color = PLOT_PALETTE[self.rows[i].color_idx % PLOT_PALETTE.len()];
                            let is_active = self.active_row == i;

                            let mut frame = card_frame(dark_mode);
                            if is_active {
                                frame = frame.stroke(Stroke::new(1.3, color));
                            }

                            frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // Visibility + Color Dot button (left-click toggles visible, right-click cycles color)
                                    let dot_fill = if self.rows[i].visible {
                                        color
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    let (dot_rect, dot_resp) =
                                        ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                                    ui.painter().circle(
                                        dot_rect.center(),
                                        7.5,
                                        dot_fill,
                                        Stroke::new(2.0, color),
                                    );
                                    if dot_resp.clicked() {
                                        self.rows[i].visible = !self.rows[i].visible;
                                    }
                                    if dot_resp.secondary_clicked() {
                                        self.rows[i].color_idx =
                                            (self.rows[i].color_idx + 1) % PLOT_PALETTE.len();
                                    }
                                    dot_resp.on_hover_text(
                                        "Links: Ein-/Ausblenden | Rechtsklick: Farbe wechseln",
                                    );

                                    let te = TextEdit::singleline(&mut self.rows[i].expr)
                                        .hint_text("z.B. sin(x), x^2+y^2=9, y<=x, r=2cos(3θ)")
                                        .font(FontId::monospace(13.5))
                                        .desired_width(ui.available_width() - 28.0);
                                    let resp = ui.add(te);
                                    if resp.gained_focus() || resp.changed() {
                                        self.active_row = i;
                                    }

                                    if ui
                                        .small_button("×")
                                        .on_hover_text("Zeile entfernen")
                                        .clicked()
                                    {
                                        remove_idx = Some(i);
                                    }
                                });

                                // Secondary status / parametric controls / unbound slider prompt
                                match &classified[i] {
                                    ClassifiedPlot2D::Error(err) if !self.rows[i].expr.trim().is_empty() => {
                                        let missing = detect_unbound_sliders(&self.rows[i].expr, &env);
                                        if !missing.is_empty() {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.small("Schieberegler anlegen:");
                                                for m in missing {
                                                    if ui.small_button(format!("+ {}", m)).clicked() {
                                                        add_slider_name = Some(m);
                                                    }
                                                }
                                            });
                                        } else {
                                            ui.colored_label(
                                                Color32::from_rgb(248, 113, 113),
                                                RichText::new(format!("! {}", err)).size(11.5),
                                            );
                                        }
                                    }
                                    ClassifiedPlot2D::Parametric { .. } => {
                                        ui.horizontal(|ui| {
                                            ui.small("Parameter t ∈");
                                            ui.add(
                                                DragValue::new(&mut self.rows[i].t_min)
                                                    .speed(0.1)
                                                    .prefix("["),
                                            );
                                            ui.add(
                                                DragValue::new(&mut self.rows[i].t_max)
                                                    .speed(0.1)
                                                    .suffix("]"),
                                            );
                                        });
                                    }
                                    ClassifiedPlot2D::PointOrVec { x, y, .. } => {
                                        ui.horizontal(|ui| {
                                            ui.checkbox(&mut self.rows[i].as_vector, "Als Vektorpfeil vom Ursprung");
                                            ui.small(format!(
                                                "|v| = {}",
                                                format_clean_f64(x.hypot(*y))
                                            ));
                                        });
                                    }
                                    ClassifiedPlot2D::ExplicitY { .. } => {
                                        let missing = detect_unbound_sliders(&self.rows[i].expr, &env);
                                        if !missing.is_empty() {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.small("Parameter:");
                                                for m in missing {
                                                    if ui.small_button(format!("+ Slider '{}'", m)).clicked() {
                                                        add_slider_name = Some(m);
                                                    }
                                                }
                                            });
                                        }
                                    }
                                    _ => {}
                                }
                            });
                            ui.add_space(3.0);
                        }

                        if let Some(idx) = remove_idx {
                            if self.rows.len() > 1 {
                                self.rows.remove(idx);
                                self.active_row = self.active_row.min(self.rows.len() - 1);
                            } else {
                                self.rows[0].expr.clear();
                            }
                        }

                        if let Some(sname) = add_slider_name {
                            if !self.sliders.iter().any(|s| s.name == sname) {
                                self.sliders.push(ParamSlider {
                                    name: sname,
                                    value: 1.0,
                                    min: -5.0,
                                    max: 5.0,
                                    animating: false,
                                    speed: 1.2,
                                });
                            }
                        }

                        // Parameter Sliders Card
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Parameter-Schieberegler").strong().size(13.0));
                            if ui.small_button("+ Neuer Parameter").clicked() {
                                let ch = (b'a' + (self.sliders.len() % 12) as u8) as char;
                                let cname = format!("{}", ch);
                                if !self.sliders.iter().any(|s| s.name == cname) {
                                    self.sliders.push(ParamSlider {
                                        name: cname,
                                        value: 1.0,
                                        min: -5.0,
                                        max: 5.0,
                                        animating: false,
                                        speed: 1.2,
                                    });
                                }
                            }
                        });

                        let mut remove_slider = None;
                        for (si, sl) in self.sliders.iter_mut().enumerate() {
                            card_frame(dark_mode).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let play_lbl = if sl.animating { "Stop" } else { "Anim" };
                                    if ui
                                        .small_button(play_lbl)
                                        .on_hover_text("Parameter animieren")
                                        .clicked()
                                    {
                                        sl.animating = !sl.animating;
                                    }
                                    ui.label(
                                        RichText::new(format!(
                                            "{} = {}",
                                            sl.name,
                                            format_clean_f64(sl.value)
                                        ))
                                        .monospace()
                                        .strong(),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.small_button("×").clicked() {
                                                remove_slider = Some(si);
                                            }
                                            ui.add(
                                                DragValue::new(&mut sl.max)
                                                    .speed(0.2)
                                                    .prefix("max "),
                                            );
                                            ui.add(
                                                DragValue::new(&mut sl.min)
                                                    .speed(0.2)
                                                    .prefix("min "),
                                            );
                                        },
                                    );
                                });
                                ui.add(Slider::new(&mut sl.value, sl.min..=sl.max));
                            });
                        }
                        if let Some(si) = remove_slider {
                            self.sliders.remove(si);
                        }

                        // Analysis & Calculus Panel (Integral, Tangent, Special Points)
                        ui.add_space(8.0);
                        ui.collapsing(
                            RichText::new("Kurvendiskussion, Integral & Tangente").strong(),
                            |ui| {
                                ui.checkbox(
                                    &mut self.show_special_points,
                                    "Nullstellen, Extrema & Schnittpunkte markieren",
                                );

                                ui.separator();
                                ui.checkbox(
                                    &mut self.enable_integral,
                                    "Bestimmtes Integral ∫ f(x) dx schraffieren",
                                );
                                if self.enable_integral {
                                    ui.horizontal(|ui| {
                                        ui.small("Zeile #:");
                                        ui.add(
                                            DragValue::new(&mut self.integral_row)
                                                .range(0..=self.rows.len().saturating_sub(1)),
                                        );
                                        ui.small("a =");
                                        ui.add(DragValue::new(&mut self.integral_a).speed(0.1));
                                        ui.small("b =");
                                        ui.add(DragValue::new(&mut self.integral_b).speed(0.1));
                                    });
                                    if let Some(ClassifiedPlot2D::ExplicitY { expr, .. }) =
                                        classified.get(self.integral_row)
                                    {
                                        if let Ok(area) = integrate_simpson(
                                            expr,
                                            "x",
                                            self.integral_a,
                                            self.integral_b,
                                            &env,
                                        ) {
                                            ui.colored_label(
                                                ACCENT_GOLD,
                                                RichText::new(format!(
                                                    "∫ f(x) dx = {}",
                                                    format_clean_f64(area)
                                                ))
                                                .monospace()
                                                .strong(),
                                            );
                                        }
                                    }
                                }

                                ui.separator();
                                ui.checkbox(
                                    &mut self.enable_tangent,
                                    "Tangente & symbolische Ableitung bei x₀",
                                );
                                if self.enable_tangent {
                                    ui.horizontal(|ui| {
                                        ui.small("Zeile #:");
                                        ui.add(
                                            DragValue::new(&mut self.tangent_row)
                                                .range(0..=self.rows.len().saturating_sub(1)),
                                        );
                                        ui.small("Berührstelle x₀ =");
                                        ui.add(DragValue::new(&mut self.tangent_x0).speed(0.05));
                                    });
                                    if let Some(ClassifiedPlot2D::ExplicitY { expr, .. }) =
                                        classified.get(self.tangent_row)
                                    {
                                        let d_expr = differentiate_nth(expr, "x", 1);
                                        let mut sub = env.clone();
                                        sub.set_var("x", self.tangent_x0);
                                        if let (Ok(y0), Ok(m)) =
                                            (sub.eval_real(expr), sub.eval_real(&d_expr))
                                        {
                                            let n = y0 - m * self.tangent_x0;
                                            let sign = if n >= 0.0 { "+" } else { "-" };
                                            ui.small(format!("f'(x) = {}", d_expr));
                                            ui.colored_label(
                                                ACCENT_TEAL,
                                                RichText::new(format!(
                                                    "t(x) = {}·x {} {}  (Steigung m = {})",
                                                    format_clean_f64(m),
                                                    sign,
                                                    format_clean_f64(n.abs()),
                                                    format_clean_f64(m)
                                                ))
                                                .monospace(),
                                            );
                                        }
                                    }
                                }
                            },
                        );
                    });
            });

        // Main Interactive 2D Graph Canvas
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let painter = ui.painter_at(rect);

                if response.dragged() {
                    self.cam.pan_pixels(response.drag_delta());
                }
                if response.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll.abs() > 0.1 {
                        if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                            let factor = (scroll as f64 * 0.0022).exp();
                            self.cam.zoom_at(rect, ptr, factor);
                        }
                    }
                }

                self.cam.draw_axes_and_grid(&painter, rect, dark_mode);

                // Optional Definite Integral shading
                if self.enable_integral {
                    if let Some(ClassifiedPlot2D::ExplicitY { expr, .. }) =
                        classified.get(self.integral_row)
                    {
                        let col = PLOT_PALETTE
                            [self.rows[self.integral_row].color_idx % PLOT_PALETTE.len()];
                        draw_integral_shade(
                            &painter,
                            rect,
                            &self.cam,
                            expr,
                            self.integral_a,
                            self.integral_b,
                            &env,
                            col,
                        );
                    }
                }

                let mut all_specials: Vec<SpecialPoint> = Vec::new();
                let mut explicit_curves: Vec<(Expr, Color32)> = Vec::new();

                for (i, row) in self.rows.iter().enumerate() {
                    if !row.visible {
                        continue;
                    }
                    let col = PLOT_PALETTE[row.color_idx % PLOT_PALETTE.len()];
                    let width = if self.active_row == i { 3.0 } else { 2.3 };

                    match &classified[i] {
                        ClassifiedPlot2D::ExplicitY { expr, .. } => {
                            let mut sp = draw_explicit_y(
                                &painter,
                                rect,
                                &self.cam,
                                expr,
                                &env,
                                col,
                                width,
                                self.show_special_points,
                            );
                            all_specials.append(&mut sp);
                            explicit_curves.push((expr.clone(), col));
                        }
                        ClassifiedPlot2D::ExplicitX { expr } => {
                            draw_explicit_x(&painter, rect, &self.cam, expr, &env, col, width);
                        }
                        ClassifiedPlot2D::PolarR { expr } => {
                            draw_polar(&painter, rect, &self.cam, expr, &env, col, width);
                        }
                        ClassifiedPlot2D::Parametric { x_expr, y_expr } => {
                            draw_parametric_2d(
                                &painter,
                                rect,
                                &self.cam,
                                x_expr,
                                y_expr,
                                row.t_min,
                                row.t_max,
                                &env,
                                col,
                                width,
                            );
                        }
                        ClassifiedPlot2D::PointOrVec { x, y, as_vector } => {
                            draw_2d_vector_or_point(
                                &painter,
                                rect,
                                &self.cam,
                                *x,
                                *y,
                                *as_vector,
                                &format!("v{}", i + 1),
                                col,
                            );
                        }
                        ClassifiedPlot2D::Implicit { diff_expr, op } => {
                            draw_implicit_or_inequality(
                                &painter, rect, &self.cam, diff_expr, *op, &env, col, width,
                            );
                        }
                        _ => {}
                    }
                }

                // Tangent overlay
                if self.enable_tangent {
                    if let Some(ClassifiedPlot2D::ExplicitY { expr, .. }) =
                        classified.get(self.tangent_row)
                    {
                        let d_expr = differentiate_nth(expr, "x", 1);
                        let mut sub = env.clone();
                        sub.set_var("x", self.tangent_x0);
                        if let (Ok(y0), Ok(m)) = (sub.eval_real(expr), sub.eval_real(&d_expr)) {
                            if y0.is_finite() && m.is_finite() {
                                let (x_min, x_max, _, _) = self.cam.world_bounds(rect);
                                let p1 = self.cam.world_to_screen(
                                    rect,
                                    x_min,
                                    y0 + m * (x_min - self.tangent_x0),
                                );
                                let p2 = self.cam.world_to_screen(
                                    rect,
                                    x_max,
                                    y0 + m * (x_max - self.tangent_x0),
                                );
                                painter.line_segment([p1, p2], Stroke::new(1.8, ACCENT_TEAL));
                                let touch = self.cam.world_to_screen(rect, self.tangent_x0, y0);
                                painter.circle_filled(touch, 5.5, ACCENT_TEAL);
                            }
                        }
                    }
                }

                // Curve-curve intersections & Special Point dots
                if self.show_special_points {
                    let (x_min, x_max, _, _) = self.cam.world_bounds(rect);
                    let mut inter = find_curve_intersections(&explicit_curves, x_min, x_max, &env);
                    all_specials.append(&mut inter);

                    for sp in &all_specials {
                        let s_pos = self.cam.world_to_screen(rect, sp.x, sp.y);
                        if rect.contains(s_pos) {
                            painter.circle_filled(s_pos, 4.2, sp.color);
                            painter.circle_stroke(
                                s_pos,
                                4.2,
                                Stroke::new(1.4, Color32::from_rgb(15, 23, 42)),
                            );
                        }
                    }
                }

                // Hover tooltip for special points or live cursor coordinate
                if let Some(hover_pos) = response.hover_pos() {
                    let mut snapped: Option<&SpecialPoint> = None;
                    let mut best_dist = 14.0_f32;
                    for sp in &all_specials {
                        let p = self.cam.world_to_screen(rect, sp.x, sp.y);
                        let d = p.distance(hover_pos);
                        if d < best_dist {
                            best_dist = d;
                            snapped = Some(sp);
                        }
                    }

                    let hud_bg = if dark_mode {
                        Color32::from_rgba_unmultiplied(17, 21, 30, 230)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 238)
                    };

                    if let Some(sp) = snapped {
                        let p = self.cam.world_to_screen(rect, sp.x, sp.y);
                        painter.circle_stroke(p, 7.5, Stroke::new(2.0, ACCENT_GOLD));
                        let label = format!(
                            "{}: ({}, {})",
                            sp.kind.label_de(),
                            format_clean_f64(sp.x),
                            format_clean_f64(sp.y)
                        );
                        let tip_pos = Pos2::new(
                            (p.x + 12.0).min(rect.right() - 210.0),
                            (p.y - 28.0).max(rect.top() + 8.0),
                        );
                        let box_rect = egui::Rect::from_min_size(tip_pos, Vec2::new(210.0, 24.0));
                        painter.rect(
                            box_rect,
                            CornerRadius::same(6),
                            hud_bg,
                            Stroke::new(1.0, ACCENT_GOLD),
                            egui::StrokeKind::Outside,
                        );
                        painter.text(
                            box_rect.center(),
                            Align2::CENTER_CENTER,
                            label,
                            FontId::monospace(11.5),
                            ACCENT_GOLD,
                        );
                    } else {
                        let (wx, wy) = self.cam.screen_to_world(rect, hover_pos);
                        let coord_str =
                            format!("x = {:+.4}   y = {:+.4}", wx, wy);
                        let badge = egui::Rect::from_min_size(
                            Pos2::new(rect.left() + 12.0, rect.bottom() - 32.0),
                            Vec2::new(215.0, 22.0),
                        );
                        painter.rect_filled(badge, CornerRadius::same(5), hud_bg);
                        painter.text(
                            badge.center(),
                            Align2::CENTER_CENTER,
                            coord_str,
                            FontId::monospace(11.5),
                            if dark_mode {
                                Color32::from_rgb(190, 202, 220)
                            } else {
                                Color32::from_rgb(30, 41, 59)
                            },
                        );
                    }
                }

                // Floating Viewport Controls (Top-Right of Graph Canvas)
                let ctrl_rect = egui::Rect::from_min_size(
                    Pos2::new(rect.right() - 355.0, rect.top() + 10.0),
                    Vec2::new(345.0, 34.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(ctrl_rect), |ui| {
                    Frame::NONE
                        .fill(if dark_mode {
                            Color32::from_rgba_unmultiplied(22, 27, 38, 228)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 235)
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if dark_mode {
                                Color32::from_rgb(48, 56, 76)
                            } else {
                                Color32::from_rgb(205, 213, 225)
                            },
                        ))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.small_button("Ursprung").clicked() {
                                    self.cam.reset_home();
                                }
                                if ui.small_button("+").clicked() {
                                    self.cam.zoom_at(rect, rect.center(), 1.28);
                                }
                                if ui.small_button("−").clicked() {
                                    self.cam.zoom_at(rect, rect.center(), 1.0 / 1.28);
                                }
                                ui.toggle_value(&mut self.cam.polar_grid, "Polar");
                                ui.toggle_value(&mut self.cam.pi_ticks_x, "π-Achse");
                                ui.toggle_value(&mut self.cam.show_grid, "Gitter");
                            });
                        });
                });
            });
    }
}

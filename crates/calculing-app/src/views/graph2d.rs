use crate::keypad::KeypadAction;
use crate::theme::{
    accent_primary, algebra_row_frame, border_hairline, card_frame, section_heading, text_muted,
    text_primary, PLOT_PALETTE,
};
use calculing_core::ast::{format_clean_f64, Expr};
use calculing_core::cas::{differentiate_nth, integrate_symbolic};
use calculing_core::eval::EvalEnv;
use calculing_core::geometry2d::{GeoScene2D, GeoShapeKind, Point2};
use calculing_render::camera2d::Camera2D;
use calculing_render::plot2d::{
    classify_and_register_2d, detect_unbound_sliders, draw_2d_arrow, draw_2d_vector_or_point,
    draw_explicit_x, draw_explicit_y, draw_implicit_or_inequality, draw_integral_shade,
    draw_parametric_2d, draw_polar, find_curve_intersections, ClassifiedPlot2D, LineStyle2D,
    SpecialPoint,
};
use egui::{
    Align, Align2, CentralPanel, Color32, CornerRadius, DragValue, FontId, Frame, Grid, Key,
    Layout, Margin, Panel, Pos2, RichText, ScrollArea, Sense, Shape, Slider, Stroke, TextEdit, Ui,
    Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sidebar2DTab {
    Algebra,
    Tools,
    Table,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanvasTool2D {
    Move,
    Inspector,
    Point,
    Midpoint,
    Segment,
    Line,
    Ray,
    Vector,
    Perpendicular,
    Parallel,
    PerpBisector,
    AngleBisector,
    CirclePoint,
    CircleFixedRadius,
    Circumcircle,
    Triangle,
    Angle,
    ReflectLine,
    ReflectPoint,
}

impl CanvasTool2D {
    pub fn label(self) -> &'static str {
        match self {
            Self::Move => "Bewegen",
            Self::Inspector => "Spur / Funktionsinspektor",
            Self::Point => "Punkt",
            Self::Midpoint => "Mittelpunkt / Zentrum",
            Self::Segment => "Strecke",
            Self::Line => "Gerade",
            Self::Ray => "Strahl (Halbgerade)",
            Self::Vector => "Vektor zwischen 2 Punkten",
            Self::Perpendicular => "Senkrechte",
            Self::Parallel => "Parallele",
            Self::PerpBisector => "Mittelsenkrechte",
            Self::AngleBisector => "Winkelhalbierende",
            Self::CirclePoint => "Kreis (Mittelpunkt & Punkt)",
            Self::CircleFixedRadius => "Kreis (Mittelpunkt & Radius)",
            Self::Circumcircle => "Umkreis durch 3 Punkte",
            Self::Triangle => "Dreieck",
            Self::Angle => "Winkel messen",
            Self::ReflectLine => "Spiegeln an Gerade",
            Self::ReflectPoint => "Spiegeln an Punkt",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Move => "Ansicht verschieben oder konstruierte Punkte mit der Maus ziehen",
            Self::Inspector => "Über einen Funktionsgraphen fahren für exakte Funktionswerte & Steigung f'(x)",
            Self::Point => "In das Koordinatensystem klicken, um einen Punkt zu setzen",
            Self::Midpoint => "Zwei Punkte anklicken, um deren Mittelpunkt zu konstruieren",
            Self::Segment => "Start- und Endpunkt anklicken",
            Self::Line => "Zwei Punkte anklicken, durch die die Gerade verläuft",
            Self::Ray => "Startpunkt und Richtungspunkt anklicken",
            Self::Vector => "Startpunkt und Zielpunkt des Vektors anklicken",
            Self::Perpendicular => "Zuerst 2 Punkte der Leitgerade, dann den Punkt anklicken",
            Self::Parallel => "Zuerst 2 Punkte der Leitgerade, dann den Punkt anklicken",
            Self::PerpBisector => "Zwei Punkte A und B anklicken",
            Self::AngleBisector => "Punkt A, Scheitelpunkt B und Punkt C anklicken",
            Self::CirclePoint => "Mittelpunkt und einen Kreispunkt anklicken",
            Self::CircleFixedRadius => "Mittelpunkt anklicken (Radius unten einstellbar)",
            Self::Circumcircle => "Drei nicht-kollineare Punkte A, B, C anklicken",
            Self::Triangle => "Drei Eckpunkte A, B, C anklicken",
            Self::Angle => "Schenkelpunkt A, Scheitel B und Schenkelpunkt C anklicken",
            Self::ReflectLine => "2 Punkte der Spiegelgerade, dann den zu spiegelnden Punkt anklicken",
            Self::ReflectPoint => "Zu spiegelnden Punkt, dann das Spiegelzentrum anklicken",
        }
    }

    pub fn needed_points(self) -> usize {
        match self {
            Self::Move | Self::Inspector => 0,
            Self::Point | Self::CircleFixedRadius => 1,
            Self::Midpoint
            | Self::Segment
            | Self::Line
            | Self::Ray
            | Self::Vector
            | Self::PerpBisector
            | Self::CirclePoint
            | Self::ReflectPoint => 2,
            Self::Perpendicular
            | Self::Parallel
            | Self::AngleBisector
            | Self::Circumcircle
            | Self::Triangle
            | Self::Angle
            | Self::ReflectLine => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphRow2D {
    pub expr: String,
    pub visible: bool,
    pub color_idx: usize,
    pub line_style: LineStyle2D,
    pub line_width: f32,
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
            line_style: LineStyle2D::Solid,
            line_width: 2.3,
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
    pub sidebar_tab: Sidebar2DTab,
    pub rows: Vec<GraphRow2D>,
    pub sliders: Vec<ParamSlider>,
    pub geo: GeoScene2D,
    pub active_tool: CanvasTool2D,
    pub fixed_circle_radius: f64,
    pub cam: Camera2D,
    pub active_row: usize,
    pub show_special_points: bool,
    // Table of Values (GeoGebra Wertetabelle)
    pub table_start: f64,
    pub table_end: f64,
    pub table_step: f64,
    pub plot_table_points: bool,

    #[serde(skip)]
    pub pending_geo_pts: Vec<usize>,
    #[serde(skip)]
    pub dragging_geo_pt: Option<usize>,
}

impl Default for Graph2DState {
    fn default() -> Self {
        // Starts 100% clean — NO pre-loaded demo curves!
        Self {
            sidebar_tab: Sidebar2DTab::Algebra,
            rows: vec![GraphRow2D::new("", 0)],
            sliders: Vec::new(),
            geo: GeoScene2D::default(),
            active_tool: CanvasTool2D::Move,
            fixed_circle_radius: 2.5,
            cam: Camera2D::default(),
            active_row: 0,
            show_special_points: true,
            table_start: -5.0,
            table_end: 5.0,
            table_step: 1.0,
            plot_table_points: false,
            pending_geo_pts: Vec::new(),
            dragging_geo_pt: None,
        }
    }
}

impl Graph2DState {
    pub fn push_expression(&mut self, expr: String) {
        if self.rows.len() == 1 && self.rows[0].expr.trim().is_empty() {
            self.rows[0].expr = expr;
            self.active_row = 0;
        } else {
            let color_idx = self.rows.len() % PLOT_PALETTE.len();
            self.rows.push(GraphRow2D::new(expr, color_idx));
            self.active_row = self.rows.len() - 1;
        }
        self.sidebar_tab = Sidebar2DTab::Algebra;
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

    pub fn ui(&mut self, ui: &mut Ui, base_env: &EvalEnv, dark_mode: bool, dt: f32) {
        // Animate active parameter sliders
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

        let mut env = base_env.clone();
        for s in &self.sliders {
            env.set_var(s.name.clone(), s.value);
        }

        // Estimate world x bounds for GeoGebra analytical commands (`Nullstelle`, `Extremum`, `Wendepunkt`)
        let approx_half_w = 600.0 / self.cam.scale_x.max(1e-300);
        let x_bounds = (self.cam.center_x - approx_half_w, self.cam.center_x + approx_half_w);

        let mut classified: Vec<ClassifiedPlot2D> = Vec::with_capacity(self.rows.len());
        for row in &self.rows {
            classified.push(classify_and_register_2d(
                &row.expr,
                &mut env,
                row.as_vector,
                x_bounds,
            ));
        }

        // LEFT GEOGEBRA SUITE SIDEBAR (Algebra | Werkzeuge | Wertetabelle)
        Panel::left("graph2d_studio_sidebar")
            .default_size(375.0)
            .min_size(295.0)
            .max_size(520.0)
            .show(ui, |ui| {
                ui.add_space(3.0);
                // GeoGebra 3-Way Sub-Navigation Switcher
                ui.columns(3, |cols| {
                    cols[0].selectable_value(
                        &mut self.sidebar_tab,
                        Sidebar2DTab::Algebra,
                        "Algebra",
                    );
                    cols[1].selectable_value(
                        &mut self.sidebar_tab,
                        Sidebar2DTab::Tools,
                        "Werkzeuge",
                    );
                    cols[2].selectable_value(
                        &mut self.sidebar_tab,
                        Sidebar2DTab::Table,
                        "Wertetabelle",
                    );
                });
                ui.separator();

                match self.sidebar_tab {
                    Sidebar2DTab::Algebra => {
                        self.render_algebra_panel(ui, &env, &classified, dark_mode);
                    }
                    Sidebar2DTab::Tools => {
                        self.render_tools_panel(ui, dark_mode);
                    }
                    Sidebar2DTab::Table => {
                        self.render_table_panel(ui, &env, &classified, dark_mode);
                    }
                }
            });

        // MAIN 2D GRAPH & GEOMETRY VIEWPORT
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let painter = ui.painter_at(rect);

                self.handle_canvas_interaction(ui, rect, &response);
                self.cam.draw_axes_and_grid(&painter, rect, dark_mode);

                let mut all_specials: Vec<SpecialPoint> = Vec::new();
                let mut explicit_curves: Vec<(Expr, Color32)> = Vec::new();

                // 1. Render all Algebra rows
                for (i, row) in self.rows.iter().enumerate() {
                    if !row.visible {
                        continue;
                    }
                    let col = PLOT_PALETTE[row.color_idx % PLOT_PALETTE.len()];
                    let width = if self.active_row == i {
                        row.line_width + 0.5
                    } else {
                        row.line_width
                    };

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
                                row.line_style,
                                self.show_special_points,
                            );
                            all_specials.append(&mut sp);
                            explicit_curves.push((expr.clone(), col));
                        }
                        ClassifiedPlot2D::ExplicitX { expr } => {
                            draw_explicit_x(
                                &painter,
                                rect,
                                &self.cam,
                                expr,
                                &env,
                                col,
                                width,
                                row.line_style,
                            );
                        }
                        ClassifiedPlot2D::PolarR { expr } => {
                            draw_polar(
                                &painter,
                                rect,
                                &self.cam,
                                expr,
                                &env,
                                col,
                                width,
                                row.line_style,
                            );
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
                                row.line_style,
                            );
                        }
                        ClassifiedPlot2D::PointOrVec {
                            name,
                            x,
                            y,
                            as_vector,
                        } => {
                            draw_2d_vector_or_point(
                                &painter,
                                rect,
                                &self.cam,
                                *x,
                                *y,
                                *as_vector,
                                name.as_deref().unwrap_or(""),
                                col,
                            );
                        }
                        ClassifiedPlot2D::Implicit { diff_expr, op } => {
                            draw_implicit_or_inequality(
                                &painter, rect, &self.cam, diff_expr, *op, &env, col, width,
                            );
                        }
                        ClassifiedPlot2D::DefiniteIntegral { expr, a, b, .. } => {
                            draw_integral_shade(
                                &painter, rect, &self.cam, expr, *a, *b, &env, col,
                            );
                        }
                        ClassifiedPlot2D::PointList { points, .. } => {
                            for (lbl, px, py) in points {
                                let sp = self.cam.world_to_screen(rect, *px, *py);
                                if rect.contains(sp) {
                                    painter.circle_filled(sp, 5.2, col);
                                    painter.circle_stroke(sp, 5.2, Stroke::new(1.5, Color32::WHITE));
                                    painter.text(
                                        Pos2::new(sp.x + 7.0, sp.y - 7.0),
                                        Align2::LEFT_BOTTOM,
                                        lbl,
                                        FontId::proportional(11.5),
                                        col,
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }

                // 2. Plot optional Table of Values points
                if self.plot_table_points && self.table_step > 1e-6 {
                    let mut sub = env.clone();
                    let mut x = self.table_start;
                    let mut guard = 0;
                    while x <= self.table_end + 1e-9 && guard < 200 {
                        sub.set_var("x", x);
                        for (i, cl) in classified.iter().enumerate() {
                            if !self.rows[i].visible {
                                continue;
                            }
                            if let ClassifiedPlot2D::ExplicitY { expr, .. } = cl {
                                if let Ok(y) = sub.eval_real(expr) {
                                    if y.is_finite() {
                                        let p = self.cam.world_to_screen(rect, x, y);
                                        if rect.contains(p) {
                                            let col = PLOT_PALETTE
                                                [self.rows[i].color_idx % PLOT_PALETTE.len()];
                                            painter.circle_filled(p, 4.5, col);
                                            painter.circle_stroke(
                                                p,
                                                4.5,
                                                Stroke::new(1.2, Color32::WHITE),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        x += self.table_step;
                        guard += 1;
                    }
                }

                // 3. Render interactive 2D Geometric Constructions on the same coordinate plane!
                self.draw_geo_layer(&painter, rect);

                // 4. Curve-curve intersections & Special Points
                if self.show_special_points && !explicit_curves.is_empty() {
                    let (x_min, x_max, _, _) = self.cam.world_bounds(rect);
                    let mut inter = find_curve_intersections(&explicit_curves, x_min, x_max, &env);
                    all_specials.append(&mut inter);

                    for sp in &all_specials {
                        let s_pos = self.cam.world_to_screen(rect, sp.x, sp.y);
                        if rect.contains(s_pos) {
                            painter.circle_filled(s_pos, 4.0, sp.color);
                            painter.circle_stroke(
                                s_pos,
                                4.0,
                                Stroke::new(
                                    1.4,
                                    if dark_mode {
                                        Color32::from_rgb(18, 20, 26)
                                    } else {
                                        Color32::WHITE
                                    },
                                ),
                            );
                        }
                    }
                }

                // 5. Hover Inspector (Special Point Snap OR Function Trace Inspector OR Cursor Coords)
                if let Some(hover_pos) = response.hover_pos() {
                    self.draw_hover_hud(
                        &painter,
                        rect,
                        hover_pos,
                        &all_specials,
                        &explicit_curves,
                        &env,
                        dark_mode,
                    );
                }

                // 6. Clean Floating Top-Right Viewport Toolbar
                self.draw_viewport_toolbar(ui, rect, dark_mode);
            });
    }

    fn render_algebra_panel(
        &mut self,
        ui: &mut Ui,
        env: &EvalEnv,
        classified: &[ClassifiedPlot2D],
        dark_mode: bool,
    ) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut remove_idx: Option<usize> = None;
                let mut append_expr: Option<String> = None;
                let mut add_slider_name: Option<String> = None;
                let mut open_table = false;

                for i in 0..self.rows.len() {
                    let color = PLOT_PALETTE[self.rows[i].color_idx % PLOT_PALETTE.len()];
                    let is_active = self.active_row == i;

                    algebra_row_frame(dark_mode, is_active, color).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            //GeoGebra Color Visibility Circle
                            let (dot_rect, dot_resp) =
                                ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                            let fill = if self.rows[i].visible && !self.rows[i].expr.trim().is_empty() {
                                color
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().circle(
                                dot_rect.center(),
                                7.0,
                                fill,
                                Stroke::new(1.8, color),
                            );
                            if dot_resp.clicked() {
                                self.rows[i].visible = !self.rows[i].visible;
                            }
                            if dot_resp.secondary_clicked() {
                                self.rows[i].color_idx =
                                    (self.rows[i].color_idx + 1) % PLOT_PALETTE.len();
                            }

                            let te = TextEdit::singleline(&mut self.rows[i].expr)
                                .hint_text("+ Eingabe...  (z.B. f(x) = x^2 - 4, Kreis, Ableitung)")
                                .font(FontId::monospace(13.5))
                                .frame(Frame::NONE)
                                .desired_width((ui.available_width() - 78.0).max(60.0));
                            let resp = ui.add(te);
                            if resp.gained_focus() || resp.changed() {
                                self.active_row = i;
                            }
                            if resp.lost_focus() && ui.input(|inp| inp.key_pressed(Key::Enter)) {
                                if i + 1 == self.rows.len() && !self.rows[i].expr.trim().is_empty() {
                                    append_expr = Some(String::new());
                                }
                            }

                            // Per-Row GeoGebra Context Menu (`⋯`)
                            ui.menu_button("⋯", |ui| {
                                ui.set_min_width(185.0);
                                if let ClassifiedPlot2D::ExplicitY { func_name, expr, .. } =
                                    &classified[i]
                                {
                                    let ref_str = func_name
                                        .clone()
                                        .unwrap_or_else(|| format!("{}", expr));
                                    if ui.button("Wertetabelle anzeigen").clicked() {
                                        open_table = true;
                                        ui.close();
                                    }
                                    if ui.button("Ableitung f'(x) anlegen").clicked() {
                                        let d = differentiate_nth(expr, "x", 1);
                                        append_expr = Some(format!("{}", d));
                                        ui.close();
                                    }
                                    if let Some(anti) = integrate_symbolic(expr, "x") {
                                        if ui.button("Stammfunktion F(x) anlegen").clicked() {
                                            append_expr = Some(format!("{}", anti));
                                            ui.close();
                                        }
                                    }
                                    if ui.button("Nullstellen berechnen").clicked() {
                                        append_expr = Some(format!("Nullstelle({})", ref_str));
                                        ui.close();
                                    }
                                    if ui.button("Extrema berechnen").clicked() {
                                        append_expr = Some(format!("Extremum({})", ref_str));
                                        ui.close();
                                    }
                                    if ui.button("Wendepunkte berechnen").clicked() {
                                        append_expr = Some(format!("Wendepunkt({})", ref_str));
                                        ui.close();
                                    }
                                    if ui.button("Tangente bei x = 1").clicked() {
                                        append_expr = Some(format!("Tangente(1, {})", ref_str));
                                        ui.close();
                                    }
                                    if ui.button("Integral auf [0, 2]").clicked() {
                                        append_expr = Some(format!("Integral({}, 0, 2)", ref_str));
                                        ui.close();
                                    }
                                    ui.separator();
                                }

                                ui.label(section_heading("LINIENSTIL & FARBE", dark_mode));
                                for st in LineStyle2D::ALL {
                                    ui.radio_value(
                                        &mut self.rows[i].line_style,
                                        st,
                                        st.label_de(),
                                    );
                                }
                                ui.add(
                                    Slider::new(&mut self.rows[i].line_width, 1.0..=5.0)
                                        .text("Stärke"),
                                );
                                ui.horizontal(|ui| {
                                    for (ci, &pal_c) in PLOT_PALETTE.iter().enumerate() {
                                        let (r, cr) = ui.allocate_exact_size(
                                            Vec2::splat(16.0),
                                            Sense::click(),
                                        );
                                        ui.painter().circle_filled(r.center(), 6.5, pal_c);
                                        if cr.clicked() {
                                            self.rows[i].color_idx = ci;
                                        }
                                    }
                                });
                                ui.separator();
                                if ui.button("Zeile duplizieren").clicked() {
                                    append_expr = Some(self.rows[i].expr.clone());
                                    ui.close();
                                }
                                if ui.button("Löschen").clicked() {
                                    remove_idx = Some(i);
                                    ui.close();
                                }
                            });

                            if ui.small_button("×").clicked() {
                                remove_idx = Some(i);
                            }
                        });

                        // Clean inline result / parameter / command output inside row card
                        match &classified[i] {
                            ClassifiedPlot2D::ExplicitY {
                                derived_note: Some(note),
                                ..
                            } => {
                                ui.label(
                                    RichText::new(format!("→ {}", note))
                                        .monospace()
                                        .size(12.0)
                                        .color(text_muted(dark_mode)),
                                );
                            }
                            ClassifiedPlot2D::ExplicitY { .. } => {
                                let missing = detect_unbound_sliders(&self.rows[i].expr, env);
                                if !missing.is_empty() {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.small("Schieberegler:");
                                        for m in missing {
                                            if ui.small_button(format!("+ {}", m)).clicked() {
                                                add_slider_name = Some(m);
                                            }
                                        }
                                    });
                                }
                            }
                            ClassifiedPlot2D::DefiniteIntegral { a, b, area, .. } => {
                                ui.label(
                                    RichText::new(format!(
                                        "∫ [{} .. {}] = {}",
                                        format_clean_f64(*a),
                                        format_clean_f64(*b),
                                        format_clean_f64(*area)
                                    ))
                                    .monospace()
                                    .strong()
                                    .size(12.5)
                                    .color(accent_primary(dark_mode)),
                                );
                            }
                            ClassifiedPlot2D::PointList { summary, .. } => {
                                ui.label(
                                    RichText::new(summary)
                                        .monospace()
                                        .size(12.0)
                                        .color(accent_primary(dark_mode)),
                                );
                            }
                            ClassifiedPlot2D::ScalarResult { text } => {
                                ui.label(
                                    RichText::new(text)
                                        .monospace()
                                        .strong()
                                        .size(13.0)
                                        .color(text_primary(dark_mode)),
                                );
                            }
                            ClassifiedPlot2D::Parametric { .. } => {
                                ui.horizontal(|ui| {
                                    ui.small("t ∈");
                                    ui.add(DragValue::new(&mut self.rows[i].t_min).speed(0.1));
                                    ui.small("bis");
                                    ui.add(DragValue::new(&mut self.rows[i].t_max).speed(0.1));
                                });
                            }
                            ClassifiedPlot2D::PointOrVec { x, y, .. } => {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.rows[i].as_vector, "Als Vektor");
                                    ui.small(format!(
                                        "|v| = {}",
                                        format_clean_f64(x.hypot(*y))
                                    ));
                                });
                            }
                            ClassifiedPlot2D::Error(err) if !self.rows[i].expr.trim().is_empty() => {
                                let missing = detect_unbound_sliders(&self.rows[i].expr, env);
                                if !missing.is_empty() {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.small("Schieberegler:");
                                        for m in missing {
                                            if ui.small_button(format!("+ {}", m)).clicked() {
                                                add_slider_name = Some(m);
                                            }
                                        }
                                    });
                                } else {
                                    ui.colored_label(
                                        Color32::from_rgb(239, 68, 68),
                                        RichText::new(err).size(11.5),
                                    );
                                }
                            }
                            _ => {}
                        }
                    });
                    ui.add_space(4.0);
                }

                if open_table {
                    self.sidebar_tab = Sidebar2DTab::Table;
                }

                if let Some(idx) = remove_idx {
                    if self.rows.len() > 1 {
                        self.rows.remove(idx);
                        self.active_row = self.active_row.min(self.rows.len() - 1);
                    } else {
                        self.rows[0].expr.clear();
                    }
                }

                if let Some(new_e) = append_expr {
                    let next_col = self.rows.len() % PLOT_PALETTE.len();
                    self.rows.push(GraphRow2D::new(new_e, next_col));
                    self.active_row = self.rows.len() - 1;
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

                ui.horizontal(|ui| {
                    if ui.button("+ Eingabe hinzufügen").clicked() {
                        let next_col = self.rows.len() % PLOT_PALETTE.len();
                        self.rows.push(GraphRow2D::new("", next_col));
                        self.active_row = self.rows.len() - 1;
                    }
                    if ui.button("+ Schieberegler").clicked() {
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

                // Render Sliders ONLY when present!
                if !self.sliders.is_empty() {
                    ui.add_space(8.0);
                    ui.label(section_heading("SCHIEBEREGLER", dark_mode));
                    let mut rem_sl = None;
                    for (si, sl) in self.sliders.iter_mut().enumerate() {
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let p_txt = if sl.animating { "Stopp" } else { "Start" };
                                if ui.small_button(p_txt).clicked() {
                                    sl.animating = !sl.animating;
                                }
                                ui.monospace(format!(
                                    "{} = {}",
                                    sl.name,
                                    format_clean_f64(sl.value)
                                ));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("×").clicked() {
                                        rem_sl = Some(si);
                                    }
                                    ui.add(DragValue::new(&mut sl.max).speed(0.2));
                                    ui.small("..");
                                    ui.add(DragValue::new(&mut sl.min).speed(0.2));
                                });
                            });
                            ui.add(Slider::new(&mut sl.value, sl.min..=sl.max));
                        });
                        ui.add_space(3.0);
                    }
                    if let Some(si) = rem_sl {
                        self.sliders.remove(si);
                    }
                }

                // Also list constructed Geometric Objects if any exist!
                if !self.geo.points.is_empty() || !self.geo.shapes.is_empty() {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(section_heading("GEOMETRIE-OBJEKTE", dark_mode));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Geometrie löschen").clicked() {
                                self.geo.clear();
                                self.pending_geo_pts.clear();
                            }
                        });
                    });
                    card_frame(dark_mode).show(ui, |ui| {
                        for pt in &self.geo.points {
                            ui.monospace(format!(
                                "{} = ({}, {})",
                                pt.name,
                                format_clean_f64(pt.pos.x),
                                format_clean_f64(pt.pos.y)
                            ));
                        }
                        for sh in &self.geo.shapes {
                            let col = PLOT_PALETTE[sh.color_idx % PLOT_PALETTE.len()];
                            ui.colored_label(
                                col,
                                RichText::new(self.geo.shape_measurement(sh))
                                    .monospace()
                                    .size(12.0),
                            );
                        }
                    });
                }
            });
    }

    fn render_tools_panel(&mut self, ui: &mut Ui, dark_mode: bool) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Active tool instruction banner
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(
                        RichText::new(self.active_tool.label())
                            .strong()
                            .color(accent_primary(dark_mode)),
                    );
                    ui.small(self.active_tool.hint());
                    if self.active_tool == CanvasTool2D::CircleFixedRadius {
                        ui.horizontal(|ui| {
                            ui.small("Radius r =");
                            ui.add(
                                DragValue::new(&mut self.fixed_circle_radius)
                                    .speed(0.1)
                                    .range(0.05..=200.0),
                            );
                        });
                    }
                    if self.active_tool.needed_points() > 1 {
                        ui.small(format!(
                            "Gewählte Punkte: {} / {}",
                            self.pending_geo_pts.len(),
                            self.active_tool.needed_points()
                        ));
                    }
                });

                ui.add_space(6.0);
                let categories: &[(&str, &[CanvasTool2D])] = &[
                    (
                        "GRUNDWERKZEUGE & ANALYSE",
                        &[
                            CanvasTool2D::Move,
                            CanvasTool2D::Inspector,
                            CanvasTool2D::Point,
                            CanvasTool2D::Midpoint,
                        ],
                    ),
                    (
                        "LINIEN, VEKTOREN & KONSTRUKTION",
                        &[
                            CanvasTool2D::Segment,
                            CanvasTool2D::Line,
                            CanvasTool2D::Ray,
                            CanvasTool2D::Vector,
                            CanvasTool2D::Perpendicular,
                            CanvasTool2D::Parallel,
                            CanvasTool2D::PerpBisector,
                            CanvasTool2D::AngleBisector,
                        ],
                    ),
                    (
                        "KREISE, VIELECKE, WINKEL & SPIEGELUNG",
                        &[
                            CanvasTool2D::CirclePoint,
                            CanvasTool2D::CircleFixedRadius,
                            CanvasTool2D::Circumcircle,
                            CanvasTool2D::Triangle,
                            CanvasTool2D::Angle,
                            CanvasTool2D::ReflectLine,
                            CanvasTool2D::ReflectPoint,
                        ],
                    ),
                ];

                for (cat_title, tools) in categories {
                    ui.label(section_heading(cat_title, dark_mode));
                    card_frame(dark_mode).show(ui, |ui| {
                        for &t in *tools {
                            if ui
                                .selectable_label(self.active_tool == t, t.label())
                                .clicked()
                            {
                                self.active_tool = t;
                                self.pending_geo_pts.clear();
                            }
                        }
                    });
                    ui.add_space(6.0);
                }

                if !self.geo.points.is_empty() || !self.geo.shapes.is_empty() {
                    if ui.button("Alle Konstruktionen löschen").clicked() {
                        self.geo.clear();
                        self.pending_geo_pts.clear();
                    }
                }
            });
    }

    fn render_table_panel(
        &mut self,
        ui: &mut Ui,
        env: &EvalEnv,
        classified: &[ClassifiedPlot2D],
        dark_mode: bool,
    ) {
        card_frame(dark_mode).show(ui, |ui| {
            ui.label(section_heading("WERTEBEREICH FÜR X", dark_mode));
            Grid::new("table2d_cfg_grid")
                .num_columns(2)
                .spacing([10.0, 5.0])
                .show(ui, |ui| {
                    ui.label("Startwert x:");
                    ui.add(DragValue::new(&mut self.table_start).speed(0.5));
                    ui.end_row();

                    ui.label("Endwert x:");
                    ui.add(DragValue::new(&mut self.table_end).speed(0.5));
                    ui.end_row();

                    ui.label("Schrittweite Δx:");
                    ui.add(
                        DragValue::new(&mut self.table_step)
                            .speed(0.1)
                            .range(0.01..=100.0),
                    );
                    ui.end_row();
                });
            ui.checkbox(
                &mut self.plot_table_points,
                "Punkte im Koordinatensystem hervorheben",
            );
        });

        ui.add_space(6.0);

        // Collect all explicit Y functions
        let funcs: Vec<(String, &Expr, Color32)> = classified
            .iter()
            .enumerate()
            .filter_map(|(i, cl)| {
                if !self.rows[i].visible {
                    return None;
                }
                if let ClassifiedPlot2D::ExplicitY {
                    func_name, expr, ..
                } = cl
                {
                    let title = func_name
                        .clone()
                        .map(|n| format!("{}(x)", n))
                        .unwrap_or_else(|| format!("y_{}", i + 1));
                    let col = PLOT_PALETTE[self.rows[i].color_idx % PLOT_PALETTE.len()];
                    Some((title, expr, col))
                } else {
                    None
                }
            })
            .collect();

        if funcs.is_empty() {
            ui.add_space(16.0);
            ui.label(
                RichText::new("Gib unter 'Algebra' mindestens eine Funktion f(x) ein, um eine Wertetabelle zu erzeugen.")
                    .size(12.5)
                    .color(text_muted(dark_mode)),
            );
            return;
        }

        ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            card_frame(dark_mode).show(ui, |ui| {
                Grid::new("geogebra_value_table")
                    .striped(true)
                    .spacing([18.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("x").monospace().strong());
                        for (name, _, col) in &funcs {
                            ui.colored_label(*col, RichText::new(name).monospace().strong());
                        }
                        ui.end_row();

                        let mut sub = env.clone();
                        let step = self.table_step.max(0.01);
                        let mut x = self.table_start;
                        let mut guard = 0;
                        while x <= self.table_end + 1e-9 && guard < 200 {
                            ui.monospace(format_clean_f64(x));
                            sub.set_var("x", x);
                            for (_, expr, _) in &funcs {
                                let val_s = sub
                                    .eval_real(expr)
                                    .map(format_clean_f64)
                                    .unwrap_or_else(|_| "—".into());
                                ui.monospace(val_s);
                            }
                            ui.end_row();
                            x += step;
                            guard += 1;
                        }
                    });
            });
        });
    }

    fn handle_canvas_interaction(
        &mut self,
        ui: &Ui,
        rect: egui::Rect,
        response: &egui::Response,
    ) {
        // Scroll Zoom (Shift+Scroll zooms Y-axis independently just like GeoGebra!)
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                    let f = (scroll as f64 * 0.0022).exp();
                    let shift = ui.input(|i| i.modifiers.shift);
                    if shift {
                        self.cam.lock_aspect = false;
                        self.cam.zoom_at(rect, ptr, 1.0, f);
                    } else {
                        self.cam.zoom_at(rect, ptr, f, f);
                    }
                }
            }
        }

        let hit_geo_point = |screen_pos: Pos2, scene: &GeoScene2D, cam: &Camera2D| -> Option<usize> {
            let mut best = None;
            let mut best_d = 13.0_f32;
            for pt in &scene.points {
                let sp = cam.world_to_screen(rect, pt.pos.x, pt.pos.y);
                let d = sp.distance(screen_pos);
                if d < best_d {
                    best_d = d;
                    best = Some(pt.id);
                }
            }
            best
        };

        if matches!(self.active_tool, CanvasTool2D::Move | CanvasTool2D::Inspector) {
            if response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    self.dragging_geo_pt = hit_geo_point(pos, &self.geo, &self.cam);
                }
            }
            if response.dragged() {
                if let Some(pid) = self.dragging_geo_pt {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let (wx, wy) = self.cam.screen_to_world(rect, pos);
                        if let Some(pt) = self.geo.get_point_mut(pid) {
                            pt.pos = Point2::new(wx, wy);
                        }
                    }
                } else {
                    self.cam.pan_pixels(response.drag_delta());
                }
            }
            if response.drag_stopped() {
                self.dragging_geo_pt = None;
            }
        } else if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let pid = if let Some(existing) = hit_geo_point(pos, &self.geo, &self.cam) {
                    existing
                } else {
                    let (wx, wy) = self.cam.screen_to_world(rect, pos);
                    self.geo.add_point(Point2::new(wx, wy))
                };

                let cidx = self.geo.shapes.len() % PLOT_PALETTE.len();
                if self.active_tool == CanvasTool2D::CircleFixedRadius {
                    self.geo.add_shape(
                        GeoShapeKind::CircleRadius {
                            center: pid,
                            radius: self.fixed_circle_radius,
                        },
                        cidx,
                    );
                } else if self.active_tool != CanvasTool2D::Point {
                    self.pending_geo_pts.push(pid);
                    if self.pending_geo_pts.len() >= self.active_tool.needed_points() {
                        let p = self.pending_geo_pts.clone();
                        self.pending_geo_pts.clear();
                        match self.active_tool {
                            CanvasTool2D::Midpoint => {
                                self.geo.add_midpoint(p[0], p[1]);
                            }
                            CanvasTool2D::Segment => {
                                self.geo.add_shape(
                                    GeoShapeKind::Segment { a: p[0], b: p[1] },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Line => {
                                self.geo.add_shape(
                                    GeoShapeKind::Line { a: p[0], b: p[1] },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Ray => {
                                self.geo.add_shape(
                                    GeoShapeKind::Ray { a: p[0], b: p[1] },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Vector => {
                                self.geo.add_shape(
                                    GeoShapeKind::Vector2D { a: p[0], b: p[1] },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Perpendicular => {
                                self.geo.add_shape(
                                    GeoShapeKind::Perpendicular {
                                        line_a: p[0],
                                        line_b: p[1],
                                        through: p[2],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Parallel => {
                                self.geo.add_shape(
                                    GeoShapeKind::Parallel {
                                        line_a: p[0],
                                        line_b: p[1],
                                        through: p[2],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::PerpBisector => {
                                self.geo.add_shape(
                                    GeoShapeKind::PerpBisector { a: p[0], b: p[1] },
                                    cidx,
                                );
                            }
                            CanvasTool2D::AngleBisector => {
                                self.geo.add_shape(
                                    GeoShapeKind::AngleBisector {
                                        a: p[0],
                                        vertex: p[1],
                                        c: p[2],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::CirclePoint => {
                                self.geo.add_shape(
                                    GeoShapeKind::CircleThrough {
                                        center: p[0],
                                        rim: p[1],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Circumcircle => {
                                self.geo.add_shape(
                                    GeoShapeKind::Circumcircle {
                                        a: p[0],
                                        b: p[1],
                                        c: p[2],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Triangle => {
                                self.geo.add_shape(
                                    GeoShapeKind::Triangle {
                                        a: p[0],
                                        b: p[1],
                                        c: p[2],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::Angle => {
                                self.geo.add_shape(
                                    GeoShapeKind::Angle {
                                        a: p[0],
                                        vertex: p[1],
                                        c: p[2],
                                    },
                                    cidx,
                                );
                            }
                            CanvasTool2D::ReflectLine => {
                                self.geo.add_line_reflection(p[0], p[1], p[2]);
                            }
                            CanvasTool2D::ReflectPoint => {
                                self.geo.add_point_reflection(p[0], p[1]);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    fn draw_geo_layer(&self, painter: &egui::Painter, rect: egui::Rect) {
        let draw_inf_line = |a: Point2, b: Point2, col: Color32| {
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let len = dx.hypot(dy);
            if len < 1e-10 {
                return;
            }
            let far = 2500.0 / self.cam.scale_x.min(self.cam.scale_y).max(1e-3);
            let p1 = Point2::new(a.x - dx / len * far, a.y - dy / len * far);
            let p2 = Point2::new(a.x + dx / len * far, a.y + dy / len * far);
            painter.line_segment(
                [
                    self.cam.world_to_screen(rect, p1.x, p1.y),
                    self.cam.world_to_screen(rect, p2.x, p2.y),
                ],
                Stroke::new(2.0, col),
            );
        };

        for sh in &self.geo.shapes {
            let col = PLOT_PALETTE[sh.color_idx % PLOT_PALETTE.len()];
            match &sh.kind {
                GeoShapeKind::Segment { a, b } => {
                    if let (Some(pa), Some(pb)) =
                        (self.geo.get_point(*a), self.geo.get_point(*b))
                    {
                        painter.line_segment(
                            [
                                self.cam.world_to_screen(rect, pa.pos.x, pa.pos.y),
                                self.cam.world_to_screen(rect, pb.pos.x, pb.pos.y),
                            ],
                            Stroke::new(2.3, col),
                        );
                    }
                }
                GeoShapeKind::Ray { a, b } => {
                    if let (Some(pa), Some(pb)) =
                        (self.geo.get_point(*a), self.geo.get_point(*b))
                    {
                        let dx = pb.pos.x - pa.pos.x;
                        let dy = pb.pos.y - pa.pos.y;
                        let len = dx.hypot(dy);
                        if len > 1e-10 {
                            let far = 2500.0 / self.cam.scale_x.min(self.cam.scale_y).max(1e-3);
                            let p2 = Point2::new(pa.pos.x + dx / len * far, pa.pos.y + dy / len * far);
                            painter.line_segment(
                                [
                                    self.cam.world_to_screen(rect, pa.pos.x, pa.pos.y),
                                    self.cam.world_to_screen(rect, p2.x, p2.y),
                                ],
                                Stroke::new(2.1, col),
                            );
                        }
                    }
                }
                GeoShapeKind::Vector2D { a, b } => {
                    if let (Some(pa), Some(pb)) =
                        (self.geo.get_point(*a), self.geo.get_point(*b))
                    {
                        draw_2d_arrow(
                            painter,
                            self.cam.world_to_screen(rect, pa.pos.x, pa.pos.y),
                            self.cam.world_to_screen(rect, pb.pos.x, pb.pos.y),
                            col,
                            2.4,
                        );
                    }
                }
                GeoShapeKind::Line { a, b } => {
                    if let (Some(pa), Some(pb)) =
                        (self.geo.get_point(*a), self.geo.get_point(*b))
                    {
                        draw_inf_line(pa.pos, pb.pos, col);
                    }
                }
                GeoShapeKind::Perpendicular {
                    line_a,
                    line_b,
                    through,
                } => {
                    if let (Some(pa), Some(pb), Some(pt)) = (
                        self.geo.get_point(*line_a),
                        self.geo.get_point(*line_b),
                        self.geo.get_point(*through),
                    ) {
                        let dx = pb.pos.x - pa.pos.x;
                        let dy = pb.pos.y - pa.pos.y;
                        draw_inf_line(pt.pos, Point2::new(pt.pos.x - dy, pt.pos.y + dx), col);
                    }
                }
                GeoShapeKind::Parallel {
                    line_a,
                    line_b,
                    through,
                } => {
                    if let (Some(pa), Some(pb), Some(pt)) = (
                        self.geo.get_point(*line_a),
                        self.geo.get_point(*line_b),
                        self.geo.get_point(*through),
                    ) {
                        let dx = pb.pos.x - pa.pos.x;
                        let dy = pb.pos.y - pa.pos.y;
                        draw_inf_line(pt.pos, Point2::new(pt.pos.x + dx, pt.pos.y + dy), col);
                    }
                }
                GeoShapeKind::PerpBisector { a, b } => {
                    if let (Some(pa), Some(pb)) =
                        (self.geo.get_point(*a), self.geo.get_point(*b))
                    {
                        let mid = pa.pos.midpoint(pb.pos);
                        let dx = pb.pos.x - pa.pos.x;
                        let dy = pb.pos.y - pa.pos.y;
                        draw_inf_line(mid, Point2::new(mid.x - dy, mid.y + dx), col);
                    }
                }
                GeoShapeKind::AngleBisector { a, vertex, c } => {
                    if let (Some(pa), Some(pv), Some(pc)) = (
                        self.geo.get_point(*a),
                        self.geo.get_point(*vertex),
                        self.geo.get_point(*c),
                    ) {
                        let u = (pa.pos.x - pv.pos.x, pa.pos.y - pv.pos.y);
                        let v = (pc.pos.x - pv.pos.x, pc.pos.y - pv.pos.y);
                        let nu = u.0.hypot(u.1);
                        let nv = v.0.hypot(v.1);
                        if nu > 1e-9 && nv > 1e-9 {
                            let dir = Point2::new(
                                pv.pos.x + u.0 / nu + v.0 / nv,
                                pv.pos.y + u.1 / nu + v.1 / nv,
                            );
                            draw_inf_line(pv.pos, dir, col);
                        }
                    }
                }
                GeoShapeKind::CircleThrough { center, rim } => {
                    if let (Some(pc), Some(pr)) =
                        (self.geo.get_point(*center), self.geo.get_point(*rim))
                    {
                        let r = pc.pos.dist(pr.pos);
                        self.draw_world_circle(painter, rect, pc.pos, r, col);
                    }
                }
                GeoShapeKind::CircleRadius { center, radius } => {
                    if let Some(pc) = self.geo.get_point(*center) {
                        self.draw_world_circle(painter, rect, pc.pos, *radius, col);
                    }
                }
                GeoShapeKind::Circumcircle { a, b, c } => {
                    if let Some((center, r)) = self.geo.circumcircle_params(*a, *b, *c) {
                        self.draw_world_circle(painter, rect, center, r, col);
                    }
                }
                GeoShapeKind::Triangle { a, b, c } => {
                    if let (Some(pa), Some(pb), Some(pc)) = (
                        self.geo.get_point(*a),
                        self.geo.get_point(*b),
                        self.geo.get_point(*c),
                    ) {
                        let p1 = self.cam.world_to_screen(rect, pa.pos.x, pa.pos.y);
                        let p2 = self.cam.world_to_screen(rect, pb.pos.x, pb.pos.y);
                        let p3 = self.cam.world_to_screen(rect, pc.pos.x, pc.pos.y);
                        let cross = (p2.x - p1.x) * (p3.y - p1.y) - (p2.y - p1.y) * (p3.x - p1.x);
                        let pts = if cross >= 0.0 {
                            vec![p1, p2, p3]
                        } else {
                            vec![p1, p3, p2]
                        };
                        let fill =
                            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 34);
                        painter.add(Shape::convex_polygon(pts, fill, Stroke::new(2.2, col)));
                    }
                }
                GeoShapeKind::Angle { a, vertex, c } => {
                    if let (Some(deg), Some(pv)) = (
                        self.geo.angle_deg(*a, *vertex, *c),
                        self.geo.get_point(*vertex),
                    ) {
                        let vp = self.cam.world_to_screen(rect, pv.pos.x, pv.pos.y);
                        painter.circle_stroke(vp, 20.0, Stroke::new(1.8, col));
                        painter.text(
                            Pos2::new(vp.x + 22.0, vp.y - 8.0),
                            Align2::LEFT_BOTTOM,
                            format!("{}°", format_clean_f64(deg)),
                            FontId::proportional(12.0),
                            col,
                        );
                    }
                }
            }
        }

        for pt in &self.geo.points {
            let sp = self.cam.world_to_screen(rect, pt.pos.x, pt.pos.y);
            let selected = self.pending_geo_pts.contains(&pt.id);
            let col = if selected {
                Color32::from_rgb(245, 158, 11)
            } else {
                Color32::from_rgb(59, 130, 246)
            };
            painter.circle_filled(sp, if selected { 6.5 } else { 5.2 }, col);
            painter.circle_stroke(sp, 5.5, Stroke::new(1.4, Color32::WHITE));
            painter.text(
                Pos2::new(sp.x + 7.0, sp.y - 7.0),
                Align2::LEFT_BOTTOM,
                &pt.name,
                FontId::proportional(12.5),
                col,
            );
        }
    }

    fn draw_world_circle(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        center: Point2,
        r: f64,
        col: Color32,
    ) {
        if (self.cam.scale_x - self.cam.scale_y).abs() < 1e-6 {
            let cp = self.cam.world_to_screen(rect, center.x, center.y);
            painter.circle_stroke(cp, (r * self.cam.scale_x) as f32, Stroke::new(2.1, col));
        } else {
            let mut pts = Vec::with_capacity(97);
            for k in 0..=96 {
                let a = std::f64::consts::TAU * (k as f64) / 96.0;
                pts.push(self.cam.world_to_screen(
                    rect,
                    center.x + r * a.cos(),
                    center.y + r * a.sin(),
                ));
            }
            painter.add(Shape::line(pts, Stroke::new(2.1, col)));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_hover_hud(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        hover_pos: Pos2,
        all_specials: &[SpecialPoint],
        explicit_curves: &[(Expr, Color32)],
        env: &EvalEnv,
        dark_mode: bool,
    ) {
        let hud_bg = if dark_mode {
            Color32::from_rgba_unmultiplied(20, 24, 33, 236)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 242)
        };
        let border_col = border_hairline(dark_mode);

        // 1. Snap to Special Point if within 13 px
        let mut snapped: Option<&SpecialPoint> = None;
        let mut best_d = 13.0_f32;
        for sp in all_specials {
            let p = self.cam.world_to_screen(rect, sp.x, sp.y);
            let d = p.distance(hover_pos);
            if d < best_d {
                best_d = d;
                snapped = Some(sp);
            }
        }

        if let Some(sp) = snapped {
            let p = self.cam.world_to_screen(rect, sp.x, sp.y);
            painter.circle_stroke(p, 7.5, Stroke::new(2.0, sp.color));
            let label = format!(
                "{}: ({}, {})",
                sp.kind.label_de(),
                format_clean_f64(sp.x),
                format_clean_f64(sp.y)
            );
            let galley =
                painter.layout_no_wrap(label, FontId::monospace(11.5), text_primary(dark_mode));
            let tip_pos = Pos2::new(
                (p.x + 12.0).min(rect.right() - galley.size().x - 20.0),
                (p.y - 30.0).max(rect.top() + 8.0),
            );
            let box_rect =
                egui::Rect::from_min_size(tip_pos, galley.size() + Vec2::new(14.0, 10.0));
            painter.rect(
                box_rect,
                CornerRadius::same(6),
                hud_bg,
                Stroke::new(1.2, sp.color),
                egui::StrokeKind::Inside,
            );
            painter.galley(
                box_rect.min + Vec2::new(7.0, 5.0),
                galley,
                text_primary(dark_mode),
            );
            return;
        }

        // 2. Function Inspector Mode: snap to closest explicit curve at cursor X and show (x, f(x)) + slope f'(x)!
        let (wx, wy) = self.cam.screen_to_world(rect, hover_pos);
        if self.active_tool == CanvasTool2D::Inspector && !explicit_curves.is_empty() {
            let mut sub = env.clone();
            sub.set_var("x", wx);
            let mut best_curve: Option<(&Expr, Color32, f64, f32)> = None;
            for (expr, col) in explicit_curves {
                if let Ok(cy) = sub.eval_real(expr) {
                    if cy.is_finite() {
                        let cp = self.cam.world_to_screen(rect, wx, cy);
                        let dy_px = (cp.y - hover_pos.y).abs();
                        if best_curve.map_or(true, |b| dy_px < b.3) {
                            best_curve = Some((expr, *col, cy, dy_px));
                        }
                    }
                }
            }
            if let Some((expr, col, cy, _)) = best_curve {
                let cp = self.cam.world_to_screen(rect, wx, cy);
                painter.circle_filled(cp, 5.5, col);
                painter.circle_stroke(cp, 5.5, Stroke::new(1.5, Color32::WHITE));
                let d1 = differentiate_nth(expr, "x", 1);
                let slope = sub.eval_real(&d1).unwrap_or(f64::NAN);
                let info = format!(
                    "x = {}  |  f(x) = {}  |  Steigung f'(x) = {}",
                    format_clean_f64(wx),
                    format_clean_f64(cy),
                    format_clean_f64(slope)
                );
                let galley =
                    painter.layout_no_wrap(info, FontId::monospace(11.5), text_primary(dark_mode));
                let badge = egui::Rect::from_min_size(
                    Pos2::new(rect.left() + 12.0, rect.bottom() - 34.0),
                    galley.size() + Vec2::new(16.0, 10.0),
                );
                painter.rect(
                    badge,
                    CornerRadius::same(6),
                    hud_bg,
                    Stroke::new(1.2, col),
                    egui::StrokeKind::Inside,
                );
                painter.galley(badge.min + Vec2::new(8.0, 5.0), galley, text_primary(dark_mode));
                return;
            }
        }

        // 3. Subtle coordinate readout in bottom-left (adapts across infinite zoom levels)
        let coord_str = format!(
            "x = {}   y = {}",
            calculing_render::camera2d::format_coord_adaptive(wx, 1.0 / self.cam.scale_x),
            calculing_render::camera2d::format_coord_adaptive(wy, 1.0 / self.cam.scale_y),
        );
        let galley = painter.layout_no_wrap(coord_str, FontId::monospace(11.0), text_muted(dark_mode));
        let badge = egui::Rect::from_min_size(
            Pos2::new(rect.left() + 10.0, rect.bottom() - 28.0),
            galley.size() + Vec2::new(12.0, 6.0),
        );
        painter.rect(
            badge,
            CornerRadius::same(5),
            hud_bg,
            Stroke::new(1.0, border_col),
            egui::StrokeKind::Inside,
        );
        painter.galley(badge.min + Vec2::new(6.0, 3.0), galley, text_muted(dark_mode));
    }

    fn draw_viewport_toolbar(&mut self, ui: &mut Ui, rect: egui::Rect, dark_mode: bool) {
        let ctrl_rect = egui::Rect::from_min_size(
            Pos2::new((rect.right() - 520.0).max(rect.left() + 8.0), rect.top() + 10.0),
            Vec2::new((rect.width() - 20.0).min(508.0), 34.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(ctrl_rect), |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                Frame::NONE
                    .fill(if dark_mode {
                        Color32::from_rgba_unmultiplied(24, 28, 37, 232)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 240)
                    })
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                    .corner_radius(CornerRadius::same(7))
                    .inner_margin(Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .small_button("Standardansicht")
                                .on_hover_text("Ursprung zentrieren & 1:1 Skalierung")
                                .clicked()
                            {
                                self.cam.reset_home();
                            }
                            if ui.small_button("+").clicked() {
                                self.cam.zoom_at(rect, rect.center(), 1.25, 1.25);
                            }
                            if ui.small_button("−").clicked() {
                                self.cam.zoom_at(rect, rect.center(), 0.8, 0.8);
                            }
                            if !self.cam.lock_aspect && ui.small_button("1:1").clicked() {
                                self.cam.equalize_axes();
                            }
                            ui.toggle_value(&mut self.cam.polar_grid, "Polar");
                            ui.toggle_value(&mut self.cam.pi_ticks_x, "π");
                            ui.toggle_value(&mut self.cam.show_grid, "Gitter");
                            ui.toggle_value(&mut self.show_special_points, "Punkte")
                                .on_hover_text("Nullstellen, Extrema, Wendepunkte & Schnittpunkte");
                        });
                    });
            });
        });
    }
}

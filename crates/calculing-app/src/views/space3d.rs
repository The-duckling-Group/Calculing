use crate::keypad::KeypadAction;
use crate::theme::{
    accent_primary, algebra_row_frame, border_hairline, card_frame, section_heading, PLOT_PALETTE,
};
use calculing_core::ast::{format_clean_f64, parse_expr, parse_statement, BinaryOp, CompOp, Expr, Statement};
use calculing_core::eval::EvalEnv;
use calculing_core::linalg::Vec3;
use calculing_core::solids3d::{build_revolution_x, SolidKind, SolidParams};
use calculing_render::engine3d::{Camera3D, Colormap3D, Scene3DBuffer};
use egui::{
    Align, CentralPanel, Color32, ComboBox, CornerRadius, DragValue, FontId, Frame, Grid, Key,
    Layout, Margin, Panel, Pos2, RichText, ScrollArea, Sense, Slider, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sidebar3DTab {
    Algebra,
    ToolsSolids,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExprRow3D {
    pub expr: String,
    pub visible: bool,
    pub color_idx: usize,
    pub colormap: Colormap3D,
    pub opacity: f32,
    pub wireframe: bool,
    pub resolution: usize,
    pub as_vector: bool,
    pub t_min: f64,
    pub t_max: f64,
}

impl ExprRow3D {
    pub fn new(expr: impl Into<String>, color_idx: usize) -> Self {
        Self {
            expr: expr.into(),
            visible: true,
            color_idx,
            colormap: Colormap3D::GeoCobaltTeal,
            opacity: 0.90,
            wireframe: true,
            resolution: 34,
            as_vector: false,
            t_min: 0.0,
            t_max: std::f64::consts::TAU,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolidObject3D {
    pub params: SolidParams,
    pub visible: bool,
    pub color_idx: usize,
    pub opacity: f32,
    pub show_faces: bool,
    pub show_wireframe: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevolutionObject3D {
    pub func_expr: String,
    pub a: f64,
    pub b: f64,
    pub visible: bool,
    pub color_idx: usize,
    pub opacity: f32,
    pub wireframe: bool,
}

fn default_auto_extent() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space3DState {
    pub sidebar_tab: Sidebar3DTab,
    pub cam: Camera3D,
    pub extent: f64,
    #[serde(default = "default_auto_extent")]
    pub auto_extent: bool,
    pub rows: Vec<ExprRow3D>,
    pub active_row: usize,
    pub solids: Vec<SolidObject3D>,
    pub revolutions: Vec<RevolutionObject3D>,
    // Tool builder inputs for Solids of Revolution
    pub rev_draft_expr: String,
    pub rev_draft_a: f64,
    pub rev_draft_b: f64,
}

impl Default for Space3DState {
    fn default() -> Self {
        // Starts 100% clean — crisp 3D coordinate system and empty Algebra input!
        Self {
            sidebar_tab: Sidebar3DTab::Algebra,
            cam: Camera3D::default(),
            extent: 5.0,
            auto_extent: true,
            rows: vec![ExprRow3D::new("", 0)],
            active_row: 0,
            solids: Vec::new(),
            revolutions: Vec::new(),
            rev_draft_expr: "sqrt(x)".into(),
            rev_draft_a: 0.0,
            rev_draft_b: 4.0,
        }
    }
}

enum Classified3D {
    Empty,
    VarAssign(String, f64),
    ExplicitZ(Expr),
    Implicit3D(Expr),
    SpaceCurve(Expr, Expr, Expr),
    PointOrVec3D(Option<String>, Vec3, bool),
    Error(String),
}

fn classify_3d_row(raw: &str, env: &mut EvalEnv, as_vec_hint: bool) -> Classified3D {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Classified3D::Empty;
    }
    let stmt = match parse_statement(trimmed) {
        Ok(s) => s,
        Err(e) => return Classified3D::Error(e),
    };

    match stmt {
        Statement::FuncDef { name, params, body } => {
            env.funcs.insert(
                name,
                calculing_core::eval::UserFunction {
                    params: params.clone(),
                    body: body.clone(),
                },
            );
            if params.len() <= 2 {
                Classified3D::ExplicitZ(body)
            } else {
                Classified3D::Empty
            }
        }
        Statement::Comparison { lhs, op, rhs } => {
            let mut r_vars = BTreeSet::new();
            rhs.collect_free_vars(&mut r_vars);

            if op == CompOp::Eq {
                // `z = f(x, y)` explicit surface
                if lhs == Expr::Var("z".into()) && !r_vars.contains("z") {
                    return Classified3D::ExplicitZ(rhs);
                }
                // Named 3D point or vector: `P = (1, 2, 3)` or `u = (2, -1, 3)`
                if let (Expr::Var(pname), Expr::Tuple(items)) = (&lhs, &rhs) {
                    if items.len() == 3 {
                        if let (Ok(x), Ok(y), Ok(z)) = (
                            env.eval_real(&items[0]),
                            env.eval_real(&items[1]),
                            env.eval_real(&items[2]),
                        ) {
                            let is_vec = pname
                                .chars()
                                .next()
                                .map(|c| c.is_lowercase())
                                .unwrap_or(false)
                                || as_vec_hint;
                            return Classified3D::PointOrVec3D(
                                Some(pname.clone()),
                                Vec3::new(x, y, z),
                                is_vec,
                            );
                        }
                    }
                }
                // Scalar variable: `a = 2`
                if let Expr::Var(vname) = &lhs {
                    if !matches!(vname.as_str(), "x" | "y" | "z")
                        && !r_vars.contains("x")
                        && !r_vars.contains("y")
                        && !r_vars.contains("z")
                        && !r_vars.contains("t")
                    {
                        if let Ok(val) = env.eval_real(&rhs) {
                            env.set_var(vname.clone(), val);
                            return Classified3D::VarAssign(vname.clone(), val);
                        }
                    }
                }
            }

            // General 3D Implicit Equation `F(x, y, z) = G(x, y, z)` (planes, spheres, cylinders, cones, hyperboloids!)
            let diff = Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(lhs),
                right: Box::new(rhs),
            };
            Classified3D::Implicit3D(diff)
        }
        Statement::Expr(expr) => {
            if let Expr::Tuple(items) = &expr {
                if items.len() == 3 {
                    let mut vars = BTreeSet::new();
                    expr.collect_free_vars(&mut vars);
                    if vars.contains("t") {
                        return Classified3D::SpaceCurve(
                            items[0].clone(),
                            items[1].clone(),
                            items[2].clone(),
                        );
                    }
                    if let (Ok(x), Ok(y), Ok(z)) = (
                        env.eval_real(&items[0]),
                        env.eval_real(&items[1]),
                        env.eval_real(&items[2]),
                    ) {
                        return Classified3D::PointOrVec3D(None, Vec3::new(x, y, z), as_vec_hint);
                    }
                }
            }
            Classified3D::ExplicitZ(expr)
        }
    }
}

impl Space3DState {
    pub fn apply_keypad(&mut self, action: &KeypadAction) {
        if self.rows.is_empty() {
            self.rows.push(ExprRow3D::new("", 0));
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
                self.rows.push(ExprRow3D::new("", next_col));
                self.active_row = self.rows.len() - 1;
            }
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, base_env: &EvalEnv, dark_mode: bool, dt: f32) {
        if self.cam.auto_rotate {
            self.cam.yaw += (dt as f64) * 0.55;
            ui.ctx().request_repaint();
        }

        let mut env = base_env.clone();
        let mut classified = Vec::with_capacity(self.rows.len());
        for row in &self.rows {
            classified.push(classify_3d_row(&row.expr, &mut env, row.as_vector));
        }

        // LEFT GEOGEBRA 3D SIDEBAR (Algebra | 3D-Körper & Werkzeuge)
        Panel::left("space3d_studio_sidebar")
            .default_size(385.0)
            .min_size(300.0)
            .max_size(530.0)
            .show(ui, |ui| {
                ui.add_space(3.0);
                ui.columns(2, |cols| {
                    cols[0].selectable_value(
                        &mut self.sidebar_tab,
                        Sidebar3DTab::Algebra,
                        "Algebra (3D)",
                    );
                    cols[1].selectable_value(
                        &mut self.sidebar_tab,
                        Sidebar3DTab::ToolsSolids,
                        "3D-Körper & Werkzeuge",
                    );
                });
                ui.separator();

                match self.sidebar_tab {
                    Sidebar3DTab::Algebra => {
                        self.render_3d_algebra(ui, &env, &classified, dark_mode);
                    }
                    Sidebar3DTab::ToolsSolids => {
                        self.render_3d_tools(ui, dark_mode);
                    }
                }
            });

        // MAIN 3D Z-UP VIEWPORT
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let scroll_y = if response.hovered() {
                    ui.input(|i| i.smooth_scroll_delta.y)
                } else {
                    0.0
                };
                self.cam.handle_mouse(&response, scroll_y);

                let eff_extent = if self.auto_extent {
                    (self.cam.distance * 0.37).clamp(1e-280, 1e+280)
                } else {
                    self.extent.abs().max(1e-280)
                };

                let painter = ui.painter_at(rect);
                let mut scene = Scene3DBuffer::new(rect, self.cam.clone());
                scene.add_reference_frame(eff_extent, dark_mode);

                // 1. Render Algebra 3D Expressions
                for (i, row) in self.rows.iter().enumerate() {
                    if !row.visible {
                        continue;
                    }
                    let col = PLOT_PALETTE[row.color_idx % PLOT_PALETTE.len()];
                    match &classified[i] {
                        Classified3D::ExplicitZ(expr) => {
                            scene.add_surface_z_fxy(
                                expr,
                                &env,
                                eff_extent,
                                row.resolution,
                                row.colormap,
                                col,
                                row.opacity,
                                row.wireframe,
                            );
                        }
                        Classified3D::Implicit3D(diff) => {
                            scene.add_implicit_surface_3d(
                                diff,
                                &env,
                                eff_extent,
                                (row.resolution / 2).clamp(12, 24),
                                col,
                                row.opacity,
                                row.wireframe,
                            );
                        }
                        Classified3D::SpaceCurve(xe, ye, ze) => {
                            scene.add_space_curve(
                                xe,
                                ye,
                                ze,
                                row.t_min,
                                row.t_max,
                                &env,
                                col,
                                2.8,
                            );
                        }
                        Classified3D::PointOrVec3D(name, pt, as_vec) => {
                            let lbl = match name {
                                Some(n) => format!("{} {}", n, pt.format_pretty()),
                                None => pt.format_pretty(),
                            };
                            if *as_vec {
                                scene.add_arrow(Vec3::ZERO, *pt, col, 2.8, Some(lbl));
                            } else {
                                scene.add_point(*pt, 5.2, col, Some(lbl));
                            }
                        }
                        _ => {}
                    }
                }

                // 2. Render 3D Geometric Solids
                for sol in &self.solids {
                    if !sol.visible {
                        continue;
                    }
                    let mesh = sol.params.generate_mesh();
                    let col = PLOT_PALETTE[sol.color_idx % PLOT_PALETTE.len()];
                    scene.add_mesh(
                        &mesh,
                        col,
                        sol.opacity,
                        sol.show_faces,
                        sol.show_wireframe,
                    );
                }

                // 3. Render Solids of Revolution
                for rev in &self.revolutions {
                    if !rev.visible {
                        continue;
                    }
                    if let Ok(expr) = parse_expr(&rev.func_expr) {
                        if let Ok((mesh, _)) =
                            build_revolution_x(&expr, &env, rev.a, rev.b, 28, 24)
                        {
                            let col = PLOT_PALETTE[rev.color_idx % PLOT_PALETTE.len()];
                            scene.add_mesh(&mesh, col, rev.opacity, true, rev.wireframe);
                        }
                    }
                }

                scene.render(&painter, dark_mode);

                // Clean Top-Right 3D Viewport Controls (auto-sized right-aligned pill)
                let hud_rect = egui::Rect::from_min_size(
                    Pos2::new((rect.right() - 565.0).max(rect.left() + 8.0), rect.top() + 10.0),
                    Vec2::new((rect.width() - 20.0).min(553.0), 34.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(hud_rect), |ui| {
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
                                    if ui.small_button("Standard").clicked() {
                                        self.cam.reset_home();
                                    }
                                    if ui.small_button("+").clicked() {
                                        self.cam.zoom_by(0.8);
                                    }
                                    if ui.small_button("−").clicked() {
                                        self.cam.zoom_by(1.25);
                                    }
                                    if ui.small_button("XY").clicked() {
                                        self.cam.yaw = -std::f64::consts::FRAC_PI_2;
                                        self.cam.pitch = 1.49;
                                    }
                                    if ui.small_button("XZ").clicked() {
                                        self.cam.yaw = -std::f64::consts::FRAC_PI_2;
                                        self.cam.pitch = 0.05;
                                    }
                                    if ui.small_button("YZ").clicked() {
                                        self.cam.yaw = 0.0;
                                        self.cam.pitch = 0.05;
                                    }
                                    ui.toggle_value(&mut self.cam.auto_rotate, "Drehen");
                                    ui.toggle_value(&mut self.cam.orthographic, "Ortho");
                                    ui.toggle_value(&mut self.cam.show_xy_plane, "Ebene");
                                    ui.toggle_value(&mut self.cam.show_box, "Box");
                                });
                            });
                    });
                });
            });
    }

    fn render_3d_algebra(
        &mut self,
        ui: &mut Ui,
        env: &EvalEnv,
        classified: &[Classified3D],
        dark_mode: bool,
    ) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut remove_row = None;
                let mut add_empty_row = false;

                for i in 0..self.rows.len() {
                    let col = PLOT_PALETTE[self.rows[i].color_idx % PLOT_PALETTE.len()];
                    let active = self.active_row == i;

                    algebra_row_frame(dark_mode, active, col).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (dot_rect, dot_resp) =
                                ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
                            let fill = if self.rows[i].visible && !self.rows[i].expr.trim().is_empty() {
                                col
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().circle(
                                dot_rect.center(),
                                7.0,
                                fill,
                                Stroke::new(1.8, col),
                            );
                            if dot_resp.clicked() {
                                self.rows[i].visible = !self.rows[i].visible;
                            }
                            if dot_resp.secondary_clicked() {
                                self.rows[i].color_idx =
                                    (self.rows[i].color_idx + 1) % PLOT_PALETTE.len();
                            }

                            let te = TextEdit::singleline(&mut self.rows[i].expr)
                                .hint_text("+ 3D-Eingabe...  (z.B. sin(x)*cos(y), x^2+y^2+z^2=9)")
                                .font(FontId::monospace(13.5))
                                .frame(Frame::NONE)
                                .desired_width((ui.available_width() - 78.0).max(60.0));
                            let resp = ui.add(te);
                            if resp.gained_focus() || resp.changed() {
                                self.active_row = i;
                            }
                            if resp.lost_focus() && ui.input(|inp| inp.key_pressed(Key::Enter)) {
                                if i + 1 == self.rows.len() && !self.rows[i].expr.trim().is_empty() {
                                    add_empty_row = true;
                                }
                            }

                            ui.menu_button("⋯", |ui| {
                                ui.set_min_width(180.0);
                                ui.label(section_heading("DARSTELLUNG", dark_mode));
                                ComboBox::from_id_salt(("cmap3d", i))
                                    .selected_text(self.rows[i].colormap.label())
                                    .show_ui(ui, |ui| {
                                        for cm in Colormap3D::ALL {
                                            ui.selectable_value(
                                                &mut self.rows[i].colormap,
                                                cm,
                                                cm.label(),
                                            );
                                        }
                                    });
                                ui.checkbox(&mut self.rows[i].wireframe, "Drahtgitter auf Fläche");
                                ui.add(
                                    Slider::new(&mut self.rows[i].opacity, 0.15..=1.0)
                                        .text("Deckkraft"),
                                );
                                ui.add(
                                    Slider::new(&mut self.rows[i].resolution, 16..=56)
                                        .text("Auflösung"),
                                );
                                ui.horizontal(|ui| {
                                    for (ci, &pal_c) in PLOT_PALETTE.iter().enumerate() {
                                        let (r, cr) =
                                            ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                                        ui.painter().circle_filled(r.center(), 6.5, pal_c);
                                        if cr.clicked() {
                                            self.rows[i].color_idx = ci;
                                        }
                                    }
                                });
                            });

                            if ui.small_button("×").clicked() {
                                remove_row = Some(i);
                            }
                        });

                        match &classified[i] {
                            Classified3D::VarAssign(name, val) => {
                                ui.small(format!("Parameter {} = {}", name, format_clean_f64(*val)));
                            }
                            Classified3D::Implicit3D(_) => {
                                ui.small("Implizite 3D-Fläche / Ebene");
                            }
                            Classified3D::SpaceCurve(_, _, _) => {
                                ui.horizontal(|ui| {
                                    ui.small("t ∈");
                                    ui.add(DragValue::new(&mut self.rows[i].t_min).speed(0.1));
                                    ui.small("bis");
                                    ui.add(DragValue::new(&mut self.rows[i].t_max).speed(0.1));
                                });
                            }
                            Classified3D::PointOrVec3D(_, v, _) => {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.rows[i].as_vector, "Als 3D-Vektor");
                                    ui.small(format!("|v| = {}", format_clean_f64(v.norm())));
                                });
                            }
                            Classified3D::Error(e) if !self.rows[i].expr.trim().is_empty() => {
                                ui.colored_label(
                                    Color32::from_rgb(239, 68, 68),
                                    RichText::new(e).size(11.5),
                                );
                            }
                            _ => {}
                        }
                    });
                    ui.add_space(4.0);
                }

                if let Some(ri) = remove_row {
                    if self.rows.len() > 1 {
                        self.rows.remove(ri);
                        self.active_row = self.active_row.min(self.rows.len() - 1);
                    } else {
                        self.rows[0].expr.clear();
                    }
                }
                if add_empty_row {
                    let next_col = self.rows.len() % PLOT_PALETTE.len();
                    self.rows.push(ExprRow3D::new("", next_col));
                    self.active_row = self.rows.len() - 1;
                }

                ui.horizontal(|ui| {
                    if ui.button("+ 3D-Ausdruck hinzufügen").clicked() {
                        let next_col = self.rows.len() % PLOT_PALETTE.len();
                        self.rows.push(ExprRow3D::new("", next_col));
                        self.active_row = self.rows.len() - 1;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(6.0);
                        if !self.auto_extent {
                            ui.add(
                                DragValue::new(&mut self.extent)
                                    .speed(0.2)
                                    .range(1e-100..=1e100)
                                    .prefix("±"),
                            );
                        }
                        ui.checkbox(&mut self.auto_extent, "Auto-Zoom")
                            .on_hover_text("Passt Achsen- und Flächenbereich beim Rein-/Rauszoomen unendlich mit an");
                    });
                });

                // Render added 3D Solids right inside the Algebra list!
                if !self.solids.is_empty() {
                    ui.add_space(8.0);
                    ui.label(section_heading("3D-KÖRPER IN DER SZENE", dark_mode));
                    let mut remove_solid = None;
                    for (si, sol) in self.solids.iter_mut().enumerate() {
                        let col = PLOT_PALETTE[sol.color_idx % PLOT_PALETTE.len()];
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut sol.visible, "");
                                ui.colored_label(
                                    col,
                                    RichText::new(sol.params.kind.label_de()).strong(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("×").clicked() {
                                        remove_solid = Some(si);
                                    }
                                    if ui.small_button("Farbe").clicked() {
                                        sol.color_idx = (sol.color_idx + 1) % PLOT_PALETTE.len();
                                    }
                                    ui.checkbox(&mut sol.show_wireframe, "Kanten");
                                    ui.checkbox(&mut sol.show_faces, "Flächen");
                                });
                            });

                            solid_param_sliders_ui(ui, &mut sol.params);

                            let m = sol.params.compute_metrics();
                            ui.separator();
                            Grid::new(("solid_m_grid", si))
                                .num_columns(2)
                                .spacing([12.0, 3.0])
                                .show(ui, |ui| {
                                    ui.small("Volumen V:");
                                    ui.monospace(format!(
                                        "{}   ({})",
                                        format_clean_f64(m.volume),
                                        m.formula_v
                                    ));
                                    ui.end_row();

                                    ui.small("Oberfläche O:");
                                    ui.monospace(format!(
                                        "{}   ({})",
                                        format_clean_f64(m.surface_area),
                                        m.formula_a
                                    ));
                                    ui.end_row();

                                    ui.small(format!("{}:", m.extra_label));
                                    ui.monospace(format_clean_f64(m.extra_value));
                                    ui.end_row();

                                    if let Some((v, e, f)) = m.euler_vef {
                                        ui.small("Euler E−K+F:");
                                        ui.monospace(format!("{} − {} + {} = 2", v, e, f));
                                        ui.end_row();
                                    }
                                });
                        });
                        ui.add_space(4.0);
                    }
                    if let Some(si) = remove_solid {
                        self.solids.remove(si);
                    }
                }

                // Render Solids of Revolution
                if !self.revolutions.is_empty() {
                    ui.add_space(8.0);
                    ui.label(section_heading("ROTATIONSKÖRPER (X-ACHSE)", dark_mode));
                    let mut remove_rev = None;
                    for (ri, rev) in self.revolutions.iter_mut().enumerate() {
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut rev.visible, "");
                                ui.monospace(format!("f(x) = {}", rev.func_expr));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("×").clicked() {
                                        remove_rev = Some(ri);
                                    }
                                    ui.checkbox(&mut rev.wireframe, "Gitter");
                                });
                            });
                            ui.horizontal(|ui| {
                                ui.small("Intervall:");
                                ui.add(DragValue::new(&mut rev.a).speed(0.1).prefix("a = "));
                                ui.add(DragValue::new(&mut rev.b).speed(0.1).prefix("b = "));
                            });
                            if let Ok(ex) = parse_expr(&rev.func_expr) {
                                if let Ok((_, vol)) =
                                    build_revolution_x(&ex, env, rev.a, rev.b, 16, 16)
                                {
                                    ui.label(
                                        RichText::new(format!(
                                            "Rotationsvolumen V = π ∫ f(x)² dx = {}",
                                            format_clean_f64(vol)
                                        ))
                                        .monospace()
                                        .size(12.0)
                                        .color(accent_primary(dark_mode)),
                                    );
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                    if let Some(ri) = remove_rev {
                        self.revolutions.remove(ri);
                    }
                }
            });
    }

    fn render_3d_tools(&mut self, ui: &mut Ui, dark_mode: bool) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(section_heading("GEOMETRISCHE 3D-KÖRPER EINFÜGEN", dark_mode));
                card_frame(dark_mode).show(ui, |ui| {
                    ui.small("Klicke auf einen Körper, um ihn mit Live-Maßen in die 3D-Szene einzufügen:");
                    ui.add_space(4.0);
                    Grid::new("add_solids_grid")
                        .num_columns(2)
                        .spacing([8.0, 6.0])
                        .show(ui, |ui| {
                            for (idx, kind) in SolidKind::ALL.iter().enumerate() {
                                if ui
                                    .add_sized(
                                        Vec2::new(165.0, 29.0),
                                        egui::Button::new(kind.label_de()),
                                    )
                                    .clicked()
                                {
                                    let mut params = SolidParams::default();
                                    params.reset_defaults_for_kind(*kind);
                                    let col_idx =
                                        (self.solids.len() + self.rows.len()) % PLOT_PALETTE.len();
                                    self.solids.push(SolidObject3D {
                                        params,
                                        visible: true,
                                        color_idx: col_idx,
                                        opacity: 0.88,
                                        show_faces: true,
                                        show_wireframe: true,
                                    });
                                    self.sidebar_tab = Sidebar3DTab::Algebra;
                                }
                                if (idx + 1) % 2 == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });

                ui.add_space(10.0);
                ui.label(section_heading("ROTATIONSKÖRPER UM DIE X-ACHSE", dark_mode));
                card_frame(dark_mode).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.small("f(x) =");
                        ui.text_edit_singleline(&mut self.rev_draft_expr);
                    });
                    ui.horizontal(|ui| {
                        ui.small("a =");
                        ui.add(DragValue::new(&mut self.rev_draft_a).speed(0.2));
                        ui.small("b =");
                        ui.add(DragValue::new(&mut self.rev_draft_b).speed(0.2));
                    });
                    if ui.button("Rotationskörper erstellen").clicked() {
                        let col_idx =
                            (self.revolutions.len() + self.solids.len() + 2) % PLOT_PALETTE.len();
                        self.revolutions.push(RevolutionObject3D {
                            func_expr: self.rev_draft_expr.clone(),
                            a: self.rev_draft_a,
                            b: self.rev_draft_b,
                            visible: true,
                            color_idx: col_idx,
                            opacity: 0.86,
                            wireframe: true,
                        });
                        self.sidebar_tab = Sidebar3DTab::Algebra;
                    }
                });

                ui.add_space(10.0);
                ui.label(section_heading("SCHNELLVORLAGEN (3D-ALGEBRA)", dark_mode));
                card_frame(dark_mode).show(ui, |ui| {
                    for (lbl, ex) in [
                        ("Sattelfläche z = 0.25(x² − y²)", "z = 0.25 * (x^2 - y^2)"),
                        ("Wellenfeld sin(√(x²+y²))", "z = 1.8 * sin(sqrt(x^2 + y^2))"),
                        ("Implizite Kugel x² + y² + z² = 9", "x^2 + y^2 + z^2 = 9"),
                        ("Einschaliges Hyperboloid", "x^2 + y^2 - z^2 = 2"),
                        ("Ebene 2x − y + 2z = 3", "2x - y + 2z = 3"),
                        ("3D-Helix Raumkurve", "(2.5*cos(t), 2.5*sin(t), 0.35*t - 2)"),
                    ] {
                        if ui.button(lbl).clicked() {
                            if self.rows.len() == 1 && self.rows[0].expr.trim().is_empty() {
                                self.rows[0].expr = ex.into();
                            } else {
                                let col_i = self.rows.len() % PLOT_PALETTE.len();
                                self.rows.push(ExprRow3D::new(ex, col_i));
                            }
                            self.sidebar_tab = Sidebar3DTab::Algebra;
                        }
                    }
                });
            });
    }
}

fn solid_param_sliders_ui(ui: &mut Ui, solid: &mut SolidParams) {
    match solid.kind {
        SolidKind::Cube
        | SolidKind::Tetrahedron
        | SolidKind::Octahedron
        | SolidKind::Dodecahedron
        | SolidKind::Icosahedron => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=6.0).text("Kante a"));
        }
        SolidKind::Sphere => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=5.0).text("Radius r"));
        }
        SolidKind::Cuboid => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=6.0).text("Breite a"));
            ui.add(Slider::new(&mut solid.p2, 0.2..=6.0).text("Tiefe b"));
            ui.add(Slider::new(&mut solid.p3, 0.2..=6.0).text("Höhe c"));
        }
        SolidKind::Cylinder | SolidKind::Cone => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=4.5).text("Radius r"));
            ui.add(Slider::new(&mut solid.p2, 0.2..=6.5).text("Höhe h"));
        }
        SolidKind::Frustum => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=4.5).text("r₁ unten"));
            ui.add(Slider::new(&mut solid.p2, 0.1..=4.5).text("r₂ oben"));
            ui.add(Slider::new(&mut solid.p3, 0.2..=6.0).text("Höhe h"));
        }
        SolidKind::Pyramid => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=6.0).text("Grundkante a"));
            ui.add(Slider::new(&mut solid.p2, 0.2..=6.5).text("Höhe h"));
        }
        SolidKind::Prism => {
            ui.add(Slider::new(&mut solid.p1, 0.2..=4.5).text("Umkreis r"));
            ui.add(Slider::new(&mut solid.p2, 0.2..=6.0).text("Höhe h"));
            ui.add(
                Slider::new(&mut solid.p3, 3.0..=12.0)
                    .step_by(1.0)
                    .text("Ecken n"),
            );
        }
        SolidKind::Torus => {
            ui.add(Slider::new(&mut solid.p1, 0.5..=4.5).text("Hauptradius R"));
            ui.add(Slider::new(&mut solid.p2, 0.1..=2.2).text("Rohrradius r"));
        }
    }
    ui.horizontal(|ui| {
        ui.small("Position:");
        ui.add(DragValue::new(&mut solid.center.x).speed(0.1).prefix("x:"));
        ui.add(DragValue::new(&mut solid.center.y).speed(0.1).prefix("y:"));
        ui.add(DragValue::new(&mut solid.center.z).speed(0.1).prefix("z:"));
    });
}

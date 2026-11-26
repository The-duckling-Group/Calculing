use crate::keypad::KeypadAction;
use crate::theme::{card_frame, ACCENT_GOLD, ACCENT_SKY, ACCENT_TEAL, PLOT_PALETTE};
use calculing_core::ast::{format_clean_f64, parse_expr, parse_statement, Statement};
use calculing_core::eval::EvalEnv;
use calculing_core::solids3d::{SolidKind, SolidParams};
use calculing_render::engine3d::{Camera3D, Colormap3D, Scene3DBuffer};
use egui::{
    CentralPanel, Color32, ComboBox, CornerRadius, DragValue, FontId, Frame, Margin, Panel, Pos2,
    RichText, ScrollArea, Sense, Slider, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurfaceLayer3D {
    pub expr: String,
    pub visible: bool,
    pub colormap: Colormap3D,
    pub color_idx: usize,
    pub opacity: f32,
    pub wireframe: bool,
    pub resolution: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceCurve3D {
    pub x_expr: String,
    pub y_expr: String,
    pub z_expr: String,
    pub t_min: f64,
    pub t_max: f64,
    pub visible: bool,
    pub color_idx: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space3DState {
    pub cam: Camera3D,
    pub extent: f64,
    pub surfaces: Vec<SurfaceLayer3D>,
    pub curves: Vec<SpaceCurve3D>,
    pub show_solid: bool,
    pub solid: SolidParams,
    pub solid_opacity: f32,
    pub solid_wireframe: bool,
    pub solid_faces: bool,
    pub solid_color_idx: usize,
}

impl Default for Space3DState {
    fn default() -> Self {
        Self {
            cam: Camera3D::default(),
            extent: 4.5,
            surfaces: vec![SurfaceLayer3D {
                expr: "z = 1.6 * sin(sqrt(x^2 + y^2) * 1.4) / (1 + 0.12*(x^2 + y^2))".into(),
                visible: true,
                colormap: Colormap3D::ObsidianGold,
                color_idx: 0,
                opacity: 0.90,
                wireframe: true,
                resolution: 36,
            }],
            curves: vec![SpaceCurve3D {
                x_expr: "3.2 * cos(t)".into(),
                y_expr: "3.2 * sin(t)".into(),
                z_expr: "0.28 * t - 1.8".into(),
                t_min: 0.0,
                t_max: 12.566,
                visible: false,
                color_idx: 3,
            }],
            show_solid: true,
            solid: {
                let mut s = SolidParams::default();
                s.reset_defaults_for_kind(SolidKind::Icosahedron);
                s.center.z = 2.2;
                s.p1 = 1.5;
                s
            },
            solid_opacity: 0.88,
            solid_wireframe: true,
            solid_faces: true,
            solid_color_idx: 1,
        }
    }
}

impl Space3DState {
    pub fn apply_keypad(&mut self, action: &KeypadAction) {
        if self.surfaces.is_empty() {
            return;
        }
        match action {
            KeypadAction::None => {}
            KeypadAction::Insert(s) => self.surfaces[0].expr.push_str(s),
            KeypadAction::Backspace => {
                self.surfaces[0].expr.pop();
            }
            KeypadAction::Clear => self.surfaces[0].expr.clear(),
            KeypadAction::Submit => {}
        }
    }

    pub fn load_preset(&mut self, idx: usize) {
        match idx {
            0 => *self = Self::default(),
            1 => {
                // Hyperbolisches Paraboloid (Sattelfläche)
                self.surfaces = vec![SurfaceLayer3D {
                    expr: "z = 0.22 * (x^2 - y^2)".into(),
                    visible: true,
                    colormap: Colormap3D::TealOcean,
                    color_idx: 1,
                    opacity: 0.92,
                    wireframe: true,
                    resolution: 36,
                }];
                self.show_solid = false;
                self.curves[0].visible = false;
            }
            2 => {
                // 3D Körper-Studio Solo (Torus / Platonische Körper)
                for s in &mut self.surfaces {
                    s.visible = false;
                }
                self.curves[0].visible = false;
                self.show_solid = true;
                self.solid.center = calculing_core::linalg::Vec3::ZERO;
                self.solid.reset_defaults_for_kind(SolidKind::Torus);
                self.cam.distance = 9.5;
            }
            3 => {
                // Kleeblattknoten (Trefoil Knot) + Kugel
                for s in &mut self.surfaces {
                    s.visible = false;
                }
                self.curves = vec![SpaceCurve3D {
                    x_expr: "(sin(t) + 2*sin(2t)) * 1.1".into(),
                    y_expr: "(cos(t) - 2*cos(2t)) * 1.1".into(),
                    z_expr: "-sin(3t) * 1.4".into(),
                    t_min: 0.0,
                    t_max: std::f64::consts::TAU,
                    visible: true,
                    color_idx: 0,
                }];
                self.show_solid = true;
                self.solid.center = calculing_core::linalg::Vec3::ZERO;
                self.solid.reset_defaults_for_kind(SolidKind::Sphere);
                self.solid.p1 = 1.05;
            }
            _ => {}
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, env: &EvalEnv, dark_mode: bool, dt: f32) {
        if self.cam.auto_rotate {
            self.cam.yaw += (dt as f64) * 0.55;
            ui.ctx().request_repaint();
        }

        Panel::left("space3d_sidebar")
            .default_size(385.0)
            .min_size(300.0)
            .max_size(530.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("+ 3D-Fläche z=f(x,y)").clicked() {
                        let col_i = self.surfaces.len() % PLOT_PALETTE.len();
                        self.surfaces.push(SurfaceLayer3D {
                            expr: "z = 0.5 * cos(x) * sin(y)".into(),
                            visible: true,
                            colormap: Colormap3D::Emerald,
                            color_idx: col_i,
                            opacity: 0.88,
                            wireframe: true,
                            resolution: 32,
                        });
                    }
                    ComboBox::from_id_salt("space3d_presets")
                        .selected_text("3D-Szenen")
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(false, "Wellenfeld & Ikosaeder").clicked() {
                                self.load_preset(0);
                            }
                            if ui.selectable_label(false, "Sattelfläche z = x² - y²").clicked() {
                                self.load_preset(1);
                            }
                            if ui.selectable_label(false, "3D-Körper Studio (Solo)").clicked() {
                                self.load_preset(2);
                            }
                            if ui.selectable_label(false, "Kleeblattknoten & Kugel").clicked() {
                                self.load_preset(3);
                            }
                        });
                });

                ui.add_space(4.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // 1. 3D Geometric Solids Studio (GeoGebra 3D Körper!)
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(
                                    &mut self.show_solid,
                                    RichText::new("3D-Körper & Volumen-Rechner")
                                        .strong()
                                        .color(ACCENT_GOLD),
                                );
                            });

                            if self.show_solid {
                                ui.add_space(4.0);
                                let mut current_kind = self.solid.kind;
                                ComboBox::from_label("Körper-Typ")
                                    .selected_text(current_kind.label_de())
                                    .width(210.0)
                                    .show_ui(ui, |ui| {
                                        for k in SolidKind::ALL {
                                            ui.selectable_value(&mut current_kind, k, k.label_de());
                                        }
                                    });
                                if current_kind != self.solid.kind {
                                    self.solid.reset_defaults_for_kind(current_kind);
                                }

                                // Dynamic dimension sliders tailored to the selected 3D solid
                                match self.solid.kind {
                                    SolidKind::Cube
                                    | SolidKind::Tetrahedron
                                    | SolidKind::Octahedron
                                    | SolidKind::Icosahedron => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.3..=6.0)
                                                .text("Kantenlänge a"),
                                        );
                                    }
                                    SolidKind::Sphere => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.3..=5.0)
                                                .text("Radius r"),
                                        );
                                    }
                                    SolidKind::Cuboid => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.3..=6.0)
                                                .text("Breite a"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p2, 0.3..=6.0)
                                                .text("Tiefe b"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p3, 0.3..=6.0)
                                                .text("Höhe c"),
                                        );
                                    }
                                    SolidKind::Cylinder | SolidKind::Cone => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.2..=4.5)
                                                .text("Radius r"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p2, 0.3..=6.5)
                                                .text("Höhe h"),
                                        );
                                    }
                                    SolidKind::Frustum => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.2..=4.5)
                                                .text("Radius unten r₁"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p2, 0.1..=4.5)
                                                .text("Radius oben r₂"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p3, 0.3..=6.0)
                                                .text("Höhe h"),
                                        );
                                    }
                                    SolidKind::Pyramid => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.3..=6.0)
                                                .text("Grundkante a"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p2, 0.3..=6.5)
                                                .text("Höhe h"),
                                        );
                                    }
                                    SolidKind::Prism => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.3..=4.5)
                                                .text("Umkreisradius r"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p2, 0.3..=6.0)
                                                .text("Höhe h"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p3, 3.0..=12.0)
                                                .step_by(1.0)
                                                .text("Eckenanzahl n"),
                                        );
                                    }
                                    SolidKind::Torus => {
                                        ui.add(
                                            Slider::new(&mut self.solid.p1, 0.6..=4.5)
                                                .text("Hauptradius R"),
                                        );
                                        ui.add(
                                            Slider::new(&mut self.solid.p2, 0.15..=2.2)
                                                .text("Rohrradius r"),
                                        );
                                    }
                                }

                                ui.horizontal(|ui| {
                                    ui.small("Zentrum:");
                                    ui.add(
                                        DragValue::new(&mut self.solid.center.x)
                                            .speed(0.1)
                                            .prefix("x:"),
                                    );
                                    ui.add(
                                        DragValue::new(&mut self.solid.center.y)
                                            .speed(0.1)
                                            .prefix("y:"),
                                    );
                                    ui.add(
                                        DragValue::new(&mut self.solid.center.z)
                                            .speed(0.1)
                                            .prefix("z:"),
                                    );
                                });

                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut self.solid_faces, "Flächen");
                                    ui.checkbox(&mut self.solid_wireframe, "Kantennetz");
                                    if ui.small_button("Farbe wechseln").clicked() {
                                        self.solid_color_idx =
                                            (self.solid_color_idx + 1) % PLOT_PALETTE.len();
                                    }
                                });

                                // Exact Analytical Metrics Box
                                let m = self.solid.compute_metrics();
                                ui.separator();
                                egui::Grid::new("solid_metrics_grid")
                                    .num_columns(2)
                                    .spacing([14.0, 4.0])
                                    .show(ui, |ui| {
                                        ui.label("Volumen V:");
                                        ui.label(
                                            RichText::new(format!(
                                                "{}   ({})",
                                                format_clean_f64(m.volume),
                                                m.formula_v
                                            ))
                                            .monospace()
                                            .strong()
                                            .color(ACCENT_GOLD),
                                        );
                                        ui.end_row();

                                        ui.label("Oberfläche O:");
                                        ui.label(
                                            RichText::new(format!(
                                                "{}   ({})",
                                                format_clean_f64(m.surface_area),
                                                m.formula_a
                                            ))
                                            .monospace()
                                            .strong()
                                            .color(ACCENT_TEAL),
                                        );
                                        ui.end_row();

                                        if let Some(lat) = m.lateral_area {
                                            ui.label("Mantelfläche M:");
                                            ui.monospace(format_clean_f64(lat));
                                            ui.end_row();
                                        }
                                        if let Some(base) = m.base_area {
                                            ui.label("Grundfläche G:");
                                            ui.monospace(format_clean_f64(base));
                                            ui.end_row();
                                        }
                                        ui.label(format!("{}:", m.extra_label));
                                        ui.monospace(format_clean_f64(m.extra_value));
                                        ui.end_row();

                                        if let Some((v, e, f)) = m.euler_vef {
                                            ui.label("Euler (E − K + F):");
                                            ui.monospace(format!(
                                                "{} − {} + {} = {}",
                                                v,
                                                e,
                                                f,
                                                (v as i32) - (e as i32) + (f as i32)
                                            ));
                                            ui.end_row();
                                        }
                                    });
                            }
                        });

                        ui.add_space(6.0);
                        ui.label(RichText::new("3D-Funktionen z = f(x, y)").strong());

                        let mut remove_surf = None;
                        for (i, surf) in self.surfaces.iter_mut().enumerate() {
                            card_frame(dark_mode).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut surf.visible, "");
                                    ui.add(
                                        TextEdit::singleline(&mut surf.expr)
                                            .font(FontId::monospace(13.0))
                                            .desired_width(ui.available_width() - 30.0),
                                    );
                                    if ui.small_button("×").clicked() {
                                        remove_surf = Some(i);
                                    }
                                });
                                if surf.visible {
                                    ui.horizontal(|ui| {
                                        ComboBox::from_id_salt(("surf_cmap", i))
                                            .selected_text(surf.colormap.label())
                                            .width(155.0)
                                            .show_ui(ui, |ui| {
                                                for cm in Colormap3D::ALL {
                                                    ui.selectable_value(
                                                        &mut surf.colormap,
                                                        cm,
                                                        cm.label(),
                                                    );
                                                }
                                            });
                                        ui.checkbox(&mut surf.wireframe, "Gitter");
                                    });
                                    ui.horizontal(|ui| {
                                        ui.small("Auflösung:");
                                        ui.add(Slider::new(&mut surf.resolution, 14..=56));
                                    });
                                }
                            });
                            ui.add_space(3.0);
                        }
                        if let Some(ri) = remove_surf {
                            self.surfaces.remove(ri);
                        }

                        // 3D Parametric Space Curves
                        ui.add_space(6.0);
                        ui.collapsing(
                            RichText::new("3D-Raumkurven r(t) = (x(t), y(t), z(t))").strong(),
                            |ui| {
                                for c in &mut self.curves {
                                    ui.checkbox(&mut c.visible, "Raumkurve anzeigen");
                                    ui.horizontal(|ui| {
                                        ui.monospace("x(t) =");
                                        ui.text_edit_singleline(&mut c.x_expr);
                                    });
                                    ui.horizontal(|ui| {
                                        ui.monospace("y(t) =");
                                        ui.text_edit_singleline(&mut c.y_expr);
                                    });
                                    ui.horizontal(|ui| {
                                        ui.monospace("z(t) =");
                                        ui.text_edit_singleline(&mut c.z_expr);
                                    });
                                    ui.horizontal(|ui| {
                                        ui.small("t ∈");
                                        ui.add(DragValue::new(&mut c.t_min).speed(0.1));
                                        ui.small("..");
                                        ui.add(DragValue::new(&mut c.t_max).speed(0.1));
                                    });
                                }
                            },
                        );

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.small("Szenengröße:");
                            ui.add(Slider::new(&mut self.extent, 2.0..=10.0));
                        });
                    });
            });

        // Interactive 3D Viewport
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

                let painter = ui.painter_at(rect);
                let mut scene = Scene3DBuffer::new(rect, self.cam.clone());
                scene.add_reference_frame(self.extent, dark_mode);

                // Render active z = f(x, y) surfaces
                for surf in &self.surfaces {
                    if !surf.visible {
                        continue;
                    }
                    if let Some(expr) = parse_z_surface_expr(&surf.expr) {
                        let col = PLOT_PALETTE[surf.color_idx % PLOT_PALETTE.len()];
                        scene.add_surface_z_fxy(
                            &expr,
                            env,
                            self.extent,
                            surf.resolution,
                            surf.colormap,
                            col,
                            surf.opacity,
                            surf.wireframe,
                        );
                    }
                }

                // Render active 3D space curves
                for c in &self.curves {
                    if !c.visible {
                        continue;
                    }
                    if let (Ok(xe), Ok(ye), Ok(ze)) = (
                        parse_expr(&c.x_expr),
                        parse_expr(&c.y_expr),
                        parse_expr(&c.z_expr),
                    ) {
                        let col = PLOT_PALETTE[c.color_idx % PLOT_PALETTE.len()];
                        scene.add_space_curve(&xe, &ye, &ze, c.t_min, c.t_max, env, col, 2.8);
                    }
                }

                // Render active 3D Geometric Solid
                if self.show_solid {
                    let mesh = self.solid.generate_mesh();
                    let col = PLOT_PALETTE[self.solid_color_idx % PLOT_PALETTE.len()];
                    scene.add_mesh(
                        &mesh,
                        col,
                        self.solid_opacity,
                        self.solid_faces,
                        self.solid_wireframe,
                    );
                }

                scene.render(&painter, dark_mode);

                // Top-right 3D Camera HUD
                let hud_rect = egui::Rect::from_min_size(
                    Pos2::new(rect.right() - 405.0, rect.top() + 10.0),
                    Vec2::new(395.0, 34.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(hud_rect), |ui| {
                    Frame::NONE
                        .fill(if dark_mode {
                            Color32::from_rgba_unmultiplied(22, 27, 38, 228)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 235)
                        })
                        .stroke(Stroke::new(1.0, Color32::from_rgb(52, 62, 82)))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.small_button("Iso").clicked() {
                                    self.cam.reset_home();
                                }
                                if ui.small_button("Oben XY").clicked() {
                                    self.cam.yaw = -std::f64::consts::FRAC_PI_2;
                                    self.cam.pitch = 1.49;
                                }
                                if ui.small_button("Vorne XZ").clicked() {
                                    self.cam.yaw = -std::f64::consts::FRAC_PI_2;
                                    self.cam.pitch = 0.05;
                                }
                                ui.toggle_value(&mut self.cam.auto_rotate, "Drehen");
                                ui.toggle_value(&mut self.cam.orthographic, "Ortho");
                                ui.toggle_value(&mut self.cam.show_xy_grid, "XY-Ebene");
                            });
                        });
                });

                // Bottom-left hint badge
                painter.text(
                    Pos2::new(rect.left() + 14.0, rect.bottom() - 12.0),
                    egui::Align2::LEFT_BOTTOM,
                    "Links ziehen: 3D-Orbit  |  Rechts ziehen: Verschieben  |  Mausrad: Zoom",
                    FontId::proportional(11.5),
                    ACCENT_SKY.gamma_multiply(0.85),
                );
            });
    }
}

fn parse_z_surface_expr(raw: &str) -> Option<calculing_core::ast::Expr> {
    let stmt = parse_statement(raw.trim()).ok()?;
    match stmt {
        Statement::Comparison { lhs, rhs, .. } => {
            if lhs == calculing_core::ast::Expr::Var("z".into()) {
                Some(rhs)
            } else {
                Some(lhs)
            }
        }
        Statement::FuncDef { body, .. } => Some(body),
        Statement::Expr(e) => Some(e),
    }
}

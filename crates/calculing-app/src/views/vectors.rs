use crate::theme::{card_frame, ACCENT_CORAL, ACCENT_GOLD, ACCENT_SKY, ACCENT_TEAL};
use calculing_core::ast::format_clean_f64;
use calculing_core::linalg::{Line3D, Plane3D, Vec3};
use calculing_render::engine3d::{Camera3D, Scene3DBuffer};
use egui::{
    CentralPanel, Color32, CornerRadius, DragValue, Frame, Margin, Panel, Pos2, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorLabState {
    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
    pub scalar_k: f64,
    pub lock_2d: bool,
    pub show_sum: bool,
    pub show_diff: bool,
    pub show_cross: bool,
    pub show_parallelogram: bool,
    pub show_projection: bool,
    pub show_w_and_spat: bool,
    pub show_plane_and_line: bool,
    pub plane: Plane3D,
    pub line: Line3D,
    pub test_point: Vec3,
    pub cam: Camera3D,
}

impl Default for VectorLabState {
    fn default() -> Self {
        Self {
            u: Vec3::new(3.0, 1.0, 1.5),
            v: Vec3::new(0.8, 3.2, 0.6),
            w: Vec3::new(-1.0, 0.8, 2.8),
            scalar_k: 1.5,
            lock_2d: false,
            show_sum: true,
            show_diff: false,
            show_cross: true,
            show_parallelogram: true,
            show_projection: true,
            show_w_and_spat: false,
            show_plane_and_line: false,
            plane: Plane3D {
                normal: Vec3::new(1.0, 1.0, 2.0),
                d: 4.0,
            },
            line: Line3D {
                origin: Vec3::new(-2.0, -1.5, 4.0),
                dir: Vec3::new(1.2, 1.0, -1.5),
            },
            test_point: Vec3::new(2.0, 2.0, 3.0),
            cam: {
                let mut c = Camera3D::default();
                c.distance = 12.0;
                c
            },
        }
    }
}

impl VectorLabState {
    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) {
        if self.lock_2d {
            self.u.z = 0.0;
            self.v.z = 0.0;
            self.w.z = 0.0;
        }

        let sum_uv = self.u.add(self.v);
        let diff_uv = self.u.sub(self.v);
        let cross_uv = self.u.cross(self.v);
        let dot_uv = self.u.dot(self.v);
        let angle_deg = self.u.angle_deg(self.v);
        let proj_u_on_v = self.u.project_onto(self.v);
        let spat = Vec3::triple_product(self.u, self.v, self.w);

        Panel::left("vectors_sidebar")
            .default_size(405.0)
            .min_size(320.0)
            .max_size(540.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Vektorrechnung & Analytische Geometrie")
                            .strong()
                            .color(ACCENT_GOLD),
                    );
                    ui.checkbox(&mut self.lock_2d, "2D (z=0)");
                });

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Vector Editors
                        card_frame(dark_mode).show(ui, |ui| {
                            vec3_editor(ui, "u =", &mut self.u, ACCENT_GOLD, self.lock_2d);
                            vec3_editor(ui, "v =", &mut self.v, ACCENT_TEAL, self.lock_2d);
                            if self.show_w_and_spat {
                                vec3_editor(ui, "w =", &mut self.w, ACCENT_SKY, self.lock_2d);
                            }
                            ui.horizontal(|ui| {
                                ui.small("Skalar k =");
                                ui.add(DragValue::new(&mut self.scalar_k).speed(0.1));
                                ui.small(format!(
                                    "k·u = {}",
                                    self.u.scale(self.scalar_k).format_pretty()
                                ));
                            });
                        });

                        ui.add_space(4.0);
                        // Visual Scene Toggles
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.label(RichText::new("3D-Visualisierung").strong().size(13.0));
                            ui.horizontal_wrapped(|ui| {
                                ui.checkbox(&mut self.show_sum, "u + v (Parallelogramm)");
                                ui.checkbox(&mut self.show_diff, "u − v");
                                ui.checkbox(&mut self.show_cross, "Kreuzprodukt u × v");
                                ui.checkbox(&mut self.show_parallelogram, "Fläche |u × v|");
                                ui.checkbox(&mut self.show_projection, "Projektion proj_v(u)");
                                ui.checkbox(&mut self.show_w_and_spat, "w & Spatprodukt");
                                ui.checkbox(&mut self.show_plane_and_line, "Ebene E & Gerade g");
                            });
                        });

                        ui.add_space(4.0);
                        // Live Vector Algebra Results
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.label(
                                RichText::new("Ergebnisse der Vektoroperationen")
                                    .strong()
                                    .size(13.0),
                            );
                            ui.separator();
                            egui::Grid::new("vec_results_grid")
                                .num_columns(2)
                                .spacing([12.0, 5.0])
                                .show(ui, |ui| {
                                    ui.label("Beträge |u|, |v|:");
                                    ui.monospace(format!(
                                        "|u| = {}  ,  |v| = {}",
                                        format_clean_f64(self.u.norm()),
                                        format_clean_f64(self.v.norm())
                                    ));
                                    ui.end_row();

                                    ui.label("Einheitsvektor u_0:");
                                    ui.monospace(self.u.normalize().format_pretty());
                                    ui.end_row();

                                    ui.label("Summe u + v:");
                                    ui.monospace(sum_uv.format_pretty());
                                    ui.end_row();

                                    ui.label("Differenz u − v:");
                                    ui.monospace(diff_uv.format_pretty());
                                    ui.end_row();

                                    ui.label("Skalarprodukt u · v:");
                                    ui.label(
                                        RichText::new(format_clean_f64(dot_uv))
                                            .monospace()
                                            .strong()
                                            .color(ACCENT_GOLD),
                                    );
                                    ui.end_row();

                                    ui.label("Winkel (u, v):");
                                    if let Some(deg) = angle_deg {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}°  ({} rad)",
                                                format_clean_f64(deg),
                                                format_clean_f64(deg.to_radians())
                                            ))
                                            .monospace()
                                            .strong()
                                            .color(ACCENT_TEAL),
                                        );
                                    } else {
                                        ui.monospace("undefiniert (Nullvektor)");
                                    }
                                    ui.end_row();

                                    ui.label("Kreuzprodukt u × v:");
                                    ui.label(
                                        RichText::new(cross_uv.format_pretty())
                                            .monospace()
                                            .strong()
                                            .color(ACCENT_CORAL),
                                    );
                                    ui.end_row();

                                    ui.label("Fläche (Parall. / Dreieck):");
                                    ui.monospace(format!(
                                        "A_par = {}  ,  A_tri = {}",
                                        format_clean_f64(self.u.parallelogram_area(self.v)),
                                        format_clean_f64(self.u.triangle_area(self.v))
                                    ));
                                    ui.end_row();

                                    if let Some(p) = proj_u_on_v {
                                        ui.label("Projektion proj_v(u):");
                                        ui.monospace(p.format_pretty());
                                        ui.end_row();
                                    }

                                    ui.label("Lagebeziehung:");
                                    let rel = if self.u.is_orthogonal(self.v) {
                                        "orthogonal (u ⊥ v)"
                                    } else if self.u.is_collinear(self.v) {
                                        "kollinear (u || v)"
                                    } else {
                                        "linear unabhängig"
                                    };
                                    ui.monospace(rel);
                                    ui.end_row();

                                    if self.show_w_and_spat {
                                        ui.label("Spatprodukt (u×v)·w:");
                                        ui.monospace(format!(
                                            "{}  (Volumen V = {})",
                                            format_clean_f64(spat),
                                            format_clean_f64(spat.abs())
                                        ));
                                        ui.end_row();
                                    }
                                });
                        });

                        // Analytic Geometry: Plane E & Line g
                        if self.show_plane_and_line {
                            ui.add_space(4.0);
                            card_frame(dark_mode).show(ui, |ui| {
                                ui.label(
                                    RichText::new("Ebene E & Gerade g im R³")
                                        .strong()
                                        .color(ACCENT_SKY),
                                );
                                vec3_editor(ui, "Normale n =", &mut self.plane.normal, ACCENT_SKY, false);
                                ui.horizontal(|ui| {
                                    ui.small("Rechte Seite d =");
                                    ui.add(DragValue::new(&mut self.plane.d).speed(0.2));
                                    if ui
                                        .small_button("E aus O, u, v aufspannen")
                                        .on_hover_text("n = u × v durch Ursprung")
                                        .clicked()
                                    {
                                        if cross_uv.norm() > 1e-8 {
                                            self.plane.normal = cross_uv;
                                            self.plane.d = 0.0;
                                        }
                                    }
                                });
                                ui.small(format!("E: {}", self.plane.koordinatenform()));
                                ui.small(format!("HNF: {}", self.plane.hesse_normalenform()));

                                ui.separator();
                                vec3_editor(ui, "Stützvektor p =", &mut self.line.origin, ACCENT_CORAL, false);
                                vec3_editor(ui, "Richtung r =", &mut self.line.dir, ACCENT_CORAL, false);
                                vec3_editor(ui, "Prüfpunkt P =", &mut self.test_point, ACCENT_GOLD, false);

                                let dist_pe = self.plane.distance_to_point(self.test_point);
                                let dist_pg = self.line.distance_to_point(self.test_point);
                                ui.monospace(format!(
                                    "Abstand d(P, E) = {}  |  d(P, g) = {}",
                                    format_clean_f64(dist_pe),
                                    format_clean_f64(dist_pg)
                                ));
                                if let Some((ipt, t_hit)) = self.plane.intersect_line(&self.line) {
                                    let ang = self.plane.angle_with_line_deg(&self.line).unwrap_or(0.0);
                                    ui.colored_label(
                                        ACCENT_GOLD,
                                        RichText::new(format!(
                                            "Schnittpunkt S = {} (t = {}, Winkel = {}°)",
                                            ipt.format_pretty(),
                                            format_clean_f64(t_hit),
                                            format_clean_f64(ang)
                                        ))
                                        .monospace(),
                                    );
                                } else {
                                    ui.monospace("Gerade g verläuft parallel zu Ebene E");
                                }
                            });
                        }
                    });
            });

        // Interactive 3D Vector Scene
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
                scene.add_reference_frame(5.0, dark_mode);

                // Shaded spanned parallelogram |u × v|
                if self.show_parallelogram && (self.u.cross(self.v).norm() > 1e-6) {
                    scene.add_shaded_triangle(
                        Vec3::ZERO,
                        self.u,
                        sum_uv,
                        ACCENT_TEAL,
                        72,
                        Stroke::NONE,
                    );
                    scene.add_shaded_triangle(
                        Vec3::ZERO,
                        sum_uv,
                        self.v,
                        ACCENT_TEAL,
                        72,
                        Stroke::NONE,
                    );
                }

                // Primary vectors u & v
                scene.add_arrow(
                    Vec3::ZERO,
                    self.u,
                    ACCENT_GOLD,
                    3.0,
                    Some(format!("u {}", self.u.format_pretty())),
                );
                scene.add_arrow(
                    Vec3::ZERO,
                    self.v,
                    ACCENT_TEAL,
                    3.0,
                    Some(format!("v {}", self.v.format_pretty())),
                );

                // Sum u + v + parallelogram helper segments
                if self.show_sum {
                    let helper_col = Color32::from_rgba_unmultiplied(200, 212, 230, 120);
                    scene.add_segment(self.u, sum_uv, Stroke::new(1.3, helper_col));
                    scene.add_segment(self.v, sum_uv, Stroke::new(1.3, helper_col));
                    scene.add_arrow(
                        Vec3::ZERO,
                        sum_uv,
                        Color32::from_rgb(74, 222, 128),
                        2.6,
                        Some("u + v".into()),
                    );
                }

                // Difference u - v (from tip of v to tip of u)
                if self.show_diff {
                    scene.add_arrow(
                        self.v,
                        self.u,
                        Color32::from_rgb(251, 146, 60),
                        2.4,
                        Some("u - v".into()),
                    );
                }

                // Cross product u × v
                if self.show_cross && cross_uv.norm() > 1e-6 {
                    scene.add_arrow(
                        Vec3::ZERO,
                        cross_uv,
                        ACCENT_CORAL,
                        2.9,
                        Some(format!("u × v {}", cross_uv.format_pretty())),
                    );
                }

                // Orthogonal Projection of u onto v
                if self.show_projection {
                    if let Some(proj) = proj_u_on_v {
                        scene.add_arrow(
                            Vec3::ZERO,
                            proj,
                            ACCENT_SKY,
                            2.6,
                            Some("proj_v(u)".into()),
                        );
                        scene.add_segment(
                            self.u,
                            proj,
                            Stroke::new(1.3, Color32::from_rgba_unmultiplied(56, 189, 248, 160)),
                        );
                    }
                }

                // Third vector w & parallelepiped edges
                if self.show_w_and_spat {
                    scene.add_arrow(Vec3::ZERO, self.w, ACCENT_SKY, 2.8, Some("w".into()));
                    let uw = self.u.add(self.w);
                    let vw = self.v.add(self.w);
                    let uvw = sum_uv.add(self.w);
                    let edge_c = Color32::from_rgba_unmultiplied(56, 189, 248, 95);
                    for (a, b) in [
                        (self.w, uw),
                        (self.w, vw),
                        (self.u, uw),
                        (self.v, vw),
                        (sum_uv, uvw),
                        (uw, uvw),
                        (vw, uvw),
                    ] {
                        scene.add_segment(a, b, Stroke::new(1.1, edge_c));
                    }
                }

                // Plane E & Line g
                if self.show_plane_and_line {
                    scene.add_plane_patch(&self.plane, 4.5, ACCENT_SKY, 68);
                    let l_a = self.line.point_at(-4.5);
                    let l_b = self.line.point_at(4.5);
                    scene.add_segment(l_a, l_b, Stroke::new(2.5, ACCENT_CORAL));
                    scene.add_point(
                        self.test_point,
                        5.0,
                        ACCENT_GOLD,
                        Some(format!("P {}", self.test_point.format_pretty())),
                    );
                    if let Some((ipt, _)) = self.plane.intersect_line(&self.line) {
                        scene.add_point(
                            ipt,
                            6.0,
                            Color32::from_rgb(74, 222, 128),
                            Some(format!("S {}", ipt.format_pretty())),
                        );
                    }
                }

                scene.render(&painter, dark_mode);

                // Camera quick-buttons HUD
                let hud_rect = egui::Rect::from_min_size(
                    Pos2::new(rect.right() - 285.0, rect.top() + 10.0),
                    Vec2::new(275.0, 34.0),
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
                                if ui.small_button("3D-Ansicht").clicked() {
                                    self.cam.reset_home();
                                }
                                if ui.small_button("2D-Draufsicht XY").clicked() {
                                    self.cam.yaw = -std::f64::consts::FRAC_PI_2;
                                    self.cam.pitch = 1.495;
                                    self.cam.orthographic = true;
                                }
                                ui.toggle_value(&mut self.cam.orthographic, "Ortho");
                            });
                        });
                });
            });
    }
}

fn vec3_editor(ui: &mut Ui, label: &str, v: &mut Vec3, color: Color32, lock_2d: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).monospace().strong().color(color));
        ui.add(DragValue::new(&mut v.x).speed(0.1).prefix("x: "));
        ui.add(DragValue::new(&mut v.y).speed(0.1).prefix("y: "));
        ui.add_enabled(!lock_2d, DragValue::new(&mut v.z).speed(0.1).prefix("z: "));
    });
}

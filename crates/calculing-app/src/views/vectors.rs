use crate::theme::{
    accent_primary, border_hairline, card_frame, section_heading, text_primary, PLOT_PALETTE,
};
use crate::views::matrix::MatrixState;
use calculing_core::ast::format_clean_f64;
use calculing_core::linalg::{Line3D, Plane3D, Vec3};
use calculing_render::engine3d::{Camera3D, Scene3DBuffer};
use egui::{
    CentralPanel, Color32, CornerRadius, DragValue, Frame, Grid, Margin, Panel, Pos2, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinearSubMode {
    Vectors3D,
    Matrices,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorLabState {
    pub sub_mode: LinearSubMode,
    pub u: Vec3,
    pub v: Vec3,
    pub w: Vec3,
    pub scalar_k: f64,
    pub lock_2d: bool,
    pub show_u: bool,
    pub show_v: bool,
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
    pub matrix_state: MatrixState,
}

impl Default for VectorLabState {
    fn default() -> Self {
        Self {
            sub_mode: LinearSubMode::Vectors3D,
            u: Vec3::new(2.0, 0.0, 0.0),
            v: Vec3::new(0.0, 2.0, 0.0),
            w: Vec3::new(0.0, 0.0, 2.0),
            scalar_k: 1.0,
            lock_2d: false,
            show_u: true,
            show_v: true,
            show_sum: false,
            show_diff: false,
            show_cross: false,
            show_parallelogram: false,
            show_projection: false,
            show_w_and_spat: false,
            show_plane_and_line: false,
            plane: Plane3D {
                normal: Vec3::new(0.0, 0.0, 1.0),
                d: 0.0,
            },
            line: Line3D {
                origin: Vec3::ZERO,
                dir: Vec3::new(1.0, 1.0, 1.0),
            },
            test_point: Vec3::new(1.0, 1.0, 1.0),
            cam: {
                let mut c = Camera3D::default();
                c.distance = 12.0;
                c
            },
            matrix_state: MatrixState::default(),
        }
    }
}

impl VectorLabState {
    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) {
        Panel::top("linalg_sub_header")
            .frame(
                Frame::NONE
                    .inner_margin(Margin::symmetric(12, 5))
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode))),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.sub_mode,
                        LinearSubMode::Vectors3D,
                        "Vektoren & Analytische Geometrie (ℝ² / ℝ³)",
                    );
                    ui.selectable_value(
                        &mut self.sub_mode,
                        LinearSubMode::Matrices,
                        "Matrizen, Determinante & Gleichungssysteme",
                    );
                });
            });

        if self.sub_mode == LinearSubMode::Matrices {
            self.matrix_state.ui(ui, dark_mode);
            return;
        }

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

        Panel::left("vectors_studio_sidebar")
            .default_size(395.0)
            .min_size(310.0)
            .max_size(530.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(section_heading("VEKTOREN DEFINIEREN", dark_mode));
                            ui.checkbox(&mut self.lock_2d, "2D-Modus (z = 0)");
                        });

                        card_frame(dark_mode).show(ui, |ui| {
                            vec3_row(
                                ui,
                                &mut self.show_u,
                                "u",
                                &mut self.u,
                                PLOT_PALETTE[0],
                                self.lock_2d,
                            );
                            vec3_row(
                                ui,
                                &mut self.show_v,
                                "v",
                                &mut self.v,
                                PLOT_PALETTE[1],
                                self.lock_2d,
                            );
                            if self.show_w_and_spat {
                                vec3_row(
                                    ui,
                                    &mut true,
                                    "w",
                                    &mut self.w,
                                    PLOT_PALETTE[3],
                                    self.lock_2d,
                                );
                            }
                            ui.horizontal(|ui| {
                                ui.small("Skalar k =");
                                ui.add(DragValue::new(&mut self.scalar_k).speed(0.1));
                                ui.monospace(format!(
                                    "k·u = {}",
                                    self.u.scale(self.scalar_k).format_pretty()
                                ));
                            });
                        });

                        ui.add_space(6.0);
                        ui.label(section_heading("GEOMETRISCHE OPERATIONEN EINBLENDEN", dark_mode));
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.checkbox(&mut self.show_sum, "Summe u + v");
                                ui.checkbox(&mut self.show_diff, "Differenz u − v");
                                ui.checkbox(&mut self.show_cross, "Kreuzprodukt u × v");
                                ui.checkbox(&mut self.show_parallelogram, "Fläche |u × v|");
                                ui.checkbox(&mut self.show_projection, "Projektion proj_v(u)");
                                ui.checkbox(&mut self.show_w_and_spat, "w & Spatprodukt");
                                ui.checkbox(&mut self.show_plane_and_line, "Ebene E & Gerade g");
                            });
                        });

                        ui.add_space(6.0);
                        ui.label(section_heading("BERECHNETE KENNWERTE", dark_mode));
                        card_frame(dark_mode).show(ui, |ui| {
                            Grid::new("vec_studio_results")
                                .num_columns(2)
                                .striped(true)
                                .spacing([14.0, 5.0])
                                .show(ui, |ui| {
                                    ui.label("Beträge:");
                                    ui.monospace(format!(
                                        "|u| = {}  ,  |v| = {}",
                                        format_clean_f64(self.u.norm()),
                                        format_clean_f64(self.v.norm())
                                    ));
                                    ui.end_row();

                                    ui.label("Einheitsvektor u₀:");
                                    ui.monospace(self.u.normalize().format_pretty());
                                    ui.end_row();

                                    ui.label("u + v / u − v:");
                                    ui.monospace(format!(
                                        "{}  /  {}",
                                        sum_uv.format_pretty(),
                                        diff_uv.format_pretty()
                                    ));
                                    ui.end_row();

                                    ui.label("Skalarprodukt u · v:");
                                    ui.label(
                                        RichText::new(format_clean_f64(dot_uv))
                                            .monospace()
                                            .strong()
                                            .color(text_primary(dark_mode)),
                                    );
                                    ui.end_row();

                                    ui.label("Winkel ∠(u, v):");
                                    if let Some(deg) = angle_deg {
                                        ui.label(
                                            RichText::new(format!(
                                                "{}°  ({} rad)",
                                                format_clean_f64(deg),
                                                format_clean_f64(deg.to_radians())
                                            ))
                                            .monospace()
                                            .color(accent_primary(dark_mode)),
                                        );
                                    } else {
                                        ui.monospace("undefiniert (Nullvektor)");
                                    }
                                    ui.end_row();

                                    ui.label("Kreuzprodukt u × v:");
                                    ui.monospace(cross_uv.format_pretty());
                                    ui.end_row();

                                    ui.label("Flächen (▱ / △):");
                                    ui.monospace(format!(
                                        "A_▱ = {}  ,  A_△ = {}",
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
                                        "kollinear (u ∥ v)"
                                    } else {
                                        "linear unabhängig"
                                    };
                                    ui.monospace(rel);
                                    ui.end_row();

                                    if self.show_w_and_spat {
                                        ui.label("Spatprodukt (u×v)·w:");
                                        ui.monospace(format!(
                                            "{}  (V = {})",
                                            format_clean_f64(spat),
                                            format_clean_f64(spat.abs())
                                        ));
                                        ui.end_row();
                                    }
                                });
                        });

                        if self.show_plane_and_line {
                            ui.add_space(6.0);
                            ui.label(section_heading("EBENE E & GERADE G IM RAUM", dark_mode));
                            card_frame(dark_mode).show(ui, |ui| {
                                vec3_simple(ui, "Normale n =", &mut self.plane.normal);
                                ui.horizontal(|ui| {
                                    ui.small("d =");
                                    ui.add(DragValue::new(&mut self.plane.d).speed(0.2));
                                    if ui.small_button("E aus u, v aufspannen").clicked()
                                        && cross_uv.norm() > 1e-8
                                    {
                                        self.plane.normal = cross_uv;
                                        self.plane.d = 0.0;
                                    }
                                });
                                ui.monospace(format!("E: {}", self.plane.koordinatenform()));
                                ui.monospace(format!("HNF: {}", self.plane.hesse_normalenform()));
                                ui.separator();
                                vec3_simple(ui, "Gerade p =", &mut self.line.origin);
                                vec3_simple(ui, "Richtung r =", &mut self.line.dir);
                                vec3_simple(ui, "Punkt P =", &mut self.test_point);

                                let dist_pe = self.plane.distance_to_point(self.test_point);
                                let dist_pg = self.line.distance_to_point(self.test_point);
                                ui.monospace(format!(
                                    "d(P, E) = {}  |  d(P, g) = {}",
                                    format_clean_f64(dist_pe),
                                    format_clean_f64(dist_pg)
                                ));
                                if let Some((ipt, t_hit)) = self.plane.intersect_line(&self.line) {
                                    let ang =
                                        self.plane.angle_with_line_deg(&self.line).unwrap_or(0.0);
                                    ui.label(
                                        RichText::new(format!(
                                            "Durchstoßpunkt S = {} (t = {}, ∡ = {}°)",
                                            ipt.format_pretty(),
                                            format_clean_f64(t_hit),
                                            format_clean_f64(ang)
                                        ))
                                        .monospace()
                                        .color(accent_primary(dark_mode)),
                                    );
                                } else {
                                    ui.monospace("Gerade g ∥ Ebene E");
                                }
                            });
                        }
                    });
            });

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
                scene.add_reference_frame((self.cam.distance * 0.37).clamp(1e-280, 1e+280), dark_mode);

                if self.show_parallelogram && cross_uv.norm() > 1e-6 {
                    scene.add_shaded_triangle(
                        Vec3::ZERO,
                        self.u,
                        sum_uv,
                        PLOT_PALETTE[1],
                        68,
                        Stroke::NONE,
                    );
                    scene.add_shaded_triangle(
                        Vec3::ZERO,
                        sum_uv,
                        self.v,
                        PLOT_PALETTE[1],
                        68,
                        Stroke::NONE,
                    );
                }

                if self.show_u {
                    scene.add_arrow(
                        Vec3::ZERO,
                        self.u,
                        PLOT_PALETTE[0],
                        2.8,
                        Some(format!("u {}", self.u.format_pretty())),
                    );
                }
                if self.show_v {
                    scene.add_arrow(
                        Vec3::ZERO,
                        self.v,
                        PLOT_PALETTE[1],
                        2.8,
                        Some(format!("v {}", self.v.format_pretty())),
                    );
                }

                if self.show_sum {
                    let helper_col = Color32::from_rgba_unmultiplied(180, 195, 215, 115);
                    scene.add_segment(self.u, sum_uv, Stroke::new(1.2, helper_col));
                    scene.add_segment(self.v, sum_uv, Stroke::new(1.2, helper_col));
                    scene.add_arrow(
                        Vec3::ZERO,
                        sum_uv,
                        PLOT_PALETTE[3],
                        2.5,
                        Some("u + v".into()),
                    );
                }

                if self.show_diff {
                    scene.add_arrow(self.v, self.u, PLOT_PALETTE[5], 2.4, Some("u − v".into()));
                }

                if self.show_cross && cross_uv.norm() > 1e-6 {
                    scene.add_arrow(
                        Vec3::ZERO,
                        cross_uv,
                        PLOT_PALETTE[2],
                        2.8,
                        Some(format!("u × v {}", cross_uv.format_pretty())),
                    );
                }

                if self.show_projection {
                    if let Some(proj) = proj_u_on_v {
                        scene.add_arrow(
                            Vec3::ZERO,
                            proj,
                            PLOT_PALETTE[4],
                            2.5,
                            Some("proj_v(u)".into()),
                        );
                        scene.add_segment(
                            self.u,
                            proj,
                            Stroke::new(1.2, Color32::from_rgba_unmultiplied(56, 189, 248, 155)),
                        );
                    }
                }

                if self.show_w_and_spat {
                    scene.add_arrow(Vec3::ZERO, self.w, PLOT_PALETTE[3], 2.7, Some("w".into()));
                }

                if self.show_plane_and_line {
                    scene.add_plane_patch(&self.plane, 4.5, PLOT_PALETTE[4], 62);
                    scene.add_segment(
                        self.line.point_at(-4.5),
                        self.line.point_at(4.5),
                        Stroke::new(2.3, PLOT_PALETTE[2]),
                    );
                    scene.add_point(
                        self.test_point,
                        4.8,
                        PLOT_PALETTE[3],
                        Some(format!("P {}", self.test_point.format_pretty())),
                    );
                    if let Some((ipt, _)) = self.plane.intersect_line(&self.line) {
                        scene.add_point(
                            ipt,
                            5.8,
                            PLOT_PALETTE[1],
                            Some(format!("S {}", ipt.format_pretty())),
                        );
                    }
                }

                scene.render(&painter, dark_mode);

                let hud_rect = egui::Rect::from_min_size(
                    Pos2::new((rect.right() - 400.0).max(rect.left() + 8.0), rect.top() + 10.0),
                    Vec2::new((rect.width() - 20.0).min(388.0), 34.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(hud_rect), |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
                                    if ui.small_button("3D-Standard").clicked() {
                                        self.cam.reset_home();
                                    }
                                    if ui.small_button("2D-Draufsicht").clicked() {
                                        self.cam.yaw = -std::f64::consts::FRAC_PI_2;
                                        self.cam.pitch = 1.495;
                                        self.cam.orthographic = true;
                                    }
                                    ui.toggle_value(&mut self.cam.orthographic, "Ortho");
                                });
                            });
                    });
                });
            });
    }
}

fn vec3_row(
    ui: &mut Ui,
    vis: &mut bool,
    label: &str,
    v: &mut Vec3,
    color: Color32,
    lock_2d: bool,
) {
    ui.horizontal(|ui| {
        ui.checkbox(vis, "");
        ui.colored_label(color, RichText::new(format!("{} =", label)).monospace().strong());
        ui.add(DragValue::new(&mut v.x).speed(0.1).prefix("x: "));
        ui.add(DragValue::new(&mut v.y).speed(0.1).prefix("y: "));
        ui.add_enabled(!lock_2d, DragValue::new(&mut v.z).speed(0.1).prefix("z: "));
    });
}

fn vec3_simple(ui: &mut Ui, label: &str, v: &mut Vec3) {
    ui.horizontal(|ui| {
        ui.small(label);
        ui.add(DragValue::new(&mut v.x).speed(0.1).prefix("x:"));
        ui.add(DragValue::new(&mut v.y).speed(0.1).prefix("y:"));
        ui.add(DragValue::new(&mut v.z).speed(0.1).prefix("z:"));
    });
}

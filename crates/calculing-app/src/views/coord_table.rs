use crate::keypad::KeypadAction;
use crate::theme::{
    accent_primary, border_hairline, card_frame, section_heading, text_muted, text_primary,
    PLOT_PALETTE,
};
use calculing_core::ast::{format_clean_f64, parse_expr};
use calculing_core::cas::differentiate_nth;
use calculing_core::eval::EvalEnv;
use calculing_core::stats::{fit_regression, RegressionKind};
use calculing_render::camera2d::Camera2D;
use calculing_render::plot2d::{draw_explicit_y, LineStyle2D};
use egui::{
    Align, CentralPanel, Color32, CornerRadius, DragValue, FontId, Frame, Grid, Layout, Margin,
    Panel, Pos2, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CoordSubMode {
    #[default]
    PointPolygonTable,
    FunctionCoordTable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoordRow {
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl CoordRow {
    pub fn new(idx: usize, x: f64, y: f64, z: f64) -> Self {
        Self {
            label: format!("P{}", idx),
            x,
            y,
            z,
        }
    }
}

pub enum CoordTableAction {
    None,
    OpenExprIn2D(String),
    SendPairsToExcel(Vec<(String, f64, f64)>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoordTableState {
    pub sub_mode: CoordSubMode,
    // Mode 1: Point / Polygon / Surveying Coordinate Table
    pub points: Vec<CoordRow>,
    pub enable_3d_z: bool,
    pub close_polygon: bool,
    pub click_to_add_points: bool,
    pub new_x: f64,
    pub new_y: f64,
    pub new_z: f64,
    // Coordinate Transformations
    pub shift_dx: f64,
    pub shift_dy: f64,
    pub shift_dz: f64,
    pub rot_deg: f64,
    pub rot_around_centroid: bool,
    pub scale_kx: f64,
    pub scale_ky: f64,
    pub reg_ngon_n: usize,
    pub reg_ngon_r: f64,

    // Mode 2: Function Coordinate Table (x -> f(x), g(x), f'(x))
    pub fn_f: String,
    pub fn_g: String,
    pub x_start: f64,
    pub x_end: f64,
    pub x_step: f64,
    pub show_derivative_col: bool,

    // Shared Interactive 2D Coordinate Canvas
    pub cam: Camera2D,
    #[serde(skip)]
    pub dragging_idx: Option<usize>,
}

impl Default for CoordTableState {
    fn default() -> Self {
        // Starts 100% clean — NO pre-loaded points or demo functions!
        Self {
            sub_mode: CoordSubMode::PointPolygonTable,
            points: Vec::new(),
            enable_3d_z: false,
            close_polygon: true,
            click_to_add_points: true,
            new_x: 0.0,
            new_y: 0.0,
            new_z: 0.0,
            shift_dx: 1.0,
            shift_dy: 1.0,
            shift_dz: 0.0,
            rot_deg: 90.0,
            rot_around_centroid: false,
            scale_kx: 2.0,
            scale_ky: 2.0,
            reg_ngon_n: 5,
            reg_ngon_r: 3.0,
            fn_f: String::new(),
            fn_g: String::new(),
            x_start: -5.0,
            x_end: 5.0,
            x_step: 1.0,
            show_derivative_col: true,
            cam: Camera2D::default(),
            dragging_idx: None,
        }
    }
}

impl CoordTableState {
    pub fn load_xy_pairs(&mut self, pairs: Vec<(String, f64, f64)>) {
        self.sub_mode = CoordSubMode::PointPolygonTable;
        self.points = pairs
            .into_iter()
            .enumerate()
            .map(|(i, (lbl, x, y))| CoordRow {
                label: if lbl.trim().is_empty() {
                    format!("P{}", i + 1)
                } else {
                    lbl
                },
                x,
                y,
                z: 0.0,
            })
            .collect();
    }

    pub fn apply_keypad(&mut self, action: &KeypadAction) {
        if self.sub_mode == CoordSubMode::FunctionCoordTable {
            match action {
                KeypadAction::None => {}
                KeypadAction::Insert(s) => self.fn_f.push_str(s),
                KeypadAction::Backspace => {
                    self.fn_f.pop();
                }
                KeypadAction::Clear => self.fn_f.clear(),
                KeypadAction::Submit => {}
            }
        }
    }

    fn centroid(&self) -> Option<(f64, f64, f64)> {
        if self.points.is_empty() {
            return None;
        }
        let n = self.points.len() as f64;
        let sx: f64 = self.points.iter().map(|p| p.x).sum();
        let sy: f64 = self.points.iter().map(|p| p.y).sum();
        let sz: f64 = self.points.iter().map(|p| p.z).sum();
        Some((sx / n, sy / n, sz / n))
    }

    /// Shoelace formula (Gaußsche Trapezformel) for exact 2D polygon area.
    fn shoelace_area(&self) -> f64 {
        let n = self.points.len();
        if n < 3 {
            return 0.0;
        }
        let mut sum = 0.0;
        for i in 0..n {
            let p1 = &self.points[i];
            let p2 = &self.points[(i + 1) % n];
            sum += p1.x * p2.y - p2.x * p1.y;
        }
        0.5 * sum.abs()
    }

    fn dist(&self, a: &CoordRow, b: &CoordRow) -> f64 {
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let dz = if self.enable_3d_z { b.z - a.z } else { 0.0 };
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    pub fn ui(&mut self, ui: &mut Ui, env: &EvalEnv, dark_mode: bool) -> CoordTableAction {
        let mut action = CoordTableAction::None;

        // TOP SUB-MODE BAR
        Panel::top("coord_table_subbar")
            .frame(
                Frame::NONE
                    .fill(if dark_mode {
                        Color32::from_rgb(20, 24, 32)
                    } else {
                        Color32::from_rgb(248, 250, 252)
                    })
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                    .inner_margin(Margin::symmetric(14, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.sub_mode,
                        CoordSubMode::PointPolygonTable,
                        "Punkte-, Strecken- & Polygon-Koordinatentabelle",
                    );
                    ui.selectable_value(
                        &mut self.sub_mode,
                        CoordSubMode::FunctionCoordTable,
                        "Funktions-Koordinatentabelle (x ↦ y)",
                    );
                });
            });

        // LEFT WIDE COORDINATE TABLE & ANALYTICS WORKBENCH
        Panel::left("coord_table_left_panel")
            .default_size(640.0)
            .min_size(460.0)
            .max_size(880.0)
            .show(ui, |ui| {
                match self.sub_mode {
                    CoordSubMode::PointPolygonTable => {
                        self.render_point_table_panel(ui, dark_mode, &mut action);
                    }
                    CoordSubMode::FunctionCoordTable => {
                        self.render_function_table_panel(ui, env, dark_mode, &mut action);
                    }
                }
            });

        // RIGHT LIVE SYNCHRONIZED COORDINATE CANVAS
        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let painter = ui.painter_at(rect);

                // Zoom & Pan / Point Dragging / Click-to-Add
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

                if self.sub_mode == CoordSubMode::PointPolygonTable {
                    if response.drag_started() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            self.dragging_idx = self.points.iter().enumerate().find_map(|(i, p)| {
                                let sp = self.cam.world_to_screen(rect, p.x, p.y);
                                if sp.distance(pos) < 13.0 {
                                    Some(i)
                                } else {
                                    None
                                }
                            });
                        }
                    }
                    if response.dragged() {
                        if let Some(idx) = self.dragging_idx {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let (wx, wy) = self.cam.screen_to_world(rect, pos);
                                if let Some(pt) = self.points.get_mut(idx) {
                                    pt.x = (wx * 1000.0).round() / 1000.0;
                                    pt.y = (wy * 1000.0).round() / 1000.0;
                                }
                            }
                        } else {
                            self.cam.pan_pixels(response.drag_delta());
                        }
                    }
                    if response.drag_stopped() {
                        self.dragging_idx = None;
                    }
                    if response.clicked() && self.click_to_add_points {
                        if let Some(pos) = response.interact_pointer_pos() {
                            let hit_existing = self.points.iter().any(|p| {
                                self.cam.world_to_screen(rect, p.x, p.y).distance(pos) < 12.0
                            });
                            if !hit_existing {
                                let (wx, wy) = self.cam.screen_to_world(rect, pos);
                                let rx = (wx * 100.0).round() / 100.0;
                                let ry = (wy * 100.0).round() / 100.0;
                                let next_i = self.points.len() + 1;
                                self.points.push(CoordRow::new(next_i, rx, ry, 0.0));
                            }
                        }
                    }
                } else if response.dragged() {
                    self.cam.pan_pixels(response.drag_delta());
                }

                self.cam.draw_axes_and_grid(&painter, rect, dark_mode);

                match self.sub_mode {
                    CoordSubMode::PointPolygonTable => {
                        let col = PLOT_PALETTE[0];
                        let screen_pts: Vec<Pos2> = self
                            .points
                            .iter()
                            .map(|p| self.cam.world_to_screen(rect, p.x, p.y))
                            .collect();

                        // Polygon fill (fan from centroid for clean rendering) + Edges
                        if self.close_polygon && screen_pts.len() >= 3 {
                            if let Some((cx, cy, _)) = self.centroid() {
                                let c_scr = self.cam.world_to_screen(rect, cx, cy);
                                let fill = Color32::from_rgba_unmultiplied(
                                    col.r(),
                                    col.g(),
                                    col.b(),
                                    34,
                                );
                                for i in 0..screen_pts.len() {
                                    let a = screen_pts[i];
                                    let b = screen_pts[(i + 1) % screen_pts.len()];
                                    let cross =
                                        (a.x - c_scr.x) * (b.y - c_scr.y) - (a.y - c_scr.y) * (b.x - c_scr.x);
                                    if cross.abs() > 0.5 {
                                        let verts = if cross > 0.0 {
                                            vec![c_scr, a, b]
                                        } else {
                                            vec![c_scr, b, a]
                                        };
                                        painter.add(egui::Shape::convex_polygon(
                                            verts,
                                            fill,
                                            Stroke::NONE,
                                        ));
                                    }
                                }
                            }
                        }

                        if screen_pts.len() >= 2 {
                            let mut poly = screen_pts.clone();
                            if self.close_polygon && screen_pts.len() >= 3 {
                                poly.push(screen_pts[0]);
                            }
                            painter.add(egui::Shape::line(poly, Stroke::new(2.2, col)));
                        }

                        // Centroid marker S
                        if self.points.len() >= 2 {
                            if let Some((cx, cy, _)) = self.centroid() {
                                let cs = self.cam.world_to_screen(rect, cx, cy);
                                painter.circle_filled(cs, 4.5, PLOT_PALETTE[3]);
                                painter.text(
                                    cs + Vec2::new(7.0, -7.0),
                                    egui::Align2::LEFT_BOTTOM,
                                    format!(
                                        "S ({}, {})",
                                        format_clean_f64(cx),
                                        format_clean_f64(cy)
                                    ),
                                    FontId::monospace(11.0),
                                    PLOT_PALETTE[3],
                                );
                            }
                        }

                        // Individual coordinate points + labels
                        for (p, sp) in self.points.iter().zip(screen_pts.iter()) {
                            painter.circle_filled(*sp, 5.2, col);
                            painter.circle_stroke(*sp, 5.2, Stroke::new(1.5, Color32::WHITE));
                            painter.text(
                                *sp + Vec2::new(7.0, -6.0),
                                egui::Align2::LEFT_BOTTOM,
                                format!(
                                    "{} ({}, {})",
                                    p.label,
                                    format_clean_f64(p.x),
                                    format_clean_f64(p.y)
                                ),
                                FontId::monospace(11.0),
                                text_primary(dark_mode),
                            );
                        }
                    }
                    CoordSubMode::FunctionCoordTable => {
                        let step = self.x_step.abs().max(1e-4);
                        let ( lo, hi ) = (self.x_start.min(self.x_end), self.x_start.max(self.x_end));
                        for (idx, expr_s) in [&self.fn_f, &self.fn_g].iter().enumerate() {
                            if expr_s.trim().is_empty() {
                                continue;
                            }
                            if let Ok(expr) = parse_expr(expr_s) {
                                let col = PLOT_PALETTE[idx % PLOT_PALETTE.len()];
                                let _ = draw_explicit_y(
                                    &painter,
                                    rect,
                                    &self.cam,
                                    &expr,
                                    env,
                                    col,
                                    2.2,
                                    LineStyle2D::Solid,
                                    false,
                                );
                                let mut sub = env.clone();
                                let mut x = lo;
                                let mut guard = 0;
                                while x <= hi + 1e-9 && guard < 400 {
                                    sub.set_var("x", x);
                                    if let Ok(y) = sub.eval_real(&expr) {
                                        if y.is_finite() {
                                            let sp = self.cam.world_to_screen(rect, x, y);
                                            if rect.contains(sp) {
                                                painter.circle_filled(sp, 4.2, col);
                                                painter.circle_stroke(
                                                    sp,
                                                    4.2,
                                                    Stroke::new(1.2, Color32::WHITE),
                                                );
                                            }
                                        }
                                    }
                                    x += step;
                                    guard += 1;
                                }
                            }
                        }
                    }
                }

                // Top-Right Viewport Controls
                let hud_rect = egui::Rect::from_min_size(
                    Pos2::new((rect.right() - 320.0).max(rect.left() + 8.0), rect.top() + 10.0),
                    Vec2::new((rect.width() - 20.0).min(308.0), 34.0),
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
                                        self.cam.zoom_at(rect, rect.center(), 1.25, 1.25);
                                    }
                                    if ui.small_button("−").clicked() {
                                        self.cam.zoom_at(rect, rect.center(), 0.8, 0.8);
                                    }
                                    ui.toggle_value(&mut self.cam.polar_grid, "Polar");
                                    ui.toggle_value(&mut self.cam.show_grid, "Gitter");
                                });
                            });
                    });
                });
            });

        action
    }

    fn render_point_table_panel(
        &mut self,
        ui: &mut Ui,
        dark_mode: bool,
        action: &mut CoordTableAction,
    ) {
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(4.0);

                // 1. Add Point & Mode Controls
                card_frame(dark_mode).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut self.enable_3d_z, "3D (x, y, z)");
                        ui.checkbox(&mut self.close_polygon, "Polygon schließen");
                        ui.checkbox(
                            &mut self.click_to_add_points,
                            "Per Klick im Koordinatensystem setzen",
                        );
                    });
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.small("Neuer Punkt:");
                        ui.add(DragValue::new(&mut self.new_x).speed(0.1).prefix("x = "));
                        ui.add(DragValue::new(&mut self.new_y).speed(0.1).prefix("y = "));
                        if self.enable_3d_z {
                            ui.add(DragValue::new(&mut self.new_z).speed(0.1).prefix("z = "));
                        }
                        if ui.button("+ Punkt eintragen").clicked() {
                            let idx = self.points.len() + 1;
                            self.points.push(CoordRow::new(
                                idx,
                                self.new_x,
                                self.new_y,
                                self.new_z,
                            ));
                        }
                        if !self.points.is_empty() && ui.small_button("Alle löschen").clicked() {
                            self.points.clear();
                        }
                    });
                });

                ui.add_space(6.0);

                // 2. Interactive Coordinate Table
                ui.label(section_heading("KOORDINATENTABELLE", dark_mode));
                card_frame(dark_mode).show(ui, |ui| {
                    if self.points.is_empty() {
                        ui.label(
                            RichText::new(
                                "Noch keine Koordinaten eingetragen — füge oben Koordinaten hinzu oder klicke direkt rechts in das Koordinatensystem.",
                            )
                            .size(12.5)
                            .color(text_muted(dark_mode)),
                        );
                    } else {
                        let mut del_idx: Option<usize> = None;
                        let n = self.points.len();
                        let snapshot = self.points.clone();

                        ScrollArea::horizontal().show(ui, |ui| {
                            Grid::new("coord_points_grid")
                                .striped(true)
                                .spacing([10.0, 5.0])
                                .show(ui, |ui| {
                                    ui.strong("Punkt");
                                    ui.strong("x");
                                    ui.strong("y");
                                    if self.enable_3d_z {
                                        ui.strong("z");
                                    }
                                    ui.strong("Polar r");
                                    ui.strong("Winkel φ");
                                    ui.strong("Strecke d");
                                    ui.strong("Steigung m");
                                    ui.strong("");
                                    ui.end_row();

                                    for i in 0..n {
                                        ui.add_sized(
                                            Vec2::new(48.0, 22.0),
                                            TextEdit::singleline(&mut self.points[i].label)
                                                .font(FontId::monospace(12.5)),
                                        );
                                        ui.add(DragValue::new(&mut self.points[i].x).speed(0.05));
                                        ui.add(DragValue::new(&mut self.points[i].y).speed(0.05));
                                        if self.enable_3d_z {
                                            ui.add(
                                                DragValue::new(&mut self.points[i].z).speed(0.05),
                                            );
                                        }

                                        let r_pol = snapshot[i].x.hypot(snapshot[i].y);
                                        let phi_deg =
                                            snapshot[i].y.atan2(snapshot[i].x).to_degrees();
                                        ui.monospace(format_clean_f64(r_pol));
                                        ui.monospace(format!("{}°", format_clean_f64(phi_deg)));

                                        // Segment to next point
                                        if i + 1 < n || (self.close_polygon && n >= 3) {
                                            let next = &snapshot[(i + 1) % n];
                                            let d = self.dist(&snapshot[i], next);
                                            let dx = next.x - snapshot[i].x;
                                            let dy = next.y - snapshot[i].y;
                                            let m_str = if dx.abs() < 1e-12 {
                                                "∞ (vert.)".to_string()
                                            } else {
                                                format_clean_f64(dy / dx)
                                            };
                                            ui.monospace(format_clean_f64(d));
                                            ui.monospace(m_str);
                                        } else {
                                            ui.monospace("—");
                                            ui.monospace("—");
                                        }

                                        if ui.small_button("×").clicked() {
                                            del_idx = Some(i);
                                        }
                                        ui.end_row();
                                    }
                                });
                        });

                        if let Some(di) = del_idx {
                            self.points.remove(di);
                        }
                    }
                });

                ui.add_space(6.0);

                // 3. Calculated Survey / Polygon / Regression Metrics
                if !self.points.is_empty() {
                    ui.label(section_heading(
                        "BERECHNETE GEOMETRIE- & STRECKENKENNWERTE",
                        dark_mode,
                    ));
                    card_frame(dark_mode).show(ui, |ui| {
                        let n = self.points.len();
                        let mut open_len = 0.0;
                        for i in 0..n.saturating_sub(1) {
                            open_len += self.dist(&self.points[i], &self.points[i + 1]);
                        }
                        let closing = if n >= 3 {
                            self.dist(&self.points[n - 1], &self.points[0])
                        } else {
                            0.0
                        };
                        let perim = open_len + closing;
                        let area = self.shoelace_area();

                        Grid::new("coord_metrics_summary")
                            .num_columns(2)
                            .spacing([18.0, 4.0])
                            .show(ui, |ui| {
                                ui.small("Anzahl Punkte n:");
                                ui.monospace(format!("{}", n));
                                ui.end_row();

                                ui.small("Streckenzug-Länge Σd:");
                                ui.monospace(format_clean_f64(open_len));
                                ui.end_row();

                                if n >= 3 {
                                    ui.small("Polygon-Umfang U:");
                                    ui.monospace(format_clean_f64(perim));
                                    ui.end_row();

                                    ui.small("Polygon-Fläche A (Gauß):");
                                    ui.label(
                                        RichText::new(format_clean_f64(area))
                                            .monospace()
                                            .strong()
                                            .color(accent_primary(dark_mode)),
                                    );
                                    ui.end_row();
                                }

                                if let Some((cx, cy, cz)) = self.centroid() {
                                    ui.small("Schwerpunkt S:");
                                    if self.enable_3d_z {
                                        ui.monospace(format!(
                                            "({}, {}, {})",
                                            format_clean_f64(cx),
                                            format_clean_f64(cy),
                                            format_clean_f64(cz)
                                        ));
                                    } else {
                                        ui.monospace(format!(
                                            "({}, {})",
                                            format_clean_f64(cx),
                                            format_clean_f64(cy)
                                        ));
                                    }
                                    ui.end_row();
                                }
                            });

                        if n >= 2 {
                            let xy: Vec<(f64, f64)> =
                                self.points.iter().map(|p| (p.x, p.y)).collect();
                            if let Ok(reg) = fit_regression(&xy, RegressionKind::Linear) {
                                ui.separator();
                                ui.horizontal_wrapped(|ui| {
                                    ui.monospace(format!(
                                        "Ausgleichsgerade: {}   (R² = {:.4})",
                                        reg.equation, reg.r_squared
                                    ));
                                    if ui.small_button("In Grafik 2D öffnen").clicked() {
                                        *action =
                                            CoordTableAction::OpenExprIn2D(reg.expr_str.clone());
                                    }
                                });
                            }
                        }

                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .button("In Excel-Tabellenrechner übernehmen")
                                .clicked()
                            {
                                let pairs: Vec<(String, f64, f64)> = self
                                    .points
                                    .iter()
                                    .map(|p| (p.label.clone(), p.x, p.y))
                                    .collect();
                                *action = CoordTableAction::SendPairsToExcel(pairs);
                            }
                            if ui.button("Koordinaten als CSV kopieren").clicked() {
                                let mut lines = vec!["Punkt;X;Y;Z".to_string()];
                                for p in &self.points {
                                    lines.push(format!(
                                        "{};{};{};{}",
                                        p.label,
                                        format_clean_f64(p.x),
                                        format_clean_f64(p.y),
                                        format_clean_f64(p.z)
                                    ));
                                }
                                ui.ctx().copy_text(lines.join("\n"));
                            }
                        });
                    });
                    ui.add_space(6.0);
                }

                // 4. Coordinate Transformations & Regular Polygon Tool
                ui.label(section_heading(
                    "KOORDINATEN-TRANSFORMATIONEN & GENERATOR",
                    dark_mode,
                ));
                card_frame(dark_mode).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.small("Verschieben:");
                        ui.add(DragValue::new(&mut self.shift_dx).speed(0.1).prefix("Δx="));
                        ui.add(DragValue::new(&mut self.shift_dy).speed(0.1).prefix("Δy="));
                        if self.enable_3d_z {
                            ui.add(DragValue::new(&mut self.shift_dz).speed(0.1).prefix("Δz="));
                        }
                        if ui.small_button("Anwenden").clicked() {
                            for p in &mut self.points {
                                p.x += self.shift_dx;
                                p.y += self.shift_dy;
                                p.z += self.shift_dz;
                            }
                        }
                    });

                    ui.horizontal_wrapped(|ui| {
                        ui.small("2D-Drehung:");
                        ui.add(
                            DragValue::new(&mut self.rot_deg)
                                .speed(1.0)
                                .suffix("°"),
                        );
                        ui.checkbox(&mut self.rot_around_centroid, "um Schwerpunkt S");
                        if ui.small_button("Drehen").clicked() {
                            let (ox, oy) = if self.rot_around_centroid {
                                self.centroid()
                                    .map(|(cx, cy, _)| (cx, cy))
                                    .unwrap_or((0.0, 0.0))
                            } else {
                                (0.0, 0.0)
                            };
                            let rad = self.rot_deg.to_radians();
                            let (s, c) = rad.sin_cos();
                            for p in &mut self.points {
                                let dx = p.x - ox;
                                let dy = p.y - oy;
                                p.x = ox + dx * c - dy * s;
                                p.y = oy + dx * s + dy * c;
                            }
                        }
                    });

                    ui.horizontal_wrapped(|ui| {
                        ui.small("Skalieren:");
                        ui.add(DragValue::new(&mut self.scale_kx).speed(0.1).prefix("kx="));
                        ui.add(DragValue::new(&mut self.scale_ky).speed(0.1).prefix("ky="));
                        if ui.small_button("Skalieren").clicked() {
                            for p in &mut self.points {
                                p.x *= self.scale_kx;
                                p.y *= self.scale_ky;
                            }
                        }
                        if ui.small_button("Spiegeln X-Achse").clicked() {
                            for p in &mut self.points {
                                p.y = -p.y;
                            }
                        }
                        if ui.small_button("Spiegeln Y-Achse").clicked() {
                            for p in &mut self.points {
                                p.x = -p.x;
                            }
                        }
                        if ui.small_button("x ↔ y tauschen").clicked() {
                            for p in &mut self.points {
                                std::mem::swap(&mut p.x, &mut p.y);
                            }
                        }
                    });

                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.small("Regelmäßiges n-Eck erzeugen:");
                        ui.add(DragValue::new(&mut self.reg_ngon_n).range(3..=24).prefix("n="));
                        ui.add(
                            DragValue::new(&mut self.reg_ngon_r)
                                .speed(0.1)
                                .range(0.2..=50.0)
                                .prefix("r="),
                        );
                        if ui.small_button("n-Eck in Tabelle setzen").clicked() {
                            self.points.clear();
                            for k in 0..self.reg_ngon_n {
                                let ang = std::f64::consts::FRAC_PI_2
                                    + (k as f64) * std::f64::consts::TAU / (self.reg_ngon_n as f64);
                                let x = (self.reg_ngon_r * ang.cos() * 10000.0).round() / 10000.0;
                                let y = (self.reg_ngon_r * ang.sin() * 10000.0).round() / 10000.0;
                                self.points.push(CoordRow::new(k + 1, x, y, 0.0));
                            }
                            self.close_polygon = true;
                        }
                    });
                });
            });
    }

    fn render_function_table_panel(
        &mut self,
        ui: &mut Ui,
        env: &EvalEnv,
        dark_mode: bool,
        action: &mut CoordTableAction,
    ) {
        ui.add_space(4.0);
        card_frame(dark_mode).show(ui, |ui| {
            ui.label(section_heading(
                "FUNKTIONEN & SCHRITTWEITE FÜR KOORDINATENTABELLE",
                dark_mode,
            ));
            ui.horizontal(|ui| {
                ui.colored_label(PLOT_PALETTE[0], RichText::new("f(x) =").monospace().strong());
                ui.add(
                    TextEdit::singleline(&mut self.fn_f)
                        .font(FontId::monospace(13.5))
                        .hint_text("z.B. x^2 - 4  oder  sin(x)")
                        .desired_width(ui.available_width() - 10.0),
                );
            });
            ui.horizontal(|ui| {
                ui.colored_label(PLOT_PALETTE[1], RichText::new("g(x) =").monospace().strong());
                ui.add(
                    TextEdit::singleline(&mut self.fn_g)
                        .font(FontId::monospace(13.5))
                        .hint_text("Optional: zweite Vergleichsfunktion (z.B. 2x - 1)")
                        .desired_width(ui.available_width() - 10.0),
                );
            });
            ui.horizontal_wrapped(|ui| {
                ui.small("Start x:");
                ui.add(DragValue::new(&mut self.x_start).speed(0.25));
                ui.small("Ende x:");
                ui.add(DragValue::new(&mut self.x_end).speed(0.25));
                ui.small("Schritt Δx:");
                ui.add(
                    DragValue::new(&mut self.x_step)
                        .speed(0.05)
                        .range(0.01..=100.0),
                );
                ui.checkbox(&mut self.show_derivative_col, "Ableitung f'(x) anzeigen");
            });

            let f_ast = if self.fn_f.trim().is_empty() {
                None
            } else {
                parse_expr(&self.fn_f).ok()
            };
            let g_ast = if self.fn_g.trim().is_empty() {
                None
            } else {
                parse_expr(&self.fn_g).ok()
            };

            if f_ast.is_some() || g_ast.is_some() {
                ui.horizontal_wrapped(|ui| {
                    if let Some(_) = &f_ast {
                        if ui.small_button("f(x) in Grafik 2D öffnen").clicked() {
                            *action = CoordTableAction::OpenExprIn2D(self.fn_f.clone());
                        }
                    }
                    if let Some(fe) = &f_ast {
                        if ui
                            .small_button("Koordinaten (x, f(x)) an Excel-Tabelle senden")
                            .clicked()
                        {
                            let mut pairs = Vec::new();
                            let step = self.x_step.abs().max(1e-4);
                            let (lo, hi) =
                                (self.x_start.min(self.x_end), self.x_start.max(self.x_end));
                            let mut sub = env.clone();
                            let mut x = lo;
                            let mut guard = 0;
                            while x <= hi + 1e-9 && guard < 200 {
                                sub.set_var("x", x);
                                if let Ok(y) = sub.eval_real(fe) {
                                    if y.is_finite() {
                                        pairs.push((
                                            format!("x={}", format_clean_f64(x)),
                                            x,
                                            y,
                                        ));
                                    }
                                }
                                x += step;
                                guard += 1;
                            }
                            *action = CoordTableAction::SendPairsToExcel(pairs);
                        }
                    }
                });
            }
        });

        ui.add_space(6.0);

        let f_ast = if self.fn_f.trim().is_empty() {
            None
        } else {
            parse_expr(&self.fn_f).ok()
        };
        let f_deriv = f_ast.as_ref().map(|e| differentiate_nth(e, "x", 1));
        let g_ast = if self.fn_g.trim().is_empty() {
            None
        } else {
            parse_expr(&self.fn_g).ok()
        };

        if f_ast.is_none() && g_ast.is_none() {
            card_frame(dark_mode).show(ui, |ui| {
                ui.label(
                    RichText::new(
                        "Gib oben mindestens eine Funktion f(x) ein, um die Koordinatentabelle (x, y) und die Punkt-Vorschau zu berechnen.",
                    )
                    .size(12.5)
                    .color(text_muted(dark_mode)),
                );
            });
            return;
        }

        ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                card_frame(dark_mode).show(ui, |ui| {
                    Grid::new("fn_coord_value_grid")
                        .striped(true)
                        .spacing([18.0, 5.0])
                        .show(ui, |ui| {
                            ui.strong("x");
                            if f_ast.is_some() {
                                ui.colored_label(
                                    PLOT_PALETTE[0],
                                    RichText::new("y₁ = f(x)").strong(),
                                );
                                if self.show_derivative_col {
                                    ui.strong("Steigung f'(x)");
                                }
                            }
                            if g_ast.is_some() {
                                ui.colored_label(
                                    PLOT_PALETTE[1],
                                    RichText::new("y₂ = g(x)").strong(),
                                );
                            }
                            ui.strong("Koordinate P(x | y)");
                            ui.end_row();

                            let step = self.x_step.abs().max(1e-4);
                            let (lo, hi) =
                                (self.x_start.min(self.x_end), self.x_start.max(self.x_end));
                            let mut sub = env.clone();
                            let mut x = lo;
                            let mut guard = 0;

                            while x <= hi + 1e-9 && guard < 400 {
                                let clean_x = if x.abs() < 1e-12 { 0.0 } else { x };
                                sub.set_var("x", clean_x);
                                ui.monospace(format_clean_f64(clean_x));

                                let mut primary_y: Option<f64> = None;
                                if let Some(fe) = &f_ast {
                                    match sub.eval_real(fe) {
                                        Ok(yv) if yv.is_finite() => {
                                            primary_y = Some(yv);
                                            let is_root = yv.abs() < 1e-9;
                                            let txt = RichText::new(format_clean_f64(yv)).monospace();
                                            if is_root {
                                                ui.label(txt.strong().color(accent_primary(dark_mode)));
                                            } else {
                                                ui.label(txt);
                                            }
                                        }
                                        _ => {
                                            ui.monospace("undef.");
                                        }
                                    }
                                    if self.show_derivative_col {
                                        if let Some(de) = &f_deriv {
                                            let dv = sub
                                                .eval_real(de)
                                                .ok()
                                                .filter(|v| v.is_finite())
                                                .map(format_clean_f64)
                                                .unwrap_or_else(|| "—".into());
                                            ui.monospace(dv);
                                        }
                                    }
                                }

                                if let Some(ge) = &g_ast {
                                    match sub.eval_real(ge) {
                                        Ok(yv) if yv.is_finite() => {
                                            if primary_y.is_none() {
                                                primary_y = Some(yv);
                                            }
                                            ui.monospace(format_clean_f64(yv));
                                        }
                                        _ => {
                                            ui.monospace("undef.");
                                        }
                                    }
                                }

                                if let Some(py) = primary_y {
                                    ui.monospace(format!(
                                        "({} | {})",
                                        format_clean_f64(clean_x),
                                        format_clean_f64(py)
                                    ));
                                } else {
                                    ui.monospace("—");
                                }

                                ui.end_row();
                                x += step;
                                guard += 1;
                            }
                        });
                });
            });
    }
}

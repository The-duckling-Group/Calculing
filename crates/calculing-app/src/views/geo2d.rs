use crate::theme::{card_frame, ACCENT_GOLD, ACCENT_TEAL, PLOT_PALETTE};
use calculing_core::ast::format_clean_f64;
use calculing_core::geometry2d::{GeoScene2D, GeoShapeKind, Point2};
use calculing_render::camera2d::Camera2D;
use egui::{
    Align2, CentralPanel, Color32, FontId, Frame, Panel, Pos2, RichText, ScrollArea, Sense, Shape,
    Stroke, Ui,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GeoTool {
    Move,
    Point,
    Segment,
    Line,
    Circle,
    Triangle,
    Midpoint,
    Perpendicular,
    Circumcircle,
    Angle,
}

impl GeoTool {
    pub const ALL: [GeoTool; 10] = [
        Self::Move,
        Self::Point,
        Self::Segment,
        Self::Line,
        Self::Circle,
        Self::Triangle,
        Self::Midpoint,
        Self::Perpendicular,
        Self::Circumcircle,
        Self::Angle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Move => "[Maus] Bewegen / Ziehen",
            Self::Point => "[•] Punkt setzen",
            Self::Segment => "[AB] Strecke AB",
            Self::Line => "[g] Gerade durch A, B",
            Self::Circle => "[O] Kreis (Mitte, Punkt)",
            Self::Triangle => "[3] Dreieck ABC",
            Self::Midpoint => "[M] Mittelpunkt AB",
            Self::Perpendicular => "[L] Lot (Gerade AB + P)",
            Self::Circumcircle => "[U] Umkreis (A, B, C)",
            Self::Angle => "[W] Winkel ABC messen",
        }
    }

    pub fn needed_points(self) -> usize {
        match self {
            Self::Move => 0,
            Self::Point => 1,
            Self::Segment | Self::Line | Self::Circle | Self::Midpoint => 2,
            Self::Triangle | Self::Perpendicular | Self::Circumcircle | Self::Angle => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geo2DViewState {
    pub scene: GeoScene2D,
    pub cam: Camera2D,
    pub active_tool: GeoTool,
    #[serde(skip)]
    pub pending_pts: Vec<usize>,
    #[serde(skip)]
    pub dragging_pt: Option<usize>,
}

impl Default for Geo2DViewState {
    fn default() -> Self {
        Self {
            scene: GeoScene2D::default(),
            cam: Camera2D::default(),
            active_tool: GeoTool::Move,
            pending_pts: Vec::new(),
            dragging_pt: None,
        }
    }
}

impl Geo2DViewState {
    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) {
        Panel::left("geo2d_sidebar")
            .default_size(340.0)
            .min_size(270.0)
            .max_size(460.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("2D-Geometrie Baukasten")
                        .strong()
                        .color(ACCENT_GOLD),
                );
                ui.horizontal(|ui| {
                    if ui.small_button("Umkreis-Demo").clicked() {
                        self.scene.load_circumcircle_demo();
                        self.pending_pts.clear();
                    }
                    if ui.small_button("Alles leeren").clicked() {
                        self.scene.clear();
                        self.pending_pts.clear();
                    }
                    if ui.small_button("Ursprung").clicked() {
                        self.cam.reset_home();
                    }
                });

                ui.separator();
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(RichText::new("Werkzeuge:").strong().size(12.5));
                    for tool in GeoTool::ALL {
                        if ui
                            .selectable_label(self.active_tool == tool, tool.label())
                            .clicked()
                        {
                            self.active_tool = tool;
                            self.pending_pts.clear();
                        }
                    }
                    if self.active_tool != GeoTool::Move {
                        ui.small(format!(
                            "Ausgewählte Punkte: {} / {}",
                            self.pending_pts.len(),
                            self.active_tool.needed_points()
                        ));
                    }
                });

                ui.add_space(6.0);
                ui.label(RichText::new("Live-Messwerte & Objekte").strong());
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for pt in &self.scene.points {
                            ui.monospace(format!(
                                "Punkt {} = ({}, {})",
                                pt.name,
                                format_clean_f64(pt.pos.x),
                                format_clean_f64(pt.pos.y)
                            ));
                        }
                        ui.separator();
                        for sh in &self.scene.shapes {
                            let col = PLOT_PALETTE[sh.color_idx % PLOT_PALETTE.len()];
                            ui.colored_label(
                                col,
                                RichText::new(self.scene.shape_measurement(sh))
                                    .monospace()
                                    .size(12.5),
                            );
                        }
                    });
            });

        CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let painter = ui.painter_at(rect);

                // Zoom with scroll wheel
                if response.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll.abs() > 0.1 {
                        if let Some(ptr) = ui.input(|i| i.pointer.hover_pos()) {
                            self.cam
                                .zoom_at(rect, ptr, (scroll as f64 * 0.002).exp());
                        }
                    }
                }

                // Hit-test existing point within 14 px
                let hit_point = |screen_pos: Pos2, scene: &GeoScene2D, cam: &Camera2D| -> Option<usize> {
                    let mut best = None;
                    let mut best_d = 14.0_f32;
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

                // Drag points in Move mode, or pan camera if dragging empty background
                if self.active_tool == GeoTool::Move {
                    if response.drag_started() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            self.dragging_pt = hit_point(pos, &self.scene, &self.cam);
                        }
                    }
                    if response.dragged() {
                        if let Some(pid) = self.dragging_pt {
                            if let Some(pos) = response.interact_pointer_pos() {
                                let (wx, wy) = self.cam.screen_to_world(rect, pos);
                                if let Some(pt) = self.scene.get_point_mut(pid) {
                                    pt.pos = Point2::new(wx, wy);
                                }
                            }
                        } else {
                            self.cam.pan_pixels(response.drag_delta());
                        }
                    }
                    if response.drag_stopped() {
                        self.dragging_pt = None;
                    }
                } else if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let pid = if let Some(existing) = hit_point(pos, &self.scene, &self.cam) {
                            existing
                        } else {
                            let (wx, wy) = self.cam.screen_to_world(rect, pos);
                            self.scene.add_point(Point2::new(wx, wy))
                        };

                        if self.active_tool != GeoTool::Point {
                            self.pending_pts.push(pid);
                            if self.pending_pts.len() >= self.active_tool.needed_points() {
                                let p = self.pending_pts.clone();
                                self.pending_pts.clear();
                                let cidx = self.scene.shapes.len() % PLOT_PALETTE.len();
                                match self.active_tool {
                                    GeoTool::Segment => {
                                        self.scene.add_shape(
                                            GeoShapeKind::Segment { a: p[0], b: p[1] },
                                            cidx,
                                        );
                                    }
                                    GeoTool::Line => {
                                        self.scene.add_shape(
                                            GeoShapeKind::Line { a: p[0], b: p[1] },
                                            cidx,
                                        );
                                    }
                                    GeoTool::Circle => {
                                        self.scene.add_shape(
                                            GeoShapeKind::CircleThrough {
                                                center: p[0],
                                                rim: p[1],
                                            },
                                            cidx,
                                        );
                                    }
                                    GeoTool::Midpoint => {
                                        self.scene.add_midpoint(p[0], p[1]);
                                    }
                                    GeoTool::Triangle => {
                                        self.scene.add_shape(
                                            GeoShapeKind::Triangle {
                                                a: p[0],
                                                b: p[1],
                                                c: p[2],
                                            },
                                            cidx,
                                        );
                                    }
                                    GeoTool::Perpendicular => {
                                        self.scene.add_shape(
                                            GeoShapeKind::Perpendicular {
                                                line_a: p[0],
                                                line_b: p[1],
                                                through: p[2],
                                            },
                                            cidx,
                                        );
                                    }
                                    GeoTool::Circumcircle => {
                                        self.scene.add_shape(
                                            GeoShapeKind::Circumcircle {
                                                a: p[0],
                                                b: p[1],
                                                c: p[2],
                                            },
                                            cidx,
                                        );
                                    }
                                    GeoTool::Angle => {
                                        self.scene.add_shape(
                                            GeoShapeKind::Angle {
                                                a: p[0],
                                                vertex: p[1],
                                                c: p[2],
                                            },
                                            cidx,
                                        );
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }

                self.cam.draw_axes_and_grid(&painter, rect, dark_mode);

                // Draw geometric shapes
                for sh in &self.scene.shapes {
                    let col = PLOT_PALETTE[sh.color_idx % PLOT_PALETTE.len()];
                    match &sh.kind {
                        GeoShapeKind::Segment { a, b } => {
                            if let (Some(pa), Some(pb)) =
                                (self.scene.get_point(*a), self.scene.get_point(*b))
                            {
                                painter.line_segment(
                                    [
                                        self.cam.world_to_screen(rect, pa.pos.x, pa.pos.y),
                                        self.cam.world_to_screen(rect, pb.pos.x, pb.pos.y),
                                    ],
                                    Stroke::new(2.5, col),
                                );
                            }
                        }
                        GeoShapeKind::Line { a, b } => {
                            if let (Some(pa), Some(pb)) =
                                (self.scene.get_point(*a), self.scene.get_point(*b))
                            {
                                draw_infinite_line(&painter, rect, &self.cam, pa.pos, pb.pos, col);
                            }
                        }
                        GeoShapeKind::CircleThrough { center, rim } => {
                            if let (Some(pc), Some(pr)) =
                                (self.scene.get_point(*center), self.scene.get_point(*rim))
                            {
                                let r_px = (pc.pos.dist(pr.pos) * self.cam.scale) as f32;
                                let c_px = self.cam.world_to_screen(rect, pc.pos.x, pc.pos.y);
                                painter.circle_stroke(c_px, r_px, Stroke::new(2.3, col));
                            }
                        }
                        GeoShapeKind::Circumcircle { a, b, c } => {
                            if let Some((center, r)) = self.scene.circumcircle_params(*a, *b, *c) {
                                let c_px = self.cam.world_to_screen(rect, center.x, center.y);
                                let r_px = (r * self.cam.scale) as f32;
                                painter.circle_stroke(c_px, r_px, Stroke::new(2.2, col));
                                painter.circle_filled(c_px, 3.5, col);
                            }
                        }
                        GeoShapeKind::Triangle { a, b, c } => {
                            if let (Some(pa), Some(pb), Some(pc)) = (
                                self.scene.get_point(*a),
                                self.scene.get_point(*b),
                                self.scene.get_point(*c),
                            ) {
                                let p1 = self.cam.world_to_screen(rect, pa.pos.x, pa.pos.y);
                                let p2 = self.cam.world_to_screen(rect, pb.pos.x, pb.pos.y);
                                let p3 = self.cam.world_to_screen(rect, pc.pos.x, pc.pos.y);
                                let fill = Color32::from_rgba_unmultiplied(
                                    col.r(),
                                    col.g(),
                                    col.b(),
                                    38,
                                );
                                painter.add(Shape::convex_polygon(
                                    vec![p1, p2, p3],
                                    fill,
                                    Stroke::new(2.4, col),
                                ));
                            }
                        }
                        GeoShapeKind::Perpendicular {
                            line_a,
                            line_b,
                            through,
                        } => {
                            if let (Some(pa), Some(pb), Some(pt)) = (
                                self.scene.get_point(*line_a),
                                self.scene.get_point(*line_b),
                                self.scene.get_point(*through),
                            ) {
                                let dx = pb.pos.x - pa.pos.x;
                                let dy = pb.pos.y - pa.pos.y;
                                let p2 = Point2::new(pt.pos.x - dy, pt.pos.y + dx);
                                draw_infinite_line(&painter, rect, &self.cam, pt.pos, p2, col);
                            }
                        }
                        GeoShapeKind::Angle { a, vertex, c } => {
                            if let (Some(deg), Some(pv)) =
                                (self.scene.angle_deg(*a, *vertex, *c), self.scene.get_point(*vertex))
                            {
                                let vp = self.cam.world_to_screen(rect, pv.pos.x, pv.pos.y);
                                painter.circle_stroke(vp, 22.0, Stroke::new(2.0, ACCENT_TEAL));
                                painter.text(
                                    Pos2::new(vp.x + 24.0, vp.y - 10.0),
                                    Align2::LEFT_BOTTOM,
                                    format!("{}°", format_clean_f64(deg)),
                                    FontId::monospace(12.5),
                                    ACCENT_TEAL,
                                );
                            }
                        }
                    }
                }

                // Draw draggable points on top
                for pt in &self.scene.points {
                    let sp = self.cam.world_to_screen(rect, pt.pos.x, pt.pos.y);
                    let selected = self.pending_pts.contains(&pt.id);
                    let col = if selected { ACCENT_TEAL } else { ACCENT_GOLD };
                    painter.circle_filled(sp, if selected { 7.0 } else { 5.8 }, col);
                    painter.circle_stroke(sp, 6.0, Stroke::new(1.5, Color32::WHITE));
                    painter.text(
                        Pos2::new(sp.x + 8.0, sp.y - 8.0),
                        Align2::LEFT_BOTTOM,
                        &pt.name,
                        FontId::proportional(13.5),
                        col,
                    );
                }
            });
    }
}

fn draw_infinite_line(
    painter: &egui::Painter,
    rect: egui::Rect,
    cam: &Camera2D,
    a: Point2,
    b: Point2,
    col: Color32,
) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = dx.hypot(dy);
    if len < 1e-10 {
        return;
    }
    let far = 2000.0 / cam.scale;
    let p1 = Point2::new(a.x - dx / len * far, a.y - dy / len * far);
    let p2 = Point2::new(a.x + dx / len * far, a.y + dy / len * far);
    painter.line_segment(
        [
            cam.world_to_screen(rect, p1.x, p1.y),
            cam.world_to_screen(rect, p2.x, p2.y),
        ],
        Stroke::new(2.0, col),
    );
}

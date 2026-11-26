use calculing_core::ast::Expr;
use calculing_core::eval::EvalEnv;
use calculing_core::linalg::{Plane3D, Vec3};
use calculing_core::solids3d::Mesh3D;
use egui::{Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Colormap3D {
    ObsidianGold,
    TealOcean,
    Thermal,
    Emerald,
    SolidColor,
}

impl Colormap3D {
    pub const ALL: [Colormap3D; 5] = [
        Self::ObsidianGold,
        Self::TealOcean,
        Self::Thermal,
        Self::Emerald,
        Self::SolidColor,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ObsidianGold => "Duckling Gold & Teal",
            Self::TealOcean => "Arktis-Ozean",
            Self::Thermal => "Thermal Spektrum",
            Self::Emerald => "Smaragd Höhenfeld",
            Self::SolidColor => "Unifarben",
        }
    }

    pub fn sample(self, t: f64, fallback: Color32) -> Color32 {
        let u = t.clamp(0.0, 1.0) as f32;
        match self {
            Self::SolidColor => fallback,
            Self::ObsidianGold => lerp3(
                Color32::from_rgb(20, 128, 138),
                Color32::from_rgb(45, 212, 191),
                Color32::from_rgb(245, 183, 49),
                u,
            ),
            Self::TealOcean => lerp3(
                Color32::from_rgb(18, 62, 124),
                Color32::from_rgb(38, 166, 188),
                Color32::from_rgb(186, 242, 239),
                u,
            ),
            Self::Thermal => lerp3(
                Color32::from_rgb(34, 94, 168),
                Color32::from_rgb(245, 158, 11),
                Color32::from_rgb(244, 63, 94),
                u,
            ),
            Self::Emerald => lerp3(
                Color32::from_rgb(16, 85, 68),
                Color32::from_rgb(34, 197, 138),
                Color32::from_rgb(217, 249, 157),
                u,
            ),
        }
    }
}

fn lerp3(c0: Color32, c1: Color32, c2: Color32, t: f32) -> Color32 {
    if t < 0.5 {
        lerp_color(c0, c1, t * 2.0)
    } else {
        lerp_color(c1, c2, (t - 0.5) * 2.0)
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t) as u8,
        (a.g() as f32 * inv + b.g() as f32 * t) as u8,
        (a.b() as f32 * inv + b.b() as f32 * t) as u8,
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Camera3D {
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
    pub target: Vec3,
    pub orthographic: bool,
    pub auto_rotate: bool,
    pub show_axes: bool,
    pub show_xy_grid: bool,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            yaw: -0.72,
            pitch: 0.48,
            distance: 13.5,
            target: Vec3::ZERO,
            orthographic: false,
            auto_rotate: false,
            show_axes: true,
            show_xy_grid: true,
        }
    }
}

impl Camera3D {
    pub fn reset_home(&mut self) {
        *self = Self::default();
    }

    pub fn basis(&self) -> (Vec3, Vec3, Vec3, Vec3) {
        // Z-up spherical coordinates around `target`
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();

        let eye_offset = Vec3::new(
            self.distance * cp * cy,
            self.distance * cp * sy,
            self.distance * sp,
        );
        let eye = self.target.add(eye_offset);
        let forward = self.target.sub(eye).normalize();
        let world_up = Vec3::Z;
        let mut right = forward.cross(world_up);
        if right.norm_sq() < 1e-9 {
            right = Vec3::Y;
        } else {
            right = right.normalize();
        }
        let up = right.cross(forward).normalize();
        (eye, right, up, forward)
    }

    /// Projects a 3D world point `(x, y, z)` to `(screen_pos, depth_along_view)`.
    pub fn project(&self, rect: Rect, p: Vec3) -> Option<(Pos2, f64)> {
        let (eye, right, up, forward) = self.basis();
        let rel = p.sub(eye);
        let z_cam = rel.dot(forward);
        if !self.orthographic && z_cam <= 0.2 {
            return None;
        }
        let x_cam = rel.dot(right);
        let y_cam = rel.dot(up);

        let min_dim = rect.width().min(rect.height()) as f64;
        let scale = if self.orthographic {
            min_dim / (self.distance * 0.95).max(0.1)
        } else {
            (min_dim * 1.05) / z_cam
        };

        let center = rect.center();
        let sx = center.x + (x_cam * scale) as f32;
        let sy = center.y - (y_cam * scale) as f32;
        Some((Pos2::new(sx, sy), z_cam))
    }

    pub fn handle_mouse(&mut self, response: &egui::Response, scroll_y: f32) {
        if response.dragged_by(egui::PointerButton::Primary) {
            let d = response.drag_delta();
            self.yaw -= (d.x as f64) * 0.0085;
            self.pitch = (self.pitch + (d.y as f64) * 0.0085).clamp(-1.50, 1.50);
            self.auto_rotate = false;
        } else if response.dragged_by(egui::PointerButton::Secondary)
            || response.dragged_by(egui::PointerButton::Middle)
        {
            let d: Vec2 = response.drag_delta();
            let (_, right, up, _) = self.basis();
            let pan_speed = self.distance * 0.0018;
            self.target = self
                .target
                .sub(right.scale((d.x as f64) * pan_speed))
                .add(up.scale((d.y as f64) * pan_speed));
        }

        if scroll_y.abs() > 0.1 {
            let factor = (-scroll_y as f64 * 0.0018).exp();
            self.distance = (self.distance * factor).clamp(1.5, 160.0);
        }
    }
}

enum Prim3D {
    Tri {
        pts: [Pos2; 3],
        fill: Color32,
        stroke: Stroke,
        depth: f64,
    },
    Line {
        a: Pos2,
        b: Pos2,
        stroke: Stroke,
        depth: f64,
    },
    Point {
        pos: Pos2,
        radius: f32,
        color: Color32,
        label: Option<String>,
        depth: f64,
    },
}

impl Prim3D {
    fn depth(&self) -> f64 {
        match self {
            Self::Tri { depth, .. } | Self::Line { depth, .. } | Self::Point { depth, .. } => *depth,
        }
    }
}

pub struct Scene3DBuffer {
    prims: Vec<Prim3D>,
    pub rect: Rect,
    pub cam: Camera3D,
    pub light_dir: Vec3,
}

impl Scene3DBuffer {
    pub fn new(rect: Rect, cam: Camera3D) -> Self {
        Self {
            prims: Vec::with_capacity(4096),
            rect,
            cam,
            light_dir: Vec3::new(0.45, -0.55, 0.72).normalize(),
        }
    }

    pub fn add_reference_frame(&mut self, extent: f64, dark_mode: bool) {
        let grid_col = if dark_mode {
            Color32::from_rgba_unmultiplied(255, 255, 255, 22)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 28)
        };

        if self.cam.show_xy_grid {
            let n = extent.round().clamp(3.0, 12.0) as i32;
            for i in -n..=n {
                let v = i as f64;
                self.add_segment(
                    Vec3::new(v, -extent, 0.0),
                    Vec3::new(v, extent, 0.0),
                    Stroke::new(1.0, grid_col),
                );
                self.add_segment(
                    Vec3::new(-extent, v, 0.0),
                    Vec3::new(extent, v, 0.0),
                    Stroke::new(1.0, grid_col),
                );
            }
        }

        if self.cam.show_axes {
            let len = extent * 1.12;
            let cx = Color32::from_rgb(244, 93, 108); // X Red-Coral
            let cy = Color32::from_rgb(52, 211, 153); // Y Emerald
            let cz = Color32::from_rgb(56, 189, 248); // Z Sky Blue

            self.add_segment(Vec3::new(-len, 0.0, 0.0), Vec3::ZERO, Stroke::new(1.1, cx.gamma_multiply(0.45)));
            self.add_segment(Vec3::new(0.0, -len, 0.0), Vec3::ZERO, Stroke::new(1.1, cy.gamma_multiply(0.45)));
            self.add_segment(Vec3::new(0.0, 0.0, -len * 0.7), Vec3::ZERO, Stroke::new(1.1, cz.gamma_multiply(0.45)));

            self.add_arrow(Vec3::ZERO, Vec3::new(len, 0.0, 0.0), cx, 2.2, Some("X".into()));
            self.add_arrow(Vec3::ZERO, Vec3::new(0.0, len, 0.0), cy, 2.2, Some("Y".into()));
            self.add_arrow(Vec3::ZERO, Vec3::new(0.0, 0.0, len * 0.9), cz, 2.2, Some("Z".into()));
        }
    }

    pub fn add_segment(&mut self, a: Vec3, b: Vec3, stroke: Stroke) {
        if let (Some((pa, da)), Some((pb, db))) =
            (self.cam.project(self.rect, a), self.cam.project(self.rect, b))
        {
            self.prims.push(Prim3D::Line {
                a: pa,
                b: pb,
                stroke,
                depth: 0.5 * (da + db),
            });
        }
    }

    pub fn add_point(&mut self, p: Vec3, radius: f32, color: Color32, label: Option<String>) {
        if let Some((pos, depth)) = self.cam.project(self.rect, p) {
            self.prims.push(Prim3D::Point {
                pos,
                radius,
                color,
                label,
                depth: depth - 0.02,
            });
        }
    }

    /// Adds a shaded 3D vector arrow with a true 3D cone arrowhead!
    pub fn add_arrow(
        &mut self,
        origin: Vec3,
        tip: Vec3,
        color: Color32,
        width: f32,
        label: Option<String>,
    ) {
        let dir = tip.sub(origin);
        let len = dir.norm();
        if len < 1e-6 {
            self.add_point(origin, 4.0, color, label);
            return;
        }
        let u = dir.scale(1.0 / len);
        let head_len = (len * 0.18).clamp(0.18, 0.52);
        let head_rad = head_len * 0.36;
        let shaft_end = tip.sub(u.scale(head_len * 0.85));

        self.add_segment(origin, shaft_end, Stroke::new(width, color));

        // Orthogonal basis for 3D cone head
        let helper = if u.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
        let b1 = u.cross(helper).normalize();
        let b2 = u.cross(b1).normalize();
        let base_center = tip.sub(u.scale(head_len));
        let segs = 10usize;
        for i in 0..segs {
            let a0 = TAU * (i as f64) / (segs as f64);
            let a1 = TAU * ((i + 1) as f64) / (segs as f64);
            let p0 = base_center
                .add(b1.scale(head_rad * a0.cos()))
                .add(b2.scale(head_rad * a0.sin()));
            let p1 = base_center
                .add(b1.scale(head_rad * a1.cos()))
                .add(b2.scale(head_rad * a1.sin()));
            self.add_shaded_triangle(p0, p1, tip, color, 245, Stroke::NONE);
        }

        if let Some(lbl) = label {
            let lbl_pos = tip.add(u.scale(0.22));
            self.add_point(lbl_pos, 0.0, color, Some(lbl));
        }
    }

    pub fn add_shaded_triangle(
        &mut self,
        v0: Vec3,
        v1: Vec3,
        v2: Vec3,
        base_col: Color32,
        alpha: u8,
        edge_stroke: Stroke,
    ) {
        let (Some((p0, d0)), Some((p1, d1)), Some((p2, d2))) = (
            self.cam.project(self.rect, v0),
            self.cam.project(self.rect, v1),
            self.cam.project(self.rect, v2),
        ) else {
            return;
        };

        let cross_2d = (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
        if cross_2d.abs() < 0.35 {
            return;
        }
        let ordered_pts = if cross_2d > 0.0 {
            [p0, p1, p2]
        } else {
            [p0, p2, p1]
        };

        let mut n = v1.sub(v0).cross(v2.sub(v0)).normalize();
        let (eye, _, _, _) = self.cam.basis();
        let centroid = v0.add(v1).add(v2).scale(1.0 / 3.0);
        let view_dir = eye.sub(centroid).normalize();
        if n.dot(view_dir) < 0.0 {
            n = n.scale(-1.0);
        }

        let diffuse = n.dot(self.light_dir).max(0.0);
        let half_vec = self.light_dir.add(view_dir).normalize();
        let spec = n.dot(half_vec).max(0.0).powi(24) * 0.28;
        let intensity = (0.36 + 0.62 * diffuse) as f32;

        let r = ((base_col.r() as f32) * intensity + 255.0 * (spec as f32)).clamp(0.0, 255.0) as u8;
        let g = ((base_col.g() as f32) * intensity + 255.0 * (spec as f32)).clamp(0.0, 255.0) as u8;
        let b = ((base_col.b() as f32) * intensity + 255.0 * (spec as f32)).clamp(0.0, 255.0) as u8;

        self.prims.push(Prim3D::Tri {
            pts: ordered_pts,
            fill: Color32::from_rgba_unmultiplied(r, g, b, alpha),
            stroke: edge_stroke,
            depth: (d0 + d1 + d2) / 3.0,
        });
    }

    pub fn add_mesh(
        &mut self,
        mesh: &Mesh3D,
        color: Color32,
        opacity: f32,
        show_faces: bool,
        show_wireframe: bool,
    ) {
        let alpha = (opacity.clamp(0.05, 1.0) * 255.0) as u8;
        if show_faces {
            for tri in &mesh.triangles {
                self.add_shaded_triangle(
                    mesh.vertices[tri[0]],
                    mesh.vertices[tri[1]],
                    mesh.vertices[tri[2]],
                    color,
                    alpha,
                    Stroke::NONE,
                );
            }
        }
        if show_wireframe {
            let wire_col = if show_faces {
                Color32::from_rgba_unmultiplied(255, 255, 255, 135)
            } else {
                color
            };
            for edge in &mesh.edges {
                self.add_segment(
                    mesh.vertices[edge[0]],
                    mesh.vertices[edge[1]],
                    Stroke::new(if show_faces { 1.1 } else { 1.8 }, wire_col),
                );
            }
        }
    }

    /// Tessellates and shades an explicit 3D surface `z = f(x, y)` over `[-extent, extent]^2`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_surface_z_fxy(
        &mut self,
        expr: &Expr,
        env: &EvalEnv,
        extent: f64,
        res: usize,
        colormap: Colormap3D,
        fallback_col: Color32,
        opacity: f32,
        wireframe: bool,
    ) {
        let n = res.clamp(12, 68);
        let mut sub = env.clone();
        let step = (2.0 * extent) / (n as f64);
        let z_clip = extent * 2.5;

        let mut pts = vec![None; (n + 1) * (n + 1)];
        let mut z_min = f64::INFINITY;
        let mut z_max = f64::NEG_INFINITY;

        for iy in 0..=n {
            let y = -extent + (iy as f64) * step;
            sub.set_var("y", y);
            for ix in 0..=n {
                let x = -extent + (ix as f64) * step;
                sub.set_var("x", x);
                if let Ok(z) = sub.eval_real(expr) {
                    if z.is_finite() && z.abs() <= z_clip {
                        z_min = z_min.min(z);
                        z_max = z_max.max(z);
                        pts[iy * (n + 1) + ix] = Some(Vec3::new(x, y, z));
                    }
                }
            }
        }

        let z_span = (z_max - z_min).max(1e-6);
        let alpha = (opacity.clamp(0.1, 1.0) * 255.0) as u8;
        let wire_stroke = if wireframe {
            Stroke::new(0.65, Color32::from_rgba_unmultiplied(15, 23, 42, 95))
        } else {
            Stroke::NONE
        };

        for iy in 0..n {
            for ix in 0..n {
                let p00 = pts[iy * (n + 1) + ix];
                let p10 = pts[iy * (n + 1) + ix + 1];
                let p01 = pts[(iy + 1) * (n + 1) + ix];
                let p11 = pts[(iy + 1) * (n + 1) + ix + 1];

                if let (Some(a), Some(b), Some(c), Some(d)) = (p00, p10, p01, p11) {
                    let max_jump = a
                        .z
                        .sub_abs(b.z)
                        .max(a.z.sub_abs(c.z))
                        .max(d.z.sub_abs(b.z));
                    if max_jump > extent * 1.6 {
                        continue;
                    }
                    let t1 = (((a.z + b.z + c.z) / 3.0) - z_min) / z_span;
                    let t2 = (((b.z + d.z + c.z) / 3.0) - z_min) / z_span;
                    self.add_shaded_triangle(
                        a,
                        b,
                        c,
                        colormap.sample(t1, fallback_col),
                        alpha,
                        wire_stroke,
                    );
                    self.add_shaded_triangle(
                        b,
                        d,
                        c,
                        colormap.sample(t2, fallback_col),
                        alpha,
                        wire_stroke,
                    );
                }
            }
        }
    }

    /// Renders a 3D parametric space curve `(x(t), y(t), z(t))` over `[t_min, t_max]`.
    #[allow(clippy::too_many_arguments)]
    pub fn add_space_curve(
        &mut self,
        x_expr: &Expr,
        y_expr: &Expr,
        z_expr: &Expr,
        t_min: f64,
        t_max: f64,
        env: &EvalEnv,
        color: Color32,
        width: f32,
    ) {
        let mut sub = env.clone();
        let samples = 360usize;
        let mut prev: Option<Vec3> = None;
        for i in 0..=samples {
            let t = t_min + (t_max - t_min) * (i as f64) / (samples as f64);
            sub.set_var("t", t);
            let (Ok(x), Ok(y), Ok(z)) = (
                sub.eval_real(x_expr),
                sub.eval_real(y_expr),
                sub.eval_real(z_expr),
            ) else {
                prev = None;
                continue;
            };
            if x.is_finite() && y.is_finite() && z.is_finite() {
                let cur = Vec3::new(x, y, z);
                if let Some(p) = prev {
                    self.add_segment(p, cur, Stroke::new(width, color));
                }
                prev = Some(cur);
            } else {
                prev = None;
            }
        }
    }

    /// Renders an analytic 3D Plane patch `n · x = d` inside `extent`.
    pub fn add_plane_patch(&mut self, plane: &Plane3D, extent: f64, color: Color32, alpha: u8) {
        let nn = plane.normal.norm_sq();
        if nn < 1e-12 {
            return;
        }
        let p0 = plane.normal.scale(plane.d / nn);
        let u_unit = plane.normal.normalize();
        let helper = if u_unit.z.abs() < 0.85 { Vec3::Z } else { Vec3::X };
        let t1 = u_unit.cross(helper).normalize().scale(extent);
        let t2 = u_unit.cross(t1).normalize().scale(extent);

        let c0 = p0.sub(t1).sub(t2);
        let c1 = p0.add(t1).sub(t2);
        let c2 = p0.add(t1).add(t2);
        let c3 = p0.sub(t1).add(t2);

        let sub_grid = 6usize;
        for i in 0..sub_grid {
            let u0 = (i as f64) / (sub_grid as f64);
            let u1 = ((i + 1) as f64) / (sub_grid as f64);
            for j in 0..sub_grid {
                let v0 = (j as f64) / (sub_grid as f64);
                let v1 = ((j + 1) as f64) / (sub_grid as f64);
                let bilerp = |u: f64, v: f64| -> Vec3 {
                    c0.scale((1.0 - u) * (1.0 - v))
                        .add(c1.scale(u * (1.0 - v)))
                        .add(c2.scale(u * v))
                        .add(c3.scale((1.0 - u) * v))
                };
                let q00 = bilerp(u0, v0);
                let q10 = bilerp(u1, v0);
                let q11 = bilerp(u1, v1);
                let q01 = bilerp(u0, v1);
                self.add_shaded_triangle(q00, q10, q11, color, alpha, Stroke::NONE);
                self.add_shaded_triangle(q00, q11, q01, color, alpha, Stroke::NONE);
            }
        }
        let border = Stroke::new(1.5, color);
        self.add_segment(c0, c1, border);
        self.add_segment(c1, c2, border);
        self.add_segment(c2, c3, border);
        self.add_segment(c3, c0, border);
    }

    /// Flushes all 3D primitives sorted back-to-front by camera depth onto the `egui::Painter`.
    pub fn render(mut self, painter: &Painter, dark_mode: bool) {
        let bg = if dark_mode {
            Color32::from_rgb(11, 14, 20)
        } else {
            Color32::from_rgb(246, 248, 252)
        };
        painter.rect_filled(self.rect, 0.0, bg);

        self.prims
            .sort_by(|a, b| b.depth().partial_cmp(&a.depth()).unwrap_or(Ordering::Equal));

        let font = FontId::monospace(12.0);
        for prim in self.prims {
            match prim {
                Prim3D::Tri {
                    pts, fill, stroke, ..
                } => {
                    painter.add(Shape::convex_polygon(pts.to_vec(), fill, stroke));
                }
                Prim3D::Line { a, b, stroke, .. } => {
                    painter.line_segment([a, b], stroke);
                }
                Prim3D::Point {
                    pos,
                    radius,
                    color,
                    label,
                    ..
                } => {
                    if radius > 0.1 {
                        painter.circle_filled(pos, radius, color);
                        painter.circle_stroke(pos, radius, Stroke::new(1.2, Color32::WHITE));
                    }
                    if let Some(txt) = label {
                        painter.text(
                            Pos2::new(pos.x + 4.0, pos.y - 4.0),
                            egui::Align2::LEFT_BOTTOM,
                            txt,
                            font.clone(),
                            color,
                        );
                    }
                }
            }
        }
    }
}

trait SubAbs {
    fn sub_abs(self, o: Self) -> Self;
}

impl SubAbs for f64 {
    fn sub_abs(self, o: Self) -> Self {
        (self - o).abs()
    }
}

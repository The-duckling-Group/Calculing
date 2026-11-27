use crate::ast::{format_clean_f64, BinaryOp, Expr};
use crate::cas::integrate_simpson;
use crate::eval::EvalEnv;
use crate::linalg::Vec3;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SolidKind {
    Cube,
    Cuboid,
    Sphere,
    Cylinder,
    Cone,
    Frustum,
    Pyramid,
    Prism,
    Torus,
    Tetrahedron,
    Octahedron,
    Dodecahedron,
    Icosahedron,
}

impl SolidKind {
    pub const ALL: [SolidKind; 13] = [
        Self::Cube,
        Self::Cuboid,
        Self::Sphere,
        Self::Cylinder,
        Self::Cone,
        Self::Frustum,
        Self::Pyramid,
        Self::Prism,
        Self::Torus,
        Self::Tetrahedron,
        Self::Octahedron,
        Self::Dodecahedron,
        Self::Icosahedron,
    ];

    pub fn label_de(self) -> &'static str {
        match self {
            Self::Cube => "Würfel",
            Self::Cuboid => "Quader",
            Self::Sphere => "Kugel",
            Self::Cylinder => "Zylinder",
            Self::Cone => "Kegel",
            Self::Frustum => "Kegelstumpf",
            Self::Pyramid => "Pyramide (quadr.)",
            Self::Prism => "Regelmäßiges n-Prisma",
            Self::Torus => "Torus",
            Self::Tetrahedron => "Tetraeder",
            Self::Octahedron => "Oktaeder",
            Self::Dodecahedron => "Dodekaeder",
            Self::Icosahedron => "Ikosaeder",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolidParams {
    pub kind: SolidKind,
    pub p1: f64,
    pub p2: f64,
    pub p3: f64,
    pub center: Vec3,
}

impl Default for SolidParams {
    fn default() -> Self {
        Self {
            kind: SolidKind::Cube,
            p1: 2.4,
            p2: 2.0,
            p3: 6.0,
            center: Vec3::ZERO,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SolidMetrics {
    pub volume: f64,
    pub surface_area: f64,
    pub lateral_area: Option<f64>,
    pub base_area: Option<f64>,
    pub extra_label: &'static str,
    pub extra_value: f64,
    pub euler_vef: Option<(usize, usize, usize)>,
    pub formula_v: &'static str,
    pub formula_a: &'static str,
}

#[derive(Debug, Clone)]
pub struct Mesh3D {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[usize; 3]>,
    pub edges: Vec<[usize; 2]>,
}

impl SolidParams {
    pub fn reset_defaults_for_kind(&mut self, kind: SolidKind) {
        self.kind = kind;
        match kind {
            SolidKind::Cube => self.p1 = 2.5,
            SolidKind::Cuboid => {
                self.p1 = 3.0;
                self.p2 = 2.0;
                self.p3 = 2.2;
            }
            SolidKind::Sphere => self.p1 = 2.0,
            SolidKind::Cylinder => {
                self.p1 = 1.5;
                self.p2 = 3.0;
            }
            SolidKind::Cone => {
                self.p1 = 1.8;
                self.p2 = 3.2;
            }
            SolidKind::Frustum => {
                self.p1 = 2.0;
                self.p2 = 1.0;
                self.p3 = 2.8;
            }
            SolidKind::Pyramid => {
                self.p1 = 2.6;
                self.p2 = 3.0;
            }
            SolidKind::Prism => {
                self.p1 = 1.8;
                self.p2 = 3.0;
                self.p3 = 6.0;
            }
            SolidKind::Torus => {
                self.p1 = 2.2;
                self.p2 = 0.75;
            }
            SolidKind::Tetrahedron => self.p1 = 3.0,
            SolidKind::Octahedron => self.p1 = 2.6,
            SolidKind::Dodecahedron => self.p1 = 1.5,
            SolidKind::Icosahedron => self.p1 = 2.1,
        }
    }

    pub fn compute_metrics(&self) -> SolidMetrics {
        match self.kind {
            SolidKind::Cube => {
                let a = self.p1.max(0.01);
                SolidMetrics {
                    volume: a * a * a,
                    surface_area: 6.0 * a * a,
                    lateral_area: Some(4.0 * a * a),
                    base_area: Some(a * a),
                    extra_label: "Raumdiagonale d",
                    extra_value: a * 3.0_f64.sqrt(),
                    euler_vef: Some((8, 12, 6)),
                    formula_v: "V = a³",
                    formula_a: "O = 6·a²",
                }
            }
            SolidKind::Cuboid => {
                let (a, b, c) = (self.p1.max(0.01), self.p2.max(0.01), self.p3.max(0.01));
                SolidMetrics {
                    volume: a * b * c,
                    surface_area: 2.0 * (a * b + b * c + a * c),
                    lateral_area: Some(2.0 * (a + b) * c),
                    base_area: Some(a * b),
                    extra_label: "Raumdiagonale d",
                    extra_value: (a * a + b * b + c * c).sqrt(),
                    euler_vef: Some((8, 12, 6)),
                    formula_v: "V = a·b·c",
                    formula_a: "O = 2(ab + bc + ac)",
                }
            }
            SolidKind::Sphere => {
                let r = self.p1.max(0.01);
                SolidMetrics {
                    volume: (4.0 / 3.0) * PI * r.powi(3),
                    surface_area: 4.0 * PI * r * r,
                    lateral_area: None,
                    base_area: Some(PI * r * r),
                    extra_label: "Äquatorumfang U",
                    extra_value: TAU * r,
                    euler_vef: None,
                    formula_v: "V = 4/3·π·r³",
                    formula_a: "O = 4·π·r²",
                }
            }
            SolidKind::Cylinder => {
                let (r, h) = (self.p1.max(0.01), self.p2.max(0.01));
                let g = PI * r * r;
                let m = TAU * r * h;
                SolidMetrics {
                    volume: g * h,
                    surface_area: 2.0 * g + m,
                    lateral_area: Some(m),
                    base_area: Some(g),
                    extra_label: "Durchmesser d",
                    extra_value: 2.0 * r,
                    euler_vef: None,
                    formula_v: "V = π·r²·h",
                    formula_a: "O = 2πr² + 2πrh",
                }
            }
            SolidKind::Cone => {
                let (r, h) = (self.p1.max(0.01), self.p2.max(0.01));
                let s = r.hypot(h);
                let g = PI * r * r;
                let m = PI * r * s;
                SolidMetrics {
                    volume: (1.0 / 3.0) * g * h,
                    surface_area: g + m,
                    lateral_area: Some(m),
                    base_area: Some(g),
                    extra_label: "Mantellinie s",
                    extra_value: s,
                    euler_vef: None,
                    formula_v: "V = 1/3·π·r²·h",
                    formula_a: "O = πr(r + s)",
                }
            }
            SolidKind::Frustum => {
                let (r1, r2, h) = (
                    self.p1.max(0.01),
                    self.p2.max(0.01),
                    self.p3.max(0.01),
                );
                let s = h.hypot(r1 - r2);
                let m = PI * (r1 + r2) * s;
                let g1 = PI * r1 * r1;
                let g2 = PI * r2 * r2;
                SolidMetrics {
                    volume: (PI * h / 3.0) * (r1 * r1 + r1 * r2 + r2 * r2),
                    surface_area: g1 + g2 + m,
                    lateral_area: Some(m),
                    base_area: Some(g1),
                    extra_label: "Mantellinie s",
                    extra_value: s,
                    euler_vef: None,
                    formula_v: "V = πh/3·(r₁² + r₁r₂ + r₂²)",
                    formula_a: "O = π(r₁² + r₂² + (r₁+r₂)s)",
                }
            }
            SolidKind::Pyramid => {
                let (a, h) = (self.p1.max(0.01), self.p2.max(0.01));
                let ha = h.hypot(0.5 * a);
                let g = a * a;
                let m = 2.0 * a * ha;
                SolidMetrics {
                    volume: (1.0 / 3.0) * g * h,
                    surface_area: g + m,
                    lateral_area: Some(m),
                    base_area: Some(g),
                    extra_label: "Seitenhöhe h_a",
                    extra_value: ha,
                    euler_vef: Some((5, 8, 5)),
                    formula_v: "V = 1/3·a²·h",
                    formula_a: "O = a² + 2·a·h_a",
                }
            }
            SolidKind::Prism => {
                let r = self.p1.max(0.01);
                let h = self.p2.max(0.01);
                let n = (self.p3.round() as usize).clamp(3, 16);
                let nf = n as f64;
                let side = 2.0 * r * (PI / nf).sin();
                let g = 0.5 * nf * r * r * (TAU / nf).sin();
                let m = nf * side * h;
                SolidMetrics {
                    volume: g * h,
                    surface_area: 2.0 * g + m,
                    lateral_area: Some(m),
                    base_area: Some(g),
                    extra_label: "Seitenlänge a",
                    extra_value: side,
                    euler_vef: Some((2 * n, 3 * n, n + 2)),
                    formula_v: "V = G·h",
                    formula_a: "O = 2G + M",
                }
            }
            SolidKind::Torus => {
                let big_r = self.p1.max(0.1);
                let small_r = self.p2.clamp(0.05, big_r * 0.95);
                SolidMetrics {
                    volume: 2.0 * PI * PI * big_r * small_r * small_r,
                    surface_area: 4.0 * PI * PI * big_r * small_r,
                    lateral_area: None,
                    base_area: None,
                    extra_label: "Außenradius R+r",
                    extra_value: big_r + small_r,
                    euler_vef: None,
                    formula_v: "V = 2·π²·R·r²",
                    formula_a: "O = 4·π²·R·r",
                }
            }
            SolidKind::Tetrahedron => {
                let a = self.p1.max(0.01);
                SolidMetrics {
                    volume: a.powi(3) / (6.0 * 2.0_f64.sqrt()),
                    surface_area: 3.0_f64.sqrt() * a * a,
                    lateral_area: None,
                    base_area: Some(0.25 * 3.0_f64.sqrt() * a * a),
                    extra_label: "Höhe h",
                    extra_value: (2.0_f64 / 3.0).sqrt() * a,
                    euler_vef: Some((4, 6, 4)),
                    formula_v: "V = a³ / (6√2)",
                    formula_a: "O = √3·a²",
                }
            }
            SolidKind::Octahedron => {
                let a = self.p1.max(0.01);
                SolidMetrics {
                    volume: 2.0_f64.sqrt() / 3.0 * a.powi(3),
                    surface_area: 2.0 * 3.0_f64.sqrt() * a * a,
                    lateral_area: None,
                    base_area: None,
                    extra_label: "Umkugelradius R",
                    extra_value: a / 2.0_f64.sqrt(),
                    euler_vef: Some((6, 12, 8)),
                    formula_v: "V = √2/3·a³",
                    formula_a: "O = 2√3·a²",
                }
            }
            SolidKind::Dodecahedron => {
                let a = self.p1.max(0.01);
                SolidMetrics {
                    volume: 0.25 * (15.0 + 7.0 * 5.0_f64.sqrt()) * a.powi(3),
                    surface_area: 3.0 * (25.0 + 10.0 * 5.0_f64.sqrt()).sqrt() * a * a,
                    lateral_area: None,
                    base_area: None,
                    extra_label: "Umkugelradius R",
                    extra_value: 0.25 * 3.0_f64.sqrt() * (1.0 + 5.0_f64.sqrt()) * a,
                    euler_vef: Some((20, 30, 12)),
                    formula_v: "V = (15+7√5)/4·a³",
                    formula_a: "O = 3√(25+10√5)·a²",
                }
            }
            SolidKind::Icosahedron => {
                let a = self.p1.max(0.01);
                let phi = (1.0 + 5.0_f64.sqrt()) * 0.5;
                SolidMetrics {
                    volume: (5.0 / 12.0) * (3.0 + 5.0_f64.sqrt()) * a.powi(3),
                    surface_area: 5.0 * 3.0_f64.sqrt() * a * a,
                    lateral_area: None,
                    base_area: None,
                    extra_label: "Umkugelradius R",
                    extra_value: 0.5 * a * (phi * phi + 1.0).sqrt(),
                    euler_vef: Some((12, 30, 20)),
                    formula_v: "V = 5(3+√5)/12·a³",
                    formula_a: "O = 5√3·a²",
                }
            }
        }
    }

    pub fn generate_mesh(&self) -> Mesh3D {
        let mut mesh = match self.kind {
            SolidKind::Cube => build_box(self.p1, self.p1, self.p1),
            SolidKind::Cuboid => build_box(self.p1, self.p2, self.p3),
            SolidKind::Sphere => build_uv_sphere(self.p1, 28, 18),
            SolidKind::Cylinder => build_frustum(self.p1, self.p1, self.p2, 32),
            SolidKind::Cone => build_cone(self.p1, self.p2, 32),
            SolidKind::Frustum => build_frustum(self.p1, self.p2, self.p3, 32),
            SolidKind::Pyramid => build_pyramid(self.p1, self.p2),
            SolidKind::Prism => {
                let n = (self.p3.round() as usize).clamp(3, 16);
                build_frustum(self.p1, self.p1, self.p2, n)
            }
            SolidKind::Torus => build_torus(self.p1, self.p2.min(self.p1 * 0.95), 32, 18),
            SolidKind::Tetrahedron => build_tetrahedron(self.p1),
            SolidKind::Octahedron => build_octahedron(self.p1),
            SolidKind::Dodecahedron => build_dodecahedron(self.p1),
            SolidKind::Icosahedron => build_icosahedron(self.p1),
        };

        if self.center.norm_sq() > 1e-12 {
            for v in &mut mesh.vertices {
                *v = v.add(self.center);
            }
        }
        mesh
    }

    pub fn summary_line(&self) -> String {
        let m = self.compute_metrics();
        format!(
            "{}: V = {} , O = {}",
            self.kind.label_de(),
            format_clean_f64(m.volume),
            format_clean_f64(m.surface_area)
        )
    }
}

/// Generates a 3D Solid of Revolution mesh by rotating `y = f(x)` on `[a, b]` around the X-axis,
/// returning `(Mesh3D, exact_volume)`.
pub fn build_revolution_x(
    expr: &Expr,
    env: &EvalEnv,
    a: f64,
    b: f64,
    x_segs: usize,
    theta_segs: usize,
) -> Result<(Mesh3D, f64), String> {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let nx = x_segs.clamp(8, 64);
    let nt = theta_segs.clamp(12, 48);
    let mut sub = env.clone();

    let mut vertices = Vec::with_capacity((nx + 1) * (nt + 1));
    for ix in 0..=nx {
        let x = lo + (hi - lo) * (ix as f64) / (nx as f64);
        sub.set_var("x", x);
        let r = sub.eval_real(expr).unwrap_or(0.0).abs().min(25.0);
        for it in 0..=nt {
            let th = TAU * (it as f64) / (nt as f64);
            vertices.push(Vec3::new(x, r * th.cos(), r * th.sin()));
        }
    }

    let stride = nt + 1;
    let mut triangles = Vec::new();
    let mut edges = Vec::new();
    for ix in 0..nx {
        for it in 0..nt {
            let i0 = ix * stride + it;
            let i1 = i0 + 1;
            let i2 = i0 + stride;
            let i3 = i2 + 1;
            triangles.push([i0, i2, i1]);
            triangles.push([i1, i2, i3]);
            if ix % 3 == 0 {
                edges.push([i0, i1]);
            }
            if it % 4 == 0 {
                edges.push([i0, i2]);
            }
        }
    }

    let f_sq = Expr::Binary {
        op: BinaryOp::Pow,
        left: Box::new(expr.clone()),
        right: Box::new(Expr::Number(2.0)),
    };
    let vol = PI * integrate_simpson(&f_sq, "x", lo, hi, env)?.abs();
    Ok((
        Mesh3D {
            vertices,
            triangles,
            edges,
        },
        vol,
    ))
}

fn build_box(a: f64, b: f64, c: f64) -> Mesh3D {
    let (hx, hy, hz) = (0.5 * a, 0.5 * b, 0.5 * c);
    let vertices = vec![
        Vec3::new(-hx, -hy, -hz),
        Vec3::new(hx, -hy, -hz),
        Vec3::new(hx, hy, -hz),
        Vec3::new(-hx, hy, -hz),
        Vec3::new(-hx, -hy, hz),
        Vec3::new(hx, -hy, hz),
        Vec3::new(hx, hy, hz),
        Vec3::new(-hx, hy, hz),
    ];
    let quads = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [1, 2, 6, 5],
        [3, 0, 4, 7],
    ];
    let mut triangles = Vec::with_capacity(12);
    for q in quads {
        triangles.push([q[0], q[1], q[2]]);
        triangles.push([q[0], q[2], q[3]]);
    }
    let edges = vec![
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 0],
        [4, 5],
        [5, 6],
        [6, 7],
        [7, 4],
        [0, 4],
        [1, 5],
        [2, 6],
        [3, 7],
    ];
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_pyramid(a: f64, h: f64) -> Mesh3D {
    let ha = 0.5 * a;
    let z0 = -0.35 * h;
    let z1 = z0 + h;
    let vertices = vec![
        Vec3::new(-ha, -ha, z0),
        Vec3::new(ha, -ha, z0),
        Vec3::new(ha, ha, z0),
        Vec3::new(-ha, ha, z0),
        Vec3::new(0.0, 0.0, z1),
    ];
    let triangles = vec![
        [0, 3, 2],
        [0, 2, 1],
        [0, 1, 4],
        [1, 2, 4],
        [2, 3, 4],
        [3, 0, 4],
    ];
    let edges = vec![
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 0],
        [0, 4],
        [1, 4],
        [2, 4],
        [3, 4],
    ];
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_cone(r: f64, h: f64, segs: usize) -> Mesh3D {
    let z0 = -0.35 * h;
    let z1 = z0 + h;
    let mut vertices = Vec::with_capacity(segs + 2);
    for i in 0..segs {
        let ang = TAU * (i as f64) / (segs as f64);
        vertices.push(Vec3::new(r * ang.cos(), r * ang.sin(), z0));
    }
    let base_center = vertices.len();
    vertices.push(Vec3::new(0.0, 0.0, z0));
    let apex = vertices.len();
    vertices.push(Vec3::new(0.0, 0.0, z1));

    let mut triangles = Vec::with_capacity(segs * 2);
    let mut edges = Vec::new();
    for i in 0..segs {
        let next = (i + 1) % segs;
        triangles.push([base_center, next, i]);
        triangles.push([i, next, apex]);
        edges.push([i, next]);
        if i % 4 == 0 {
            edges.push([i, apex]);
        }
    }
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_frustum(r_bottom: f64, r_top: f64, h: f64, segs: usize) -> Mesh3D {
    let z0 = -0.5 * h;
    let z1 = 0.5 * h;
    let mut vertices = Vec::with_capacity(2 * segs + 2);
    for i in 0..segs {
        let ang = TAU * (i as f64) / (segs as f64);
        vertices.push(Vec3::new(r_bottom * ang.cos(), r_bottom * ang.sin(), z0));
    }
    for i in 0..segs {
        let ang = TAU * (i as f64) / (segs as f64);
        vertices.push(Vec3::new(r_top * ang.cos(), r_top * ang.sin(), z1));
    }
    let c_bot = vertices.len();
    vertices.push(Vec3::new(0.0, 0.0, z0));
    let c_top = vertices.len();
    vertices.push(Vec3::new(0.0, 0.0, z1));

    let mut triangles = Vec::new();
    let mut edges = Vec::new();
    let step = if segs <= 12 { 1 } else { 4 };

    for i in 0..segs {
        let next = (i + 1) % segs;
        let b0 = i;
        let b1 = next;
        let t0 = segs + i;
        let t1 = segs + next;

        triangles.push([c_bot, b1, b0]);
        triangles.push([c_top, t0, t1]);
        triangles.push([b0, b1, t1]);
        triangles.push([b0, t1, t0]);

        edges.push([b0, b1]);
        edges.push([t0, t1]);
        if i % step == 0 {
            edges.push([b0, t0]);
        }
    }
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_uv_sphere(r: f64, u_segs: usize, v_segs: usize) -> Mesh3D {
    let mut vertices = Vec::new();
    for iv in 0..=v_segs {
        let phi = PI * (iv as f64) / (v_segs as f64);
        for iu in 0..=u_segs {
            let theta = TAU * (iu as f64) / (u_segs as f64);
            let x = r * phi.sin() * theta.cos();
            let y = r * phi.sin() * theta.sin();
            let z = r * phi.cos();
            vertices.push(Vec3::new(x, y, z));
        }
    }
    let stride = u_segs + 1;
    let mut triangles = Vec::new();
    let mut edges = Vec::new();
    for iv in 0..v_segs {
        for iu in 0..u_segs {
            let i0 = iv * stride + iu;
            let i1 = i0 + 1;
            let i2 = i0 + stride;
            let i3 = i2 + 1;
            triangles.push([i0, i2, i1]);
            triangles.push([i1, i2, i3]);
            if iv % 3 == 0 {
                edges.push([i0, i1]);
            }
            if iu % 4 == 0 {
                edges.push([i0, i2]);
            }
        }
    }
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_torus(big_r: f64, small_r: f64, u_segs: usize, v_segs: usize) -> Mesh3D {
    let mut vertices = Vec::new();
    for iu in 0..=u_segs {
        let u = TAU * (iu as f64) / (u_segs as f64);
        for iv in 0..=v_segs {
            let v = TAU * (iv as f64) / (v_segs as f64);
            let rc = big_r + small_r * v.cos();
            vertices.push(Vec3::new(rc * u.cos(), rc * u.sin(), small_r * v.sin()));
        }
    }
    let stride = v_segs + 1;
    let mut triangles = Vec::new();
    let mut edges = Vec::new();
    for iu in 0..u_segs {
        for iv in 0..v_segs {
            let i0 = iu * stride + iv;
            let i1 = i0 + 1;
            let i2 = i0 + stride;
            let i3 = i2 + 1;
            triangles.push([i0, i2, i1]);
            triangles.push([i1, i2, i3]);
            if iu % 2 == 0 {
                edges.push([i0, i1]);
            }
            if iv % 3 == 0 {
                edges.push([i0, i2]);
            }
        }
    }
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_tetrahedron(a: f64) -> Mesh3D {
    let s = a / (2.0 * 2.0_f64.sqrt());
    let vertices = vec![
        Vec3::new(s, s, s),
        Vec3::new(s, -s, -s),
        Vec3::new(-s, s, -s),
        Vec3::new(-s, -s, s),
    ];
    let triangles = vec![[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]];
    let edges = vec![[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

fn build_octahedron(a: f64) -> Mesh3D {
    let r = a / 2.0_f64.sqrt();
    let vertices = vec![
        Vec3::new(r, 0.0, 0.0),
        Vec3::new(-r, 0.0, 0.0),
        Vec3::new(0.0, r, 0.0),
        Vec3::new(0.0, -r, 0.0),
        Vec3::new(0.0, 0.0, r),
        Vec3::new(0.0, 0.0, -r),
    ];
    let triangles = vec![
        [0, 2, 4],
        [2, 1, 4],
        [1, 3, 4],
        [3, 0, 4],
        [2, 0, 5],
        [1, 2, 5],
        [3, 1, 5],
        [0, 3, 5],
    ];
    let edges = vec![
        [0, 2],
        [2, 1],
        [1, 3],
        [3, 0],
        [0, 4],
        [2, 4],
        [1, 4],
        [3, 4],
        [0, 5],
        [2, 5],
        [1, 5],
        [3, 5],
    ];
    Mesh3D {
        vertices,
        triangles,
        edges,
    }
}

/// Constructs a regular Dodecahedron as the exact geometric dual of the Icosahedron!
fn build_dodecahedron(a: f64) -> Mesh3D {
    let ico = build_icosahedron(1.0);
    // The 20 face centroids of the icosahedron form the 20 vertices of the dual dodecahedron!
    let mut raw_verts: Vec<Vec3> = ico
        .triangles
        .iter()
        .map(|t| {
            ico.vertices[t[0]]
                .add(ico.vertices[t[1]])
                .add(ico.vertices[t[2]])
                .scale(1.0 / 3.0)
        })
        .collect();

    // Compute natural edge length between two adjacent face centroids and scale to `a`
    let mut min_d = f64::INFINITY;
    for i in 0..raw_verts.len() {
        for j in (i + 1)..raw_verts.len() {
            let d = raw_verts[i].sub(raw_verts[j]).norm();
            if d > 1e-6 && d < min_d {
                min_d = d;
            }
        }
    }
    let scale = a / min_d;
    for v in &mut raw_verts {
        *v = v.scale(scale);
    }

    // Each of the 12 icosahedron vertices corresponds to 1 pentagonal face of the dodecahedron!
    let mut triangles = Vec::with_capacity(36);
    let mut edge_set = std::collections::BTreeSet::new();

    for ico_v_idx in 0..ico.vertices.len() {
        let mut incident_faces: Vec<usize> = ico
            .triangles
            .iter()
            .enumerate()
            .filter_map(|(f_idx, t)| {
                if t.contains(&ico_v_idx) {
                    Some(f_idx)
                } else {
                    None
                }
            })
            .collect();

        if incident_faces.len() == 5 {
            let normal = ico.vertices[ico_v_idx].normalize();
            let helper = if normal.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
            let b1 = normal.cross(helper).normalize();
            let b2 = normal.cross(b1).normalize();
            let center = incident_faces
                .iter()
                .fold(Vec3::ZERO, |acc, &fi| acc.add(raw_verts[fi]))
                .scale(0.2);

            incident_faces.sort_by(|&fa, &fb| {
                let da = raw_verts[fa].sub(center);
                let db = raw_verts[fb].sub(center);
                let ang_a = da.dot(b2).atan2(da.dot(b1));
                let ang_b = db.dot(b2).atan2(db.dot(b1));
                ang_a.partial_cmp(&ang_b).unwrap_or(std::cmp::Ordering::Equal)
            });

            for k in 0..5 {
                let va = incident_faces[k];
                let vb = incident_faces[(k + 1) % 5];
                let (lo, hi) = if va < vb { (va, vb) } else { (vb, va) };
                edge_set.insert([lo, hi]);
            }
            triangles.push([incident_faces[0], incident_faces[1], incident_faces[2]]);
            triangles.push([incident_faces[0], incident_faces[2], incident_faces[3]]);
            triangles.push([incident_faces[0], incident_faces[3], incident_faces[4]]);
        }
    }

    Mesh3D {
        vertices: raw_verts,
        triangles,
        edges: edge_set.into_iter().collect(),
    }
}

fn build_icosahedron(a: f64) -> Mesh3D {
    let phi = (1.0 + 5.0_f64.sqrt()) * 0.5;
    let s = 0.5 * a;
    let p = s * phi;
    let vertices = vec![
        Vec3::new(-s, p, 0.0),
        Vec3::new(s, p, 0.0),
        Vec3::new(-s, -p, 0.0),
        Vec3::new(s, -p, 0.0),
        Vec3::new(0.0, -s, p),
        Vec3::new(0.0, s, p),
        Vec3::new(0.0, -s, -p),
        Vec3::new(0.0, s, -p),
        Vec3::new(p, 0.0, -s),
        Vec3::new(p, 0.0, s),
        Vec3::new(-p, 0.0, -s),
        Vec3::new(-p, 0.0, s),
    ];
    let triangles = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let mut edge_set = std::collections::BTreeSet::new();
    for t in &triangles {
        for &(i, j) in &[(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (lo, hi) = if i < j { (i, j) } else { (j, i) };
            edge_set.insert([lo, hi]);
        }
    }
    Mesh3D {
        vertices,
        triangles,
        edges: edge_set.into_iter().collect(),
    }
}

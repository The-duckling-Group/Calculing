use crate::ast::format_clean_f64;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

impl Point2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn dist(self, o: Self) -> f64 {
        (self.x - o.x).hypot(self.y - o.y)
    }

    pub fn midpoint(self, o: Self) -> Self {
        Self::new(0.5 * (self.x + o.x), 0.5 * (self.y + o.y))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoPoint {
    pub id: usize,
    pub name: String,
    pub pos: Point2,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GeoShapeKind {
    Segment { a: usize, b: usize },
    Line { a: usize, b: usize },
    CircleThrough { center: usize, rim: usize },
    Circumcircle { a: usize, b: usize, c: usize },
    Triangle { a: usize, b: usize, c: usize },
    Perpendicular { line_a: usize, line_b: usize, through: usize },
    Angle { a: usize, vertex: usize, c: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoShape {
    pub id: usize,
    pub label: String,
    pub kind: GeoShapeKind,
    pub color_idx: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoScene2D {
    pub points: Vec<GeoPoint>,
    pub shapes: Vec<GeoShape>,
    next_id: usize,
}

impl Default for GeoScene2D {
    fn default() -> Self {
        let mut s = Self {
            points: Vec::new(),
            shapes: Vec::new(),
            next_id: 1,
        };
        s.load_circumcircle_demo();
        s
    }
}

impl GeoScene2D {
    pub fn clear(&mut self) {
        self.points.clear();
        self.shapes.clear();
        self.next_id = 1;
    }

    pub fn load_circumcircle_demo(&mut self) {
        self.clear();
        let a = self.add_point(Point2::new(-3.0, -1.8));
        let b = self.add_point(Point2::new(3.4, -1.4));
        let c = self.add_point(Point2::new(0.4, 3.0));
        self.add_shape(GeoShapeKind::Triangle { a, b, c }, 0);
        self.add_shape(GeoShapeKind::Circumcircle { a, b, c }, 1);
        self.add_shape(
            GeoShapeKind::Angle {
                a: b,
                vertex: a,
                c,
            },
            2,
        );
    }

    pub fn add_point(&mut self, pos: Point2) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let idx = self.points.len();
        let letter = (b'A' + (idx % 26) as u8) as char;
        let name = if idx < 26 {
            format!("{}", letter)
        } else {
            format!("{}{}", letter, idx / 26)
        };
        self.points.push(GeoPoint {
            id,
            name,
            pos,
            locked: false,
        });
        id
    }

    pub fn get_point(&self, id: usize) -> Option<&GeoPoint> {
        self.points.iter().find(|p| p.id == id)
    }

    pub fn get_point_mut(&mut self, id: usize) -> Option<&mut GeoPoint> {
        self.points.iter_mut().find(|p| p.id == id)
    }

    pub fn add_midpoint(&mut self, a_id: usize, b_id: usize) -> Option<usize> {
        let pa = self.get_point(a_id)?.pos;
        let pb = self.get_point(b_id)?.pos;
        Some(self.add_point(pa.midpoint(pb)))
    }

    pub fn add_shape(&mut self, kind: GeoShapeKind, color_idx: usize) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let label = format!("g{}", self.shapes.len() + 1);
        self.shapes.push(GeoShape {
            id,
            label,
            kind,
            color_idx,
        });
        id
    }

    pub fn shape_measurement(&self, shape: &GeoShape) -> String {
        match &shape.kind {
            GeoShapeKind::Segment { a, b } => {
                if let (Some(pa), Some(pb)) = (self.get_point(*a), self.get_point(*b)) {
                    format!(
                        "Strecke {}{}: |{}{}| = {}",
                        pa.name,
                        pb.name,
                        pa.name,
                        pb.name,
                        format_clean_f64(pa.pos.dist(pb.pos))
                    )
                } else {
                    "Strecke".into()
                }
            }
            GeoShapeKind::Line { a, b } => {
                if let (Some(pa), Some(pb)) = (self.get_point(*a), self.get_point(*b)) {
                    let dx = pb.pos.x - pa.pos.x;
                    let dy = pb.pos.y - pa.pos.y;
                    if dx.abs() < 1e-9 {
                        format!("Gerade ({}{}): x = {}", pa.name, pb.name, format_clean_f64(pa.pos.x))
                    } else {
                        let m = dy / dx;
                        let n = pa.pos.y - m * pa.pos.x;
                        let sign = if n >= 0.0 { "+" } else { "-" };
                        format!(
                            "Gerade ({}{}): y = {}x {} {}",
                            pa.name,
                            pb.name,
                            format_clean_f64(m),
                            sign,
                            format_clean_f64(n.abs())
                        )
                    }
                } else {
                    "Gerade".into()
                }
            }
            GeoShapeKind::CircleThrough { center, rim } => {
                if let (Some(pc), Some(pr)) = (self.get_point(*center), self.get_point(*rim)) {
                    let r = pc.pos.dist(pr.pos);
                    format!(
                        "Kreis({}, r={}): A = {} , U = {}",
                        pc.name,
                        format_clean_f64(r),
                        format_clean_f64(PI * r * r),
                        format_clean_f64(2.0 * PI * r)
                    )
                } else {
                    "Kreis".into()
                }
            }
            GeoShapeKind::Circumcircle { a, b, c } => {
                if let Some((center, r)) = self.circumcircle_params(*a, *b, *c) {
                    format!(
                        "Umkreis: M({}, {}) , R = {}",
                        format_clean_f64(center.x),
                        format_clean_f64(center.y),
                        format_clean_f64(r)
                    )
                } else {
                    "Umkreis (kollinear)".into()
                }
            }
            GeoShapeKind::Triangle { a, b, c } => {
                if let (Some(pa), Some(pb), Some(pc)) =
                    (self.get_point(*a), self.get_point(*b), self.get_point(*c))
                {
                    let area = 0.5
                        * ((pb.pos.x - pa.pos.x) * (pc.pos.y - pa.pos.y)
                            - (pc.pos.x - pa.pos.x) * (pb.pos.y - pa.pos.y))
                            .abs();
                    let perim = pa.pos.dist(pb.pos) + pb.pos.dist(pc.pos) + pc.pos.dist(pa.pos);
                    format!(
                        "△{}{}{}: Fläche A = {} , Umfang U = {}",
                        pa.name,
                        pb.name,
                        pc.name,
                        format_clean_f64(area),
                        format_clean_f64(perim)
                    )
                } else {
                    "Dreieck".into()
                }
            }
            GeoShapeKind::Perpendicular {
                line_a,
                line_b,
                through,
            } => {
                if let (Some(pa), Some(pb), Some(pt)) = (
                    self.get_point(*line_a),
                    self.get_point(*line_b),
                    self.get_point(*through),
                ) {
                    format!("Lot zu {}{} durch {}", pa.name, pb.name, pt.name)
                } else {
                    "Senkrechte".into()
                }
            }
            GeoShapeKind::Angle { a, vertex, c } => {
                if let Some(deg) = self.angle_deg(*a, *vertex, *c) {
                    if let (Some(pa), Some(pv), Some(pc)) = (
                        self.get_point(*a),
                        self.get_point(*vertex),
                        self.get_point(*c),
                    ) {
                        return format!(
                            "∠{}{}{} = {}°",
                            pa.name,
                            pv.name,
                            pc.name,
                            format_clean_f64(deg)
                        );
                    }
                }
                "Winkel".into()
            }
        }
    }

    pub fn circumcircle_params(&self, a: usize, b: usize, c: usize) -> Option<(Point2, f64)> {
        let pa = self.get_point(a)?.pos;
        let pb = self.get_point(b)?.pos;
        let pc = self.get_point(c)?.pos;
        let d = 2.0
            * (pa.x * (pb.y - pc.y) + pb.x * (pc.y - pa.y) + pc.x * (pa.y - pb.y));
        if d.abs() < 1e-10 {
            return None;
        }
        let a2 = pa.x * pa.x + pa.y * pa.y;
        let b2 = pb.x * pb.x + pb.y * pb.y;
        let c2 = pc.x * pc.x + pc.y * pc.y;
        let ux = (a2 * (pb.y - pc.y) + b2 * (pc.y - pa.y) + c2 * (pa.y - pb.y)) / d;
        let uy = (a2 * (pc.x - pb.x) + b2 * (pa.x - pc.x) + c2 * (pb.x - pa.x)) / d;
        let center = Point2::new(ux, uy);
        Some((center, center.dist(pa)))
    }

    pub fn angle_deg(&self, a: usize, vertex: usize, c: usize) -> Option<f64> {
        let pa = self.get_point(a)?.pos;
        let pv = self.get_point(vertex)?.pos;
        let pc = self.get_point(c)?.pos;
        let u = (pa.x - pv.x, pa.y - pv.y);
        let v = (pc.x - pv.x, pc.y - pv.y);
        let denom = u.0.hypot(u.1) * v.0.hypot(v.1);
        if denom < 1e-11 {
            return None;
        }
        let cos_t = ((u.0 * v.0 + u.1 * v.1) / denom).clamp(-1.0, 1.0);
        Some(cos_t.acos().to_degrees())
    }
}

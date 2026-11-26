use crate::ast::format_clean_f64;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Self = Self {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    pub const Y: Self = Self {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    pub const Z: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }

    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn norm_sq(self) -> f64 {
        self.dot(self)
    }

    pub fn norm(self) -> f64 {
        self.norm_sq().sqrt()
    }

    pub fn normalize(self) -> Self {
        let n = self.norm();
        if n < 1e-12 {
            Self::ZERO
        } else {
            self.scale(1.0 / n)
        }
    }

    /// Scalar triple product `(u × v) · w` (Spatprodukt — signed parallelepiped volume).
    pub fn triple_product(u: Self, v: Self, w: Self) -> f64 {
        u.cross(v).dot(w)
    }

    pub fn angle_rad(self, o: Self) -> Option<f64> {
        let denom = self.norm() * o.norm();
        if denom < 1e-12 {
            None
        } else {
            Some((self.dot(o) / denom).clamp(-1.0, 1.0).acos())
        }
    }

    pub fn angle_deg(self, o: Self) -> Option<f64> {
        self.angle_rad(o).map(|r| r.to_degrees())
    }

    /// Orthogonal projection of `self` onto `onto`: `(self · onto / |onto|^2) * onto`
    pub fn project_onto(self, onto: Self) -> Option<Self> {
        let denom = onto.norm_sq();
        if denom < 1e-12 {
            None
        } else {
            Some(onto.scale(self.dot(onto) / denom))
        }
    }

    pub fn parallelogram_area(self, o: Self) -> f64 {
        self.cross(o).norm()
    }

    pub fn triangle_area(self, o: Self) -> f64 {
        0.5 * self.parallelogram_area(o)
    }

    pub fn is_orthogonal(self, o: Self) -> bool {
        self.dot(o).abs() < 1e-8
    }

    pub fn is_collinear(self, o: Self) -> bool {
        self.cross(o).norm() < 1e-8
    }

    pub fn format_pretty(self) -> String {
        format!(
            "({}, {}, {})",
            format_clean_f64(self.x),
            format_clean_f64(self.y),
            format_clean_f64(self.z)
        )
    }
}

/// 3D Line `g: x = origin + t * dir`
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Line3D {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Line3D {
    pub fn point_at(&self, t: f64) -> Vec3 {
        self.origin.add(self.dir.scale(t))
    }

    pub fn distance_to_point(&self, p: Vec3) -> f64 {
        let dn = self.dir.norm();
        if dn < 1e-12 {
            return p.sub(self.origin).norm();
        }
        p.sub(self.origin).cross(self.dir).norm() / dn
    }

    /// Distance between two 3D lines (handles parallel & skew / windschiefe Geraden).
    pub fn distance_to_line(&self, other: &Line3D) -> f64 {
        let n = self.dir.cross(other.dir);
        let nn = n.norm();
        let dp = other.origin.sub(self.origin);
        if nn < 1e-10 {
            // Parallel lines
            self.distance_to_point(other.origin)
        } else {
            dp.dot(n).abs() / nn
        }
    }
}

/// 3D Plane `E: normal.x * x + normal.y * y + normal.z * z = d`
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Plane3D {
    pub normal: Vec3,
    pub d: f64,
}

impl Plane3D {
    pub fn from_three_points(a: Vec3, b: Vec3, c: Vec3) -> Option<Self> {
        let n = b.sub(a).cross(c.sub(a));
        if n.norm() < 1e-11 {
            return None;
        }
        let d = n.dot(a);
        Some(Self { normal: n, d })
    }

    pub fn signed_distance(&self, p: Vec3) -> f64 {
        let nn = self.normal.norm();
        if nn < 1e-12 {
            0.0
        } else {
            (self.normal.dot(p) - self.d) / nn
        }
    }

    pub fn distance_to_point(&self, p: Vec3) -> f64 {
        self.signed_distance(p).abs()
    }

    pub fn intersect_line(&self, line: &Line3D) -> Option<(Vec3, f64)> {
        let denom = self.normal.dot(line.dir);
        if denom.abs() < 1e-11 {
            None
        } else {
            let t = (self.d - self.normal.dot(line.origin)) / denom;
            Some((line.point_at(t), t))
        }
    }

    pub fn angle_with_line_deg(&self, line: &Line3D) -> Option<f64> {
        let denom = self.normal.norm() * line.dir.norm();
        if denom < 1e-12 {
            None
        } else {
            let sin_phi = (self.normal.dot(line.dir).abs() / denom).clamp(0.0, 1.0);
            Some(sin_phi.asin().to_degrees())
        }
    }

    pub fn koordinatenform(&self) -> String {
        format!(
            "{}·x + {}·y + {}·z = {}",
            format_clean_f64(self.normal.x),
            format_clean_f64(self.normal.y),
            format_clean_f64(self.normal.z),
            format_clean_f64(self.d)
        )
    }

    pub fn hesse_normalenform(&self) -> String {
        let nn = self.normal.norm();
        if nn < 1e-12 {
            return "Ungültige Ebene (n = 0)".into();
        }
        let un = self.normal.scale(1.0 / nn);
        let d0 = self.d / nn;
        format!(
            "({}·x + {}·y + {}·z - {}) = 0",
            format_clean_f64(un.x),
            format_clean_f64(un.y),
            format_clean_f64(un.z),
            format_clean_f64(d0)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Matrix {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m.set(i, i, 1.0);
        }
        m
    }

    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * self.cols + c]
    }

    pub fn set(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * self.cols + c] = val;
    }

    pub fn resize(&mut self, new_rows: usize, new_cols: usize) {
        let mut next = Self::zeros(new_rows, new_cols);
        for r in 0..self.rows.min(new_rows) {
            for c in 0..self.cols.min(new_cols) {
                next.set(r, c, self.get(r, c));
            }
        }
        *self = next;
    }

    pub fn add(&self, o: &Self) -> Result<Self, String> {
        if self.rows != o.rows || self.cols != o.cols {
            return Err(format!(
                "Dimensionen passen nicht für Addition: {}×{} vs {}×{}",
                self.rows, self.cols, o.rows, o.cols
            ));
        }
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data: self
                .data
                .iter()
                .zip(o.data.iter())
                .map(|(a, b)| a + b)
                .collect(),
        })
    }

    pub fn sub(&self, o: &Self) -> Result<Self, String> {
        if self.rows != o.rows || self.cols != o.cols {
            return Err(format!(
                "Dimensionen passen nicht für Subtraktion: {}×{} vs {}×{}",
                self.rows, self.cols, o.rows, o.cols
            ));
        }
        Ok(Self {
            rows: self.rows,
            cols: self.cols,
            data: self
                .data
                .iter()
                .zip(o.data.iter())
                .map(|(a, b)| a - b)
                .collect(),
        })
    }

    pub fn scale(&self, k: f64) -> Self {
        Self {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(|v| v * k).collect(),
        }
    }

    pub fn mul(&self, o: &Self) -> Result<Self, String> {
        if self.cols != o.rows {
            return Err(format!(
                "Spaltenanzahl A ({}) ≠ Zeilenanzahl B ({})",
                self.cols, o.rows
            ));
        }
        let mut res = Self::zeros(self.rows, o.cols);
        for r in 0..self.rows {
            for c in 0..o.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(r, k) * o.get(k, c);
                }
                res.set(r, c, sum);
            }
        }
        Ok(res)
    }

    pub fn transpose(&self) -> Self {
        let mut res = Self::zeros(self.cols, self.rows);
        for r in 0..self.rows {
            for c in 0..self.cols {
                res.set(c, r, self.get(r, c));
            }
        }
        res
    }

    pub fn trace(&self) -> Result<f64, String> {
        if self.rows != self.cols {
            return Err("Spur ist nur für quadratische Matrizen definiert".into());
        }
        Ok((0..self.rows).map(|i| self.get(i, i)).sum())
    }

    pub fn pow(&self, mut exp: u32) -> Result<Self, String> {
        if self.rows != self.cols {
            return Err("Potenz ist nur für quadratische Matrizen definiert".into());
        }
        let mut result = Self::identity(self.rows);
        let mut base = self.clone();
        while exp > 0 {
            if exp & 1 == 1 {
                result = result.mul(&base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.mul(&base)?;
            }
        }
        Ok(result)
    }

    /// Determinant via Gaussian elimination with partial pivoting.
    pub fn det(&self) -> Result<f64, String> {
        if self.rows != self.cols {
            return Err("Determinante erfordert eine quadratische Matrix".into());
        }
        let n = self.rows;
        let mut m = self.clone();
        let mut sign = 1.0;

        for col in 0..n {
            let mut pivot_row = col;
            let mut max_val = m.get(col, col).abs();
            for r in (col + 1)..n {
                let v = m.get(r, col).abs();
                if v > max_val {
                    max_val = v;
                    pivot_row = r;
                }
            }
            if max_val < 1e-12 {
                return Ok(0.0);
            }
            if pivot_row != col {
                m.swap_rows(pivot_row, col);
                sign = -sign;
            }
            let piv = m.get(col, col);
            for r in (col + 1)..n {
                let factor = m.get(r, col) / piv;
                for c in col..n {
                    let updated = m.get(r, c) - factor * m.get(col, c);
                    m.set(r, c, updated);
                }
            }
        }

        let prod: f64 = (0..n).map(|i| m.get(i, i)).product();
        Ok(sign * prod)
    }

    /// Reduced Row Echelon Form (Gauß-Jordan Stufenform) + Matrix Rank + Step-by-Step log!
    pub fn rref_with_steps(&self) -> (Self, usize, Vec<String>) {
        let mut m = self.clone();
        let mut steps = Vec::new();
        let mut lead = 0usize;
        let mut rank = 0usize;

        for r in 0..m.rows {
            if lead >= m.cols {
                break;
            }
            let mut i = r;
            let mut best = m.get(i, lead).abs();
            for cand in (r + 1)..m.rows {
                let v = m.get(cand, lead).abs();
                if v > best {
                    best = v;
                    i = cand;
                }
            }

            while best < 1e-11 {
                lead += 1;
                if lead >= m.cols {
                    return (m, rank, steps);
                }
                i = r;
                best = m.get(i, lead).abs();
                for cand in (r + 1)..m.rows {
                    let v = m.get(cand, lead).abs();
                    if v > best {
                        best = v;
                        i = cand;
                    }
                }
            }

            if i != r {
                m.swap_rows(i, r);
                steps.push(format!("Z{} ↔ Z{}", r + 1, i + 1));
            }

            let piv = m.get(r, lead);
            if (piv - 1.0).abs() > 1e-11 {
                for c in 0..m.cols {
                    let v = m.get(r, c) / piv;
                    m.set(r, c, if v.abs() < 1e-13 { 0.0 } else { v });
                }
                steps.push(format!("Z{} := Z{} / {}", r + 1, r + 1, format_clean_f64(piv)));
            }

            for other in 0..m.rows {
                if other != r {
                    let factor = m.get(other, lead);
                    if factor.abs() > 1e-11 {
                        for c in 0..m.cols {
                            let v = m.get(other, c) - factor * m.get(r, c);
                            m.set(other, c, if v.abs() < 1e-13 { 0.0 } else { v });
                        }
                        steps.push(format!(
                            "Z{} := Z{} - ({})·Z{}",
                            other + 1,
                            other + 1,
                            format_clean_f64(factor),
                            r + 1
                        ));
                    }
                }
            }

            rank += 1;
            lead += 1;
        }

        (m, rank, steps)
    }

    pub fn inverse(&self) -> Result<Self, String> {
        if self.rows != self.cols {
            return Err("Inverse existiert nur für quadratische Matrizen".into());
        }
        let n = self.rows;
        let mut aug = Self::zeros(n, 2 * n);
        for r in 0..n {
            for c in 0..n {
                aug.set(r, c, self.get(r, c));
            }
            aug.set(r, n + r, 1.0);
        }
        let (rref, rank, _) = aug.rref_with_steps();
        if rank < n {
            return Err("Matrix ist singulär (det = 0) — nicht invertierbar".into());
        }
        for i in 0..n {
            if (rref.get(i, i) - 1.0).abs() > 1e-8 {
                return Err("Matrix ist singulär — nicht invertierbar".into());
            }
        }
        let mut inv = Self::zeros(n, n);
        for r in 0..n {
            for c in 0..n {
                inv.set(r, c, rref.get(r, n + c));
            }
        }
        Ok(inv)
    }

    /// Solves `A * x = b` via Gauss-Jordan.
    pub fn solve_linear_system(&self, b: &[f64]) -> Result<Vec<f64>, String> {
        if self.rows != self.cols || b.len() != self.rows {
            return Err("Gleichungssystem erfordert n×n Matrix A und Vektor b der Länge n".into());
        }
        let n = self.rows;
        let mut aug = Self::zeros(n, n + 1);
        for r in 0..n {
            for c in 0..n {
                aug.set(r, c, self.get(r, c));
            }
            aug.set(r, n, b[r]);
        }
        let (rref, rank, _) = aug.rref_with_steps();
        if rank < n {
            return Err("System hat keine eindeutige Lösung (det(A) = 0)".into());
        }
        Ok((0..n).map(|r| rref.get(r, n)).collect())
    }

    /// Computes eigenvalues for 2×2 (including complex!) or QR-shifted real eigenvalues for n×n.
    pub fn eigenvalues_summary(&self) -> Result<Vec<String>, String> {
        if self.rows != self.cols {
            return Err("Eigenwerte erfordern eine quadratische Matrix".into());
        }
        let n = self.rows;
        if n == 1 {
            return Ok(vec![format!("λ₁ = {}", format_clean_f64(self.get(0, 0)))]);
        }
        if n == 2 {
            let tr = self.get(0, 0) + self.get(1, 1);
            let det = self.get(0, 0) * self.get(1, 1) - self.get(0, 1) * self.get(1, 0);
            let disc = tr * tr - 4.0 * det;
            if disc >= -1e-11 {
                let s = disc.max(0.0).sqrt();
                return Ok(vec![
                    format!("λ₁ = {}", format_clean_f64(0.5 * (tr + s))),
                    format!("λ₂ = {}", format_clean_f64(0.5 * (tr - s))),
                ]);
            } else {
                let re = 0.5 * tr;
                let im = 0.5 * (-disc).sqrt();
                return Ok(vec![
                    format!("λ₁ = {} + {}i", format_clean_f64(re), format_clean_f64(im)),
                    format!("λ₂ = {} - {}i", format_clean_f64(re), format_clean_f64(im)),
                ]);
            }
        }

        // QR iteration with Wilkinson shift approximation for general n×n
        let mut a = self.clone();
        for _ in 0..120 {
            let (q, r) = a.qr_decompose();
            a = r.mul(&q)?;
        }
        let mut out = Vec::with_capacity(n);
        let mut idx = 0;
        while idx < n {
            if idx + 1 < n && a.get(idx + 1, idx).abs() > 1e-5 {
                // 2×2 complex conjugate block
                let tr = a.get(idx, idx) + a.get(idx + 1, idx + 1);
                let det = a.get(idx, idx) * a.get(idx + 1, idx + 1)
                    - a.get(idx, idx + 1) * a.get(idx + 1, idx);
                let disc = tr * tr - 4.0 * det;
                if disc < 0.0 {
                    let re = 0.5 * tr;
                    let im = 0.5 * (-disc).sqrt();
                    out.push(format!(
                        "λ{} = {} + {}i",
                        idx + 1,
                        format_clean_f64(re),
                        format_clean_f64(im)
                    ));
                    out.push(format!(
                        "λ{} = {} - {}i",
                        idx + 2,
                        format_clean_f64(re),
                        format_clean_f64(im)
                    ));
                    idx += 2;
                    continue;
                }
            }
            out.push(format!(
                "λ{} = {}",
                idx + 1,
                format_clean_f64(a.get(idx, idx))
            ));
            idx += 1;
        }
        Ok(out)
    }

    fn qr_decompose(&self) -> (Self, Self) {
        let n = self.rows;
        let mut q = Self::zeros(n, n);
        let mut r = Self::zeros(n, n);

        for j in 0..n {
            let mut v: Vec<f64> = (0..n).map(|row| self.get(row, j)).collect();
            for i in 0..j {
                let mut dot = 0.0;
                for row in 0..n {
                    dot += q.get(row, i) * self.get(row, j);
                }
                r.set(i, j, dot);
                for row in 0..n {
                    v[row] -= dot * q.get(row, i);
                }
            }
            let norm: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
            r.set(j, j, norm);
            if norm > 1e-12 {
                for row in 0..n {
                    q.set(row, j, v[row] / norm);
                }
            }
        }
        (q, r)
    }

    fn swap_rows(&mut self, r1: usize, r2: usize) {
        if r1 == r2 {
            return;
        }
        for c in 0..self.cols {
            let a = self.get(r1, c);
            let b = self.get(r2, c);
            self.set(r1, c, b);
            self.set(r2, c, a);
        }
    }
}

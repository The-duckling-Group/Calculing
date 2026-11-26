use crate::ast::format_clean_f64;
use crate::linalg::Matrix;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptiveStats {
    pub count: usize,
    pub sum: f64,
    pub mean: f64,
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub q1: f64,
    pub q3: f64,
    pub iqr: f64,
    pub pop_variance: f64,
    pub sample_variance: f64,
    pub pop_std_dev: f64,
    pub sample_std_dev: f64,
}

pub fn compute_descriptive(raw: &[f64]) -> Option<DescriptiveStats> {
    let mut sorted: Vec<f64> = raw.iter().copied().filter(|x| x.is_finite()).collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    let sum: f64 = sorted.iter().sum();
    let mean = sum / (n as f64);

    let median = percentile_sorted(&sorted, 0.5);
    let q1 = percentile_sorted(&sorted, 0.25);
    let q3 = percentile_sorted(&sorted, 0.75);
    let sq_diff: f64 = sorted.iter().map(|x| (x - mean).powi(2)).sum();
    let pop_variance = sq_diff / (n as f64);
    let sample_variance = if n > 1 {
        sq_diff / ((n - 1) as f64)
    } else {
        0.0
    };

    Some(DescriptiveStats {
        count: n,
        sum,
        mean,
        median,
        min: sorted[0],
        max: sorted[n - 1],
        q1,
        q3,
        iqr: q3 - q1,
        pop_variance,
        sample_variance,
        pop_std_dev: pop_variance.sqrt(),
        sample_std_dev: sample_variance.sqrt(),
    })
}

fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let idx = p * ((sorted.len() - 1) as f64);
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    let frac = idx - (lo as f64);
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegressionKind {
    Linear,
    Quadratic,
    Exponential,
    Logarithmic,
    Power,
}

impl RegressionKind {
    pub const ALL: [RegressionKind; 5] = [
        Self::Linear,
        Self::Quadratic,
        Self::Exponential,
        Self::Logarithmic,
        Self::Power,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear (y = m·x + b)",
            Self::Quadratic => "Quadratisch (y = a·x² + b·x + c)",
            Self::Exponential => "Exponentiell (y = a · e^(b·x))",
            Self::Logarithmic => "Logarithmisch (y = a + b · ln(x))",
            Self::Power => "Potenz (y = a · x^b)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RegressionResult {
    pub kind: RegressionKind,
    pub coeffs: Vec<f64>,
    pub r_squared: f64,
    pub equation: String,
    pub expr_str: String,
}

impl RegressionResult {
    pub fn eval(&self, x: f64) -> f64 {
        match self.kind {
            RegressionKind::Linear => self.coeffs[0] * x + self.coeffs[1],
            RegressionKind::Quadratic => {
                self.coeffs[0] * x * x + self.coeffs[1] * x + self.coeffs[2]
            }
            RegressionKind::Exponential => self.coeffs[0] * (self.coeffs[1] * x).exp(),
            RegressionKind::Logarithmic => self.coeffs[0] + self.coeffs[1] * x.ln(),
            RegressionKind::Power => self.coeffs[0] * x.powf(self.coeffs[1]),
        }
    }
}

pub fn fit_regression(points: &[(f64, f64)], kind: RegressionKind) -> Result<RegressionResult, String> {
    if points.len() < 2 {
        return Err("Mindestens 2 Datenpunkte (x, y) erforderlich".into());
    }

    let result = match kind {
        RegressionKind::Linear => {
            let (m, b) = simple_ols(points)?;
            let r2 = compute_r2(points, |x| m * x + b);
            let sign = if b >= 0.0 { "+" } else { "-" };
            RegressionResult {
                kind,
                coeffs: vec![m, b],
                r_squared: r2,
                equation: format!(
                    "y = {}·x {} {}",
                    format_clean_f64(m),
                    sign,
                    format_clean_f64(b.abs())
                ),
                expr_str: format!("({})*x + ({})", m, b),
            }
        }
        RegressionKind::Quadratic => {
            if points.len() < 3 {
                return Err("Quadratische Regression benötigt mindestens 3 Punkte".into());
            }
            let mut s = [0.0f64; 5];
            let mut sy = [0.0f64; 3];
            for &(x, y) in points {
                let mut xp = 1.0;
                for item in &mut s {
                    *item += xp;
                    xp *= x;
                }
                sy[0] += y;
                sy[1] += x * y;
                sy[2] += x * x * y;
            }
            let mut mat = Matrix::zeros(3, 3);
            mat.data = vec![s[4], s[3], s[2], s[3], s[2], s[1], s[2], s[1], s[0]];
            let sol = mat.solve_linear_system(&sy)?;
            let (a, b, c) = (sol[0], sol[1], sol[2]);
            let r2 = compute_r2(points, |x| a * x * x + b * x + c);
            RegressionResult {
                kind,
                coeffs: vec![a, b, c],
                r_squared: r2,
                equation: format!(
                    "y = {}·x² + ({})·x + ({})",
                    format_clean_f64(a),
                    format_clean_f64(b),
                    format_clean_f64(c)
                ),
                expr_str: format!("({})*x^2 + ({})*x + ({})", a, b, c),
            }
        }
        RegressionKind::Exponential => {
            let transformed: Vec<(f64, f64)> = points
                .iter()
                .filter(|(_, y)| *y > 0.0)
                .map(|&(x, y)| (x, y.ln()))
                .collect();
            if transformed.len() < 2 {
                return Err("Exponentielle Regression erfordert y > 0".into());
            }
            let (b, ln_a) = simple_ols(&transformed)?;
            let a = ln_a.exp();
            let r2 = compute_r2(points, |x| a * (b * x).exp());
            RegressionResult {
                kind,
                coeffs: vec![a, b],
                r_squared: r2,
                equation: format!("y = {} · e^({}·x)", format_clean_f64(a), format_clean_f64(b)),
                expr_str: format!("({})*exp(({})*x)", a, b),
            }
        }
        RegressionKind::Logarithmic => {
            let transformed: Vec<(f64, f64)> = points
                .iter()
                .filter(|(x, _)| *x > 0.0)
                .map(|&(x, y)| (x.ln(), y))
                .collect();
            if transformed.len() < 2 {
                return Err("Logarithmische Regression erfordert x > 0".into());
            }
            let (b, a) = simple_ols(&transformed)?;
            let r2 = compute_r2(points, |x| a + b * x.ln());
            RegressionResult {
                kind,
                coeffs: vec![a, b],
                r_squared: r2,
                equation: format!("y = {} + ({})·ln(x)", format_clean_f64(a), format_clean_f64(b)),
                expr_str: format!("({}) + ({})*ln(x)", a, b),
            }
        }
        RegressionKind::Power => {
            let transformed: Vec<(f64, f64)> = points
                .iter()
                .filter(|(x, y)| *x > 0.0 && *y > 0.0)
                .map(|&(x, y)| (x.ln(), y.ln()))
                .collect();
            if transformed.len() < 2 {
                return Err("Potenzregression erfordert x > 0 und y > 0".into());
            }
            let (b, ln_a) = simple_ols(&transformed)?;
            let a = ln_a.exp();
            let r2 = compute_r2(points, |x| a * x.powf(b));
            RegressionResult {
                kind,
                coeffs: vec![a, b],
                r_squared: r2,
                equation: format!("y = {} · x^({})", format_clean_f64(a), format_clean_f64(b)),
                expr_str: format!("({})*x^({})", a, b),
            }
        }
    };
    Ok(result)
}

fn simple_ols(pts: &[(f64, f64)]) -> Result<(f64, f64), String> {
    let n = pts.len() as f64;
    let sx: f64 = pts.iter().map(|p| p.0).sum();
    let sy: f64 = pts.iter().map(|p| p.1).sum();
    let sxx: f64 = pts.iter().map(|p| p.0 * p.0).sum();
    let sxy: f64 = pts.iter().map(|p| p.0 * p.1).sum();
    let denom = n * sxx - sx * sx;
    if denom.abs() < 1e-13 {
        return Err("Alle x-Werte sind identisch".into());
    }
    let m = (n * sxy - sx * sy) / denom;
    let b = (sy - m * sx) / n;
    Ok((m, b))
}

fn compute_r2<F: Fn(f64) -> f64>(pts: &[(f64, f64)], pred: F) -> f64 {
    let mean_y: f64 = pts.iter().map(|p| p.1).sum::<f64>() / (pts.len() as f64);
    let ss_tot: f64 = pts.iter().map(|p| (p.1 - mean_y).powi(2)).sum();
    if ss_tot < 1e-14 {
        return 1.0;
    }
    let ss_res: f64 = pts.iter().map(|p| (p.1 - pred(p.0)).powi(2)).sum();
    (1.0 - ss_res / ss_tot).clamp(-1.0, 1.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitCategory {
    Length,
    Mass,
    Temperature,
    Speed,
    Area,
    Volume,
    Energy,
    Pressure,
    DataSize,
    Angle,
}

impl UnitCategory {
    pub const ALL: [UnitCategory; 10] = [
        Self::Length,
        Self::Mass,
        Self::Temperature,
        Self::Speed,
        Self::Area,
        Self::Volume,
        Self::Energy,
        Self::Pressure,
        Self::DataSize,
        Self::Angle,
    ];

    pub fn label_de(self) -> &'static str {
        match self {
            Self::Length => "Länge",
            Self::Mass => "Masse",
            Self::Temperature => "Temperatur",
            Self::Speed => "Geschwindigkeit",
            Self::Area => "Fläche",
            Self::Volume => "Volumen",
            Self::Energy => "Energie",
            Self::Pressure => "Druck",
            Self::DataSize => "Datenmenge",
            Self::Angle => "Winkel",
        }
    }

    pub fn units(self) -> &'static [(&'static str, f64)] {
        match self {
            Self::Length => &[
                ("mm", 0.001),
                ("cm", 0.01),
                ("m", 1.0),
                ("km", 1000.0),
                ("in (Zoll)", 0.0254),
                ("ft (Fuß)", 0.3048),
                ("mi (Meile)", 1609.344),
                ("nm", 1e-9),
            ],
            Self::Mass => &[
                ("mg", 1e-6),
                ("g", 0.001),
                ("kg", 1.0),
                ("t (Tonne)", 1000.0),
                ("lb (Pfund)", 0.45359237),
                ("oz (Unze)", 0.02834952),
            ],
            Self::Temperature => &[("°C", 1.0), ("°F", 1.0), ("K", 1.0)],
            Self::Speed => &[
                ("m/s", 1.0),
                ("km/h", 1.0 / 3.6),
                ("mph", 0.44704),
                ("kn (Knoten)", 0.514444),
                ("c (Licht)", 299_792_458.0),
            ],
            Self::Area => &[
                ("cm²", 1e-4),
                ("m²", 1.0),
                ("a (Ar)", 100.0),
                ("ha (Hektar)", 10_000.0),
                ("km²", 1e6),
                ("ft²", 0.09290304),
            ],
            Self::Volume => &[
                ("mL / cm³", 1e-6),
                ("L (Liter)", 0.001),
                ("m³", 1.0),
                ("gal (US)", 0.0037854118),
            ],
            Self::Energy => &[
                ("J (Joule)", 1.0),
                ("kJ", 1000.0),
                ("Wh", 3600.0),
                ("kWh", 3.6e6),
                ("kcal", 4184.0),
                ("eV", 1.602_176_634e-19),
            ],
            Self::Pressure => &[
                ("Pa", 1.0),
                ("hPa / mbar", 100.0),
                ("bar", 100_000.0),
                ("atm", 101_325.0),
                ("psi", 6894.757),
            ],
            Self::DataSize => &[
                ("B (Byte)", 1.0),
                ("KB", 1000.0),
                ("KiB", 1024.0),
                ("MB", 1e6),
                ("MiB", 1_048_576.0),
                ("GB", 1e9),
                ("GiB", 1_073_741_824.0),
                ("TB", 1e12),
            ],
            Self::Angle => &[
                ("rad", 1.0),
                ("° (Grad)", std::f64::consts::PI / 180.0),
                ("gon (Neugrad)", std::f64::consts::PI / 200.0),
                ("Umdrehung", std::f64::consts::TAU),
            ],
        }
    }

    pub fn convert(self, val: f64, from_idx: usize, to_idx: usize) -> f64 {
        if self == Self::Temperature {
            let kelvin = match from_idx {
                0 => val + 273.15,
                1 => (val - 32.0) * 5.0 / 9.0 + 273.15,
                _ => val,
            };
            return match to_idx {
                0 => kelvin - 273.15,
                1 => (kelvin - 273.15) * 9.0 / 5.0 + 32.0,
                _ => kelvin,
            };
        }
        let u = self.units();
        let f_from = u.get(from_idx).map(|x| x.1).unwrap_or(1.0);
        let f_to = u.get(to_idx).map(|x| x.1).unwrap_or(1.0);
        val * f_from / f_to
    }
}

use crate::ast::{
    format_clean_f64, parse_expr, parse_statement, BinaryOp, CompOp, Expr, Statement, UnaryOp,
};
use crate::cas::{differentiate_nth, solve_real_roots};
use crate::eval::{gcd_u64, EvalEnv};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

// ============================================================================
// STEP-BY-STEP OUTPUT TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolutionStep {
    pub title: String,
    pub math: String,
    pub explanation: Option<String>,
}

impl SolutionStep {
    pub fn new(title: impl Into<String>, math: impl Into<String>, explanation: Option<String>) -> Self {
        Self {
            title: title.into(),
            math: math.into(),
            explanation,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepSolution {
    pub heading: String,
    pub final_result: String,
    pub secondary_result: Option<String>,
    pub steps: Vec<SolutionStep>,
    pub plot_expressions_2d: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TermTaskKind {
    #[default]
    Auto,
    SimplifyExpand,
    Factorize,
    SolveEquation,
}

impl TermTaskKind {
    pub const ALL: [TermTaskKind; 4] = [
        Self::Auto,
        Self::SimplifyExpand,
        Self::Factorize,
        Self::SolveEquation,
    ];

    pub fn label_de(self) -> &'static str {
        match self {
            Self::Auto => "Automatisch erkennen",
            Self::SimplifyExpand => "Ausmultiplizieren & Zusammenfassen",
            Self::Factorize => "Faktorisieren / Ausklammern",
            Self::SolveEquation => "Gleichung lösen",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SystemMethod {
    #[default]
    Gauss,
    Substitution,
    Equating,
    Cramer,
}

impl SystemMethod {
    pub const ALL: [SystemMethod; 4] = [
        Self::Gauss,
        Self::Substitution,
        Self::Equating,
        Self::Cramer,
    ];

    pub fn label_de(self) -> &'static str {
        match self {
            Self::Gauss => "Gauß- / Additionsverfahren",
            Self::Substitution => "Einsetzungsverfahren",
            Self::Equating => "Gleichsetzungsverfahren",
            Self::Cramer => "Cramersche Regel (Determinanten)",
        }
    }
}

// ============================================================================
// EXACT RATIONAL ARITHMETIC (`Rat`) FOR CLEAN FRACTION STEPS
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rat {
    pub num: i128,
    pub den: i128,
}

fn gcd_i128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.max(1)
}

impl Rat {
    pub const ZERO: Rat = Rat { num: 0, den: 1 };
    pub const ONE: Rat = Rat { num: 1, den: 1 };

    pub fn new(num: i128, den: i128) -> Self {
        if den == 0 {
            return Self {
                num: num.signum(),
                den: 1,
            };
        }
        if num == 0 {
            return Self::ZERO;
        }
        let sign = if den < 0 { -1 } else { 1 };
        let n = num * sign;
        let d = den.abs();
        let g = gcd_i128(n.unsigned_abs(), d.unsigned_abs()) as i128;
        Self {
            num: n / g,
            den: d / g,
        }
    }

    pub fn from_f64(x: f64) -> Option<Self> {
        if !x.is_finite() {
            return None;
        }
        if x.abs() < 1e-12 {
            return Some(Self::ZERO);
        }
        let rounded = x.round();
        if (x - rounded).abs() < 1e-9 && rounded.abs() < 1e15 {
            return Some(Self::new(rounded as i128, 1));
        }
        // Continued fraction up to denominator 10_000
        let sign = if x < 0.0 { -1_i128 } else { 1_i128 };
        let val = x.abs();
        let (mut h0, mut h1) = (0_i128, 1_i128);
        let (mut k0, mut k1) = (1_i128, 0_i128);
        let mut b = val;
        for _ in 0..24 {
            let a = b.floor() as i128;
            let h2 = a.checked_mul(h1)?.checked_add(h0)?;
            let k2 = a.checked_mul(k1)?.checked_add(k0)?;
            if k2 > 100_000 {
                break;
            }
            h0 = h1;
            h1 = h2;
            k0 = k1;
            k1 = k2;
            let approx = (h1 as f64) / (k1 as f64);
            if (val - approx).abs() <= 1e-10 * val.max(1.0) {
                return Some(Self::new(sign * h1, k1));
            }
            let rem = b - (a as f64);
            if rem.abs() < 1e-12 {
                break;
            }
            b = 1.0 / rem;
        }
        None
    }

    pub fn to_f64(self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }

    pub fn is_zero(self) -> bool {
        self.num == 0
    }

    pub fn abs(self) -> Self {
        Self {
            num: self.num.abs(),
            den: self.den,
        }
    }

    pub fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }

    pub fn add(self, rhs: Self) -> Self {
        Self::new(
            self.num.saturating_mul(rhs.den).saturating_add(rhs.num.saturating_mul(self.den)),
            self.den.saturating_mul(rhs.den),
        )
    }

    pub fn sub(self, rhs: Self) -> Self {
        self.add(rhs.neg())
    }

    pub fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.num.saturating_mul(rhs.num),
            self.den.saturating_mul(rhs.den),
        )
    }

    pub fn div(self, rhs: Self) -> Option<Self> {
        if rhs.num == 0 {
            None
        } else {
            Some(Self::new(
                self.num.saturating_mul(rhs.den),
                self.den.saturating_mul(rhs.num),
            ))
        }
    }

    pub fn display(self) -> String {
        if self.den == 1 {
            format!("{}", self.num)
        } else {
            format!("{}/{}", self.num, self.den)
        }
    }

    pub fn display_with_decimal(self) -> String {
        if self.den == 1 {
            format!("{}", self.num)
        } else {
            format!("{}  (≈ {})", self.display(), format_clean_f64(self.to_f64()))
        }
    }
}

pub fn format_num_exact(v: f64) -> String {
    if let Some(r) = Rat::from_f64(v) {
        if r.den <= 1000 {
            return r.display();
        }
    }
    format_clean_f64(v)
}

// ============================================================================
// MULTIVARIATE SYMBOLIC POLYNOMIAL (`MultiPoly`) FOR STEP-BY-STEP ALGEBRA
// ============================================================================

/// Sorted map `var_name -> exponent` (only non-zero exponents stored).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Monomial(pub BTreeMap<String, u32>);

impl Monomial {
    pub fn constant() -> Self {
        Self(BTreeMap::new())
    }

    pub fn var(name: &str, power: u32) -> Self {
        let mut m = BTreeMap::new();
        if power > 0 {
            m.insert(name.to_string(), power);
        }
        Self(m)
    }

    pub fn total_degree(&self) -> u32 {
        self.0.values().sum()
    }

    pub fn mul(&self, other: &Self) -> Self {
        let mut out = self.0.clone();
        for (k, &p) in &other.0 {
            let entry = out.entry(k.clone()).or_insert(0);
            *entry += p;
            if *entry == 0 {
                out.remove(k);
            }
        }
        Self(out)
    }

    pub fn display(&self) -> String {
        if self.0.is_empty() {
            return String::new();
        }
        let mut parts = Vec::new();
        for (v, &p) in &self.0 {
            if p == 1 {
                parts.push(v.clone());
            } else {
                parts.push(format!("{}^{}", v, p));
            }
        }
        parts.join("·")
    }
}

impl Ord for Monomial {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Higher total degree comes FIRST; tie-break lexicographically by variable name
        other
            .total_degree()
            .cmp(&self.total_degree())
            .then_with(|| {
                let mut vars: BTreeSet<&String> = self.0.keys().collect();
                vars.extend(other.0.keys());
                for v in vars {
                    let pa = self.0.get(v).copied().unwrap_or(0);
                    let pb = other.0.get(v).copied().unwrap_or(0);
                    if pa != pb {
                        return pb.cmp(&pa);
                    }
                }
                std::cmp::Ordering::Equal
            })
    }
}

impl PartialOrd for Monomial {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Default)]
pub struct MultiPoly {
    pub terms: BTreeMap<Monomial, f64>,
}

impl MultiPoly {
    pub fn zero() -> Self {
        Self {
            terms: BTreeMap::new(),
        }
    }

    pub fn constant(c: f64) -> Self {
        let mut p = Self::zero();
        if c.abs() > 1e-12 {
            p.terms.insert(Monomial::constant(), c);
        }
        p
    }

    pub fn single_var(name: &str) -> Self {
        let mut p = Self::zero();
        p.terms.insert(Monomial::var(name, 1), 1.0);
        p
    }

    pub fn cleanup(&mut self) {
        self.terms.retain(|_, c| c.abs() > 1e-11);
        for c in self.terms.values_mut() {
            let r = c.round();
            if (*c - r).abs() < 1e-11 {
                *c = r;
            }
        }
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    pub fn as_constant(&self) -> Option<f64> {
        if self.terms.is_empty() {
            Some(0.0)
        } else if self.terms.len() == 1 {
            self.terms.get(&Monomial::constant()).copied()
        } else {
            None
        }
    }

    pub fn add(&self, rhs: &Self) -> Self {
        let mut out = self.clone();
        for (m, &c) in &rhs.terms {
            *out.terms.entry(m.clone()).or_insert(0.0) += c;
        }
        out.cleanup();
        out
    }

    pub fn sub(&self, rhs: &Self) -> Self {
        self.add(&rhs.neg())
    }

    pub fn neg(&self) -> Self {
        let mut out = Self::zero();
        for (m, &c) in &self.terms {
            out.terms.insert(m.clone(), -c);
        }
        out.cleanup();
        out
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        let mut out = Self::zero();
        for (m1, &c1) in &self.terms {
            for (m2, &c2) in &rhs.terms {
                let prod_m = m1.mul(m2);
                *out.terms.entry(prod_m).or_insert(0.0) += c1 * c2;
            }
        }
        out.cleanup();
        out
    }

    pub fn scale(&self, k: f64) -> Self {
        if k.abs() <= 1e-12 {
            return Self::zero();
        }
        let mut out = Self::zero();
        for (m, &c) in &self.terms {
            out.terms.insert(m.clone(), c * k);
        }
        out.cleanup();
        out
    }

    pub fn pow_u32(&self, exp: u32) -> Self {
        let mut acc = Self::constant(1.0);
        for _ in 0..exp {
            acc = acc.mul(self);
        }
        acc
    }

    pub fn variables(&self) -> BTreeSet<String> {
        let mut s = BTreeSet::new();
        for m in self.terms.keys() {
            for v in m.0.keys() {
                s.insert(v.clone());
            }
        }
        s
    }

    pub fn max_total_degree(&self) -> u32 {
        self.terms
            .keys()
            .map(|m| m.total_degree())
            .max()
            .unwrap_or(0)
    }

    /// Extracts univariate coefficients `[c0, c1, c2, ..., cd]` in `var` if no other variables appear.
    pub fn to_univariate(&self, var: &str) -> Option<Vec<f64>> {
        let vars = self.variables();
        if vars.iter().any(|v| v != var) {
            return None;
        }
        let deg = self.max_total_degree() as usize;
        let mut coeffs = vec![0.0; deg + 1];
        for (m, &c) in &self.terms {
            let p = m.0.get(var).copied().unwrap_or(0) as usize;
            coeffs[p] += c;
        }
        Some(coeffs)
    }

    pub fn display(&self) -> String {
        if self.terms.is_empty() {
            return "0".into();
        }
        let mut out = String::new();
        for (idx, (m, &c)) in self.terms.iter().enumerate() {
            let is_neg = c < 0.0;
            let abs_c = c.abs();
            let m_str = m.display();
            let c_str = format_num_exact(abs_c);

            if idx == 0 {
                if is_neg {
                    out.push('-');
                }
            } else if is_neg {
                out.push_str(" - ");
            } else {
                out.push_str(" + ");
            }

            if m_str.is_empty() {
                out.push_str(&c_str);
            } else if (abs_c - 1.0).abs() < 1e-11 {
                out.push_str(&m_str);
            } else if c_str.contains('/') {
                out.push_str(&format!("({})·{}", c_str, m_str));
            } else {
                out.push_str(&format!("{}{}", c_str, m_str));
            }
        }
        out
    }

    pub fn to_plot_expr_string(&self) -> String {
        if self.terms.is_empty() {
            return "0".into();
        }
        let mut parts = Vec::new();
        for (m, &c) in &self.terms {
            let mut factors = vec![format_clean_f64(c)];
            for (v, &p) in &m.0 {
                if p == 1 {
                    factors.push(v.clone());
                } else {
                    factors.push(format!("{}^{}", v, p));
                }
            }
            parts.push(factors.join("*"));
        }
        parts.join(" + ")
    }
}

/// Converts an `Expr` into a `MultiPoly` while recording algebraic expansion steps (Binomische Formeln, Distributivgesetz, Minusklammer)!
fn expr_to_multipoly_with_notes(
    expr: &Expr,
    env: &EvalEnv,
    notes: &mut Vec<SolutionStep>,
) -> Option<MultiPoly> {
    match expr {
        Expr::Number(n) => Some(MultiPoly::constant(*n)),
        Expr::Var(name) => match name.as_str() {
            "pi" | "π" => Some(MultiPoly::constant(std::f64::consts::PI)),
            "e" => Some(MultiPoly::constant(std::f64::consts::E)),
            _ => {
                if let Some(&v) = env.vars.get(name) {
                    Some(MultiPoly::constant(v))
                } else {
                    Some(MultiPoly::single_var(name))
                }
            }
        },
        Expr::Unary {
            op: UnaryOp::Pos,
            expr: inner,
        } => expr_to_multipoly_with_notes(inner, env, notes),
        Expr::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => {
            let p = expr_to_multipoly_with_notes(inner, env, notes)?;
            let res = p.neg();
            if p.terms.len() >= 2 {
                notes.push(SolutionStep::new(
                    "Minusklammer auflösen",
                    format!("-({})  =  {}", p.display(), res.display()),
                    Some("Alle Vorzeichen innerhalb der Klammer kehren sich um.".into()),
                ));
            }
            Some(res)
        }
        Expr::Binary { op, left, right } => match op {
            BinaryOp::Add => {
                let lp = expr_to_multipoly_with_notes(left, env, notes)?;
                let rp = expr_to_multipoly_with_notes(right, env, notes)?;
                Some(lp.add(&rp))
            }
            BinaryOp::Sub => {
                let lp = expr_to_multipoly_with_notes(left, env, notes)?;
                let rp = expr_to_multipoly_with_notes(right, env, notes)?;
                if rp.terms.len() >= 2 {
                    notes.push(SolutionStep::new(
                        "Minusklammer beachten",
                        format!(
                            "{} - ({})  =  {}",
                            lp.display(),
                            rp.display(),
                            lp.sub(&rp).display()
                        ),
                        Some(
                            "Beim Subtrahieren einer Summe werden alle Summanden in der Klammer subtrahiert."
                                .into(),
                        ),
                    ));
                }
                Some(lp.sub(&rp))
            }
            BinaryOp::Mul => {
                // Detect 3. Binomische Formel `(A + B)(A - B)` or `(A - B)(A + B)`!
                if let (
                    Expr::Binary {
                        op: op1,
                        left: a1,
                        right: b1,
                    },
                    Expr::Binary {
                        op: op2,
                        left: a2,
                        right: b2,
                    },
                ) = (left.as_ref(), right.as_ref())
                {
                    if (*op1 == BinaryOp::Add && *op2 == BinaryOp::Sub)
                        || (*op1 == BinaryOp::Sub && *op2 == BinaryOp::Add)
                    {
                        let mut dummy = Vec::new();
                        if let (Some(pa1), Some(pb1), Some(pa2), Some(pb2)) = (
                            expr_to_multipoly_with_notes(a1, env, &mut dummy),
                            expr_to_multipoly_with_notes(b1, env, &mut dummy),
                            expr_to_multipoly_with_notes(a2, env, &mut dummy),
                            expr_to_multipoly_with_notes(b2, env, &mut dummy),
                        ) {
                            if pa1.sub(&pa2).is_zero() && pb1.sub(&pb2).is_zero() {
                                let res = pa1.mul(&pa1).sub(&pb1.mul(&pb1));
                                notes.push(SolutionStep::new(
                                    "3. Binomische Formel anwenden: (a + b)(a - b) = a² - b²",
                                    format!(
                                        "({} + {})·({} - {})  =  ({})² - ({})²  =  {}",
                                        pa1.display(),
                                        pb1.display(),
                                        pa1.display(),
                                        pb1.display(),
                                        pa1.display(),
                                        pb1.display(),
                                        res.display()
                                    ),
                                    Some("Produkt aus Summe und Differenz zweier gleicher Glieder.".into()),
                                ));
                                return Some(res);
                            }
                        }
                    }
                }

                let lp = expr_to_multipoly_with_notes(left, env, notes)?;
                let rp = expr_to_multipoly_with_notes(right, env, notes)?;
                let res = lp.mul(&rp);
                if (lp.terms.len() >= 2 && !rp.is_zero()) || (rp.terms.len() >= 2 && !lp.is_zero())
                {
                    let rule_lbl = if lp.terms.len() >= 2 && rp.terms.len() >= 2 {
                        "Summen ausmultiplizieren (Jedes Glied mit jedem)"
                    } else {
                        "Distributivgesetz (Klammer ausmultiplizieren)"
                    };
                    notes.push(SolutionStep::new(
                        rule_lbl,
                        format!("({}) · ({})  =  {}", lp.display(), rp.display(), res.display()),
                        None,
                    ));
                }
                Some(res)
            }
            BinaryOp::Div => {
                let lp = expr_to_multipoly_with_notes(left, env, notes)?;
                let rp = expr_to_multipoly_with_notes(right, env, notes)?;
                if let Some(k) = rp.as_constant() {
                    if k.abs() > 1e-12 {
                        return Some(lp.scale(1.0 / k));
                    }
                }
                None
            }
            BinaryOp::Pow => {
                let rp = expr_to_multipoly_with_notes(right, env, notes)?;
                let exp_f = rp.as_constant()?;
                if exp_f >= 0.0 && (exp_f - exp_f.round()).abs() < 1e-11 && exp_f <= 12.0 {
                    let exp = exp_f.round() as u32;
                    if exp == 2 {
                        if let Expr::Binary {
                            op: bop @ (BinaryOp::Add | BinaryOp::Sub),
                            left: ba,
                            right: bb,
                        } = left.as_ref()
                        {
                            let pa = expr_to_multipoly_with_notes(ba, env, notes)?;
                            let pb = expr_to_multipoly_with_notes(bb, env, notes)?;
                            if !pa.is_zero() && !pb.is_zero() {
                                let a2 = pa.mul(&pa);
                                let ab2 = pa.mul(&pb).scale(2.0);
                                let b2 = pb.mul(&pb);
                                let res = if *bop == BinaryOp::Add {
                                    a2.add(&ab2).add(&b2)
                                } else {
                                    a2.sub(&ab2).add(&b2)
                                };
                                let (title, sign_ch) = if *bop == BinaryOp::Add {
                                    ("1. Binomische Formel: (a + b)² = a² + 2ab + b²", '+')
                                } else {
                                    ("2. Binomische Formel: (a - b)² = a² - 2ab + b²", '-')
                                };
                                notes.push(SolutionStep::new(
                                    title,
                                    format!(
                                        "({} {} {})²  =  {}",
                                        pa.display(),
                                        sign_ch,
                                        pb.display(),
                                        res.display()
                                    ),
                                    None,
                                ));
                                return Some(res);
                            }
                        }
                    }
                    let lp = expr_to_multipoly_with_notes(left, env, notes)?;
                    let res = lp.pow_u32(exp);
                    if exp >= 2 && lp.terms.len() >= 2 {
                        notes.push(SolutionStep::new(
                            format!("Potenz hoch {} ausmultiplizieren", exp),
                            format!("({})^{}  =  {}", lp.display(), exp, res.display()),
                            None,
                        ));
                    }
                    Some(res)
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => {
            // Constant math call like `sqrt(9)` or `sin(30°)`
            let mut vars = BTreeSet::new();
            expr.collect_free_vars(&mut vars);
            if vars.is_empty() {
                if let Ok(val) = env.eval_real(expr) {
                    if val.is_finite() {
                        return Some(MultiPoly::constant(val));
                    }
                }
            }
            None
        }
    }
}

// ============================================================================
// UNIVARIATE POLYNOMIAL HELPERS (FACTORIZATION & POLYNOMIAL DIVISION)
// ============================================================================

/// Divides `P(x)` (descending `[a_n, ..., a_0]` or ascending `[c_0, ..., c_d]`) by `(x - r)`.
/// Input `coeffs` is ascending `[c_0, c_1, ..., c_d]`. Returns `(quotient_ascending, remainder)`.
fn synthetic_divide(coeffs_asc: &[f64], root: f64) -> (Vec<f64>, f64) {
    let d = coeffs_asc.len().saturating_sub(1);
    if d == 0 {
        return (vec![0.0], coeffs_asc.first().copied().unwrap_or(0.0));
    }
    let mut q_asc = vec![0.0; d];
    let mut carry = coeffs_asc[d];
    for deg in (1..=d).rev() {
        q_asc[deg - 1] = carry;
        carry = coeffs_asc[deg - 1] + carry * root;
    }
    (q_asc, carry)
}

fn format_univariate_asc(coeffs: &[f64], var: &str) -> String {
    let mut mp = MultiPoly::zero();
    for (p, &c) in coeffs.iter().enumerate() {
        if c.abs() > 1e-11 {
            mp.terms.insert(Monomial::var(var, p as u32), c);
        }
    }
    mp.cleanup();
    mp.display()
}

fn find_rational_root(coeffs_asc: &[f64]) -> Option<Rat> {
    // Scale to integer polynomial if all coefficients are rational
    let mut rats = Vec::with_capacity(coeffs_asc.len());
    let mut common_den: i128 = 1;
    for &c in coeffs_asc {
        let r = Rat::from_f64(c)?;
        let g = gcd_i128(common_den.unsigned_abs(), r.den.unsigned_abs()) as i128;
        common_den = common_den.checked_div(g)?.checked_mul(r.den)?;
        rats.push(r);
    }
    let ints: Vec<i128> = rats
        .iter()
        .map(|r| r.num * (common_den / r.den))
        .collect();

    let eval_at = |cand: Rat| -> bool {
        let x = cand.to_f64();
        let mut acc = 0.0;
        for &c in coeffs_asc.iter().rev() {
            acc = acc * x + c;
        }
        acc.abs() < 1e-9
    };

    if ints.first().copied() == Some(0) {
        return Some(Rat::ZERO);
    }
    let a0 = ints.first()?.unsigned_abs();
    let an = ints.last()?.unsigned_abs();
    if a0 == 0 || an == 0 || a0 > 100_000 || an > 10_000 {
        return None;
    }

    let divisors = |n: u128| -> Vec<i128> {
        let mut ds = Vec::new();
        let mut d = 1_u128;
        while d * d <= n && ds.len() < 64 {
            if n % d == 0 {
                ds.push(d as i128);
                if d * d != n {
                    ds.push((n / d) as i128);
                }
            }
            d += 1;
        }
        ds.sort_unstable();
        ds
    };

    let ps = divisors(a0);
    let qs = divisors(an);
    for q in &qs {
        for p in &ps {
            for sign in [1_i128, -1_i128] {
                let cand = Rat::new(sign * (*p), *q);
                if eval_at(cand) {
                    return Some(cand);
                }
            }
        }
    }
    None
}

fn format_linear_factor(var: &str, root: f64) -> String {
    if root.abs() < 1e-11 {
        var.to_string()
    } else if root > 0.0 {
        format!("({} - {})", var, format_num_exact(root))
    } else {
        format!("({} + {})", var, format_num_exact(root.abs()))
    }
}

// ============================================================================
// PUBLIC API 1: STEP-BY-STEP TERM & SINGLE-EQUATION SOLVER
// ============================================================================

pub fn solve_term_or_equation_steps(
    raw_input: &str,
    task: TermTaskKind,
    var_substitutions: &BTreeMap<String, f64>,
    base_env: &EvalEnv,
) -> Result<StepSolution, String> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Err("Bitte gib einen mathematischen Term oder eine Gleichung ein.".into());
    }

    let stmt = parse_statement(trimmed)?;
    let effective_task = match (&stmt, task) {
        (Statement::Comparison { op: CompOp::Eq, .. }, _) => TermTaskKind::SolveEquation,
        (_, TermTaskKind::SolveEquation) => {
            // Treat `expr` without `=` as `expr = 0`!
            if let Statement::Expr(e) = stmt {
                return solve_single_equation_steps(
                    &e,
                    &Expr::Number(0.0),
                    &format!("{} = 0", trimmed),
                    base_env,
                );
            }
            TermTaskKind::SimplifyExpand
        }
        (_, TermTaskKind::Auto) => TermTaskKind::SimplifyExpand,
        (_, other) => other,
    };

    match (stmt, effective_task) {
        (
            Statement::Comparison {
                lhs,
                op: CompOp::Eq,
                rhs,
            },
            _,
        ) => solve_single_equation_steps(&lhs, &rhs, trimmed, base_env),
        (Statement::FuncDef { body, .. }, tk) => {
            solve_expression_task_steps(&body, trimmed, tk, var_substitutions, base_env)
        }
        (Statement::Expr(expr), tk) => {
            solve_expression_task_steps(&expr, trimmed, tk, var_substitutions, base_env)
        }
        _ => Err("Ungleichungen bitte im 2D-Grafikrechner eingeben oder mit '=' als Gleichung formulieren.".into()),
    }
}

fn solve_expression_task_steps(
    expr: &Expr,
    raw_input: &str,
    task: TermTaskKind,
    var_substitutions: &BTreeMap<String, f64>,
    base_env: &EvalEnv,
) -> Result<StepSolution, String> {
    let mut steps = Vec::new();
    steps.push(SolutionStep::new(
        "1. Ausgangsterm",
        raw_input.trim().to_string(),
        None,
    ));

    // Special Case: Rational algebraic fraction `P(x) / Q(x)` cancellation!
    if let Expr::Binary {
        op: BinaryOp::Div,
        left,
        right,
    } = expr
    {
        let mut n_notes = Vec::new();
        let mut d_notes = Vec::new();
        if let (Some(num_p), Some(den_p)) = (
            expr_to_multipoly_with_notes(left, base_env, &mut n_notes),
            expr_to_multipoly_with_notes(right, base_env, &mut d_notes),
        ) {
            if den_p.as_constant().is_none() {
                if let Some(sol) = simplify_rational_fraction_steps(&num_p, &den_p, steps.clone()) {
                    return Ok(sol);
                }
            }
        }
    }

    let mut expand_notes = Vec::new();
    let empty_vars_env = EvalEnv::default();
    if let Some(poly) = expr_to_multipoly_with_notes(expr, &empty_vars_env, &mut expand_notes) {
        for note in expand_notes {
            steps.push(note);
        }

        let simplified_str = poly.display();
        steps.push(SolutionStep::new(
            "Gleichartige Glieder ordnen & zusammenfassen",
            simplified_str.clone(),
            Some(format!(
                "Polynom vom Gesamtgrad {} in {} Variable(n).",
                poly.max_total_degree(),
                poly.variables().len()
            )),
        ));

        let mut plot_exprs = Vec::new();
        let vars = poly.variables();
        if vars.len() <= 1 && vars.iter().all(|v| v == "x") {
            plot_exprs.push(poly.to_plot_expr_string());
        }

        if task == TermTaskKind::Factorize {
            return factorize_poly_steps(&poly, steps, plot_exprs);
        }

        // Optional step-by-step variable evaluation (`Termwert berechnen`)
        let mut secondary = None;
        if !var_substitutions.is_empty() && !vars.is_empty() {
            let mut sub_env = base_env.clone();
            let mut assign_strs = Vec::new();
            for (k, &v) in var_substitutions {
                if vars.contains(k) {
                    sub_env.set_var(k.clone(), v);
                    assign_strs.push(format!("{} = {}", k, format_clean_f64(v)));
                }
            }
            if !assign_strs.is_empty() {
                if let Ok(val) = sub_env.eval_real(expr) {
                    if val.is_finite() {
                        let exact = format_num_exact(val);
                        steps.push(SolutionStep::new(
                            format!("Termwert berechnen (Einsetzen: {})", assign_strs.join(", ")),
                            format!("T({})  =  {}", assign_strs.join("; "), exact),
                            None,
                        ));
                        secondary = Some(format!("Termwert = {}", exact));
                    }
                }
            }
        }

        // Also show symbolic derivative if univariate in `x` and degree >= 1
        if vars.len() == 1 && vars.contains("x") {
            let d1 = differentiate_nth(expr, "x", 1);
            let mut d_notes = Vec::new();
            if let Some(dp) = expr_to_multipoly_with_notes(&d1, &empty_vars_env, &mut d_notes) {
                if secondary.is_none() {
                    secondary = Some(format!("Ableitung T'(x) = {}", dp.display()));
                }
            }
        }

        return Ok(StepSolution {
            heading: "Term vereinfacht & zusammengefasst".into(),
            final_result: simplified_str,
            secondary_result: secondary,
            steps,
            plot_expressions_2d: plot_exprs,
        });
    }

    // Fallback for non-polynomial transcendental expressions using CAS simplifier + evaluation
    let simp = crate::cas::simplify(expr);
    let simp_s = format!("{}", simp);
    steps.push(SolutionStep::new(
        "Algebraische Vereinfachung",
        simp_s.clone(),
        Some("Anwendung von Identitäts-, Potenz- und Konstantenregeln.".into()),
    ));

    let mut sub_env = base_env.clone();
    for (k, &v) in var_substitutions {
        sub_env.set_var(k.clone(), v);
    }
    let secondary = sub_env
        .eval_real(&simp)
        .ok()
        .filter(|v| v.is_finite())
        .map(|v| format!("Numerischer Wert ≈ {}", format_clean_f64(v)));

    Ok(StepSolution {
        heading: "Term vereinfacht".into(),
        final_result: simp_s.clone(),
        secondary_result: secondary,
        steps,
        plot_expressions_2d: vec![simp_s],
    })
}

fn simplify_rational_fraction_steps(
    num_p: &MultiPoly,
    den_p: &MultiPoly,
    mut steps: Vec<SolutionStep>,
) -> Option<StepSolution> {
    let mut vars = num_p.variables();
    vars.extend(den_p.variables());
    if vars.len() != 1 {
        return None;
    }
    let var = vars.into_iter().next()?;
    let mut n_asc = num_p.to_univariate(&var)?;
    let mut d_asc = den_p.to_univariate(&var)?;

    steps.push(SolutionStep::new(
        "Zähler und Nenner getrennt zusammenfassen",
        format!("({}) / ({})", num_p.display(), den_p.display()),
        None,
    ));

    let mut canceled_roots = Vec::new();
    for _ in 0..8 {
        if d_asc.len() <= 1 {
            break;
        }
        let Some(r_rat) = find_rational_root(&d_asc) else {
            break;
        };
        let r = r_rat.to_f64();
        let (qn, rem_n) = synthetic_divide(&n_asc, r);
        let (qd, rem_d) = synthetic_divide(&d_asc, r);
        if rem_n.abs() < 1e-8 && rem_d.abs() < 1e-8 {
            canceled_roots.push(r);
            n_asc = qn;
            d_asc = qd;
            steps.push(SolutionStep::new(
                format!(
                    "Gemeinsamen Linearfaktor {} kürzen",
                    format_linear_factor(&var, r)
                ),
                format!(
                    "= ({}) / ({})    für {} ≠ {}",
                    format_univariate_asc(&n_asc, &var),
                    format_univariate_asc(&d_asc, &var),
                    var,
                    format_num_exact(r)
                ),
                Some("Polynomdivision von Zähler und Nenner durch denselben Nullstellenfaktor.".into()),
            ));
        } else {
            break;
        }
    }

    if canceled_roots.is_empty() {
        return None;
    }

    let final_str = if d_asc.len() == 1 && (d_asc[0] - 1.0).abs() < 1e-10 {
        format_univariate_asc(&n_asc, &var)
    } else if d_asc.len() == 1 && d_asc[0].abs() > 1e-10 {
        let scaled: Vec<f64> = n_asc.iter().map(|c| c / d_asc[0]).collect();
        format_univariate_asc(&scaled, &var)
    } else {
        format!(
            "({}) / ({})",
            format_univariate_asc(&n_asc, &var),
            format_univariate_asc(&d_asc, &var)
        )
    };

    let excl = canceled_roots
        .iter()
        .map(|r| format!("{} ≠ {}", var, format_num_exact(*r)))
        .collect::<Vec<_>>()
        .join(", ");

    Some(StepSolution {
        heading: "Bruchterm gekürzt".into(),
        final_result: final_str.clone(),
        secondary_result: Some(format!("Definitionsbereich: {}", excl)),
        steps,
        plot_expressions_2d: if var == "x" {
            vec![final_str]
        } else {
            Vec::new()
        },
    })
}

fn factorize_poly_steps(
    poly: &MultiPoly,
    mut steps: Vec<SolutionStep>,
    plot_exprs: Vec<String>,
) -> Result<StepSolution, String> {
    if poly.is_zero() {
        return Ok(StepSolution {
            heading: "Faktorisierung".into(),
            final_result: "0".into(),
            secondary_result: None,
            steps,
            plot_expressions_2d: plot_exprs,
        });
    }

    // 1. Check Multivariate Common Monomial + Integer GCD Factor (`Ausklammern`)
    let mut common_vars: Option<BTreeMap<String, u32>> = None;
    let mut int_gcd: Option<u64> = None;
    let mut all_int = true;

    for (m, &c) in &poly.terms {
        common_vars = Some(match common_vars {
            None => m.0.clone(),
            Some(prev) => {
                let mut next = BTreeMap::new();
                for (v, &p1) in &prev {
                    if let Some(&p2) = m.0.get(v) {
                        let min_p = p1.min(p2);
                        if min_p > 0 {
                            next.insert(v.clone(), min_p);
                        }
                    }
                }
                next
            }
        });
        let r = c.round();
        if (c - r).abs() < 1e-9 && r.abs() >= 1.0 {
            let u = r.abs() as u64;
            int_gcd = Some(match int_gcd {
                None => u,
                Some(g) => gcd_u64(g, u),
            });
        } else {
            all_int = false;
        }
    }

    let c_mon = Monomial(common_vars.unwrap_or_default());
    let num_factor = if all_int {
        int_gcd.unwrap_or(1) as f64
    } else {
        1.0
    };
    let lead_neg = poly
        .terms
        .values()
        .next()
        .map(|&c| c < 0.0)
        .unwrap_or(false);
    let signed_factor = if lead_neg { -num_factor } else { num_factor };

    let mut inner = MultiPoly::zero();
    for (m, &c) in &poly.terms {
        let mut rem_m = m.0.clone();
        for (v, &cp) in &c_mon.0 {
            if let Some(p) = rem_m.get_mut(v) {
                *p -= cp;
                if *p == 0 {
                    rem_m.remove(v);
                }
            }
        }
        inner.terms.insert(Monomial(rem_m), c / signed_factor);
    }
    inner.cleanup();

    let mut prefix_factors = Vec::new();
    let has_common = (signed_factor - 1.0).abs() > 1e-11 || !c_mon.0.is_empty();
    if has_common && inner.terms.len() >= 2 {
        let mut fac_mp = MultiPoly::zero();
        fac_mp.terms.insert(c_mon.clone(), signed_factor);
        let fac_str = fac_mp.display();
        steps.push(SolutionStep::new(
            "Gemeinsamen Faktor ausklammern",
            format!("{} · ({})", fac_str, inner.display()),
            Some("Größten gemeinsamen Zahlen- und Variablenfaktor vor die Klammer ziehen.".into()),
        ));
        prefix_factors.push(fac_str);
    } else {
        inner = poly.clone();
    }

    // 2. If `inner` is univariate, factorize into linear/quadratic irreducible factors!
    let vars = inner.variables();
    if vars.len() == 1 {
        let var = vars.into_iter().next().unwrap();
        if let Some(mut cur_asc) = inner.to_univariate(&var) {
            let lead = *cur_asc.last().unwrap_or(&1.0);
            if (lead - 1.0).abs() > 1e-11 && cur_asc.len() > 2 {
                for c in &mut cur_asc {
                    *c /= lead;
                }
                prefix_factors.push(format_num_exact(lead));
            }

            let mut lin_factors: Vec<String> = Vec::new();
            while cur_asc.len() > 3 {
                if let Some(r_rat) = find_rational_root(&cur_asc) {
                    let r = r_rat.to_f64();
                    let (q_asc, _) = synthetic_divide(&cur_asc, r);
                    let f_str = format_linear_factor(&var, r);
                    steps.push(SolutionStep::new(
                        format!(
                            "Nullstelle {} = {} gefunden → Polynomdivision durch {}",
                            var,
                            r_rat.display(),
                            f_str
                        ),
                        format!(
                            "({}) : {}  =  {}",
                            format_univariate_asc(&cur_asc, &var),
                            f_str,
                            format_univariate_asc(&q_asc, &var)
                        ),
                        None,
                    ));
                    lin_factors.push(f_str);
                    cur_asc = q_asc;
                } else {
                    break;
                }
            }

            if cur_asc.len() == 3 {
                // Quadratic `x^2 + p*x + q` (or `a*x^2 + b*x + c`)
                let c = cur_asc[0];
                let b = cur_asc[1];
                let a = cur_asc[2];
                let disc = b * b - 4.0 * a * c;
                if disc.abs() < 1e-10 {
                    let x0 = -b / (2.0 * a);
                    if (a - 1.0).abs() > 1e-11 {
                        prefix_factors.push(format_num_exact(a));
                    }
                    let sq = format!("{}²", format_linear_factor(&var, x0));
                    steps.push(SolutionStep::new(
                        "Binomische Formel erkennen (Doppelte Nullstelle)",
                        format!("{}  =  {}", format_univariate_asc(&cur_asc, &var), sq),
                        Some(format!("Diskriminante D = 0 bei {} = {}.", var, format_num_exact(x0))),
                    ));
                    lin_factors.push(sq);
                    cur_asc.clear();
                } else if disc > 0.0 {
                    let sqrt_d = disc.sqrt();
                    let x1 = (-b - sqrt_d) / (2.0 * a);
                    let x2 = (-b + sqrt_d) / (2.0 * a);
                    if (a - 1.0).abs() > 1e-11 {
                        prefix_factors.push(format_num_exact(a));
                    }
                    let f1 = format_linear_factor(&var, x1);
                    let f2 = format_linear_factor(&var, x2);
                    let rule_lbl = if b.abs() < 1e-10 && c < 0.0 {
                        "3. Binomische Formel rückwärts: a² - b² = (a - b)(a + b)"
                    } else {
                        "Quadratischen Term in Linearfaktoren zerlegen (Satz von Vieta / pq-Formel)"
                    };
                    steps.push(SolutionStep::new(
                        rule_lbl,
                        format!(
                            "{}  =  {} · {}",
                            format_univariate_asc(&cur_asc, &var),
                            f1,
                            f2
                        ),
                        Some(format!(
                            "Nullstellen: {}₁ = {}, {}₂ = {}",
                            var,
                            format_num_exact(x1),
                            var,
                            format_num_exact(x2)
                        )),
                    ));
                    lin_factors.push(f1);
                    lin_factors.push(f2);
                    cur_asc.clear();
                } else {
                    steps.push(SolutionStep::new(
                        "Quadratischer Restterm ist über ℝ irreduzibel",
                        format!("Diskriminante D = {} < 0 (keine reellen Linearfaktoren)", format_clean_f64(disc)),
                        None,
                    ));
                }
            }

            let mut all_parts = prefix_factors;
            all_parts.extend(lin_factors);
            if !cur_asc.is_empty() {
                let rem_s = format_univariate_asc(&cur_asc, &var);
                if all_parts.is_empty() {
                    all_parts.push(rem_s);
                } else {
                    all_parts.push(format!("({})", rem_s));
                }
            }
            let result = all_parts.join(" · ");
            return Ok(StepSolution {
                heading: "Vollständige Faktorisierung".into(),
                final_result: result,
                secondary_result: None,
                steps,
                plot_expressions_2d: plot_exprs,
            });
        }
    }

    let result = if prefix_factors.is_empty() {
        inner.display()
    } else {
        format!("{} · ({})", prefix_factors.join(" · "), inner.display())
    };

    Ok(StepSolution {
        heading: "Faktorisierung / Ausklammern".into(),
        final_result: result,
        secondary_result: None,
        steps,
        plot_expressions_2d: plot_exprs,
    })
}

// ============================================================================
// SINGLE EQUATION STEP-BY-STEP SOLVER (LINEAR, QUADRATIC, CUBIC+, GENERAL)
// ============================================================================

fn solve_single_equation_steps(
    lhs: &Expr,
    rhs: &Expr,
    raw_eq: &str,
    base_env: &EvalEnv,
) -> Result<StepSolution, String> {
    let mut steps = Vec::new();
    steps.push(SolutionStep::new(
        "1. Ausgangsgleichung",
        raw_eq.trim().to_string(),
        None,
    ));

    let empty_env = EvalEnv::default();
    let mut l_notes = Vec::new();
    let mut r_notes = Vec::new();

    if let (Some(lp), Some(rp)) = (
        expr_to_multipoly_with_notes(lhs, &empty_env, &mut l_notes),
        expr_to_multipoly_with_notes(rhs, &empty_env, &mut r_notes),
    ) {
        for n in l_notes.into_iter().chain(r_notes.into_iter()) {
            steps.push(n);
        }

        let l_disp = lp.display();
        let r_disp = rp.display();
        if format!("{} = {}", l_disp, r_disp) != raw_eq.trim() {
            steps.push(SolutionStep::new(
                "Beide Seiten getrennt zusammenfassen",
                format!("{}  =  {}", l_disp, r_disp),
                None,
            ));
        }

        let diff = lp.sub(&rp);
        let mut vars = diff.variables();
        if vars.is_empty() {
            vars = lp.variables();
            vars.extend(rp.variables());
        }
        let var = vars.iter().next().cloned().unwrap_or_else(|| "x".into());

        if vars.len() <= 1 {
            let coeffs = diff.to_univariate(&var).unwrap_or_else(|| vec![0.0]);
            let deg = coeffs
                .iter()
                .enumerate()
                .rev()
                .find(|(_, &c)| c.abs() > 1e-11)
                .map(|(i, _)| i)
                .unwrap_or(0);

            if deg == 0 {
                let c0 = coeffs.first().copied().unwrap_or(0.0);
                if c0.abs() < 1e-10 {
                    steps.push(SolutionStep::new(
                        "Äquivalenzumformung",
                        "0  =  0  (wahre Aussage)",
                        Some("Die Gleichung ist für jede reelle Zahl erfüllt.".into()),
                    ));
                    return Ok(StepSolution {
                        heading: "Allgemeingültige Gleichung".into(),
                        final_result: format!("𝕃 = ℝ  (unendlich viele Lösungen für {})", var),
                        secondary_result: None,
                        steps,
                        plot_expressions_2d: Vec::new(),
                    });
                } else {
                    steps.push(SolutionStep::new(
                        "Äquivalenzumformung",
                        format!("{}  =  0  (Widerspruch!)", format_num_exact(c0)),
                        Some("Die Variable fällt weg und es bleibt eine falsche Aussage.".into()),
                    ));
                    return Ok(StepSolution {
                        heading: "Unlösbare Gleichung (Widerspruch)".into(),
                        final_result: "𝕃 = ∅  (keine Lösung)".into(),
                        secondary_result: None,
                        steps,
                        plot_expressions_2d: Vec::new(),
                    });
                }
            }

            if deg == 1 {
                return solve_linear_1d_steps(&lp, &rp, &var, lhs, rhs, steps);
            }
            if deg == 2 {
                return solve_quadratic_1d_steps(&diff, &rp, &var, steps);
            }
            return solve_higher_poly_1d_steps(&diff, &var, steps);
        }
    }

    // General numerical / transcendental equation fallback (`sin(x) = 0.5`, `2^x = 10`, etc.)
    let diff = Expr::Binary {
        op: BinaryOp::Sub,
        left: Box::new(lhs.clone()),
        right: Box::new(rhs.clone()),
    };
    let mut vars = BTreeSet::new();
    diff.collect_free_vars(&mut vars);
    let var = vars.iter().next().cloned().unwrap_or_else(|| "x".into());

    steps.push(SolutionStep::new(
        "2. Auf Nullstellenform F(x) = 0 umstellen",
        format!("{} - ({})  =  0", lhs, rhs),
        Some("Gesucht sind alle Schnittstellen der linken und rechten Seite.".into()),
    ));

    let roots = solve_real_roots(&diff, &var, -100.0, 100.0, base_env);
    if roots.is_empty() {
        steps.push(SolutionStep::new(
            "3. Numerische Intervallsuche & Newton-Verfahren",
            "Keine reelle Lösung im Intervall [-100, 100] gefunden.",
            None,
        ));
        Ok(StepSolution {
            heading: "Gleichungsanalyse".into(),
            final_result: "Keine reelle Lösung in [-100, 100]".into(),
            secondary_result: None,
            steps,
            plot_expressions_2d: if var == "x" {
                vec![format!("{}", lhs), format!("{}", rhs)]
            } else {
                Vec::new()
            },
        })
    } else {
        let formatted: Vec<String> = roots
            .iter()
            .enumerate()
            .map(|(i, &r)| format!("{}₁ = {}", var, format_num_exact(r)).replacen('₁', &subscript_idx(i + 1), 1))
            .collect();
        steps.push(SolutionStep::new(
            "3. Nullstellenbestimmung (Bisektion + Newton-Raphson-Verfeinerung)",
            formatted.join("   ;   "),
            Some("Jede Lösung wurde auf volle doppelte Genauigkeit (10⁻¹³) verfeinert.".into()),
        ));
        Ok(StepSolution {
            heading: format!("{} Lösung(en) gefunden", roots.len()),
            final_result: formatted.join("  ;  "),
            secondary_result: None,
            steps,
            plot_expressions_2d: if var == "x" {
                vec![format!("{}", lhs), format!("{}", rhs)]
            } else {
                Vec::new()
            },
        })
    }
}

fn solve_linear_1d_steps(
    lp: &MultiPoly,
    rp: &MultiPoly,
    var: &str,
    orig_lhs: &Expr,
    orig_rhs: &Expr,
    mut steps: Vec<SolutionStep>,
) -> Result<StepSolution, String> {
    let l_c = lp.to_univariate(var).unwrap_or_else(|| vec![0.0]);
    let r_c = rp.to_univariate(var).unwrap_or_else(|| vec![0.0]);
    let a_l = l_c.get(1).copied().unwrap_or(0.0);
    let b_l = l_c.first().copied().unwrap_or(0.0);
    let a_r = r_c.get(1).copied().unwrap_or(0.0);
    let b_r = r_c.first().copied().unwrap_or(0.0);

    let mut cur_a = a_l;
    let cur_b_l = b_l;
    let mut cur_rhs = b_r;

    if a_r.abs() > 1e-11 {
        cur_a = a_l - a_r;
        let op_str = if a_r > 0.0 {
            format!("| - {}{}", format_num_exact(a_r), var)
        } else {
            format!("| + {}{}", format_num_exact(a_r.abs()), var)
        };
        let lhs_now = format_univariate_asc(&[cur_b_l, cur_a], var);
        steps.push(SolutionStep::new(
            format!("Variablen auf die linke Seite bringen  ({})", op_str),
            format!("{}  =  {}", lhs_now, format_num_exact(cur_rhs)),
            None,
        ));
    }

    if cur_b_l.abs() > 1e-11 {
        cur_rhs -= cur_b_l;
        let op_str = if cur_b_l > 0.0 {
            format!("| - {}", format_num_exact(cur_b_l))
        } else {
            format!("| + {}", format_num_exact(cur_b_l.abs()))
        };
        let lhs_now = format_univariate_asc(&[0.0, cur_a], var);
        steps.push(SolutionStep::new(
            format!("Konstanten auf die rechte Seite bringen  ({})", op_str),
            format!("{}  =  {}", lhs_now, format_num_exact(cur_rhs)),
            None,
        ));
    }

    let x_val = cur_rhs / cur_a;
    if (cur_a - 1.0).abs() > 1e-11 {
        steps.push(SolutionStep::new(
            format!("Durch den Koeffizienten vor {} teilen  (| : ({}))", var, format_num_exact(cur_a)),
            format!(
                "{}  =  ({}) / ({})  =  {}",
                var,
                format_num_exact(cur_rhs),
                format_num_exact(cur_a),
                format_num_exact(x_val)
            ),
            None,
        ));
    }

    // Probe (Verification in original LHS & RHS!)
    let mut probe_env = EvalEnv::default();
    probe_env.set_var(var.to_string(), x_val);
    if let (Ok(lv), Ok(rv)) = (probe_env.eval_real(orig_lhs), probe_env.eval_real(orig_rhs)) {
        steps.push(SolutionStep::new(
            "Probe (Einsetzen in die Ausgangsgleichung)",
            format!(
                "Linke Seite = {}   |   Rechte Seite = {}   ✓",
                format_num_exact(lv),
                format_num_exact(rv)
            ),
            None,
        ));
    }

    let exact_rat = Rat::from_f64(x_val);
    let primary = match exact_rat {
        Some(r) => format!("{} = {}", var, r.display_with_decimal()),
        None => format!("{} = {}", var, format_clean_f64(x_val)),
    };

    Ok(StepSolution {
        heading: "Lineare Gleichung eindeutig gelöst".into(),
        final_result: primary,
        secondary_result: Some(format!("𝕃 = {{ {} }}", format_num_exact(x_val))),
        steps,
        plot_expressions_2d: if var == "x" {
            vec![lp.to_plot_expr_string(), rp.to_plot_expr_string()]
        } else {
            Vec::new()
        },
    })
}

fn solve_quadratic_1d_steps(
    diff: &MultiPoly,
    rp: &MultiPoly,
    var: &str,
    mut steps: Vec<SolutionStep>,
) -> Result<StepSolution, String> {
    let coeffs = diff.to_univariate(var).unwrap();
    let c = coeffs[0];
    let b = coeffs[1];
    let a = coeffs[2];

    if !rp.is_zero() {
        steps.push(SolutionStep::new(
            format!("Gleichung auf allgemeine Form a·{}² + b·{} + c = 0 bringen  (| - ({}))", var, var, rp.display()),
            format!("{}  =  0", diff.display()),
            None,
        ));
    }

    steps.push(SolutionStep::new(
        "Koeffizienten ablesen",
        format!(
            "a = {}   ,   b = {}   ,   c = {}",
            format_num_exact(a),
            format_num_exact(b),
            format_num_exact(c)
        ),
        None,
    ));

    let disc = b * b - 4.0 * a * c;
    steps.push(SolutionStep::new(
        "Diskriminante D = b² - 4·a·c berechnen",
        format!(
            "D = ({})² - 4 · ({}) · ({})  =  {} - ({})  =  {}",
            format_num_exact(b),
            format_num_exact(a),
            format_num_exact(c),
            format_num_exact(b * b),
            format_num_exact(4.0 * a * c),
            format_num_exact(disc)
        ),
        Some(if disc > 1e-11 {
            "Da D > 0 ist, besitzt die Gleichung genau zwei verschiedene reelle Lösungen.".into()
        } else if disc.abs() <= 1e-11 {
            "Da D = 0 ist, besitzt die Gleichung genau eine doppelte reelle Lösung.".into()
        } else {
            "Da D < 0 ist, gibt es keine reelle Lösung, aber zwei konjugiert komplexe Lösungen in ℂ.".into()
        }),
    ));

    // Also show pq-Formel normalization note!
    let p = b / a;
    let q = c / a;
    if (a - 1.0).abs() > 1e-11 {
        steps.push(SolutionStep::new(
            format!("Alternativ: Normierte Form für pq-Formel  (| : ({}))", format_num_exact(a)),
            format!(
                "{}  =  0    mit  p = {},  q = {}",
                format_univariate_asc(&[q, p, 1.0], var),
                format_num_exact(p),
                format_num_exact(q)
            ),
            None,
        ));
    }

    let vx = -b / (2.0 * a);
    let vy = c - (b * b) / (4.0 * a);
    let vertex_note = format!(
        "Scheitelpunkt S({} | {})",
        format_num_exact(vx),
        format_num_exact(vy)
    );

    if disc.abs() <= 1e-11 {
        let x0 = -b / (2.0 * a);
        steps.push(SolutionStep::new(
            "Mitternachtsformel einsetzen: x = -b / (2a)",
            format!(
                "{}  =  -({}) / (2 · ({}))  =  {}",
                var,
                format_num_exact(b),
                format_num_exact(a),
                format_num_exact(x0)
            ),
            None,
        ));
        let res = format!("{} = {}", var, format_num_exact(x0));
        Ok(StepSolution {
            heading: "Quadratische Gleichung (Doppellösung)".into(),
            final_result: res,
            secondary_result: Some(vertex_note),
            steps,
            plot_expressions_2d: if var == "x" {
                vec![diff.to_plot_expr_string()]
            } else {
                Vec::new()
            },
        })
    } else if disc > 0.0 {
        let sqrt_d = disc.sqrt();
        let x1 = (-b - sqrt_d) / (2.0 * a);
        let x2 = (-b + sqrt_d) / (2.0 * a);
        let (r1, r2) = if x1 <= x2 { (x1, x2) } else { (x2, x1) };

        steps.push(SolutionStep::new(
            "Mitternachtsformel anwenden: x₁,₂ = (-b ± √D) / (2a)",
            format!(
                "{}₁,₂  =  (-({}) ± √({})) / (2 · ({}))  =  ({} ± {}) / ({})",
                var,
                format_num_exact(b),
                format_num_exact(disc),
                format_num_exact(a),
                format_num_exact(-b),
                format_num_exact(sqrt_d),
                format_num_exact(2.0 * a),
            ),
            None,
        ));

        let s1 = Rat::from_f64(r1)
            .map(|r| r.display_with_decimal())
            .unwrap_or_else(|| format_clean_f64(r1));
        let s2 = Rat::from_f64(r2)
            .map(|r| r.display_with_decimal())
            .unwrap_or_else(|| format_clean_f64(r2));

        steps.push(SolutionStep::new(
            "Beide Lösungen ausrechnen",
            format!("{}₁ = {}     ;     {}₂ = {}", var, s1, var, s2),
            Some(format!(
                "Linearfaktorzerlegung: {} · {} · {} = 0",
                if (a - 1.0).abs() < 1e-11 {
                    String::new()
                } else {
                    format_num_exact(a)
                },
                format_linear_factor(var, r1),
                format_linear_factor(var, r2)
            ).trim_start_matches(" · ").to_string()),
        ));

        Ok(StepSolution {
            heading: "Quadratische Gleichung gelöst (2 reelle Lösungen)".into(),
            final_result: format!(
                "{}₁ = {}   ;   {}₂ = {}",
                var,
                format_num_exact(r1),
                var,
                format_num_exact(r2)
            ),
            secondary_result: Some(format!(
                "Dezimal: {}₁ ≈ {}, {}₂ ≈ {}  |  {}",
                var,
                format_clean_f64(r1),
                var,
                format_clean_f64(r2),
                vertex_note
            )),
            steps,
            plot_expressions_2d: if var == "x" {
                vec![diff.to_plot_expr_string()]
            } else {
                Vec::new()
            },
        })
    } else {
        let re = -b / (2.0 * a);
        let im = ((-disc).sqrt() / (2.0 * a)).abs();
        steps.push(SolutionStep::new(
            "Komplexe Mitternachtsformel (√(-|D|) = i·√|D|)",
            format!(
                "{}₁,₂  =  {} ± {}·i",
                var,
                format_num_exact(re),
                format_num_exact(im)
            ),
            None,
        ));
        Ok(StepSolution {
            heading: "Quadratische Gleichung (Komplexe Lösungen in ℂ)".into(),
            final_result: format!(
                "{}₁ = {} - {}i   ;   {}₂ = {} + {}i",
                var,
                format_num_exact(re),
                format_num_exact(im),
                var,
                format_num_exact(re),
                format_num_exact(im)
            ),
            secondary_result: Some(format!("Über ℝ: 𝕃 = ∅   |   {}", vertex_note)),
            steps,
            plot_expressions_2d: if var == "x" {
                vec![diff.to_plot_expr_string()]
            } else {
                Vec::new()
            },
        })
    }
}

fn solve_higher_poly_1d_steps(
    diff: &MultiPoly,
    var: &str,
    mut steps: Vec<SolutionStep>,
) -> Result<StepSolution, String> {
    let mut cur_asc = diff.to_univariate(var).unwrap();
    steps.push(SolutionStep::new(
        "Polynomgleichung in Normalform",
        format!("{}  =  0", diff.display()),
        None,
    ));

    let mut roots: Vec<f64> = Vec::new();
    while cur_asc.len() > 3 {
        if let Some(r_rat) = find_rational_root(&cur_asc) {
            let r = r_rat.to_f64();
            let (q_asc, _) = synthetic_divide(&cur_asc, r);
            let lin = format_linear_factor(var, r);
            steps.push(SolutionStep::new(
                format!(
                    "Rationale Nullstelle {} = {} gefunden → Polynomdivision",
                    var,
                    r_rat.display()
                ),
                format!(
                    "({}) : {}  =  {}",
                    format_univariate_asc(&cur_asc, var),
                    lin,
                    format_univariate_asc(&q_asc, var)
                ),
                Some("Abspalten des Linearfaktors reduziert den Grad des Restpolynoms um 1.".into()),
            ));
            roots.push(r);
            cur_asc = q_asc;
        } else {
            break;
        }
    }

    if cur_asc.len() == 3 {
        let c = cur_asc[0];
        let b = cur_asc[1];
        let a = cur_asc[2];
        let disc = b * b - 4.0 * a * c;
        steps.push(SolutionStep::new(
            "Quadratische Restgleichung mit Mitternachtsformel lösen",
            format!(
                "{} = 0   →   D = {}",
                format_univariate_asc(&cur_asc, var),
                format_num_exact(disc)
            ),
            None,
        ));
        if disc >= -1e-11 {
            let sd = disc.max(0.0).sqrt();
            roots.push((-b - sd) / (2.0 * a));
            if disc > 1e-11 {
                roots.push((-b + sd) / (2.0 * a));
            }
        }
    } else if cur_asc.len() > 3 {
        // Numerical roots for irreducible higher-degree remainder
        if let Ok(rem_expr) = parse_expr(&format_univariate_asc(&cur_asc, var)) {
            let num_r = solve_real_roots(&rem_expr, var, -100.0, 100.0, &EvalEnv::default());
            if !num_r.is_empty() {
                steps.push(SolutionStep::new(
                    "Numerische Nullstellen des Restpolynoms (Newton-Verfahren)",
                    num_r
                        .iter()
                        .map(|v| format_clean_f64(*v))
                        .collect::<Vec<_>>()
                        .join("  ;  "),
                    None,
                ));
                roots.extend(num_r);
            }
        }
    }

    roots.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    roots.dedup_by(|a, b| (*a - *b).abs() < 1e-7);

    let out_s = if roots.is_empty() {
        "Keine reellen Lösungen".into()
    } else {
        roots
            .iter()
            .enumerate()
            .map(|(i, &r)| format!("{}{} = {}", var, subscript_idx(i + 1), format_num_exact(r)))
            .collect::<Vec<_>>()
            .join("   ;   ")
    };

    Ok(StepSolution {
        heading: format!("Polynomgleichung gelöst ({} reelle Lösung(en))", roots.len()),
        final_result: out_s,
        secondary_result: None,
        steps,
        plot_expressions_2d: if var == "x" {
            vec![diff.to_plot_expr_string()]
        } else {
            Vec::new()
        },
    })
}

// ============================================================================
// PUBLIC API 2: STEP-BY-STEP SYSTEM OF EQUATIONS SOLVER (`GS-Rechner`)
// ============================================================================

pub fn solve_equation_system_steps(
    raw_equations: &[String],
    method: SystemMethod,
) -> Result<StepSolution, String> {
    let non_empty: Vec<String> = raw_equations
        .iter()
        .flat_map(|s| s.split(';'))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if non_empty.len() < 2 {
        return Err(
            "Bitte gib mindestens 2 Gleichungen für das Gleichungssystem ein (z.B. 2x + 3y = 12 und 4x - y = 5)."
                .into(),
        );
    }

    let empty_env = EvalEnv::default();
    let mut parsed_polys: Vec<(MultiPoly, Expr, Expr, String)> = Vec::with_capacity(non_empty.len());
    let mut all_vars = BTreeSet::new();
    let mut all_linear = true;

    for raw_eq in &non_empty {
        let stmt = parse_statement(raw_eq)?;
        let (lhs, rhs) = match stmt {
            Statement::Comparison {
                lhs,
                op: CompOp::Eq,
                rhs,
            } => (lhs, rhs),
            Statement::Expr(e) => (e, Expr::Number(0.0)),
            _ => {
                return Err(format!(
                    "Zeile '{}' ist keine gültige Gleichung mit '='.",
                    raw_eq
                ));
            }
        };

        let mut dummy = Vec::new();
        if let (Some(lp), Some(rp)) = (
            expr_to_multipoly_with_notes(&lhs, &empty_env, &mut dummy),
            expr_to_multipoly_with_notes(&rhs, &empty_env, &mut dummy),
        ) {
            let diff = lp.sub(&rp);
            if diff.max_total_degree() > 1 {
                all_linear = false;
            }
            all_vars.extend(diff.variables());
            parsed_polys.push((diff, lhs, rhs, raw_eq.clone()));
        } else {
            all_linear = false;
            let mut vs = BTreeSet::new();
            lhs.collect_free_vars(&mut vs);
            rhs.collect_free_vars(&mut vs);
            all_vars.extend(vs);
            parsed_polys.push((MultiPoly::zero(), lhs, rhs, raw_eq.clone()));
        }
    }

    let vars: Vec<String> = all_vars.into_iter().collect();
    if vars.is_empty() {
        return Err("Keine Unbekannten (z.B. x, y, z) in den Gleichungen gefunden.".into());
    }

    // Nonlinear 2x2 system handler (e.g., y = x^2 - 2 and y = x + 4, or x^2 + y^2 = 25 and y = x + 1)!
    if !all_linear {
        return solve_nonlinear_2d_system_steps(&parsed_polys, &vars);
    }

    // Build exact Rational Linear System `A * x = b` where each poly is `sum(a_j * x_j) - b_i = 0`
    let m = parsed_polys.len();
    let n = vars.len();
    let mut a_mat = vec![vec![Rat::ZERO; n]; m];
    let mut b_vec = vec![Rat::ZERO; m];

    for (i, (diff, _, _, _)) in parsed_polys.iter().enumerate() {
        for (mon, &coeff) in &diff.terms {
            let r = Rat::from_f64(coeff)
                .ok_or_else(|| "Koeffizient konnte nicht exakt dargestellt werden.".to_string())?;
            if mon.0.is_empty() {
                // Constant on LHS `... + c = 0` -> move to RHS `b_i = -c`
                b_vec[i] = b_vec[i].sub(r);
            } else if mon.total_degree() == 1 {
                let (vname, _) = mon.0.iter().next().unwrap();
                if let Some(col) = vars.iter().position(|v| v == vname) {
                    a_mat[i][col] = a_mat[i][col].add(r);
                }
            }
        }
    }

    // Collect 2D plot expressions if variables are `{x, y}`
    let plot_2d: Vec<String> = if n <= 2 && vars.iter().all(|v| v == "x" || v == "y") {
        non_empty.clone()
    } else {
        Vec::new()
    };

    let mut steps = Vec::new();
    let orig_listing = non_empty
        .iter()
        .enumerate()
        .map(|(i, eq)| format!("({})   {}", roman_numeral(i + 1), eq))
        .collect::<Vec<_>>()
        .join("\n");
    steps.push(SolutionStep::new(
        "1. Gegebenes Gleichungssystem",
        orig_listing,
        Some(format!(
            "{} Gleichungen mit {} Unbekannten ({}).",
            m,
            n,
            vars.join(", ")
        )),
    ));

    let norm_listing = format_linear_system(&a_mat, &b_vec, &vars);
    steps.push(SolutionStep::new(
        "2. Gleichungen in geordnete Normalform bringen (Variablen links, Zahlen rechts)",
        norm_listing,
        None,
    ));

    match method {
        SystemMethod::Substitution if m == 2 && n == 2 => {
            solve_2x2_substitution_steps(&a_mat, &b_vec, &vars, &parsed_polys, steps, plot_2d)
        }
        SystemMethod::Equating if m == 2 && n == 2 => {
            solve_2x2_equating_steps(&a_mat, &b_vec, &vars, &parsed_polys, steps, plot_2d)
        }
        SystemMethod::Cramer if m == n && (n == 2 || n == 3) => {
            solve_cramer_steps(&a_mat, &b_vec, &vars, &parsed_polys, steps, plot_2d)
        }
        _ => {
            if method != SystemMethod::Gauss {
                steps.push(SolutionStep::new(
                    "Hinweis zur Verfahrenswahl",
                    format!(
                        "{} ist auf 2×2- (bzw. Cramer auf quadratische 2×2/3×3-) Systeme spezialisiert — führe allgemeines exaktes Gauß-/Additionsverfahren für {}×{} durch.",
                        method.label_de(),
                        m,
                        n
                    ),
                    None,
                ));
            }
            solve_gauss_rational_steps(&a_mat, &b_vec, &vars, &parsed_polys, steps, plot_2d)
        }
    }
}

fn format_linear_row(row: &[Rat], rhs: Rat, vars: &[String]) -> String {
    let mut out = String::new();
    let mut first = true;
    for (j, &c) in row.iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        let neg = c.num < 0;
        let abs_c = c.abs();
        if first {
            if neg {
                out.push('-');
            }
            first = false;
        } else if neg {
            out.push_str(" - ");
        } else {
            out.push_str(" + ");
        }
        if abs_c == Rat::ONE {
            out.push_str(&vars[j]);
        } else {
            out.push_str(&format!("{}·{}", abs_c.display(), vars[j]));
        }
    }
    if first {
        out.push('0');
    }
    format!("{}  =  {}", out, rhs.display())
}

fn format_linear_system(a: &[Vec<Rat>], b: &[Rat], vars: &[String]) -> String {
    a.iter()
        .zip(b.iter())
        .enumerate()
        .map(|(i, (r, & bi))| format!("({})   {}", roman_numeral(i + 1), format_linear_row(r, bi, vars)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_augmented_matrix(a: &[Vec<Rat>], b: &[Rat]) -> String {
    a.iter()
        .zip(b.iter())
        .map(|(row, &rhs)| {
            let cols = row
                .iter()
                .map(|r| format!("{:>7}", r.display()))
                .collect::<Vec<_>>()
                .join("  ");
            format!("( {}  | {:>7} )", cols, rhs.display())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn append_probe_step(
    vars: &[String],
    sol: &[Rat],
    parsed_polys: &[(MultiPoly, Expr, Expr, String)],
    steps: &mut Vec<SolutionStep>,
) {
    let mut env = EvalEnv::default();
    for (v, &r) in vars.iter().zip(sol.iter()) {
        env.set_var(v.clone(), r.to_f64());
    }
    let mut lines = Vec::new();
    for (i, (_, lhs, rhs, _)) in parsed_polys.iter().enumerate() {
        if let (Ok(lv), Ok(rv)) = (env.eval_real(lhs), env.eval_real(rhs)) {
            lines.push(format!(
                "({})  LS = {}   |   RS = {}   ✓",
                roman_numeral(i + 1),
                format_num_exact(lv),
                format_num_exact(rv)
            ));
        }
    }
    if !lines.is_empty() {
        steps.push(SolutionStep::new(
            "Probe (Einsetzen der Lösung in alle Ausgangsgleichungen)",
            lines.join("\n"),
            None,
        ));
    }
}

fn format_unique_solution_summary(vars: &[String], sol: &[Rat]) -> (String, String) {
    let primary = vars
        .iter()
        .zip(sol.iter())
        .map(|(v, r)| format!("{} = {}", v, r.display()))
        .collect::<Vec<_>>()
        .join("   ;   ");
    let dec = vars
        .iter()
        .zip(sol.iter())
        .map(|(v, r)| format!("{} ≈ {}", v, format_clean_f64(r.to_f64())))
        .collect::<Vec<_>>()
        .join("  ,  ");
    let tuple_s = sol.iter().map(|r| r.display()).collect::<Vec<_>>().join(" | ");
    (primary, format!("𝕃 = {{ ({}) }}    [{}]", tuple_s, dec))
}

fn solve_gauss_rational_steps(
    a_init: &[Vec<Rat>],
    b_init: &[Rat],
    vars: &[String],
    parsed_polys: &[(MultiPoly, Expr, Expr, String)],
    mut steps: Vec<SolutionStep>,
    plot_2d: Vec<String>,
) -> Result<StepSolution, String> {
    let m = a_init.len();
    let n = vars.len();
    let mut a = a_init.to_vec();
    let mut b = b_init.to_vec();

    steps.push(SolutionStep::new(
        "3. Erweiterte Koeffizientenmatrix (A | b) aufstellen",
        format_augmented_matrix(&a, &b),
        None,
    ));

    let mut pivot_cols = Vec::new();
    let mut piv_row = 0usize;

    for col in 0..n {
        if piv_row >= m {
            break;
        }
        let Some(found) = (piv_row..m).find(|&r| !a[r][col].is_zero()) else {
            continue;
        };
        if found != piv_row {
            a.swap(piv_row, found);
            b.swap(piv_row, found);
            steps.push(SolutionStep::new(
                format!(
                    "Zeilentausch: ({}) ↔ ({})",
                    roman_numeral(piv_row + 1),
                    roman_numeral(found + 1)
                ),
                format_linear_system(&a, &b, vars),
                Some("Nicht-Null-Pivotelement in die aktuelle Stufenzeile holen.".into()),
            ));
        }

        let piv_val = a[piv_row][col];
        let mut ops_desc = Vec::new();
        for r in (piv_row + 1)..m {
            if !a[r][col].is_zero() {
                let factor = a[r][col].div(piv_val).unwrap();
                for c in col..n {
                    let sub_v = factor.mul(a[piv_row][c]);
                    a[r][c] = a[r][c].sub(sub_v);
                }
                let sub_b = factor.mul(b[piv_row]);
                b[r] = b[r].sub(sub_b);

                let sign_op = if factor.num > 0 { "-" } else { "+" };
                ops_desc.push(format!(
                    "({}') = ({}) {} {} · ({})",
                    roman_numeral(r + 1),
                    roman_numeral(r + 1),
                    sign_op,
                    factor.abs().display(),
                    roman_numeral(piv_row + 1)
                ));
            }
        }
        if !ops_desc.is_empty() {
            steps.push(SolutionStep::new(
                format!(
                    "Elimination von {} unterhalb von ({}):  {}",
                    vars[col],
                    roman_numeral(piv_row + 1),
                    ops_desc.join("  ,  ")
                ),
                format!(
                    "{}\n\nMatrix in Stufenform:\n{}",
                    format_linear_system(&a, &b, vars),
                    format_augmented_matrix(&a, &b)
                ),
                None,
            ));
        }

        pivot_cols.push((piv_row, col));
        piv_row += 1;
    }

    // 1. Check for contradiction row `0 = c` (c != 0)
    for r in 0..m {
        if a[r].iter().all(|c| c.is_zero()) && !b[r].is_zero() {
            steps.push(SolutionStep::new(
                format!("Widerspruchszeile in ({}) erkannt!", roman_numeral(r + 1)),
                format!("0  =  {}   (falsche Aussage!)", b[r].display()),
                Some(
                    "Das Gleichungssystem besitzt keine gemeinsame Lösung (geometrisch: echt parallele / windschiefe Lage)."
                        .into(),
                ),
            ));
            return Ok(StepSolution {
                heading: "Keine Lösung (Widersprüchliches Gleichungssystem)".into(),
                final_result: "𝕃 = ∅  (keine Lösung)".into(),
                secondary_result: None,
                steps,
                plot_expressions_2d: plot_2d,
            });
        }
    }

    // 2. Reduced Row Echelon back-solve for unique OR infinite parametric solutions!
    if pivot_cols.len() < n {
        // Compute full RREF to express pivot variables cleanly in terms of free parameters t, s, u
        let mut rref_a = a.clone();
        let mut rref_b = b.clone();
        for &(pr, pc) in pivot_cols.iter().rev() {
            let pv = rref_a[pr][pc];
            for c in pc..n {
                rref_a[pr][c] = rref_a[pr][c].div(pv).unwrap();
            }
            rref_b[pr] = rref_b[pr].div(pv).unwrap();
            for r in 0..pr {
                let f = rref_a[r][pc];
                if !f.is_zero() {
                    for c in pc..n {
                        let sv = f.mul(rref_a[pr][c]);
                        rref_a[r][c] = rref_a[r][c].sub(sv);
                    }
                    rref_b[r] = rref_b[r].sub(f.mul(rref_b[pr]));
                }
            }
        }

        let piv_set: BTreeSet<usize> = pivot_cols.iter().map(|&(_, c)| c).collect();
        let param_names = ["t", "s", "r", "u", "v"];
        let mut free_map = BTreeMap::new();
        let mut p_idx = 0;
        for c in 0..n {
            if !piv_set.contains(&c) {
                let pname = param_names.get(p_idx).copied().unwrap_or("t").to_string();
                free_map.insert(c, pname);
                p_idx += 1;
            }
        }

        let mut expr_lines = vec![String::new(); n];
        for (&fc, pname) in &free_map {
            expr_lines[fc] = format!("{} = {}   (freier Parameter {} ∈ ℝ)", vars[fc], pname, pname);
        }
        for &(pr, pc) in &pivot_cols {
            let mut rhs_s = rref_b[pr].display();
            for (&fc, pname) in &free_map {
                let coeff = rref_a[pr][fc].neg();
                if !coeff.is_zero() {
                    let sign = if coeff.num < 0 { " - " } else { " + " };
                    let abs_c = coeff.abs();
                    let term = if abs_c == Rat::ONE {
                        pname.clone()
                    } else {
                        format!("{}·{}", abs_c.display(), pname)
                    };
                    if rhs_s == "0" {
                        rhs_s = if coeff.num < 0 {
                            format!("-{}", term)
                        } else {
                            term
                        };
                    } else {
                        rhs_s.push_str(&format!("{}{}", sign, term));
                    }
                }
            }
            expr_lines[pc] = format!("{} = {}", vars[pc], rhs_s);
        }

        steps.push(SolutionStep::new(
            format!(
                "Unterbestimmtes System (Rang = {} < {} Unbekannte) → Freie Parameter einführen",
                pivot_cols.len(),
                n
            ),
            expr_lines.join("\n"),
            None,
        ));

        return Ok(StepSolution {
            heading: "Unendlich viele Lösungen (Parameterform)".into(),
            final_result: expr_lines
                .iter()
                .map(|l| l.split("   (").next().unwrap_or(l))
                .collect::<Vec<_>>()
                .join("  ;  "),
            secondary_result: Some(format!("Freiheitsgrade: {}", n - pivot_cols.len())),
            steps,
            plot_expressions_2d: plot_2d,
        });
    }

    // 3. Unique Solution (`pivot_cols.len() == n`) -> Step-by-step Back-Substitution!
    let mut sol = vec![Rat::ZERO; n];
    let mut back_lines = Vec::new();

    for &(pr, pc) in pivot_cols.iter().rev() {
        let mut rhs_acc = b[pr];
        let mut sub_parts = Vec::new();
        for c in (pc + 1)..n {
            if !a[pr][c].is_zero() {
                let prod = a[pr][c].mul(sol[c]);
                rhs_acc = rhs_acc.sub(prod);
                sub_parts.push(format!("{}·({})", a[pr][c].display(), sol[c].display()));
            }
        }
        let val = rhs_acc.div(a[pr][pc]).unwrap();
        sol[pc] = val;

        if sub_parts.is_empty() {
            back_lines.push(format!(
                "Aus ({}):   {}·{} = {}   ⇒   {} = {}",
                roman_numeral(pr + 1),
                a[pr][pc].display(),
                vars[pc],
                b[pr].display(),
                vars[pc],
                val.display_with_decimal()
            ));
        } else {
            back_lines.push(format!(
                "Einsetzen in ({}):   {}·{} + {} = {}   ⇒   {}·{} = {}   ⇒   {} = {}",
                roman_numeral(pr + 1),
                a[pr][pc].display(),
                vars[pc],
                sub_parts.join(" + "),
                b[pr].display(),
                a[pr][pc].display(),
                vars[pc],
                rhs_acc.display(),
                vars[pc],
                val.display_with_decimal()
            ));
        }
    }

    steps.push(SolutionStep::new(
        "Rückwärtseinsetzen (von unten nach oben auflösen)",
        back_lines.join("\n"),
        None,
    ));

    append_probe_step(vars, &sol, parsed_polys, &mut steps);
    let (primary, secondary) = format_unique_solution_summary(vars, &sol);

    Ok(StepSolution {
        heading: "Gleichungssystem eindeutig gelöst (Gauß-Verfahren)".into(),
        final_result: primary,
        secondary_result: Some(secondary),
        steps,
        plot_expressions_2d: plot_2d,
    })
}

fn solve_2x2_substitution_steps(
    a: &[Vec<Rat>],
    b: &[Rat],
    vars: &[String],
    parsed_polys: &[(MultiPoly, Expr, Expr, String)],
    mut steps: Vec<SolutionStep>,
    plot_2d: Vec<String>,
) -> Result<StepSolution, String> {
    // Pick best (eq_idx, var_idx) with non-zero coeff (prefer coeff ±1)
    let mut best: Option<(usize, usize)> = None;
    for r in 0..2 {
        for c in 0..2 {
            if !a[r][c].is_zero() {
                if a[r][c].abs() == Rat::ONE {
                    best = Some((r, c));
                    break;
                } else if best.is_none() {
                    best = Some((r, c));
                }
            }
        }
    }
    let Some((r_iso, c_iso)) = best else {
        return solve_gauss_rational_steps(a, b, vars, parsed_polys, steps, plot_2d);
    };
    let r_other = 1 - r_iso;
    let c_other = 1 - c_iso;

    // Isolate `vars[c_iso] = k0 + k1 * vars[c_other]` from equation `r_iso`
    let denom = a[r_iso][c_iso];
    let k0 = b[r_iso].div(denom).unwrap();
    let k1 = a[r_iso][c_other].neg().div(denom).unwrap();

    let iso_expr_str = format_affine_expr(k0, k1, &vars[c_other]);
    steps.push(SolutionStep::new(
        format!(
            "3. Einsetzungsverfahren — Gleichung ({}) nach {} auflösen",
            roman_numeral(r_iso + 1),
            vars[c_iso]
        ),
        format!("({}')   {}  =  {}", roman_numeral(r_iso + 1), vars[c_iso], iso_expr_str),
        None,
    ));

    // Substitute into `r_other`: `a[r_other][c_other]*x_other + a[r_other][c_iso]*(k0 + k1*x_other) = b[r_other]`
    let m_iso = a[r_other][c_iso];
    let m_oth = a[r_other][c_other];
    steps.push(SolutionStep::new(
        format!(
            "4. ({}') in Gleichung ({}) für {} einsetzen",
            roman_numeral(r_iso + 1),
            roman_numeral(r_other + 1),
            vars[c_iso]
        ),
        format!(
            "{}·{} + {}·({})  =  {}",
            m_oth.display(),
            vars[c_other],
            m_iso.display(),
            iso_expr_str,
            b[r_other].display()
        ),
        None,
    ));

    let net_coeff = m_oth.add(m_iso.mul(k1));
    let const_term = m_iso.mul(k0);
    let net_rhs = b[r_other].sub(const_term);

    steps.push(SolutionStep::new(
        format!("5. Klammer auflösen & nach {} zusammenfassen", vars[c_other]),
        format!(
            "{}·{} + {} = {}   ⇒   {}·{} = {}",
            net_coeff.display(),
            vars[c_other],
            const_term.display(),
            b[r_other].display(),
            net_coeff.display(),
            vars[c_other],
            net_rhs.display()
        ),
        None,
    ));

    if net_coeff.is_zero() {
        return solve_gauss_rational_steps(a, b, vars, parsed_polys, steps, plot_2d);
    }

    let val_other = net_rhs.div(net_coeff).unwrap();
    let val_iso = k0.add(k1.mul(val_other));

    steps.push(SolutionStep::new(
        format!(
            "6. {} berechnen und zurück in ({}') einsetzen",
            vars[c_other],
            roman_numeral(r_iso + 1)
        ),
        format!(
            "{} = {}\n{} = {} + ({})·({})  =  {}",
            vars[c_other],
            val_other.display_with_decimal(),
            vars[c_iso],
            k0.display(),
            k1.display(),
            val_other.display(),
            val_iso.display_with_decimal()
        ),
        None,
    ));

    let mut sol = vec![Rat::ZERO; 2];
    sol[c_iso] = val_iso;
    sol[c_other] = val_other;

    append_probe_step(vars, &sol, parsed_polys, &mut steps);
    let (primary, secondary) = format_unique_solution_summary(vars, &sol);

    Ok(StepSolution {
        heading: "Gleichungssystem gelöst (Einsetzungsverfahren)".into(),
        final_result: primary,
        secondary_result: Some(secondary),
        steps,
        plot_expressions_2d: plot_2d,
    })
}

fn solve_2x2_equating_steps(
    a: &[Vec<Rat>],
    b: &[Rat],
    vars: &[String],
    parsed_polys: &[(MultiPoly, Expr, Expr, String)],
    mut steps: Vec<SolutionStep>,
    plot_2d: Vec<String>,
) -> Result<StepSolution, String> {
    // Choose variable present in BOTH equations (prefer y = index 1, else x = index 0)
    let c_iso = if !a[0][1].is_zero() && !a[1][1].is_zero() {
        1
    } else if !a[0][0].is_zero() && !a[1][0].is_zero() {
        0
    } else {
        return solve_2x2_substitution_steps(a, b, vars, parsed_polys, steps, plot_2d);
    };
    let c_other = 1 - c_iso;

    let k0_1 = b[0].div(a[0][c_iso]).unwrap();
    let k1_1 = a[0][c_other].neg().div(a[0][c_iso]).unwrap();
    let k0_2 = b[1].div(a[1][c_iso]).unwrap();
    let k1_2 = a[1][c_other].neg().div(a[1][c_iso]).unwrap();

    let s1 = format_affine_expr(k0_1, k1_1, &vars[c_other]);
    let s2 = format_affine_expr(k0_2, k1_2, &vars[c_other]);

    steps.push(SolutionStep::new(
        format!(
            "3. Gleichsetzungsverfahren — Beide Gleichungen (I) und (II) nach {} umstellen",
            vars[c_iso]
        ),
        format!("(I')    {}  =  {}\n(II')   {}  =  {}", vars[c_iso], s1, vars[c_iso], s2),
        None,
    ));

    steps.push(SolutionStep::new(
        "4. Beide rechten Seiten gleichsetzen: (I') = (II')",
        format!("{}  =  {}", s1, s2),
        None,
    ));

    let net_coeff = k1_1.sub(k1_2);
    let net_rhs = k0_2.sub(k0_1);
    if net_coeff.is_zero() {
        return solve_gauss_rational_steps(a, b, vars, parsed_polys, steps, plot_2d);
    }

    let val_other = net_rhs.div(net_coeff).unwrap();
    let val_iso = k0_1.add(k1_1.mul(val_other));

    steps.push(SolutionStep::new(
        format!("5. Nach {} auflösen", vars[c_other]),
        format!(
            "{}·{}  =  {}   ⇒   {}  =  {}",
            net_coeff.display(),
            vars[c_other],
            net_rhs.display(),
            vars[c_other],
            val_other.display_with_decimal()
        ),
        None,
    ));

    steps.push(SolutionStep::new(
        format!("6. {} in (I') einsetzen, um {} zu berechnen", vars[c_other], vars[c_iso]),
        format!(
            "{}  =  {} + ({})·({})  =  {}",
            vars[c_iso],
            k0_1.display(),
            k1_1.display(),
            val_other.display(),
            val_iso.display_with_decimal()
        ),
        None,
    ));

    let mut sol = vec![Rat::ZERO; 2];
    sol[c_iso] = val_iso;
    sol[c_other] = val_other;

    append_probe_step(vars, &sol, parsed_polys, &mut steps);
    let (primary, secondary) = format_unique_solution_summary(vars, &sol);

    Ok(StepSolution {
        heading: "Gleichungssystem gelöst (Gleichsetzungsverfahren)".into(),
        final_result: primary,
        secondary_result: Some(secondary),
        steps,
        plot_expressions_2d: plot_2d,
    })
}

fn solve_cramer_steps(
    a: &[Vec<Rat>],
    b: &[Rat],
    vars: &[String],
    parsed_polys: &[(MultiPoly, Expr, Expr, String)],
    mut steps: Vec<SolutionStep>,
    plot_2d: Vec<String>,
) -> Result<StepSolution, String> {
    let n = vars.len();
    let det_r = |m: &[Vec<Rat>]| -> (Rat, String) {
        if m.len() == 2 {
            let d1 = m[0][0].mul(m[1][1]);
            let d2 = m[0][1].mul(m[1][0]);
            let d = d1.sub(d2);
            let calc = format!(
                "({})·({}) - ({})·({}) = {} - ({}) = {}",
                m[0][0].display(),
                m[1][1].display(),
                m[0][1].display(),
                m[1][0].display(),
                d1.display(),
                d2.display(),
                d.display()
            );
            (d, calc)
        } else {
            // 3x3 Rule of Sarrus
            let p1 = m[0][0].mul(m[1][1]).mul(m[2][2]);
            let p2 = m[0][1].mul(m[1][2]).mul(m[2][0]);
            let p3 = m[0][2].mul(m[1][0]).mul(m[2][1]);
            let m1 = m[0][2].mul(m[1][1]).mul(m[2][0]);
            let m2 = m[0][0].mul(m[1][2]).mul(m[2][1]);
            let m3 = m[0][1].mul(m[1][0]).mul(m[2][2]);
            let pos = p1.add(p2).add(p3);
            let neg = m1.add(m2).add(m3);
            let d = pos.sub(neg);
            let calc = format!(
                "Sarrus: ({} + {} + {}) - ({} + {} + {}) = {} - ({}) = {}",
                p1.display(),
                p2.display(),
                p3.display(),
                m1.display(),
                m2.display(),
                m3.display(),
                pos.display(),
                neg.display(),
                d.display()
            );
            (d, calc)
        }
    };

    let (d_main, d_calc) = det_r(a);
    steps.push(SolutionStep::new(
        "3. Hauptdeterminante D = det(A) berechnen",
        format!("D = {}", d_calc),
        None,
    ));

    if d_main.is_zero() {
        steps.push(SolutionStep::new(
            "Hauptdeterminante D = 0 → Singuläres System",
            "Da det(A) = 0 ist, ist die Cramersche Regel nicht eindeutig anwendbar — wechsle auf Gauß-Verfahren zur Ranganalyse.",
            None,
        ));
        return solve_gauss_rational_steps(a, b, vars, parsed_polys, steps, plot_2d);
    }

    let mut sol = Vec::with_capacity(n);
    let mut sub_dets = Vec::new();
    let mut quot_lines = Vec::new();

    for col in 0..n {
        let mut mod_a = a.to_vec();
        for r in 0..n {
            mod_a[r][col] = b[r];
        }
        let (di, di_calc) = det_r(&mod_a);
        let xi = di.div(d_main).unwrap();
        sol.push(xi);
        sub_dets.push(format!("D_{} = {}", vars[col], di_calc));
        quot_lines.push(format!(
            "{}  =  D_{} / D  =  ({}) / ({})  =  {}",
            vars[col],
            vars[col],
            di.display(),
            d_main.display(),
            xi.display_with_decimal()
        ));
    }

    steps.push(SolutionStep::new(
        "4. Nebendeterminanten durch Spaltenersetzung mit b berechnen",
        sub_dets.join("\n"),
        None,
    ));

    steps.push(SolutionStep::new(
        "5. Unbekannte über xᵢ = Dᵢ / D bestimmen",
        quot_lines.join("\n"),
        None,
    ));

    append_probe_step(vars, &sol, parsed_polys, &mut steps);
    let (primary, secondary) = format_unique_solution_summary(vars, &sol);

    Ok(StepSolution {
        heading: "Gleichungssystem gelöst (Cramersche Regel)".into(),
        final_result: primary,
        secondary_result: Some(secondary),
        steps,
        plot_expressions_2d: plot_2d,
    })
}

fn solve_nonlinear_2d_system_steps(
    parsed_polys: &[(MultiPoly, Expr, Expr, String)],
    vars: &[String],
) -> Result<StepSolution, String> {
    if parsed_polys.len() != 2 || vars.len() != 2 {
        return Err(
            "Nichtlineare Gleichungssysteme werden für 2 Gleichungen mit 2 Unbekannten (z.B. x, y) unterstützt."
                .into(),
        );
    }
    let v0 = &vars[0];
    let v1 = &vars[1];
    let plot_2d: Vec<String> = parsed_polys.iter().map(|p| p.3.clone()).collect();

    let mut steps = Vec::new();
    steps.push(SolutionStep::new(
        "1. Nichtlineares 2×2-Gleichungssystem erkannt",
        format!("(I)    {}\n(II)   {}", parsed_polys[0].3, parsed_polys[1].3),
        None,
    ));

    // Check if either equation is linear in v1 (`a*y + P(x) = 0`) so we can substitute `y = -P(x)/a`!
    for (iso_idx, target_var, other_var) in [
        (0usize, v1.as_str(), v0.as_str()),
        (1usize, v1.as_str(), v0.as_str()),
        (0usize, v0.as_str(), v1.as_str()),
        (1usize, v0.as_str(), v1.as_str()),
    ] {
        let poly = &parsed_polys[iso_idx].0;
        let other_poly = &parsed_polys[1 - iso_idx].0;
        if poly.is_zero() || other_poly.is_zero() {
            continue;
        }
        // Check that `target_var` only appears linearly with constant coefficient (no `x*y` or `y^2`)
        let mut target_coeff = 0.0;
        let mut valid_iso = true;
        let mut rest = MultiPoly::zero();
        for (m, &c) in &poly.terms {
            let tp = m.0.get(target_var).copied().unwrap_or(0);
            if tp == 0 {
                rest.terms.insert(m.clone(), c);
            } else if tp == 1 && m.total_degree() == 1 {
                target_coeff += c;
            } else {
                valid_iso = false;
                break;
            }
        }
        if valid_iso && target_coeff.abs() > 1e-11 {
            // `target_var = (-1 / target_coeff) * rest`
            let sub_poly = rest.scale(-1.0 / target_coeff);
            steps.push(SolutionStep::new(
                format!(
                    "2. Gleichung ({}) nach {} auflösen",
                    roman_numeral(iso_idx + 1),
                    target_var
                ),
                format!("{}  =  {}", target_var, sub_poly.display()),
                None,
            ));

            // Substitute `sub_poly` for `target_var` in `other_poly`
            let mut combined = MultiPoly::zero();
            for (m, &c) in &other_poly.terms {
                let tp = m.0.get(target_var).copied().unwrap_or(0);
                let mut rem_m = m.0.clone();
                rem_m.remove(target_var);
                let mut base_term = MultiPoly::zero();
                base_term.terms.insert(Monomial(rem_m), c);
                let factor = sub_poly.pow_u32(tp);
                combined = combined.add(&base_term.mul(&factor));
            }

            steps.push(SolutionStep::new(
                format!(
                    "3. In Gleichung ({}) einsetzen & zusammenfassen",
                    roman_numeral(2 - iso_idx)
                ),
                format!("{}  =  0", combined.display()),
                None,
            ));

            // Solve univariate `combined(other_var) = 0`
            let uni_expr = parse_expr(&combined.to_plot_expr_string())?;
            let roots = solve_real_roots(&uni_expr, other_var, -200.0, 200.0, &EvalEnv::default());
            if roots.is_empty() {
                steps.push(SolutionStep::new(
                    "4. reelle Lösungen prüfen",
                    "Keine reelle Schnittstelle vorhanden (Diskriminante < 0).",
                    None,
                ));
                return Ok(StepSolution {
                    heading: "Keine reellen Schnittpunkte".into(),
                    final_result: "𝕃 = ∅  (keine reelle Lösung)".into(),
                    secondary_result: None,
                    steps,
                    plot_expressions_2d: plot_2d,
                });
            }

            let sub_expr = parse_expr(&sub_poly.to_plot_expr_string())?;
            let mut sub_env = EvalEnv::default();
            let mut pairs = Vec::new();
            let mut pair_lines = Vec::new();

            for (k, &ov) in roots.iter().enumerate() {
                sub_env.set_var(other_var.to_string(), ov);
                if let Ok(tv) = sub_env.eval_real(&sub_expr) {
                    let (xv, yv) = if other_var == v0 { (ov, tv) } else { (tv, ov) };
                    pairs.push((xv, yv));
                    pair_lines.push(format!(
                        "Lösung {}:   {} = {}   ⇒   {} = {}    →    S{}({} | {})",
                        k + 1,
                        other_var,
                        format_num_exact(ov),
                        target_var,
                        format_num_exact(tv),
                        k + 1,
                        format_num_exact(xv),
                        format_num_exact(yv)
                    ));
                }
            }

            steps.push(SolutionStep::new(
                "4. Nullstellen bestimmen & zweite Koordinate berechnen",
                pair_lines.join("\n"),
                None,
            ));

            let res_str = pairs
                .iter()
                .enumerate()
                .map(|(i, (x, y))| {
                    format!(
                        "({}{} = {}, {}{} = {})",
                        v0,
                        subscript_idx(i + 1),
                        format_num_exact(*x),
                        v1,
                        subscript_idx(i + 1),
                        format_num_exact(*y)
                    )
                })
                .collect::<Vec<_>>()
                .join("  ;  ");

            return Ok(StepSolution {
                heading: format!("Nichtlineares System gelöst ({} Schnittpunkt(e))", pairs.len()),
                final_result: res_str,
                secondary_result: None,
                steps,
                plot_expressions_2d: plot_2d,
            });
        }
    }

    Err("Dieses nichtlineare System konnte nicht nach einer Variablen aufgelöst werden — nutze 'In Grafik 2D zeichnen', um die Schnittpunkte grafisch zu bestimmen.".into())
}

fn format_affine_expr(k0: Rat, k1: Rat, var: &str) -> String {
    if k1.is_zero() {
        return k0.display();
    }
    let sign = if k1.num < 0 { "-" } else { "+" };
    let abs_k1 = k1.abs();
    let var_part = if abs_k1 == Rat::ONE {
        var.to_string()
    } else {
        format!("{}·{}", abs_k1.display(), var)
    };
    if k0.is_zero() {
        if k1.num < 0 {
            format!("-{}", var_part)
        } else {
            var_part
        }
    } else {
        format!("{} {} {}", k0.display(), sign, var_part)
    }
}

fn roman_numeral(n: usize) -> String {
    match n {
        1 => "I".into(),
        2 => "II".into(),
        3 => "III".into(),
        4 => "IV".into(),
        5 => "V".into(),
        6 => "VI".into(),
        k => format!("{}", k),
    }
}

fn subscript_idx(n: usize) -> String {
    n.to_string()
        .chars()
        .map(|ch| match ch {
            '0' => '₀',
            '1' => '₁',
            '2' => '₂',
            '3' => '₃',
            '4' => '₄',
            '5' => '₅',
            '6' => '₆',
            '7' => '₇',
            '8' => '₈',
            '9' => '₉',
            _ => ch,
        })
        .collect()
}

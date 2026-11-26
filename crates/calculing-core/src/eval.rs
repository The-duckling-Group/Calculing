use crate::ast::{format_clean_f64, BinaryOp, CompOp, Expr, Statement, UnaryOp};
use crate::cas::{
    differentiate_nth, format_fraction, integrate_simpson, limit_numerical, prime_factorization_str,
    simplify, solve_real_roots, taylor_series,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::{E, PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AngleUnit {
    Radians,
    Degrees,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };
    pub const ONE: Self = Self { re: 1.0, im: 0.0 };
    pub const I: Self = Self { re: 0.0, im: 1.0 };

    pub fn real(re: f64) -> Self {
        Self { re, im: 0.0 }
    }

    pub fn is_real(self) -> bool {
        self.im.abs() < 1e-11
    }

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn arg(self) -> f64 {
        let im = if self.im.abs() < 1e-15 { 0.0 } else { self.im };
        im.atan2(self.re)
    }

    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    pub fn add(self, o: Self) -> Self {
        Self {
            re: self.re + o.re,
            im: self.im + o.im,
        }
    }

    pub fn sub(self, o: Self) -> Self {
        Self {
            re: self.re - o.re,
            im: self.im - o.im,
        }
    }

    pub fn mul(self, o: Self) -> Self {
        Self {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
    }

    pub fn div(self, o: Self) -> Self {
        let denom = o.re * o.re + o.im * o.im;
        Self {
            re: (self.re * o.re + self.im * o.im) / denom,
            im: (self.im * o.re - self.re * o.im) / denom,
        }
    }

    pub fn exp(self) -> Self {
        let ea = self.re.exp();
        Self {
            re: ea * self.im.cos(),
            im: ea * self.im.sin(),
        }
    }

    pub fn ln(self) -> Self {
        Self {
            re: self.abs().ln(),
            im: self.arg(),
        }
    }

    pub fn sqrt(self) -> Self {
        if self.is_real() && self.re >= 0.0 {
            return Self::real(self.re.sqrt());
        }
        let r = self.abs().sqrt();
        let theta = self.arg() * 0.5;
        Self {
            re: r * theta.cos(),
            im: r * theta.sin(),
        }
    }

    pub fn pow(self, exp: Self) -> Self {
        if self.abs() == 0.0 {
            return Self::ZERO;
        }
        if self.is_real() && exp.is_real() && (self.re > 0.0 || exp.re.fract() == 0.0) {
            return Self::real(self.re.powf(exp.re));
        }
        exp.mul(self.ln()).exp()
    }

    pub fn sin(self) -> Self {
        Self {
            re: self.re.sin() * self.im.cosh(),
            im: self.re.cos() * self.im.sinh(),
        }
    }

    pub fn cos(self) -> Self {
        Self {
            re: self.re.cos() * self.im.cosh(),
            im: -self.re.sin() * self.im.sinh(),
        }
    }

    pub fn format_pretty(self) -> String {
        if self.im.abs() < 1e-11 {
            format_clean_f64(self.re)
        } else if self.re.abs() < 1e-11 {
            if (self.im - 1.0).abs() < 1e-11 {
                "i".into()
            } else if (self.im + 1.0).abs() < 1e-11 {
                "-i".into()
            } else {
                format!("{}i", format_clean_f64(self.im))
            }
        } else {
            let sign = if self.im >= 0.0 { "+" } else { "-" };
            let abs_im = self.im.abs();
            let im_part = if (abs_im - 1.0).abs() < 1e-11 {
                "i".into()
            } else {
                format!("{}i", format_clean_f64(abs_im))
            };
            format!("{} {} {}", format_clean_f64(self.re), sign, im_part)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFunction {
    pub params: Vec<String>,
    pub body: Expr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalEnv {
    pub vars: HashMap<String, f64>,
    pub complex_vars: HashMap<String, Complex>,
    pub funcs: HashMap<String, UserFunction>,
    pub angle_unit: AngleUnit,
    pub ans: Complex,
}

impl Default for EvalEnv {
    fn default() -> Self {
        let mut vars = HashMap::new();
        vars.insert("pi".into(), PI);
        vars.insert("tau".into(), TAU);
        vars.insert("e".into(), E);
        vars.insert("phi".into(), 1.618_033_988_749_895);
        vars.insert("c_light".into(), 299_792_458.0);
        vars.insert("g_earth".into(), 9.80665);
        vars.insert("avogadro".into(), 6.022_140_76e23);
        vars.insert("planck".into(), 6.626_070_15e-34);
        vars.insert("boltzmann".into(), 1.380_649e-23);

        Self {
            vars,
            complex_vars: HashMap::new(),
            funcs: HashMap::new(),
            angle_unit: AngleUnit::Radians,
            ans: Complex::ZERO,
        }
    }
}

impl EvalEnv {
    pub fn set_var(&mut self, name: impl Into<String>, val: f64) {
        let n = name.into();
        self.vars.insert(n.clone(), val);
        self.complex_vars.remove(&n);
    }

    pub fn get_real(&self, name: &str) -> Option<f64> {
        match name {
            "pi" => Some(PI),
            "tau" => Some(TAU),
            "e" => Some(E),
            "phi" => Some(1.618_033_988_749_895),
            "ans" => Some(self.ans.re),
            _ => self.vars.get(name).copied(),
        }
    }

    fn to_rad(&self, v: f64) -> f64 {
        match self.angle_unit {
            AngleUnit::Radians => v,
            AngleUnit::Degrees => v.to_radians(),
        }
    }

    fn from_rad(&self, rad: f64) -> f64 {
        match self.angle_unit {
            AngleUnit::Radians => rad,
            AngleUnit::Degrees => rad.to_degrees(),
        }
    }

    /// Ultra-fast real-valued evaluator used for 2D/3D graphing, marching squares, and numerical solvers.
    pub fn eval_real(&self, expr: &Expr) -> Result<f64, String> {
        self.eval_real_depth(expr, 0)
    }

    fn eval_real_depth(&self, expr: &Expr, depth: u8) -> Result<f64, String> {
        if depth > 32 {
            return Err("Maximale Rekursionstiefe erreicht".into());
        }
        match expr {
            Expr::Number(n) => Ok(*n),
            Expr::Var(name) => self
                .get_real(name)
                .ok_or_else(|| format!("Unbekannte Variable '{}'", name)),
            Expr::Unary { op, expr } => {
                let v = self.eval_real_depth(expr, depth + 1)?;
                match op {
                    UnaryOp::Neg => Ok(-v),
                    UnaryOp::Pos => Ok(v),
                    UnaryOp::Factorial => Ok(gamma_factorial(v)),
                }
            }
            Expr::Binary { op, left, right } => {
                let l = self.eval_real_depth(left, depth + 1)?;
                let r = self.eval_real_depth(right, depth + 1)?;
                Ok(match op {
                    BinaryOp::Add => l + r,
                    BinaryOp::Sub => l - r,
                    BinaryOp::Mul => l * r,
                    BinaryOp::Div => l / r,
                    BinaryOp::Rem => l % r,
                    BinaryOp::Pow => l.powf(r),
                })
            }
            Expr::Call { name, args } => self.eval_call_real(name, args, depth + 1),
            Expr::Tuple(items) => {
                if let Some(first) = items.first() {
                    self.eval_real_depth(first, depth + 1)
                } else {
                    Ok(f64::NAN)
                }
            }
        }
    }

    fn eval_call_real(&self, name: &str, args: &[Expr], depth: u8) -> Result<f64, String> {
        // Check user-defined function first
        if let Some(uf) = self.funcs.get(name) {
            if uf.params.len() != args.len() {
                return Err(format!(
                    "Funktion '{}' erwartet {} Argument(e), erhielt {}",
                    name,
                    uf.params.len(),
                    args.len()
                ));
            }
            let mut sub_env = self.clone();
            for (param, arg_expr) in uf.params.iter().zip(args.iter()) {
                let val = self.eval_real_depth(arg_expr, depth)?;
                sub_env.set_var(param.clone(), val);
            }
            return sub_env.eval_real_depth(&uf.body, depth);
        }

        let lname = name.to_ascii_lowercase();

        // Special symbolic/calculus functions that take variable names!
        match lname.as_str() {
            "diff" | "ableitung" => {
                if args.is_empty() {
                    return Err("diff(expr, [var], [x0]) erwartet mindestens 1 Argument".into());
                }
                let var = if args.len() >= 2 {
                    extract_var_name(&args[1]).unwrap_or_else(|| "x".into())
                } else {
                    "x".into()
                };
                let deriv = differentiate_nth(&args[0], &var, 1);
                if args.len() >= 3 {
                    let at = self.eval_real_depth(&args[2], depth)?;
                    let mut sub = self.clone();
                    sub.set_var(var, at);
                    return sub.eval_real_depth(&deriv, depth);
                }
                return self.eval_real_depth(&deriv, depth);
            }
            "integrate" | "integral" | "int" => {
                if args.len() < 4 {
                    return Err("integrate(expr, var, a, b) erwartet 4 Argumente".into());
                }
                let var = extract_var_name(&args[1]).unwrap_or_else(|| "x".into());
                let a = self.eval_real_depth(&args[2], depth)?;
                let b = self.eval_real_depth(&args[3], depth)?;
                return integrate_simpson(&args[0], &var, a, b, self);
            }
            "sum" => {
                if args.len() < 4 {
                    return Err("sum(expr, k, start, end) erwartet 4 Argumente".into());
                }
                let var = extract_var_name(&args[1]).unwrap_or_else(|| "k".into());
                let start = self.eval_real_depth(&args[2], depth)?.round() as i64;
                let end = self.eval_real_depth(&args[3], depth)?.round() as i64;
                if end - start > 100_000 {
                    return Err("Summationsbereich zu groß (> 100.000)".into());
                }
                let mut total = 0.0;
                let mut sub = self.clone();
                for k in start..=end {
                    sub.set_var(&var, k as f64);
                    total += sub.eval_real_depth(&args[0], depth)?;
                }
                return Ok(total);
            }
            "prod" => {
                if args.len() < 4 {
                    return Err("prod(expr, k, start, end) erwartet 4 Argumente".into());
                }
                let var = extract_var_name(&args[1]).unwrap_or_else(|| "k".into());
                let start = self.eval_real_depth(&args[2], depth)?.round() as i64;
                let end = self.eval_real_depth(&args[3], depth)?.round() as i64;
                if end - start > 100_000 {
                    return Err("Produktbereich zu groß".into());
                }
                let mut total = 1.0;
                let mut sub = self.clone();
                for k in start..=end {
                    sub.set_var(&var, k as f64);
                    total *= sub.eval_real_depth(&args[0], depth)?;
                }
                return Ok(total);
            }
            "limit" | "lim" => {
                if args.len() < 3 {
                    return Err("limit(expr, x, a) erwartet 3 Argumente".into());
                }
                let var = extract_var_name(&args[1]).unwrap_or_else(|| "x".into());
                let target = self.eval_real_depth(&args[2], depth)?;
                return limit_numerical(&args[0], &var, target, self);
            }
            _ => {}
        }

        let mut vals = Vec::with_capacity(args.len());
        for a in args {
            vals.push(self.eval_real_depth(a, depth)?);
        }

        let need1 = |fn_name: &str| -> Result<f64, String> {
            vals.first()
                .copied()
                .ok_or_else(|| format!("'{}' benötigt 1 Argument", fn_name))
        };
        let need2 = |fn_name: &str| -> Result<(f64, f64), String> {
            if vals.len() >= 2 {
                Ok((vals[0], vals[1]))
            } else {
                Err(format!("'{}' benötigt 2 Argumente", fn_name))
            }
        };

        Ok(match lname.as_str() {
            "sin" => self.to_rad(need1("sin")?).sin(),
            "cos" => self.to_rad(need1("cos")?).cos(),
            "tan" => self.to_rad(need1("tan")?).tan(),
            "sec" => 1.0 / self.to_rad(need1("sec")?).cos(),
            "csc" => 1.0 / self.to_rad(need1("csc")?).sin(),
            "cot" => 1.0 / self.to_rad(need1("cot")?).tan(),
            "asin" | "arcsin" => self.from_rad(need1("asin")?.asin()),
            "acos" | "arccos" => self.from_rad(need1("acos")?.acos()),
            "atan" | "arctan" => self.from_rad(need1("atan")?.atan()),
            "atan2" => {
                let (y, x) = need2("atan2")?;
                self.from_rad(y.atan2(x))
            }
            "sinh" => need1("sinh")?.sinh(),
            "cosh" => need1("cosh")?.cosh(),
            "tanh" => need1("tanh")?.tanh(),
            "asinh" => need1("asinh")?.asinh(),
            "acosh" => need1("acosh")?.acosh(),
            "atanh" => need1("atanh")?.atanh(),
            "sqrt" => need1("sqrt")?.sqrt(),
            "cbrt" => need1("cbrt")?.cbrt(),
            "root" => {
                let (x, n) = need2("root")?;
                x.powf(1.0 / n)
            }
            "abs" => need1("abs")?.abs(),
            "ln" => need1("ln")?.ln(),
            "log" | "log10" => {
                if vals.len() == 2 {
                    vals[0].log(vals[1])
                } else {
                    need1("log10")?.log10()
                }
            }
            "log2" => need1("log2")?.log2(),
            "exp" => need1("exp")?.exp(),
            "floor" => need1("floor")?.floor(),
            "ceil" => need1("ceil")?.ceil(),
            "round" => need1("round")?.round(),
            "fract" => need1("fract")?.fract(),
            "sign" | "sgn" => {
                let x = need1("sgn")?;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            }
            "sinc" => {
                let x = need1("sinc")?;
                if x.abs() < 1e-9 {
                    1.0
                } else {
                    x.sin() / x
                }
            }
            "fact" => gamma_factorial(need1("fact")?),
            "gamma" => lanczos_gamma(need1("gamma")?),
            "ncr" => {
                let (n, r) = need2("nCr")?;
                binomial_coeff(n, r)
            }
            "npr" => {
                let (n, r) = need2("nPr")?;
                binomial_coeff(n, r) * gamma_factorial(r)
            }
            "gcd" | "ggt" => {
                let (a, b) = need2("gcd")?;
                gcd_u64(a.abs().round() as u64, b.abs().round() as u64) as f64
            }
            "lcm" | "kgv" => {
                let (a, b) = need2("lcm")?;
                let ua = a.abs().round() as u64;
                let ub = b.abs().round() as u64;
                if ua == 0 || ub == 0 {
                    0.0
                } else {
                    ((ua / gcd_u64(ua, ub)) * ub) as f64
                }
            }
            "mod" => {
                let (a, b) = need2("mod")?;
                a.rem_euclid(b)
            }
            "min" => vals.iter().copied().fold(f64::INFINITY, f64::min),
            "max" => vals.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            "clamp" => {
                if vals.len() < 3 {
                    return Err("clamp(x, min, max) benötigt 3 Argumente".into());
                }
                vals[0].clamp(vals[1], vals[2])
            }
            "hypot" => {
                let (a, b) = need2("hypot")?;
                a.hypot(b)
            }
            "deg" => need1("deg")?.to_degrees(),
            "rad" => need1("rad")?.to_radians(),
            "erf" => erf_approx(need1("erf")?),
            "normpdf" => {
                let x = need1("normpdf")?;
                let mu = vals.get(1).copied().unwrap_or(0.0);
                let sigma = vals.get(2).copied().unwrap_or(1.0);
                let z = (x - mu) / sigma;
                (-0.5 * z * z).exp() / (sigma * (2.0 * PI).sqrt())
            }
            "normcdf" => {
                let x = need1("normcdf")?;
                let mu = vals.get(1).copied().unwrap_or(0.0);
                let sigma = vals.get(2).copied().unwrap_or(1.0);
                0.5 * (1.0 + erf_approx((x - mu) / (sigma * std::f64::consts::SQRT_2)))
            }
            _ => return Err(format!("Unbekannte Funktion '{}'", name)),
        })
    }

    /// Evaluates Complex-capable expressions for the Scientific / CAS calculator.
    pub fn eval_complex(&self, expr: &Expr) -> Result<Complex, String> {
        match expr {
            Expr::Number(n) => Ok(Complex::real(*n)),
            Expr::Var(name) => {
                if name == "i" {
                    Ok(Complex::I)
                } else if name == "ans" {
                    Ok(self.ans)
                } else if let Some(c) = self.complex_vars.get(name) {
                    Ok(*c)
                } else if let Some(r) = self.get_real(name) {
                    Ok(Complex::real(r))
                } else {
                    Err(format!("Unbekannte Variable '{}'", name))
                }
            }
            Expr::Unary { op, expr } => {
                let v = self.eval_complex(expr)?;
                match op {
                    UnaryOp::Neg => Ok(Complex {
                        re: -v.re,
                        im: -v.im,
                    }),
                    UnaryOp::Pos => Ok(v),
                    UnaryOp::Factorial => Ok(Complex::real(gamma_factorial(v.re))),
                }
            }
            Expr::Binary { op, left, right } => {
                let l = self.eval_complex(left)?;
                let r = self.eval_complex(right)?;
                Ok(match op {
                    BinaryOp::Add => l.add(r),
                    BinaryOp::Sub => l.sub(r),
                    BinaryOp::Mul => l.mul(r),
                    BinaryOp::Div => l.div(r),
                    BinaryOp::Rem => Complex::real(l.re % r.re),
                    BinaryOp::Pow => l.pow(r),
                })
            }
            Expr::Call { name, args } => {
                let lname = name.to_ascii_lowercase();
                if matches!(lname.as_str(), "re" | "im" | "arg" | "conj" | "abs" | "sqrt" | "exp" | "ln" | "sin" | "cos") && args.len() == 1 {
                    let z = self.eval_complex(&args[0])?;
                    if !z.is_real() || matches!(lname.as_str(), "re" | "im" | "arg" | "conj" | "sqrt") {
                        return Ok(match lname.as_str() {
                            "re" => Complex::real(z.re),
                            "im" => Complex::real(z.im),
                            "arg" => Complex::real(self.from_rad(z.arg())),
                            "conj" => z.conj(),
                            "abs" => Complex::real(z.abs()),
                            "sqrt" => z.sqrt(),
                            "exp" => z.exp(),
                            "ln" => z.ln(),
                            "sin" => z.sin(),
                            "cos" => z.cos(),
                            _ => unreachable!(),
                        });
                    }
                }
                let r = self.eval_real(expr)?;
                Ok(Complex::real(r))
            }
            Expr::Tuple(items) => {
                if let Some(first) = items.first() {
                    self.eval_complex(first)
                } else {
                    Ok(Complex::ZERO)
                }
            }
        }
    }

    /// High-level interactive CAS / Scientific evaluation returning rich formatted output + exact / symbolic insights.
    pub fn execute_interactive(&mut self, input: &str) -> Result<CasOutput, String> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err("Bitte gib einen Ausdruck oder Befehl ein.".into());
        }

        let stmt = crate::ast::parse_statement(trimmed)?;

        match stmt {
            Statement::FuncDef { name, params, body } => {
                let simplified = simplify(&body);
                let display = format!("{}({}) = {}", name, params.join(", "), simplified);
                self.funcs.insert(
                    name,
                    UserFunction {
                        params,
                        body: simplified,
                    },
                );
                Ok(CasOutput {
                    primary: display,
                    secondary: Some("Funktion gespeichert".into()),
                    numeric: None,
                })
            }
            Statement::Comparison { lhs, op, rhs } => {
                // Variable assignment if LHS is a single variable name not equal to x and op is `=`
                if op == CompOp::Eq {
                    if let Expr::Var(vname) = &lhs {
                        // Check if vname does NOT appear on RHS; if not and vname != "x", treat as variable assignment!
                        let mut rhs_vars = std::collections::BTreeSet::new();
                        rhs.collect_free_vars(&mut rhs_vars);
                        if !rhs_vars.contains(vname) && vname != "x" {
                            let val = self.eval_complex(&rhs)?;
                            if val.is_real() {
                                self.set_var(vname.clone(), val.re);
                            } else {
                                self.complex_vars.insert(vname.clone(), val);
                            }
                            self.ans = val;
                            let sec = if val.is_real() {
                                format_fraction(val.re)
                            } else {
                                None
                            };
                            return Ok(CasOutput {
                                primary: format!("{} = {}", vname, val.format_pretty()),
                                secondary: sec,
                                numeric: Some(val),
                            });
                        }
                    }

                    // Otherwise solve equation lhs = rhs!
                    let diff_expr = Expr::Binary {
                        op: BinaryOp::Sub,
                        left: Box::new(lhs),
                        right: Box::new(rhs),
                    };
                    let mut vars = std::collections::BTreeSet::new();
                    diff_expr.collect_free_vars(&mut vars);
                    let solve_var = vars
                        .iter()
                        .find(|v| !self.vars.contains_key(*v))
                        .or_else(|| vars.first())
                        .cloned()
                        .unwrap_or_else(|| "x".into());

                    let roots = solve_real_roots(&diff_expr, &solve_var, -100.0, 100.0, self);
                    if roots.is_empty() {
                        return Ok(CasOutput {
                            primary: format!("Keine reelle Lösung in [-100, 100] für {}", solve_var),
                            secondary: None,
                            numeric: None,
                        });
                    }
                    let formatted: Vec<String> = roots
                        .iter()
                        .map(|r| format!("{} = {}", solve_var, format_clean_f64(*r)))
                        .collect();
                    return Ok(CasOutput {
                        primary: formatted.join("  ;  "),
                        secondary: Some(format!("{} Nullstelle(n) gefunden", roots.len())),
                        numeric: roots.first().copied().map(Complex::real),
                    });
                }

                // Inequality evaluation
                let lv = self.eval_real(&lhs)?;
                let rv = self.eval_real(&rhs)?;
                let ok = op.check(lv, rv);
                Ok(CasOutput {
                    primary: if ok { "wahr (true)" } else { "falsch (false)" }.into(),
                    secondary: Some(format!(
                        "{} {} {}",
                        format_clean_f64(lv),
                        op.as_str(),
                        format_clean_f64(rv)
                    )),
                    numeric: None,
                })
            }
            Statement::Expr(expr) => {
                // Check for symbolic CAS top-level commands first
                if let Expr::Call { name, args } = &expr {
                    let lname = name.to_ascii_lowercase();
                    match lname.as_str() {
                        "diff" | "ableitung" if args.len() <= 2 => {
                            let var = args
                                .get(1)
                                .and_then(extract_var_name)
                                .unwrap_or_else(|| "x".into());
                            let deriv = differentiate_nth(&args[0], &var, 1);
                            return Ok(CasOutput {
                                primary: format!("d/d{} = {}", var, deriv),
                                secondary: Some(format!("Symbolische Ableitung nach {}", var)),
                                numeric: None,
                            });
                        }
                        "diff" | "ableitung" if args.len() == 3 => {
                            // Could be diff(expr, x, order_or_point) — let's show symbolic nth if integer 1..=6 AND point value!
                            let var = extract_var_name(&args[1]).unwrap_or_else(|| "x".into());
                            let third = self.eval_real(&args[2])?;
                            if third.fract() == 0.0 && (1.0..=6.0).contains(&third) {
                                let n = third as usize;
                                let deriv_n = differentiate_nth(&args[0], &var, n);
                                return Ok(CasOutput {
                                    primary: format!("d^{}/d{}^{} = {}", n, var, n, deriv_n),
                                    secondary: Some(format!("{}. symbolische Ableitung", n)),
                                    numeric: None,
                                });
                            }
                        }
                        "taylor" => {
                            if args.is_empty() {
                                return Err("taylor(expr, [x], [x0], [ordnung])".into());
                            }
                            let var = args
                                .get(1)
                                .and_then(extract_var_name)
                                .unwrap_or_else(|| "x".into());
                            let x0 = args
                                .get(2)
                                .map(|a| self.eval_real(a))
                                .transpose()?
                                .unwrap_or(0.0);
                            let order = args
                                .get(3)
                                .map(|a| self.eval_real(a))
                                .transpose()?
                                .unwrap_or(5.0)
                                .clamp(1.0, 9.0) as usize;
                            let poly = taylor_series(&args[0], &var, x0, order, self)?;
                            return Ok(CasOutput {
                                primary: format!("T_{}({}) = {}", order, var, poly),
                                secondary: Some(format!(
                                    "Taylor-Polynom {}. Ordnung um {} = {}",
                                    order,
                                    var,
                                    format_clean_f64(x0)
                                )),
                                numeric: None,
                            });
                        }
                        "solve" | "loese" => {
                            if args.is_empty() {
                                return Err("solve(Gleichung, [x]) benötigt mindestens 1 Argument".into());
                            }
                            let var = args
                                .get(1)
                                .and_then(extract_var_name)
                                .unwrap_or_else(|| "x".into());
                            let roots = solve_real_roots(&args[0], &var, -200.0, 200.0, self);
                            if roots.is_empty() {
                                return Ok(CasOutput {
                                    primary: "Keine reellen Nullstellen in [-200, 200]".into(),
                                    secondary: None,
                                    numeric: None,
                                });
                            }
                            let list: Vec<String> = roots
                                .iter()
                                .map(|r| format!("{} = {}", var, format_clean_f64(*r)))
                                .collect();
                            return Ok(CasOutput {
                                primary: list.join("  ;  "),
                                secondary: Some(format!("{} Lösung(en)", roots.len())),
                                numeric: roots.first().copied().map(Complex::real),
                            });
                        }
                        "factor" => {
                            let val = self.eval_real(&args[0])?;
                            let n = val.round() as i64;
                            return Ok(CasOutput {
                                primary: prime_factorization_str(n),
                                secondary: Some(format!("Primfaktorzerlegung von {}", n)),
                                numeric: Some(Complex::real(n as f64)),
                            });
                        }
                        "frac" => {
                            let val = self.eval_real(&args[0])?;
                            let fstr = format_fraction(val)
                                .unwrap_or_else(|| format_clean_f64(val));
                            return Ok(CasOutput {
                                primary: fstr,
                                secondary: Some(format!("≈ {}", format_clean_f64(val))),
                                numeric: Some(Complex::real(val)),
                            });
                        }
                        _ => {}
                    }
                }

                // Tuple evaluation e.g. `(2 + 3, sin(pi/2))`
                if let Expr::Tuple(items) = &expr {
                    let mut parts = Vec::new();
                    for it in items {
                        parts.push(self.eval_complex(it)?.format_pretty());
                    }
                    return Ok(CasOutput {
                        primary: format!("({})", parts.join(", ")),
                        secondary: Some(format!("{}-D Vektor / Punkt", items.len())),
                        numeric: None,
                    });
                }

                // Standard numeric / complex evaluation; if unbound variables exist, simplify symbolically!
                match self.eval_complex(&expr) {
                    Ok(c) => {
                        self.ans = c;
                        let secondary = if c.is_real() {
                            format_fraction(c.re)
                        } else {
                            let r = c.abs();
                            let deg = c.arg().to_degrees();
                            Some(format!(
                                "Polar: |z| = {} , φ = {}°",
                                format_clean_f64(r),
                                format_clean_f64(deg)
                            ))
                        };
                        Ok(CasOutput {
                            primary: c.format_pretty(),
                            secondary,
                            numeric: Some(c),
                        })
                    }
                    Err(_) => {
                        let simp = simplify(&expr);
                        Ok(CasOutput {
                            primary: format!("{}", simp),
                            secondary: Some("Symbolisch vereinfacht".into()),
                            numeric: None,
                        })
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasOutput {
    pub primary: String,
    pub secondary: Option<String>,
    pub numeric: Option<Complex>,
}

fn extract_var_name(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Var(s) => Some(s.clone()),
        _ => None,
    }
}

pub fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

pub fn gamma_factorial(n: f64) -> f64 {
    if n < 0.0 && n.fract() == 0.0 {
        return f64::NAN;
    }
    if n.fract() == 0.0 && (0.0..=20.0).contains(&n) {
        let mut acc = 1u64;
        for k in 2..=(n as u64) {
            acc = acc.saturating_mul(k);
        }
        return acc as f64;
    }
    lanczos_gamma(n + 1.0)
}

pub fn lanczos_gamma(z: f64) -> f64 {
    const P: [f64; 8] = [
        676.5203681218851,
        -1259.1392167224028,
        771.3234287776531,
        -176.6150291621406,
        12.507343278686905,
        -0.13857109526572012,
        9.984369578019572e-6,
        1.5056327351493116e-7,
    ];
    if z < 0.5 {
        PI / ((PI * z).sin() * lanczos_gamma(1.0 - z))
    } else {
        let zm1 = z - 1.0;
        let mut x = 0.999_999_999_999_809_9;
        for (i, &coeff) in P.iter().enumerate() {
            x += coeff / (zm1 + (i as f64) + 1.0);
        }
        let t = zm1 + 7.5;
        (2.0 * PI).sqrt() * t.powf(zm1 + 0.5) * (-t).exp() * x
    }
}

pub fn binomial_coeff(n: f64, r: f64) -> f64 {
    if r < 0.0 || r > n {
        return 0.0;
    }
    gamma_factorial(n) / (gamma_factorial(r) * gamma_factorial(n - r))
}

pub fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let ax = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * ax);
    let y = 1.0
        - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
            + 0.254829592)
            * t
            * (-ax * ax).exp();
    sign * y
}

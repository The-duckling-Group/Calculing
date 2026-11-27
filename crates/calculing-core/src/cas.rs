use crate::ast::{BinaryOp, Expr, UnaryOp};
use crate::eval::{gamma_factorial, gcd_u64, EvalEnv};
use std::f64::consts::PI;

fn num(v: f64) -> Expr {
    Expr::Number(v)
}

fn add(a: Expr, b: Expr) -> Expr {
    Expr::Binary {
        op: BinaryOp::Add,
        left: Box::new(a),
        right: Box::new(b),
    }
}

fn sub(a: Expr, b: Expr) -> Expr {
    Expr::Binary {
        op: BinaryOp::Sub,
        left: Box::new(a),
        right: Box::new(b),
    }
}

fn mul(a: Expr, b: Expr) -> Expr {
    Expr::Binary {
        op: BinaryOp::Mul,
        left: Box::new(a),
        right: Box::new(b),
    }
}

fn div(a: Expr, b: Expr) -> Expr {
    Expr::Binary {
        op: BinaryOp::Div,
        left: Box::new(a),
        right: Box::new(b),
    }
}

fn pow(a: Expr, b: Expr) -> Expr {
    Expr::Binary {
        op: BinaryOp::Pow,
        left: Box::new(a),
        right: Box::new(b),
    }
}

fn neg(a: Expr) -> Expr {
    Expr::Unary {
        op: UnaryOp::Neg,
        expr: Box::new(a),
    }
}

fn call1(name: &str, arg: Expr) -> Expr {
    Expr::Call {
        name: name.into(),
        args: vec![arg],
    }
}

pub fn contains_var(expr: &Expr, var: &str) -> bool {
    match expr {
        Expr::Number(_) => false,
        Expr::Var(v) => v == var,
        Expr::Unary { expr, .. } => contains_var(expr, var),
        Expr::Binary { left, right, .. } | Expr::Compare { left, right, .. } => {
            contains_var(left, var) || contains_var(right, var)
        }
        Expr::Call { args, .. } | Expr::Tuple(args) => args.iter().any(|a| contains_var(a, var)),
    }
}

/// Symbolic differentiation of `expr` with respect to `var`.
pub fn differentiate(expr: &Expr, var: &str) -> Expr {
    if !contains_var(expr, var) {
        return num(0.0);
    }

    match expr {
        Expr::Number(_) | Expr::Compare { .. } => num(0.0),
        Expr::Var(v) => {
            if v == var {
                num(1.0)
            } else {
                num(0.0)
            }
        }
        Expr::Unary { op, expr: inner } => match op {
            UnaryOp::Neg => neg(differentiate(inner, var)),
            UnaryOp::Pos => differentiate(inner, var),
            UnaryOp::Factorial => num(0.0),
        },
        Expr::Binary { op, left, right } => {
            let dl = differentiate(left, var);
            let dr = differentiate(right, var);
            match op {
                BinaryOp::Add => add(dl, dr),
                BinaryOp::Sub => sub(dl, dr),
                BinaryOp::Mul => add(mul(dl, (**right).clone()), mul((**left).clone(), dr)),
                BinaryOp::Div => div(
                    sub(mul(dl, (**right).clone()), mul((**left).clone(), dr)),
                    pow((**right).clone(), num(2.0)),
                ),
                BinaryOp::Rem => dl,
                BinaryOp::Pow => {
                    let l_has = contains_var(left, var);
                    let r_has = contains_var(right, var);
                    match (l_has, r_has) {
                        (true, false) => mul(
                            mul(
                                (**right).clone(),
                                pow((**left).clone(), sub((**right).clone(), num(1.0))),
                            ),
                            dl,
                        ),
                        (false, true) => mul(mul(expr.clone(), call1("ln", (**left).clone())), dr),
                        (true, true) => mul(
                            expr.clone(),
                            add(
                                mul(dr, call1("ln", (**left).clone())),
                                div(mul((**right).clone(), dl), (**left).clone()),
                            ),
                        ),
                        (false, false) => num(0.0),
                    }
                }
            }
        }
        Expr::Call { name, args } => {
            if args.is_empty() {
                return num(0.0);
            }
            let lname = name.to_ascii_lowercase();
            if matches!(lname.as_str(), "if" | "wenn") && args.len() >= 2 {
                let mut new_args = vec![args[0].clone(), differentiate(&args[1], var)];
                if args.len() >= 3 {
                    new_args.push(differentiate(&args[2], var));
                }
                return Expr::Call {
                    name: name.clone(),
                    args: new_args,
                };
            }

            let u = &args[0];
            let du = differentiate(u, var);
            let outer = match lname.as_str() {
                "sin" => call1("cos", u.clone()),
                "cos" => neg(call1("sin", u.clone())),
                "tan" => div(num(1.0), pow(call1("cos", u.clone()), num(2.0))),
                "cot" => neg(div(num(1.0), pow(call1("sin", u.clone()), num(2.0)))),
                "sec" => mul(call1("sec", u.clone()), call1("tan", u.clone())),
                "csc" => neg(mul(call1("csc", u.clone()), call1("cot", u.clone()))),
                "asin" | "arcsin" => {
                    div(num(1.0), call1("sqrt", sub(num(1.0), pow(u.clone(), num(2.0)))))
                }
                "acos" | "arccos" => neg(div(
                    num(1.0),
                    call1("sqrt", sub(num(1.0), pow(u.clone(), num(2.0)))),
                )),
                "atan" | "arctan" => div(num(1.0), add(num(1.0), pow(u.clone(), num(2.0)))),
                "sinh" => call1("cosh", u.clone()),
                "cosh" => call1("sinh", u.clone()),
                "tanh" => div(num(1.0), pow(call1("cosh", u.clone()), num(2.0))),
                "exp" => call1("exp", u.clone()),
                "ln" => div(num(1.0), u.clone()),
                "log" | "log10" => div(num(1.0), mul(u.clone(), call1("ln", num(10.0)))),
                "log2" => div(num(1.0), mul(u.clone(), call1("ln", num(2.0)))),
                "sqrt" => div(num(1.0), mul(num(2.0), call1("sqrt", u.clone()))),
                "cbrt" => div(num(1.0), mul(num(3.0), pow(u.clone(), div(num(2.0), num(3.0))))),
                "abs" => div(u.clone(), call1("abs", u.clone())),
                _ => return num(0.0),
            };
            mul(outer, du)
        }
        Expr::Tuple(items) => {
            Expr::Tuple(items.iter().map(|it| differentiate(it, var)).collect())
        }
    }
}

pub fn differentiate_nth(expr: &Expr, var: &str, order: usize) -> Expr {
    let mut cur = simplify(expr);
    for _ in 0..order {
        cur = simplify(&differentiate(&cur, var));
    }
    cur
}

/// Symbolic indefinite integration (Stammfunktion `∫ f(x) dx`) for polynomials, powers, exponentials, trig, and linear combinations.
pub fn integrate_symbolic(expr: &Expr, var: &str) -> Option<Expr> {
    let s = simplify(expr);
    let res = integrate_sym_inner(&s, var)?;
    Some(simplify(&res))
}

fn extract_linear_ax_b(expr: &Expr, var: &str) -> Option<(f64, f64)> {
    // Checks if `expr` is `a * var + b` (with constant `a != 0`)
    if !contains_var(expr, var) {
        return None;
    }
    match expr {
        Expr::Var(v) if v == var => Some((1.0, 0.0)),
        Expr::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => {
            let (a, b) = extract_linear_ax_b(inner, var)?;
            Some((-a, -b))
        }
        Expr::Binary { op, left, right } => match op {
            BinaryOp::Mul => {
                if let Expr::Number(c) = **left {
                    let (a, b) = extract_linear_ax_b(right, var)?;
                    Some((c * a, c * b))
                } else if let Expr::Number(c) = **right {
                    let (a, b) = extract_linear_ax_b(left, var)?;
                    Some((c * a, c * b))
                } else {
                    None
                }
            }
            BinaryOp::Add => {
                if !contains_var(right, var) {
                    if let Expr::Number(b2) = **right {
                        let (a, b1) = extract_linear_ax_b(left, var)?;
                        return Some((a, b1 + b2));
                    }
                }
                if !contains_var(left, var) {
                    if let Expr::Number(b1) = **left {
                        let (a, b2) = extract_linear_ax_b(right, var)?;
                        return Some((a, b1 + b2));
                    }
                }
                None
            }
            BinaryOp::Sub => {
                if !contains_var(right, var) {
                    if let Expr::Number(b2) = **right {
                        let (a, b1) = extract_linear_ax_b(left, var)?;
                        return Some((a, b1 - b2));
                    }
                }
                None
            }
            _ => None,
        },
        _ => None,
    }
}

fn integrate_sym_inner(expr: &Expr, var: &str) -> Option<Expr> {
    if !contains_var(expr, var) {
        return Some(mul(expr.clone(), Expr::Var(var.into())));
    }

    match expr {
        Expr::Var(v) if v == var => Some(mul(num(0.5), pow(Expr::Var(var.into()), num(2.0)))),
        Expr::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => Some(neg(integrate_sym_inner(inner, var)?)),
        Expr::Binary { op, left, right } => match op {
            BinaryOp::Add => Some(add(
                integrate_sym_inner(left, var)?,
                integrate_sym_inner(right, var)?,
            )),
            BinaryOp::Sub => Some(sub(
                integrate_sym_inner(left, var)?,
                integrate_sym_inner(right, var)?,
            )),
            BinaryOp::Mul => {
                if !contains_var(left, var) {
                    Some(mul((**left).clone(), integrate_sym_inner(right, var)?))
                } else if !contains_var(right, var) {
                    Some(mul((**right).clone(), integrate_sym_inner(left, var)?))
                } else {
                    None
                }
            }
            BinaryOp::Div => {
                if !contains_var(right, var) {
                    Some(div(integrate_sym_inner(left, var)?, (**right).clone()))
                } else if !contains_var(left, var) {
                    // c / (a*x + b) -> (c/a) * ln(|a*x + b|)
                    if let Some((a, _)) = extract_linear_ax_b(right, var) {
                        return Some(mul(
                            div((**left).clone(), num(a)),
                            call1("ln", call1("abs", (**right).clone())),
                        ));
                    }
                    // c / (1 + x^2) -> c * atan(x)
                    if **right == add(num(1.0), pow(Expr::Var(var.into()), num(2.0)))
                        || **right == add(pow(Expr::Var(var.into()), num(2.0)), num(1.0))
                    {
                        return Some(mul((**left).clone(), call1("atan", Expr::Var(var.into()))));
                    }
                    None
                } else {
                    None
                }
            }
            BinaryOp::Pow => {
                // (a*x + b)^n
                if !contains_var(right, var) {
                    if let Expr::Number(n) = **right {
                        if let Some((a, _)) = extract_linear_ax_b(left, var) {
                            if (n + 1.0).abs() < 1e-12 {
                                return Some(mul(
                                    num(1.0 / a),
                                    call1("ln", call1("abs", (**left).clone())),
                                ));
                            } else {
                                return Some(div(
                                    pow((**left).clone(), num(n + 1.0)),
                                    num(a * (n + 1.0)),
                                ));
                            }
                        }
                    }
                }
                // e^(a*x + b)
                if **left == Expr::Var("e".into()) {
                    if let Some((a, _)) = extract_linear_ax_b(right, var) {
                        return Some(div(expr.clone(), num(a)));
                    }
                }
                None
            }
            BinaryOp::Rem => None,
        },
        Expr::Call { name, args } if args.len() == 1 => {
            let u = &args[0];
            let (a, _) = extract_linear_ax_b(u, var)?;
            let inv_a = num(1.0 / a);
            match name.to_ascii_lowercase().as_str() {
                "sin" => Some(neg(mul(inv_a, call1("cos", u.clone())))),
                "cos" => Some(mul(inv_a, call1("sin", u.clone()))),
                "exp" => Some(mul(inv_a, call1("exp", u.clone()))),
                "sinh" => Some(mul(inv_a, call1("cosh", u.clone()))),
                "cosh" => Some(mul(inv_a, call1("sinh", u.clone()))),
                "sqrt" => Some(mul(
                    num(2.0 / (3.0 * a)),
                    pow(u.clone(), num(1.5)),
                )),
                "ln" if (a - 1.0).abs() < 1e-12 && *u == Expr::Var(var.into()) => {
                    Some(sub(mul(u.clone(), call1("ln", u.clone())), u.clone()))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn simplify(expr: &Expr) -> Expr {
    let mut cur = expr.clone();
    for _ in 0..5 {
        let next = simplify_once(&cur);
        if next == cur {
            break;
        }
        cur = next;
    }
    cur
}

fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Number(n) if n.abs() < 1e-14)
}

fn is_one(e: &Expr) -> bool {
    matches!(e, Expr::Number(n) if (*n - 1.0).abs() < 1e-14)
}

fn is_minus_one(e: &Expr) -> bool {
    matches!(e, Expr::Number(n) if (*n + 1.0).abs() < 1e-14)
}

fn simplify_once(expr: &Expr) -> Expr {
    match expr {
        Expr::Number(n) => {
            if n.abs() < 1e-14 {
                Expr::Number(0.0)
            } else {
                Expr::Number(*n)
            }
        }
        Expr::Var(v) => Expr::Var(v.clone()),
        Expr::Compare { op, left, right } => Expr::Compare {
            op: *op,
            left: Box::new(simplify_once(left)),
            right: Box::new(simplify_once(right)),
        },
        Expr::Unary { op, expr: inner } => {
            let s = simplify_once(inner);
            match op {
                UnaryOp::Pos => s,
                UnaryOp::Neg => match s {
                    Expr::Number(n) => Expr::Number(-n),
                    Expr::Unary {
                        op: UnaryOp::Neg,
                        expr: inner2,
                    } => *inner2,
                    _ => Expr::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(s),
                    },
                },
                UnaryOp::Factorial => {
                    if let Expr::Number(n) = s {
                        Expr::Number(gamma_factorial(n))
                    } else {
                        Expr::Unary {
                            op: UnaryOp::Factorial,
                            expr: Box::new(s),
                        }
                    }
                }
            }
        }
        Expr::Binary { op, left, right } => {
            let l = simplify_once(left);
            let r = simplify_once(right);

            if let (Expr::Number(a), Expr::Number(b)) = (&l, &r) {
                let folded = match op {
                    BinaryOp::Add => Some(a + b),
                    BinaryOp::Sub => Some(a - b),
                    BinaryOp::Mul => Some(a * b),
                    BinaryOp::Div => {
                        if b.abs() > 1e-14 && ((a / b) * 1e8).fract().abs() < 1e-9 {
                            Some(a / b)
                        } else {
                            None
                        }
                    }
                    BinaryOp::Rem => Some(a % b),
                    BinaryOp::Pow => {
                        let p = a.powf(*b);
                        if p.is_finite() && (p.fract().abs() < 1e-11 || b.fract() != 0.0) {
                            Some(p)
                        } else {
                            None
                        }
                    }
                };
                if let Some(val) = folded {
                    return Expr::Number(if val.abs() < 1e-14 { 0.0 } else { val });
                }
            }

            match op {
                BinaryOp::Add => {
                    if is_zero(&l) {
                        return r;
                    }
                    if is_zero(&r) {
                        return l;
                    }
                    if l == r {
                        return mul(num(2.0), l);
                    }
                    if let Expr::Unary {
                        op: UnaryOp::Neg,
                        expr: r_inner,
                    } = r
                    {
                        return sub(l, *r_inner);
                    }
                    if let Expr::Number(b) = r {
                        if b < 0.0 {
                            return sub(l, num(-b));
                        }
                    }
                    add(l, r)
                }
                BinaryOp::Sub => {
                    if is_zero(&r) {
                        return l;
                    }
                    if is_zero(&l) {
                        return neg(r);
                    }
                    if l == r {
                        return num(0.0);
                    }
                    if let Expr::Number(b) = r {
                        if b < 0.0 {
                            return add(l, num(-b));
                        }
                    }
                    sub(l, r)
                }
                BinaryOp::Mul => {
                    if is_zero(&l) || is_zero(&r) {
                        return num(0.0);
                    }
                    if is_one(&l) {
                        return r;
                    }
                    if is_one(&r) {
                        return l;
                    }
                    if is_minus_one(&l) {
                        return neg(r);
                    }
                    if is_minus_one(&r) {
                        return neg(l);
                    }
                    if let (other, Expr::Number(c)) = (&l, &r) {
                        if !matches!(other, Expr::Number(_)) {
                            return mul(num(*c), other.clone());
                        }
                    }
                    if let (
                        Expr::Number(a),
                        Expr::Binary {
                            op: BinaryOp::Mul,
                            left: bl,
                            right: br,
                        },
                    ) = (&l, &r)
                    {
                        if let Expr::Number(b) = **bl {
                            return mul(num(a * b), (**br).clone());
                        }
                    }
                    if l == r {
                        return pow(l, num(2.0));
                    }
                    mul(l, r)
                }
                BinaryOp::Div => {
                    if is_zero(&l) && !is_zero(&r) {
                        return num(0.0);
                    }
                    if is_one(&r) {
                        return l;
                    }
                    if l == r {
                        return num(1.0);
                    }
                    div(l, r)
                }
                BinaryOp::Pow => {
                    if is_zero(&r) {
                        return num(1.0);
                    }
                    if is_one(&r) {
                        return l;
                    }
                    if is_zero(&l) {
                        return num(0.0);
                    }
                    if is_one(&l) {
                        return num(1.0);
                    }
                    if let Expr::Binary {
                        op: BinaryOp::Pow,
                        left: base,
                        right: exp1,
                    } = l
                    {
                        return pow(*base, mul(*exp1, r));
                    }
                    pow(l, r)
                }
                BinaryOp::Rem => Expr::Binary {
                    op: BinaryOp::Rem,
                    left: Box::new(l),
                    right: Box::new(r),
                },
            }
        }
        Expr::Call { name, args } => {
            let s_args: Vec<Expr> = args.iter().map(simplify_once).collect();
            if s_args.len() == 1 {
                if name == "ln" && s_args[0] == Expr::Var("e".into()) {
                    return num(1.0);
                }
                if name == "ln" && is_one(&s_args[0]) {
                    return num(0.0);
                }
                if name == "exp" && is_zero(&s_args[0]) {
                    return num(1.0);
                }
            }
            Expr::Call {
                name: name.clone(),
                args: s_args,
            }
        }
        Expr::Tuple(items) => Expr::Tuple(items.iter().map(simplify_once).collect()),
    }
}

pub fn taylor_series(
    expr: &Expr,
    var: &str,
    x0: f64,
    order: usize,
    env: &EvalEnv,
) -> Result<Expr, String> {
    let mut sub_env = env.clone();
    sub_env.set_var(var, x0);

    let mut cur_deriv = simplify(expr);
    let mut total = num(0.0);

    for k in 0..=order {
        let deriv_val = sub_env.eval_real(&cur_deriv)?;
        if deriv_val.is_finite() && deriv_val.abs() > 1e-12 {
            let coeff = deriv_val / gamma_factorial(k as f64);
            let dx = if x0.abs() < 1e-13 {
                Expr::Var(var.into())
            } else {
                sub(Expr::Var(var.into()), num(x0))
            };
            let term = match k {
                0 => num(coeff),
                1 => mul(num(coeff), dx),
                _ => mul(num(coeff), pow(dx, num(k as f64))),
            };
            total = add(total, term);
        }
        if k < order {
            cur_deriv = simplify(&differentiate(&cur_deriv, var));
        }
    }

    Ok(simplify(&total))
}

pub fn integrate_simpson(
    expr: &Expr,
    var: &str,
    a: f64,
    b: f64,
    env: &EvalEnv,
) -> Result<f64, String> {
    if (b - a).abs() < 1e-15 {
        return Ok(0.0);
    }
    let sign = if b >= a { 1.0 } else { -1.0 };
    let (lo, hi) = if b >= a { (a, b) } else { (b, a) };

    let mut sub = env.clone();
    let eval_at = |x: f64, e: &mut EvalEnv| -> f64 {
        e.set_var(var, x);
        e.eval_real(expr).unwrap_or(f64::NAN)
    };

    let panels = 16;
    let h = (hi - lo) / (panels as f64);
    let mut sum = 0.0;
    for i in 0..panels {
        let p_a = lo + (i as f64) * h;
        let p_b = p_a + h;
        let fa = eval_at(p_a + 1e-13 * h, &mut sub);
        let fb = eval_at(p_b - 1e-13 * h, &mut sub);
        let fm = eval_at(0.5 * (p_a + p_b), &mut sub);
        let whole = (p_b - p_a) / 6.0 * (fa + 4.0 * fm + fb);
        sum += adaptive_simpson_rec(
            expr,
            var,
            &mut sub,
            p_a + 1e-13 * h,
            p_b - 1e-13 * h,
            1e-10,
            whole,
            fa,
            fb,
            fm,
            14,
        );
    }
    Ok(sign * sum)
}

#[allow(clippy::too_many_arguments)]
fn adaptive_simpson_rec(
    expr: &Expr,
    var: &str,
    env: &mut EvalEnv,
    a: f64,
    b: f64,
    eps: f64,
    whole: f64,
    fa: f64,
    fb: f64,
    fm: f64,
    depth: usize,
) -> f64 {
    let m = 0.5 * (a + b);
    let h = 0.5 * (b - a);
    let lm = 0.5 * (a + m);
    let rm = 0.5 * (m + b);

    env.set_var(var, lm);
    let flm = env.eval_real(expr).unwrap_or(0.0);
    env.set_var(var, rm);
    let frm = env.eval_real(expr).unwrap_or(0.0);

    let left = (h / 6.0) * (fa + 4.0 * flm + fm);
    let right = (h / 6.0) * (fm + 4.0 * frm + fb);
    let delta = left + right - whole;

    if !delta.is_finite() {
        return 0.0;
    }
    if depth == 0 || delta.abs() <= 15.0 * eps {
        left + right + delta / 15.0
    } else {
        adaptive_simpson_rec(expr, var, env, a, m, eps * 0.5, left, fa, fm, flm, depth - 1)
            + adaptive_simpson_rec(expr, var, env, m, b, eps * 0.5, right, fm, fb, frm, depth - 1)
    }
}

pub fn limit_numerical(
    expr: &Expr,
    var: &str,
    target: f64,
    env: &EvalEnv,
) -> Result<f64, String> {
    let mut sub = env.clone();
    if target.is_infinite() {
        let sign = if target.is_sign_positive() { 1.0 } else { -1.0 };
        let mut last = f64::NAN;
        for exp in [2.0, 4.0, 6.0, 8.0] {
            sub.set_var(var, sign * 10.0_f64.powf(exp));
            if let Ok(v) = sub.eval_real(expr) {
                last = v;
            }
        }
        return Ok(last);
    }

    let steps = [1e-3, 1e-5, 1e-7, 1e-9];
    let mut left_vals = Vec::new();
    let mut right_vals = Vec::new();
    for &h in &steps {
        sub.set_var(var, target - h);
        if let Ok(v) = sub.eval_real(expr) {
            if v.is_finite() {
                left_vals.push(v);
            }
        }
        sub.set_var(var, target + h);
        if let Ok(v) = sub.eval_real(expr) {
            if v.is_finite() {
                right_vals.push(v);
            }
        }
    }

    match (left_vals.last(), right_vals.last()) {
        (Some(&l), Some(&r)) => {
            if (l - r).abs() <= 1e-4 * (1.0 + l.abs().max(r.abs())) {
                Ok(0.5 * (l + r))
            } else {
                Err(format!(
                    "Linksseitiger ({:.4}) ≠ rechtsseitiger ({:.4}) Grenzwert",
                    l, r
                ))
            }
        }
        (Some(&l), None) => Ok(l),
        (None, Some(&r)) => Ok(r),
        (None, None) => Err("Grenzwert existiert nicht oder divergiert".into()),
    }
}

pub fn solve_real_roots(
    expr: &Expr,
    var: &str,
    min: f64,
    max: f64,
    env: &EvalEnv,
) -> Vec<f64> {
    let mut sub = env.clone();
    let samples = 1200usize;
    let dx = (max - min) / (samples as f64);
    let mut roots: Vec<f64> = Vec::new();

    let mut push_unique = |r: f64| {
        if !r.is_finite() || r < min - 1e-9 || r > max + 1e-9 {
            return;
        }
        let clean = if r.abs() < 1e-11 { 0.0 } else { r };
        if !roots.iter().any(|existing| (existing - clean).abs() < 1e-5) {
            roots.push(clean);
        }
    };

    let mut prev_x = min;
    sub.set_var(var, prev_x);
    let mut prev_y = sub.eval_real(expr).unwrap_or(f64::NAN);
    let mut prev_prev_y = f64::NAN;

    for i in 1..=samples {
        let x = min + (i as f64) * dx;
        sub.set_var(var, x);
        let y = sub.eval_real(expr).unwrap_or(f64::NAN);

        if prev_y.is_finite() && prev_y.abs() < 1e-12 {
            push_unique(prev_x);
        } else if prev_y.is_finite() && y.is_finite() && prev_y * y < 0.0 {
            if let Some(r) = bisect_root(expr, var, prev_x, x, prev_y, y, &mut sub) {
                sub.set_var(var, r);
                if let Ok(vr) = sub.eval_real(expr) {
                    if vr.abs() < 1e-3 {
                        push_unique(r);
                    }
                }
            }
        } else if prev_prev_y.is_finite() && prev_y.is_finite() && y.is_finite() {
            let a0 = prev_prev_y.abs();
            let a1 = prev_y.abs();
            let a2 = y.abs();
            if a1 <= a0 && a1 <= a2 && a1 < dx * dx * 4.0 + 1e-4 {
                let r = golden_min_abs(expr, var, prev_x - dx, x, &mut sub);
                sub.set_var(var, r);
                if let Ok(vr) = sub.eval_real(expr) {
                    if vr.abs() < 1e-6 {
                        push_unique(r);
                    }
                }
            }
        }

        prev_prev_y = prev_y;
        prev_x = x;
        prev_y = y;
    }

    if prev_y.is_finite() && prev_y.abs() < 1e-12 {
        push_unique(prev_x);
    }

    roots.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    roots
}

fn bisect_root(
    expr: &Expr,
    var: &str,
    mut a: f64,
    mut b: f64,
    mut fa: f64,
    _fb: f64,
    env: &mut EvalEnv,
) -> Option<f64> {
    for _ in 0..56 {
        let m = 0.5 * (a + b);
        env.set_var(var, m);
        let fm = env.eval_real(expr).ok()?;
        if !fm.is_finite() {
            return None;
        }
        if fm.abs() < 1e-13 || (b - a).abs() < 1e-13 {
            return Some(m);
        }
        if fa * fm <= 0.0 {
            b = m;
        } else {
            a = m;
            fa = fm;
        }
    }
    Some(0.5 * (a + b))
}

fn golden_min_abs(expr: &Expr, var: &str, mut a: f64, mut b: f64, env: &mut EvalEnv) -> f64 {
    let invphi = (5.0_f64.sqrt() - 1.0) * 0.5;
    let mut c = b - invphi * (b - a);
    let mut d = a + invphi * (b - a);
    for _ in 0..48 {
        env.set_var(var, c);
        let fc = env.eval_real(expr).map(|v| v.abs()).unwrap_or(f64::INFINITY);
        env.set_var(var, d);
        let fd = env.eval_real(expr).map(|v| v.abs()).unwrap_or(f64::INFINITY);
        if fc < fd {
            b = d;
        } else {
            a = c;
        }
        c = b - invphi * (b - a);
        d = a + invphi * (b - a);
    }
    0.5 * (a + b)
}

/// Converts a floating-point number into an exact fraction, exact surd (`p·√d / q`), or exact π-multiple!
pub fn format_fraction(val: f64) -> Option<String> {
    if !val.is_finite() || val.abs() > 1e8 || (val - val.round()).abs() < 1e-11 {
        return None;
    }

    // 1. Direct rational p/q
    if let Some((p, q)) = approximate_rational(val, 10_000, 1e-9) {
        if q > 1 {
            return Some(format!("= {} / {}", p, q));
        }
    }

    // 2. Common square root surds: (p/q) * √d for d ∈ {2, 3, 5, 6, 7, 10}
    for d in [2i64, 3, 5, 6, 7, 10] {
        let rt = (d as f64).sqrt();
        let ratio = val / rt;
        if let Some((p, q)) = approximate_rational(ratio, 64, 1e-9) {
            if p != 0 {
                let coeff = match p {
                    1 => format!("√{}", d),
                    -1 => format!("-√{}", d),
                    k => format!("{}·√{}", k, d),
                };
                if q == 1 {
                    return Some(format!("= {}", coeff));
                } else {
                    return Some(format!("= {} / {}", coeff, q));
                }
            }
        }
    }

    // 3. Rational multiple of π: (p/q) * π
    let over_pi = val / PI;
    if over_pi.abs() > 1e-6 {
        if (over_pi - over_pi.round()).abs() < 1e-9 {
            let k = over_pi.round() as i64;
            if k == 1 {
                return Some("= π".into());
            } else if k == -1 {
                return Some("= -π".into());
            } else if k != 0 {
                return Some(format!("= {}π", k));
            }
        }
        if let Some((p, q)) = approximate_rational(over_pi, 360, 1e-9) {
            if q > 1 {
                let num_s = if p == 1 {
                    "π".into()
                } else if p == -1 {
                    "-π".into()
                } else {
                    format!("{}π", p)
                };
                return Some(format!("= {} / {}", num_s, q));
            }
        }
    }

    None
}

pub fn approximate_rational(x: f64, max_denom: i64, tol: f64) -> Option<(i64, i64)> {
    let sign = if x < 0.0 { -1 } else { 1 };
    let ax = x.abs();
    let mut h1: i64 = 1;
    let mut h2: i64 = 0;
    let mut k1: i64 = 0;
    let mut k2: i64 = 1;
    let mut b = ax;

    for _ in 0..24 {
        let a = b.floor();
        if a > 1e12 {
            break;
        }
        let ai = a as i64;
        let h = ai.checked_mul(h1)?.checked_add(h2)?;
        let k = ai.checked_mul(k1)?.checked_add(k2)?;
        if k > max_denom {
            break;
        }
        h2 = h1;
        h1 = h;
        k2 = k1;
        k1 = k;

        let approx = (h1 as f64) / (k1 as f64);
        if (ax - approx).abs() <= tol {
            let g = gcd_u64(h1.unsigned_abs(), k1.unsigned_abs()) as i64;
            return Some((sign * (h1 / g), k1 / g));
        }
        let rem = b - a;
        if rem.abs() < 1e-12 {
            break;
        }
        b = 1.0 / rem;
    }
    None
}

pub fn prime_factorization_str(n: i64) -> String {
    if n == 0 {
        return "0".into();
    }
    if n == 1 || n == -1 {
        return format!("{}", n);
    }
    let mut rem = n.unsigned_abs();
    let mut factors: Vec<(u64, u32)> = Vec::new();

    let mut d = 2u64;
    while d * d <= rem {
        if rem % d == 0 {
            let mut count = 0;
            while rem % d == 0 {
                rem /= d;
                count += 1;
            }
            factors.push((d, count));
        }
        d = if d == 2 { 3 } else { d + 2 };
    }
    if rem > 1 {
        factors.push((rem, 1));
    }

    let prefix = if n < 0 { "-1 · " } else { "" };
    let parts: Vec<String> = factors
        .into_iter()
        .map(|(p, exp)| {
            if exp == 1 {
                format!("{}", p)
            } else {
                format!("{}{}", p, to_superscript(exp))
            }
        })
        .collect();
    format!("{}{}", prefix, parts.join(" · "))
}

fn to_superscript(mut exp: u32) -> String {
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    if exp == 0 {
        return "⁰".into();
    }
    let mut chars = Vec::new();
    while exp > 0 {
        chars.push(SUP[(exp % 10) as usize]);
        exp /= 10;
    }
    chars.reverse();
    chars.into_iter().collect()
}

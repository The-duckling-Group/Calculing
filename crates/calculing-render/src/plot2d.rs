use crate::camera2d::Camera2D;
use calculing_core::ast::{format_clean_f64, parse_statement, BinaryOp, CompOp, Expr, Statement};
use calculing_core::cas::{
    differentiate_nth, integrate_simpson, integrate_symbolic, solve_real_roots, taylor_series,
};
use calculing_core::eval::{EvalEnv, UserFunction};
use egui::{Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineStyle2D {
    Solid,
    Dashed,
    Dotted,
}

impl LineStyle2D {
    pub const ALL: [LineStyle2D; 3] = [Self::Solid, Self::Dashed, Self::Dotted];

    pub fn label_de(self) -> &'static str {
        match self {
            Self::Solid => "Durchgezogen",
            Self::Dashed => "Gestrichelt",
            Self::Dotted => "Gepunktet",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialPointKind {
    Root,
    YIntercept,
    Extremum,
    Inflection,
    Intersection,
}

impl SpecialPointKind {
    pub fn label_de(self) -> &'static str {
        match self {
            Self::Root => "Nullstelle",
            Self::YIntercept => "y-Achsenschnittpunkt",
            Self::Extremum => "Extrempunkt",
            Self::Inflection => "Wendepunkt",
            Self::Intersection => "Schnittpunkt",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpecialPoint {
    pub x: f64,
    pub y: f64,
    pub kind: SpecialPointKind,
    pub color: Color32,
}

#[derive(Debug, Clone)]
pub enum ClassifiedPlot2D {
    Empty,
    SliderDef {
        name: String,
        val: f64,
    },
    ExplicitY {
        func_name: Option<String>,
        expr: Expr,
        derived_note: Option<String>,
    },
    ExplicitX {
        expr: Expr,
    },
    PolarR {
        expr: Expr,
    },
    Parametric {
        x_expr: Expr,
        y_expr: Expr,
    },
    PointOrVec {
        name: Option<String>,
        x: f64,
        y: f64,
        as_vector: bool,
    },
    Implicit {
        diff_expr: Expr,
        op: CompOp,
    },
    DefiniteIntegral {
        expr: Expr,
        a: f64,
        b: f64,
        area: f64,
    },
    PointList {
        summary: String,
        points: Vec<(String, f64, f64)>,
    },
    ScalarResult {
        text: String,
    },
    Error(String),
}

pub fn classify_and_register_2d(
    raw: &str,
    env: &mut EvalEnv,
    as_vector_hint: bool,
    x_bounds: (f64, f64),
) -> ClassifiedPlot2D {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ClassifiedPlot2D::Empty;
    }

    let stmt = match parse_statement(trimmed) {
        Ok(s) => s,
        Err(e) => return ClassifiedPlot2D::Error(e),
    };

    match stmt {
        Statement::FuncDef { name, params, body } => {
            // Check if RHS is a GeoGebra command like `g(x) = Ableitung(f)`
            let resolved_body = expand_geogebra_expr_2d(&body, env);
            env.funcs.insert(
                name.clone(),
                UserFunction {
                    params: params.clone(),
                    body: resolved_body.clone(),
                },
            );
            if params.len() == 1 && params[0] == "x" {
                ClassifiedPlot2D::ExplicitY {
                    func_name: Some(name),
                    expr: resolved_body,
                    derived_note: None,
                }
            } else {
                ClassifiedPlot2D::Empty
            }
        }
        Statement::Comparison { lhs, op, rhs } => {
            let mut l_vars = BTreeSet::new();
            let mut r_vars = BTreeSet::new();
            lhs.collect_free_vars(&mut l_vars);
            rhs.collect_free_vars(&mut r_vars);

            if op == CompOp::Eq {
                if lhs == Expr::Var("y".into()) && !r_vars.contains("y") {
                    let expanded = expand_geogebra_expr_2d(&rhs, env);
                    return ClassifiedPlot2D::ExplicitY {
                        func_name: None,
                        expr: expanded,
                        derived_note: None,
                    };
                }
                if lhs == Expr::Var("x".into()) && !r_vars.contains("x") {
                    return ClassifiedPlot2D::ExplicitX { expr: rhs };
                }
                if lhs == Expr::Var("r".into()) && !r_vars.contains("r") && !r_vars.contains("x") {
                    return ClassifiedPlot2D::PolarR { expr: rhs };
                }
                // Named Point or Vector: `A = (2, 3)` or `u = (3, -1)`
                if let (Expr::Var(pname), Expr::Tuple(items)) = (&lhs, &rhs) {
                    if items.len() == 2 {
                        if let (Ok(px), Ok(py)) =
                            (env.eval_real(&items[0]), env.eval_real(&items[1]))
                        {
                            env.points.insert(pname.clone(), vec![px, py]);
                            let is_vec_default = pname
                                .chars()
                                .next()
                                .map(|c| c.is_lowercase())
                                .unwrap_or(false)
                                || as_vector_hint;
                            return ClassifiedPlot2D::PointOrVec {
                                name: Some(pname.clone()),
                                x: px,
                                y: py,
                                as_vector: is_vec_default,
                            };
                        }
                    }
                }
                // Parameter definition: `a = 2.5`
                if let Expr::Var(vname) = &lhs {
                    if vname != "x"
                        && vname != "y"
                        && vname != "r"
                        && !r_vars.contains("x")
                        && !r_vars.contains("y")
                        && !r_vars.contains("t")
                        && !r_vars.contains("theta")
                    {
                        if let Ok(val) = env.eval_real(&rhs) {
                            env.set_var(vname.clone(), val);
                            return ClassifiedPlot2D::SliderDef {
                                name: vname.clone(),
                                val,
                            };
                        }
                    }
                }
            }

            let diff_expr = Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(lhs),
                right: Box::new(rhs),
            };
            ClassifiedPlot2D::Implicit { diff_expr, op }
        }
        Statement::Expr(expr) => {
            // Check GeoGebra 2D Commands first!
            if let Some(cmd_plot) = try_classify_geogebra_command_2d(&expr, env, x_bounds) {
                return cmd_plot;
            }

            if let Expr::Tuple(items) = &expr {
                if items.len() == 2 {
                    let mut vars = BTreeSet::new();
                    expr.collect_free_vars(&mut vars);
                    if vars.contains("t") {
                        return ClassifiedPlot2D::Parametric {
                            x_expr: items[0].clone(),
                            y_expr: items[1].clone(),
                        };
                    }
                    if let (Ok(px), Ok(py)) =
                        (env.eval_real(&items[0]), env.eval_real(&items[1]))
                    {
                        return ClassifiedPlot2D::PointOrVec {
                            name: None,
                            x: px,
                            y: py,
                            as_vector: as_vector_hint,
                        };
                    }
                }
            }

            let mut vars = BTreeSet::new();
            expr.collect_free_vars(&mut vars);
            if vars.contains("theta") && !vars.contains("x") {
                return ClassifiedPlot2D::PolarR { expr };
            }
            if vars.contains("y") && !vars.contains("x") {
                return ClassifiedPlot2D::ExplicitX { expr };
            }
            // Pure constant calculation inside Algebra row (e.g. `2 + 3 * sin(pi/4)`) -> show numeric value AND horizontal line or scalar readout!
            if !vars.contains("x") && !vars.contains("y") && !vars.contains("t") {
                if let Ok(val) = env.eval_real(&expr) {
                    if val.is_finite() {
                        return ClassifiedPlot2D::ScalarResult {
                            text: format!("= {}", format_clean_f64(val)),
                        };
                    }
                }
            }

            ClassifiedPlot2D::ExplicitY {
                func_name: None,
                expr,
                derived_note: None,
            }
        }
    }
}

fn expand_geogebra_expr_2d(expr: &Expr, env: &EvalEnv) -> Expr {
    if let Expr::Call { name, args } = expr {
        let lname = name.to_ascii_lowercase();
        match lname.as_str() {
            "ableitung" | "derivative" | "diff" if !args.is_empty() && args.len() <= 2 => {
                let target = env.resolve_func_expr(&args[0]);
                let order = if args.len() == 2 {
                    env.eval_real(&args[1]).ok().map(|v| v.round() as usize).unwrap_or(1)
                } else {
                    1
                };
                return differentiate_nth(&target, "x", order.clamp(1, 6));
            }
            "stammfunktion" if !args.is_empty() => {
                let target = env.resolve_func_expr(&args[0]);
                if let Some(anti) = integrate_symbolic(&target, "x") {
                    return anti;
                }
            }
            _ => {}
        }
    }
    expr.clone()
}

fn try_classify_geogebra_command_2d(
    expr: &Expr,
    env: &EvalEnv,
    x_bounds: (f64, f64),
) -> Option<ClassifiedPlot2D> {
    let Expr::Call { name, args } = expr else {
        return None;
    };
    let lname = name.to_ascii_lowercase();
    let (xmin, xmax) = (x_bounds.0.min(-20.0), x_bounds.1.max(20.0));

    match lname.as_str() {
        "ableitung" | "derivative" | "diff" if !args.is_empty() && args.len() <= 2 => {
            let target = env.resolve_func_expr(&args[0]);
            let order = if args.len() == 2 {
                if let Expr::Var(_) = &args[1] {
                    1
                } else {
                    env.eval_real(&args[1]).ok().map(|v| v.round() as usize).unwrap_or(1)
                }
            } else {
                1
            };
            let d = differentiate_nth(&target, "x", order.clamp(1, 6));
            let note = format!("f'(x) = {}", d);
            Some(ClassifiedPlot2D::ExplicitY {
                func_name: None,
                expr: d,
                derived_note: Some(note),
            })
        }
        "stammfunktion" if !args.is_empty() => {
            let target = env.resolve_func_expr(&args[0]);
            if let Some(anti) = integrate_symbolic(&target, "x") {
                let note = format!("F(x) = {}", anti);
                Some(ClassifiedPlot2D::ExplicitY {
                    func_name: None,
                    expr: anti,
                    derived_note: Some(note),
                })
            } else {
                None
            }
        }
        "integral" | "integrate" => {
            if args.is_empty() {
                return None;
            }
            let target = env.resolve_func_expr(&args[0]);
            if args.len() == 1 {
                if let Some(anti) = integrate_symbolic(&target, "x") {
                    let note = format!("F(x) = {}", anti);
                    return Some(ClassifiedPlot2D::ExplicitY {
                        func_name: None,
                        expr: anti,
                        derived_note: Some(note),
                    });
                }
            } else if args.len() == 3 {
                let a = env.eval_real(&args[1]).ok()?;
                let b = env.eval_real(&args[2]).ok()?;
                let area = integrate_simpson(&target, "x", a, b, env).ok()?;
                return Some(ClassifiedPlot2D::DefiniteIntegral {
                    expr: target,
                    a,
                    b,
                    area,
                });
            } else if args.len() >= 4 {
                let a = env.eval_real(&args[2]).ok()?;
                let b = env.eval_real(&args[3]).ok()?;
                let area = integrate_simpson(&target, "x", a, b, env).ok()?;
                return Some(ClassifiedPlot2D::DefiniteIntegral {
                    expr: target,
                    a,
                    b,
                    area,
                });
            }
            None
        }
        "tangente" | "tangent" if args.len() == 2 => {
            // Supports both `Tangente(x0, f)` and `Tangente(f, x0)`!
            let (x0, target) = if let Ok(v) = env.eval_real(&args[0]) {
                (v, env.resolve_func_expr(&args[1]))
            } else {
                let v = env.eval_real(&args[1]).ok()?;
                (v, env.resolve_func_expr(&args[0]))
            };
            let d1 = differentiate_nth(&target, "x", 1);
            let mut sub = env.clone();
            sub.set_var("x", x0);
            let y0 = sub.eval_real(&target).ok()?;
            let m = sub.eval_real(&d1).ok()?;
            let b = y0 - m * x0;
            let sign = if b >= 0.0 { "+" } else { "−" };
            let note = format!(
                "y = {}·x {} {}",
                format_clean_f64(m),
                sign,
                format_clean_f64(b.abs())
            );
            let line_expr = Expr::Binary {
                op: BinaryOp::Add,
                left: Box::new(Expr::Binary {
                    op: BinaryOp::Mul,
                    left: Box::new(Expr::Number(m)),
                    right: Box::new(Expr::Var("x".into())),
                }),
                right: Box::new(Expr::Number(b)),
            };
            Some(ClassifiedPlot2D::ExplicitY {
                func_name: None,
                expr: line_expr,
                derived_note: Some(note),
            })
        }
        "taylorpolynom" | "taylor" if !args.is_empty() => {
            let target = env.resolve_func_expr(&args[0]);
            let (x0, deg) = if args.len() == 3 {
                (
                    env.eval_real(&args[1]).unwrap_or(0.0),
                    env.eval_real(&args[2]).unwrap_or(5.0).clamp(1.0, 9.0) as usize,
                )
            } else {
                (
                    args.get(2).and_then(|a| env.eval_real(a).ok()).unwrap_or(0.0),
                    args.get(3).and_then(|a| env.eval_real(a).ok()).unwrap_or(5.0).clamp(1.0, 9.0)
                        as usize,
                )
            };
            let poly = taylor_series(&target, "x", x0, deg, env).ok()?;
            let note = format!("T_{}(x) = {}", deg, poly);
            Some(ClassifiedPlot2D::ExplicitY {
                func_name: None,
                expr: poly,
                derived_note: Some(note),
            })
        }
        "nullstelle" | "roots" if !args.is_empty() => {
            let target = env.resolve_func_expr(&args[0]);
            let rs = solve_real_roots(&target, "x", xmin, xmax, env);
            let pts: Vec<(String, f64, f64)> = rs
                .iter()
                .enumerate()
                .map(|(k, &rx)| (format!("N{}", k + 1), rx, 0.0))
                .collect();
            let summary = if pts.is_empty() {
                "Keine Nullstellen im Bereich".into()
            } else {
                pts.iter()
                    .map(|(n, x, _)| format!("{}({}, 0)", n, format_clean_f64(*x)))
                    .collect::<Vec<_>>()
                    .join(" , ")
            };
            Some(ClassifiedPlot2D::PointList {
                summary,
                points: pts,
            })
        }
        "extremum" if !args.is_empty() => {
            let target = env.resolve_func_expr(&args[0]);
            let d1 = differentiate_nth(&target, "x", 1);
            let d2 = differentiate_nth(&target, "x", 2);
            let crit = solve_real_roots(&d1, "x", xmin, xmax, env);
            let mut sub = env.clone();
            let mut pts = Vec::new();
            for cx in crit {
                sub.set_var("x", cx);
                let y = sub.eval_real(&target).unwrap_or(f64::NAN);
                let c2 = sub.eval_real(&d2).unwrap_or(0.0);
                if y.is_finite() && c2.abs() > 1e-6 {
                    let prefix = if c2 < 0.0 { "HP" } else { "TP" };
                    pts.push((format!("{}{}", prefix, pts.len() + 1), cx, y));
                }
            }
            let summary = if pts.is_empty() {
                "Keine Extrema im Bereich".into()
            } else {
                pts.iter()
                    .map(|(n, x, y)| {
                        format!("{}({}, {})", n, format_clean_f64(*x), format_clean_f64(*y))
                    })
                    .collect::<Vec<_>>()
                    .join(" , ")
            };
            Some(ClassifiedPlot2D::PointList {
                summary,
                points: pts,
            })
        }
        "wendepunkt" | "inflectionpoint" if !args.is_empty() => {
            let target = env.resolve_func_expr(&args[0]);
            let d2 = differentiate_nth(&target, "x", 2);
            let d3 = differentiate_nth(&target, "x", 3);
            let cand = solve_real_roots(&d2, "x", xmin, xmax, env);
            let mut sub = env.clone();
            let mut pts = Vec::new();
            for wx in cand {
                sub.set_var("x", wx);
                let y = sub.eval_real(&target).unwrap_or(f64::NAN);
                let c3 = sub.eval_real(&d3).unwrap_or(0.0);
                if y.is_finite() && c3.abs() > 1e-6 {
                    pts.push((format!("W{}", pts.len() + 1), wx, y));
                }
            }
            let summary = if pts.is_empty() {
                "Keine Wendepunkte im Bereich".into()
            } else {
                pts.iter()
                    .map(|(n, x, y)| {
                        format!("{}({}, {})", n, format_clean_f64(*x), format_clean_f64(*y))
                    })
                    .collect::<Vec<_>>()
                    .join(" , ")
            };
            Some(ClassifiedPlot2D::PointList {
                summary,
                points: pts,
            })
        }
        "schnittpunkt" | "intersect" if args.len() >= 2 => {
            let f1 = env.resolve_func_expr(&args[0]);
            let f2 = env.resolve_func_expr(&args[1]);
            let diff = Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(f1.clone()),
                right: Box::new(f2),
            };
            let xs = solve_real_roots(&diff, "x", xmin, xmax, env);
            let mut sub = env.clone();
            let mut pts = Vec::new();
            for sx in xs {
                sub.set_var("x", sx);
                if let Ok(sy) = sub.eval_real(&f1) {
                    if sy.is_finite() {
                        pts.push((format!("S{}", pts.len() + 1), sx, sy));
                    }
                }
            }
            let summary = if pts.is_empty() {
                "Keine Schnittpunkte im Bereich".into()
            } else {
                pts.iter()
                    .map(|(n, x, y)| {
                        format!("{}({}, {})", n, format_clean_f64(*x), format_clean_f64(*y))
                    })
                    .collect::<Vec<_>>()
                    .join(" , ")
            };
            Some(ClassifiedPlot2D::PointList {
                summary,
                points: pts,
            })
        }
        "kreis" | "circle" if args.len() == 2 => {
            let center = env.resolve_point(&args[0])?;
            if center.len() >= 2 {
                let r = env.eval_real(&args[1]).ok()?;
                let dx = Expr::Binary {
                    op: BinaryOp::Sub,
                    left: Box::new(Expr::Var("x".into())),
                    right: Box::new(Expr::Number(center[0])),
                };
                let dy = Expr::Binary {
                    op: BinaryOp::Sub,
                    left: Box::new(Expr::Var("y".into())),
                    right: Box::new(Expr::Number(center[1])),
                };
                let lhs = Expr::Binary {
                    op: BinaryOp::Add,
                    left: Box::new(Expr::Binary {
                        op: BinaryOp::Pow,
                        left: Box::new(dx),
                        right: Box::new(Expr::Number(2.0)),
                    }),
                    right: Box::new(Expr::Binary {
                        op: BinaryOp::Pow,
                        left: Box::new(dy),
                        right: Box::new(Expr::Number(2.0)),
                    }),
                };
                let diff_expr = Expr::Binary {
                    op: BinaryOp::Sub,
                    left: Box::new(lhs),
                    right: Box::new(Expr::Number(r * r)),
                };
                return Some(ClassifiedPlot2D::Implicit {
                    diff_expr,
                    op: CompOp::Eq,
                });
            }
            None
        }
        _ => None,
    }
}

pub fn detect_unbound_sliders(raw: &str, env: &EvalEnv) -> Vec<String> {
    let Ok(stmt) = parse_statement(raw.trim()) else {
        return Vec::new();
    };
    let mut vars = BTreeSet::new();
    match stmt {
        Statement::FuncDef { params, body, .. } => {
            body.collect_free_vars(&mut vars);
            for p in params {
                vars.remove(&p);
            }
        }
        Statement::Comparison { lhs, rhs, .. } => {
            lhs.collect_free_vars(&mut vars);
            rhs.collect_free_vars(&mut vars);
        }
        Statement::Expr(e) => e.collect_free_vars(&mut vars),
    }

    vars.into_iter()
        .filter(|v| {
            !matches!(v.as_str(), "x" | "y" | "z" | "t" | "r" | "theta" | "ans")
                && !env.vars.contains_key(v)
                && !env.funcs.contains_key(v)
                && !env.points.contains_key(v)
        })
        .collect()
}

fn paint_styled_polyline(
    painter: &Painter,
    pts: Vec<Pos2>,
    color: Color32,
    width: f32,
    style: LineStyle2D,
) {
    if pts.len() < 2 {
        return;
    }
    match style {
        LineStyle2D::Solid => {
            painter.add(Shape::line(pts, Stroke::new(width, color)));
        }
        LineStyle2D::Dashed => {
            let stroke = Stroke::new(width, color);
            let mut acc = 0.0_f32;
            let period = 13.0_f32;
            let on_len = 7.5_f32;
            for seg in pts.windows(2) {
                let d = seg[0].distance(seg[1]);
                if (acc % period) < on_len {
                    painter.line_segment([seg[0], seg[1]], stroke);
                }
                acc += d;
            }
        }
        LineStyle2D::Dotted => {
            let mut acc = 0.0_f32;
            let spacing = 6.5_f32;
            for seg in pts.windows(2) {
                let d = seg[0].distance(seg[1]);
                if acc >= spacing {
                    painter.circle_filled(seg[0], width * 0.62, color);
                    acc = 0.0;
                }
                acc += d;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_explicit_y(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    expr: &Expr,
    env: &EvalEnv,
    color: Color32,
    width: f32,
    style: LineStyle2D,
    collect_special: bool,
) -> Vec<SpecialPoint> {
    let mut sub = env.clone();
    let samples = (rect.width().round() as usize).clamp(360, 1200);
    let (x_min, x_max, y_min, y_max) = cam.world_bounds(rect);
    let dx = (x_max - x_min) / (samples as f64);
    let y_span = (y_max - y_min).max(1e-6);

    let mut current_strip: Vec<Pos2> = Vec::with_capacity(samples);
    let mut specials = Vec::new();

    let mut prev_x = f64::NAN;
    let mut prev_y = f64::NAN;
    let mut prev_prev_y = f64::NAN;

    for i in 0..=samples {
        let wx = x_min + (i as f64) * dx;
        sub.set_var("x", wx);
        let wy = sub.eval_real(expr).unwrap_or(f64::NAN);

        if wy.is_finite() {
            let screen_pt = cam.world_to_screen(rect, wx, wy);
            let jump_too_steep = prev_y.is_finite()
                && (wy - prev_y).abs() > y_span * 1.4
                && (wy - prev_y).signum() != 0.0;

            if jump_too_steep {
                paint_styled_polyline(
                    painter,
                    std::mem::take(&mut current_strip),
                    color,
                    width,
                    style,
                );
            }
            if screen_pt.y > rect.top() - 2200.0 && screen_pt.y < rect.bottom() + 2200.0 {
                current_strip.push(screen_pt);
            } else {
                paint_styled_polyline(
                    painter,
                    std::mem::take(&mut current_strip),
                    color,
                    width,
                    style,
                );
            }

            if collect_special && prev_y.is_finite() && !jump_too_steep {
                if prev_y * wy <= 0.0 && (wy - prev_y).abs() < y_span {
                    if let Some(rx) = refine_bisect_1d(expr, prev_x, wx, &mut sub) {
                        if specials.len() < 48 {
                            specials.push(SpecialPoint {
                                x: rx,
                                y: 0.0,
                                kind: SpecialPointKind::Root,
                                color,
                            });
                        }
                    }
                }
                if prev_prev_y.is_finite() {
                    let d1 = prev_y - prev_prev_y;
                    let d2 = wy - prev_y;
                    if d1 * d2 < 0.0 && (wy - prev_prev_y).abs() < y_span * 0.5 {
                        let is_max = d1 > 0.0;
                        let ex = refine_extremum_1d(expr, prev_x - dx, wx, is_max, &mut sub);
                        sub.set_var("x", ex);
                        if let Ok(ey) = sub.eval_real(expr) {
                            if ey.is_finite() && specials.len() < 48 {
                                specials.push(SpecialPoint {
                                    x: ex,
                                    y: ey,
                                    kind: SpecialPointKind::Extremum,
                                    color,
                                });
                            }
                        }
                    }
                }
            }
        } else {
            paint_styled_polyline(
                painter,
                std::mem::take(&mut current_strip),
                color,
                width,
                style,
            );
        }

        prev_prev_y = prev_y;
        prev_x = wx;
        prev_y = wy;
    }

    paint_styled_polyline(painter, current_strip, color, width, style);

    if collect_special && x_min <= 0.0 && x_max >= 0.0 {
        sub.set_var("x", 0.0);
        if let Ok(y0) = sub.eval_real(expr) {
            if y0.is_finite() && y0 >= y_min && y0 <= y_max {
                specials.push(SpecialPoint {
                    x: 0.0,
                    y: y0,
                    kind: SpecialPointKind::YIntercept,
                    color,
                });
            }
        }
    }

    // Also detect inflection points (Wendepunkte f''(x) = 0) symbolically when collecting special points!
    if collect_special {
        let d2 = differentiate_nth(expr, "x", 2);
        if d2 != Expr::Number(0.0) {
            let d3 = differentiate_nth(expr, "x", 3);
            let mut prev_d2 = f64::NAN;
            let mut prev_wx = x_min;
            let step_w = (x_max - x_min) / 180.0;
            for k in 0..=180 {
                let wx = x_min + (k as f64) * step_w;
                sub.set_var("x", wx);
                let v2 = sub.eval_real(&d2).unwrap_or(f64::NAN);
                if prev_d2.is_finite() && v2.is_finite() && prev_d2 * v2 <= 0.0 {
                    if let Some(ix) = refine_bisect_1d(&d2, prev_wx, wx, &mut sub) {
                        sub.set_var("x", ix);
                        let v3 = sub.eval_real(&d3).unwrap_or(0.0);
                        let iy = sub.eval_real(expr).unwrap_or(f64::NAN);
                        if v3.abs() > 1e-5
                            && iy.is_finite()
                            && iy >= y_min
                            && iy <= y_max
                            && specials.len() < 56
                        {
                            specials.push(SpecialPoint {
                                x: ix,
                                y: iy,
                                kind: SpecialPointKind::Inflection,
                                color,
                            });
                        }
                    }
                }
                prev_wx = wx;
                prev_d2 = v2;
            }
        }
    }

    specials
}

pub fn draw_explicit_x(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    expr: &Expr,
    env: &EvalEnv,
    color: Color32,
    width: f32,
    style: LineStyle2D,
) {
    let mut sub = env.clone();
    let samples = (rect.height().round() as usize).clamp(300, 950);
    let (x_min, x_max, y_min, y_max) = cam.world_bounds(rect);
    let dy = (y_max - y_min) / (samples as f64);
    let x_span = (x_max - x_min).max(1e-6);

    let mut strip = Vec::new();
    let mut prev_x = f64::NAN;
    for i in 0..=samples {
        let wy = y_min + (i as f64) * dy;
        sub.set_var("y", wy);
        let wx = sub.eval_real(expr).unwrap_or(f64::NAN);
        if wx.is_finite() {
            if prev_x.is_finite() && (wx - prev_x).abs() > x_span * 1.4 {
                paint_styled_polyline(painter, std::mem::take(&mut strip), color, width, style);
            }
            strip.push(cam.world_to_screen(rect, wx, wy));
        } else {
            paint_styled_polyline(painter, std::mem::take(&mut strip), color, width, style);
        }
        prev_x = wx;
    }
    paint_styled_polyline(painter, strip, color, width, style);
}

pub fn draw_polar(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    expr: &Expr,
    env: &EvalEnv,
    color: Color32,
    width: f32,
    style: LineStyle2D,
) {
    let mut sub = env.clone();
    let samples = 1000usize;
    let theta_max = 2.0 * TAU;
    let mut strip = Vec::with_capacity(samples);
    for i in 0..=samples {
        let th = theta_max * (i as f64) / (samples as f64);
        sub.set_var("theta", th);
        let r = sub.eval_real(expr).unwrap_or(f64::NAN);
        if r.is_finite() {
            strip.push(cam.world_to_screen(rect, r * th.cos(), r * th.sin()));
        } else {
            paint_styled_polyline(painter, std::mem::take(&mut strip), color, width, style);
        }
    }
    paint_styled_polyline(painter, strip, color, width, style);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_parametric_2d(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    x_expr: &Expr,
    y_expr: &Expr,
    t_min: f64,
    t_max: f64,
    env: &EvalEnv,
    color: Color32,
    width: f32,
    style: LineStyle2D,
) {
    let mut sub = env.clone();
    let samples = 950usize;
    let mut strip = Vec::with_capacity(samples);
    for i in 0..=samples {
        let t = t_min + (t_max - t_min) * (i as f64) / (samples as f64);
        sub.set_var("t", t);
        let wx = sub.eval_real(x_expr).unwrap_or(f64::NAN);
        let wy = sub.eval_real(y_expr).unwrap_or(f64::NAN);
        if wx.is_finite() && wy.is_finite() {
            strip.push(cam.world_to_screen(rect, wx, wy));
        } else {
            paint_styled_polyline(painter, std::mem::take(&mut strip), color, width, style);
        }
    }
    paint_styled_polyline(painter, strip, color, width, style);
}

pub fn draw_implicit_or_inequality(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    diff_expr: &Expr,
    op: CompOp,
    env: &EvalEnv,
    color: Color32,
    width: f32,
) {
    let mut sub = env.clone();
    let nx = 148usize;
    let ny = 108usize;
    let (x_min, x_max, y_min, y_max) = cam.world_bounds(rect);
    let dx = (x_max - x_min) / (nx as f64);
    let dy = (y_max - y_min) / (ny as f64);

    let mut grid = vec![f64::NAN; (nx + 1) * (ny + 1)];
    for iy in 0..=ny {
        let wy = y_min + (iy as f64) * dy;
        sub.set_var("y", wy);
        for ix in 0..=nx {
            let wx = x_min + (ix as f64) * dx;
            sub.set_var("x", wx);
            grid[iy * (nx + 1) + ix] = sub.eval_real(diff_expr).unwrap_or(f64::NAN);
        }
    }

    if op != CompOp::Eq {
        let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40);
        for iy in 0..ny {
            for ix in 0..nx {
                let v00 = grid[iy * (nx + 1) + ix];
                let v10 = grid[iy * (nx + 1) + ix + 1];
                let v01 = grid[(iy + 1) * (nx + 1) + ix];
                let v11 = grid[(iy + 1) * (nx + 1) + ix + 1];
                if !v00.is_finite() || !v10.is_finite() || !v01.is_finite() || !v11.is_finite() {
                    continue;
                }
                let center_val = 0.25 * (v00 + v10 + v01 + v11);
                let inside = match op {
                    CompOp::Lt | CompOp::Le => center_val < 0.0,
                    CompOp::Gt | CompOp::Ge => center_val > 0.0,
                    CompOp::Eq => false,
                };
                if inside {
                    let p_tl = cam.world_to_screen(
                        rect,
                        x_min + (ix as f64) * dx,
                        y_min + ((iy + 1) as f64) * dy,
                    );
                    let p_br = cam.world_to_screen(
                        rect,
                        x_min + ((ix + 1) as f64) * dx,
                        y_min + (iy as f64) * dy,
                    );
                    painter.rect_filled(Rect::from_min_max(p_tl, p_br), 0.0, fill);
                }
            }
        }
    }

    let dashed = matches!(op, CompOp::Lt | CompOp::Gt);
    let stroke = Stroke::new(width, color);

    let interp = |a: f64, b: f64| -> f64 {
        if (b - a).abs() < 1e-14 {
            0.5
        } else {
            (-a / (b - a)).clamp(0.0, 1.0)
        }
    };

    for iy in 0..ny {
        let y0 = y_min + (iy as f64) * dy;
        let y1 = y0 + dy;
        for ix in 0..nx {
            if dashed && (ix + iy) % 2 == 1 {
                continue;
            }
            let x0 = x_min + (ix as f64) * dx;
            let x1 = x0 + dx;

            let v_bl = grid[iy * (nx + 1) + ix];
            let v_br = grid[iy * (nx + 1) + ix + 1];
            let v_tr = grid[(iy + 1) * (nx + 1) + ix + 1];
            let v_tl = grid[(iy + 1) * (nx + 1) + ix];
            if !v_bl.is_finite() || !v_br.is_finite() || !v_tr.is_finite() || !v_tl.is_finite() {
                continue;
            }

            let mut idx = 0u8;
            if v_bl >= 0.0 {
                idx |= 1;
            }
            if v_br >= 0.0 {
                idx |= 2;
            }
            if v_tr >= 0.0 {
                idx |= 4;
            }
            if v_tl >= 0.0 {
                idx |= 8;
            }
            if idx == 0 || idx == 15 {
                continue;
            }

            let e_bot = (x0 + interp(v_bl, v_br) * dx, y0);
            let e_right = (x1, y0 + interp(v_br, v_tr) * dy);
            let e_top = (x0 + interp(v_tl, v_tr) * dx, y1);
            let e_left = (x0, y0 + interp(v_bl, v_tl) * dy);

            let emit = |p1: (f64, f64), p2: (f64, f64)| {
                painter.line_segment(
                    [
                        cam.world_to_screen(rect, p1.0, p1.1),
                        cam.world_to_screen(rect, p2.0, p2.1),
                    ],
                    stroke,
                );
            };

            match idx {
                1 | 14 => emit(e_left, e_bot),
                2 | 13 => emit(e_bot, e_right),
                3 | 12 => emit(e_left, e_right),
                4 | 11 => emit(e_top, e_right),
                5 => {
                    emit(e_left, e_top);
                    emit(e_bot, e_right);
                }
                6 | 9 => emit(e_bot, e_top),
                7 | 8 => emit(e_left, e_top),
                10 => {
                    emit(e_left, e_bot);
                    emit(e_top, e_right);
                }
                _ => {}
            }
        }
    }
}

pub fn draw_2d_vector_or_point(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    wx: f64,
    wy: f64,
    as_vector: bool,
    label: &str,
    color: Color32,
) {
    let tip = cam.world_to_screen(rect, wx, wy);
    if as_vector {
        let orig = cam.world_to_screen(rect, 0.0, 0.0);
        draw_2d_arrow(painter, orig, tip, color, 2.4);
        painter.text(
            Pos2::new(tip.x + 8.0, tip.y - 8.0),
            egui::Align2::LEFT_BOTTOM,
            format!(
                "{} ({}, {})",
                label,
                format_clean_f64(wx),
                format_clean_f64(wy)
            ),
            FontId::proportional(12.0),
            color,
        );
    } else {
        painter.circle_filled(tip, 5.0, color);
        painter.circle_stroke(tip, 5.0, Stroke::new(1.5, Color32::WHITE));
        let txt = if label.is_empty() {
            format!("({}, {})", format_clean_f64(wx), format_clean_f64(wy))
        } else {
            format!("{} = ({}, {})", label, format_clean_f64(wx), format_clean_f64(wy))
        };
        painter.text(
            Pos2::new(tip.x + 7.0, tip.y - 7.0),
            egui::Align2::LEFT_BOTTOM,
            txt,
            FontId::proportional(12.0),
            color,
        );
    }
}

pub fn draw_2d_arrow(painter: &Painter, from: Pos2, to: Pos2, color: Color32, width: f32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    let dir = to - from;
    let len = dir.length();
    if len > 6.0 {
        let u = dir / len;
        let n = egui::vec2(-u.y, u.x);
        let head_len = 11.0_f32.min(len * 0.38);
        let head_w = 5.0_f32;
        let base = to - u * head_len;
        let cross = u.x * n.y - u.y * n.x;
        let pts = if cross > 0.0 {
            vec![to, base + n * head_w, base - n * head_w]
        } else {
            vec![to, base - n * head_w, base + n * head_w]
        };
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_integral_shade(
    painter: &Painter,
    rect: Rect,
    cam: &Camera2D,
    expr: &Expr,
    a: f64,
    b: f64,
    env: &EvalEnv,
    color: Color32,
) {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    if (hi - lo).abs() < 1e-9 {
        return;
    }
    let mut sub = env.clone();
    let steps = 180usize;
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 52);
    let dx = (hi - lo) / (steps as f64);

    let mut top_curve = Vec::with_capacity(steps + 1);
    for i in 0..steps {
        let x0 = lo + (i as f64) * dx;
        let x1 = x0 + dx;
        sub.set_var("x", x0);
        let y0 = sub.eval_real(expr).unwrap_or(f64::NAN);
        sub.set_var("x", x1);
        let y1 = sub.eval_real(expr).unwrap_or(f64::NAN);
        if y0.is_finite() && y1.is_finite() {
            let p0 = cam.world_to_screen(rect, x0, 0.0);
            let p1 = cam.world_to_screen(rect, x0, y0);
            let p2 = cam.world_to_screen(rect, x1, y1);
            let p3 = cam.world_to_screen(rect, x1, 0.0);
            let cross = (p1.x - p0.x) * (p2.y - p0.y) - (p1.y - p0.y) * (p2.x - p0.x);
            let quad = if cross >= 0.0 {
                vec![p0, p1, p2, p3]
            } else {
                vec![p0, p3, p2, p1]
            };
            painter.add(Shape::convex_polygon(quad, fill, Stroke::NONE));
            if top_curve.is_empty() {
                top_curve.push(p1);
            }
            top_curve.push(p2);
        }
    }
    if top_curve.len() >= 2 {
        painter.add(Shape::line(top_curve, Stroke::new(2.2, color)));
    }
}

pub fn find_curve_intersections(
    curves: &[(Expr, Color32)],
    x_min: f64,
    x_max: f64,
    env: &EvalEnv,
) -> Vec<SpecialPoint> {
    let mut out = Vec::new();
    if curves.len() < 2 {
        return out;
    }
    let mut sub = env.clone();
    let samples = 320usize;
    let dx = (x_max - x_min) / (samples as f64);

    for i in 0..curves.len() {
        for j in (i + 1)..curves.len() {
            let diff = Expr::Binary {
                op: BinaryOp::Sub,
                left: Box::new(curves[i].0.clone()),
                right: Box::new(curves[j].0.clone()),
            };
            let mut prev_x = x_min;
            sub.set_var("x", prev_x);
            let mut prev_d = sub.eval_real(&diff).unwrap_or(f64::NAN);

            for k in 1..=samples {
                let x = x_min + (k as f64) * dx;
                sub.set_var("x", x);
                let d = sub.eval_real(&diff).unwrap_or(f64::NAN);
                if prev_d.is_finite() && d.is_finite() && prev_d * d <= 0.0 {
                    if let Some(ix) = refine_bisect_1d(&diff, prev_x, x, &mut sub) {
                        sub.set_var("x", ix);
                        if let (Ok(y1), Ok(y2)) =
                            (sub.eval_real(&curves[i].0), sub.eval_real(&curves[j].0))
                        {
                            if (y1 - y2).abs() < 1e-3 && out.len() < 32 {
                                out.push(SpecialPoint {
                                    x: ix,
                                    y: 0.5 * (y1 + y2),
                                    kind: SpecialPointKind::Intersection,
                                    color: Color32::from_rgb(148, 163, 184),
                                });
                            }
                        }
                    }
                }
                prev_x = x;
                prev_d = d;
            }
        }
    }
    out
}

fn refine_bisect_1d(expr: &Expr, mut a: f64, mut b: f64, env: &mut EvalEnv) -> Option<f64> {
    env.set_var("x", a);
    let mut fa = env.eval_real(expr).ok()?;
    for _ in 0..36 {
        let m = 0.5 * (a + b);
        env.set_var("x", m);
        let fm = env.eval_real(expr).ok()?;
        if !fm.is_finite() {
            return None;
        }
        if fm.abs() < 1e-11 || (b - a).abs() < 1e-11 {
            return if fm.abs() < 1e-2 { Some(m) } else { None };
        }
        if fa * fm <= 0.0 {
            b = m;
        } else {
            a = m;
            fa = fm;
        }
    }
    let m = 0.5 * (a + b);
    env.set_var("x", m);
    let fm = env.eval_real(expr).ok()?;
    if fm.abs() < 1e-2 {
        Some(m)
    } else {
        None
    }
}

fn refine_extremum_1d(
    expr: &Expr,
    mut a: f64,
    mut b: f64,
    find_max: bool,
    env: &mut EvalEnv,
) -> f64 {
    let invphi = (5.0_f64.sqrt() - 1.0) * 0.5;
    let mut c = b - invphi * (b - a);
    let mut d = a + invphi * (b - a);
    for _ in 0..32 {
        env.set_var("x", c);
        let fc = env.eval_real(expr).unwrap_or(0.0);
        env.set_var("x", d);
        let fd = env.eval_real(expr).unwrap_or(0.0);
        if (find_max && fc > fd) || (!find_max && fc < fd) {
            b = d;
        } else {
            a = c;
        }
        c = b - invphi * (b - a);
        d = a + invphi * (b - a);
    }
    0.5 * (a + b)
}

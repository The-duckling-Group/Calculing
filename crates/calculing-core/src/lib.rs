pub mod ast;
pub mod cas;
pub mod eval;
pub mod geometry2d;
pub mod linalg;
pub mod solids3d;
pub mod spreadsheet;
pub mod stats;
pub mod step_solver;

#[cfg(test)]
mod tests {
    use super::ast::*;
    use super::cas::*;
    use super::eval::*;
    use super::linalg::*;
    use super::solids3d::*;
    use super::spreadsheet::*;
    use super::stats::*;
    use super::step_solver::*;
    use std::collections::BTreeMap;

    #[test]
    fn test_implicit_multiplication_and_piecewise() {
        let mut env = EvalEnv::default();
        env.set_var("x", 3.0);
        let e1 = parse_expr("2x + 3(x + 1)").unwrap();
        assert!((env.eval_real(&e1).unwrap() - 18.0).abs() < 1e-12);

        let pw = parse_expr("Wenn(x < 0, -x, x^2)").unwrap();
        assert!((env.eval_real(&pw).unwrap() - 9.0).abs() < 1e-12);
        env.set_var("x", -4.0);
        assert!((env.eval_real(&pw).unwrap() - 4.0).abs() < 1e-12);

        let e3 = parse_expr("sin(30°) + cos(60°)").unwrap();
        assert!((env.eval_real(&e3).unwrap() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_symbolic_calculus_and_surds() {
        let mut env = EvalEnv::default();
        let expr = parse_expr("x^3 + sin(2x)").unwrap();
        let deriv = differentiate_nth(&expr, "x", 1);
        env.set_var("x", 1.5);
        let num_d = env.eval_real(&deriv).unwrap();
        let expected = 3.0 * 1.5_f64.powi(2) + 2.0 * (3.0_f64).cos();
        assert!((num_d - expected).abs() < 1e-10);

        let anti = integrate_symbolic(&parse_expr("3x^2 + cos(x)").unwrap(), "x").unwrap();
        env.set_var("x", 2.0);
        let v2 = env.eval_real(&anti).unwrap();
        env.set_var("x", 0.0);
        let v0 = env.eval_real(&anti).unwrap();
        let def_area =
            integrate_simpson(&parse_expr("3x^2 + cos(x)").unwrap(), "x", 0.0, 2.0, &env).unwrap();
        assert!(((v2 - v0) - def_area).abs() < 1e-8);

        let surd = format_fraction((60.0_f64).to_radians().sin()).unwrap();
        assert!(surd.contains("√3"));
    }

    #[test]
    fn test_equation_solver_and_complex() {
        let mut env = EvalEnv::default();
        let out = env
            .execute_interactive("solve(x^3 - 6x^2 + 11x - 6 = 0, x)")
            .unwrap();
        assert!(out.primary.contains("1"));
        assert!(out.primary.contains("2"));
        assert!(out.primary.contains("3"));

        let c_out = env.execute_interactive("sqrt(-16) + 3").unwrap();
        assert_eq!(c_out.primary, "3 + 4i");
    }

    #[test]
    fn test_vectors_and_matrices() {
        let u = Vec3::new(1.0, 0.0, 0.0);
        let v = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(u.cross(v), Vec3::new(0.0, 0.0, 1.0));
        assert!((u.angle_deg(v).unwrap() - 90.0).abs() < 1e-10);

        let mut m = Matrix::zeros(2, 2);
        m.data = vec![4.0, 7.0, 2.0, 6.0];
        assert!((m.det().unwrap() - 10.0).abs() < 1e-10);
        let inv = m.inverse().unwrap();
        let prod = m.mul(&inv).unwrap();
        assert!((prod.get(0, 0) - 1.0).abs() < 1e-10);
        assert!((prod.get(1, 1) - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_all_13_solids_and_revolution() {
        for kind in SolidKind::ALL {
            let mut p = SolidParams::default();
            p.reset_defaults_for_kind(kind);
            let m = p.compute_metrics();
            assert!(m.volume > 0.0);
            assert!(m.surface_area > 0.0);
            let mesh = p.generate_mesh();
            assert!(!mesh.vertices.is_empty());
            assert!(!mesh.triangles.is_empty());
        }

        let env = EvalEnv::default();
        let (_, vol) = build_revolution_x(&parse_expr("2").unwrap(), &env, 0.0, 3.0, 16, 16).unwrap();
        assert!((vol - 12.0 * std::f64::consts::PI).abs() < 1e-7);

        let pts = vec![(1.0, 3.0), (2.0, 5.0), (3.0, 7.0), (4.0, 9.0)];
        let reg = fit_regression(&pts, RegressionKind::Linear).unwrap();
        assert!((reg.r_squared - 1.0).abs() < 1e-12);
    }

    #[test]
    fn test_excel_spreadsheet_engine() {
        let env = EvalEnv::default();
        let mut grid = vec![vec![SheetCell::default(); 4]; 6];
        grid[0][0].raw = "10".into();
        grid[1][0].raw = "20".into();
        grid[2][0].raw = "30".into();
        grid[3][0].raw = "=SUMME(A1:A3)".into();
        grid[4][0].raw = "=MITTELWERT(A1:A3)".into();
        grid[0][1].raw = "=WENN(A4 > 50; A5 * 2; 0)".into();
        grid[0][2].raw = "=C2 + 1".into();
        grid[1][2].raw = "=C1 + 1".into();

        let vals = evaluate_grid(&grid, 6, 4, &env);
        assert_eq!(vals[3][0], CellValue::Number(60.0));
        assert_eq!(vals[4][0], CellValue::Number(20.0));
        assert_eq!(vals[0][1], CellValue::Number(40.0));
        assert_eq!(vals[0][2], CellValue::Error("#ZIRKEL!".into()));

        let shifted = shift_formula_references("=A1 + $B$1 * C$2", 3, 1);
        assert_eq!(shifted, "=B4 + $B$1 * D$2");
    }

    #[test]
    fn test_step_by_step_term_and_system_solver() {
        let env = EvalEnv::default();
        let empty_subs = BTreeMap::new();

        // 1. Term expansion + Binomial formula
        let t_sol = solve_term_or_equation_steps(
            "3(2x - 4) - (x + 2)^2",
            TermTaskKind::SimplifyExpand,
            &empty_subs,
            &env,
        )
        .unwrap();
        assert_eq!(t_sol.final_result, "-x^2 + 2x - 16");
        assert!(t_sol.steps.len() >= 3);

        // 2. Factorization
        let f_sol =
            solve_term_or_equation_steps("2x^3 - 8x", TermTaskKind::Factorize, &empty_subs, &env)
                .unwrap();
        assert!(f_sol.final_result.contains("2x"));
        assert!(f_sol.final_result.contains("(x - 2)"));
        assert!(f_sol.final_result.contains("(x + 2)"));

        // 3. Rational fraction cancellation
        let r_sol = solve_term_or_equation_steps(
            "(x^2 - 9)/(x + 3)",
            TermTaskKind::SimplifyExpand,
            &empty_subs,
            &env,
        )
        .unwrap();
        assert_eq!(r_sol.final_result, "x - 3");

        // 4. All 4 GS methods on 2x + 3y = 12, 4x - y = 5 -> x = 27/14, y = 19/7
        let eqs = vec!["2x + 3y = 12".to_string(), "4x - y = 5".to_string()];
        for method in SystemMethod::ALL {
            let gs = solve_equation_system_steps(&eqs, method).unwrap();
            assert!(gs.final_result.contains("x = 27/14"));
            assert!(gs.final_result.contains("y = 19/7"));
            assert!(gs.steps.len() >= 4);
        }

        // 5. 3x3 Gauss & Cramer
        let eqs3 = vec![
            "x + y + z = 6".into(),
            "2x - y + z = 3".into(),
            "x + 2y - z = 2".into(),
        ];
        let gs3 = solve_equation_system_steps(&eqs3, SystemMethod::Cramer).unwrap();
        assert!(gs3.final_result.contains("x = 1"));
        assert!(gs3.final_result.contains("y = 2"));
        assert!(gs3.final_result.contains("z = 3"));

        // 6. Nonlinear 2x2 system (Parabola & Line)
        let nl_eqs = vec!["y = x^2 - 3x + 2".into(), "y = x - 1".into()];
        let nl = solve_equation_system_steps(&nl_eqs, SystemMethod::Substitution).unwrap();
        assert!(nl.final_result.contains("1"));
        assert!(nl.final_result.contains("3"));
    }
}

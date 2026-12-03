use crate::ast::{format_clean_f64, parse_statement, CompOp, Statement};
use crate::eval::EvalEnv;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CellFormat {
    #[default]
    Auto,
    Fixed2,
    Integer,
    Percent,
    CurrencyEur,
    Scientific,
}

impl CellFormat {
    pub const ALL: [CellFormat; 6] = [
        Self::Auto,
        Self::Fixed2,
        Self::Integer,
        Self::Percent,
        Self::CurrencyEur,
        Self::Scientific,
    ];

    pub fn label_de(self) -> &'static str {
        match self {
            Self::Auto => "Standard",
            Self::Fixed2 => "Dezimal (0.00)",
            Self::Integer => "Ganzzahl (0)",
            Self::Percent => "Prozent (%)",
            Self::CurrencyEur => "Währung (€)",
            Self::Scientific => "Wissenschaftlich",
        }
    }

    pub fn format_number(self, v: f64) -> String {
        if !v.is_finite() {
            return "#WERT!".into();
        }
        let clean = if v.abs() < 1e-13 { 0.0 } else { v };
        match self {
            Self::Auto => format_clean_f64(clean),
            Self::Fixed2 => format!("{:.2}", clean),
            Self::Integer => format!("{:.0}", clean),
            Self::Percent => format!("{:.2} %", clean * 100.0),
            Self::CurrencyEur => format!("{:.2} €", clean),
            Self::Scientific => format!("{:.4e}", clean),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SheetCell {
    pub raw: String,
    pub format: CellFormat,
    pub bold: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Empty,
    Number(f64),
    Text(String),
    Error(String),
}

impl CellValue {
    pub fn display(&self, fmt: CellFormat) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Number(v) => fmt.format_number(*v),
            Self::Text(s) => s.clone(),
            Self::Error(e) => e.clone(),
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(v) if v.is_finite() => Some(*v),
            _ => None,
        }
    }
}

pub fn col_to_letters(mut col: usize) -> String {
    let mut chars = Vec::new();
    loop {
        chars.push((b'A' + (col % 26) as u8) as char);
        if col < 26 {
            break;
        }
        col = col / 26 - 1;
    }
    chars.into_iter().rev().collect()
}

pub fn cell_address(row: usize, col: usize) -> String {
    format!("{}{}", col_to_letters(col), row + 1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedCellRef {
    pub row: usize,
    pub col: usize,
    pub abs_row: bool,
    pub abs_col: bool,
}

pub fn parse_cell_ref_detailed(s: &str) -> Option<ParsedCellRef> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let bytes = t.as_bytes();
    let mut i = 0;
    let abs_col = if bytes.get(i) == Some(&b'$') {
        i += 1;
        true
    } else {
        false
    };

    let col_start = i;
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        i += 1;
    }
    let col_len = i - col_start;
    if col_len == 0 || col_len > 2 {
        return None;
    }

    let mut col: usize = 0;
    for &b in &bytes[col_start..i] {
        let idx = (b.to_ascii_uppercase() - b'A') as usize;
        col = col * 26 + (idx + 1);
    }
    col -= 1;

    let abs_row = if bytes.get(i) == Some(&b'$') {
        i += 1;
        true
    } else {
        false
    };

    let row_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i != bytes.len() || i == row_start {
        return None;
    }
    let row_1based: usize = t[row_start..i].parse().ok()?;
    if row_1based == 0 || row_1based > 9999 {
        return None;
    }

    Some(ParsedCellRef {
        row: row_1based - 1,
        col,
        abs_row,
        abs_col,
    })
}

pub fn parse_cell_ref(s: &str) -> Option<(usize, usize)> {
    parse_cell_ref_detailed(s).map(|r| (r.row, r.col))
}

pub fn parse_range_ref(s: &str) -> Option<((usize, usize), (usize, usize))> {
    let (a, b) = s.trim().split_once(':')?;
    let (r1, c1) = parse_cell_ref(a)?;
    let (r2, c2) = parse_cell_ref(b)?;
    Some(((r1.min(r2), c1.min(c2)), (r1.max(r2), c1.max(c2))))
}

/// Shifts relative cell references inside an Excel formula (`=A1+$B$1*2` -> `=A2+$B$1*2`).
pub fn shift_formula_references(raw: &str, d_row: isize, d_col: isize) -> String {
    let trimmed = raw.trim();
    if !trimmed.starts_with('=') {
        return raw.to_string();
    }
    let bytes = trimmed.as_bytes();
    let mut out = String::with_capacity(trimmed.len() + 8);
    let mut i = 0;
    while i < bytes.len() {
        let prev = if i > 0 { Some(bytes[i - 1]) } else { None };
        let prev_is_ident = prev
            .map(|b| b.is_ascii_alphanumeric() || b == b'_')
            .unwrap_or(false);

        if !prev_is_ident && (bytes[i] == b'$' || bytes[i].is_ascii_alphabetic()) {
            let start = i;
            let mut j = i;
            if j < bytes.len() && bytes[j] == b'$' {
                j += 1;
            }
            let c_start = j;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            let c_len = j - c_start;
            let mut r_part_ok = false;
            if (1..=2).contains(&c_len) {
                if j < bytes.len() && bytes[j] == b'$' {
                    j += 1;
                }
                let r_start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > r_start {
                    let next = bytes.get(j).copied();
                    let next_is_ident = next
                        .map(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'(')
                        .unwrap_or(false);
                    if !next_is_ident {
                        r_part_ok = true;
                    }
                }
            }

            if r_part_ok {
                let token = &trimmed[start..j];
                if let Some(pref) = parse_cell_ref_detailed(token) {
                    let new_r = if pref.abs_row {
                        pref.row as isize
                    } else {
                        (pref.row as isize + d_row).max(0)
                    };
                    let new_c = if pref.abs_col {
                        pref.col as isize
                    } else {
                        (pref.col as isize + d_col).max(0)
                    };
                    if pref.abs_col {
                        out.push('$');
                    }
                    out.push_str(&col_to_letters(new_c as usize));
                    if pref.abs_row {
                        out.push('$');
                    }
                    out.push_str(&(new_r as usize + 1).to_string());
                    i = j;
                    continue;
                }
            }
        }
        let ch = trimmed[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[derive(Clone)]
enum VisitState {
    Unvisited,
    Visiting,
    Done(CellValue),
}

/// Evaluates an entire `rows x cols` grid of `SheetCell`s with Excel/GeoGebra formulas and cycle detection.
pub fn evaluate_grid(
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
) -> Vec<Vec<CellValue>> {
    let mut states = vec![vec![VisitState::Unvisited; cols]; rows];
    for r in 0..rows {
        for c in 0..cols {
            let _ = eval_cell_recursive(r, c, cells, rows, cols, base_env, &mut states);
        }
    }
    states
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|st| match st {
                    VisitState::Done(v) => v,
                    _ => CellValue::Empty,
                })
                .collect()
        })
        .collect()
}

fn parse_plain_number(s: &str) -> Option<f64> {
    if let Ok(v) = s.parse::<f64>() {
        return Some(v);
    }
    // Support German decimal comma `12,5` when unambiguous
    if !s.contains('.') && s.matches(',').count() == 1 {
        let normalized = s.replace(',', ".");
        if let Ok(v) = normalized.parse::<f64>() {
            return Some(v);
        }
    }
    None
}

fn eval_cell_recursive(
    r: usize,
    c: usize,
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
    states: &mut [Vec<VisitState>],
) -> CellValue {
    if r >= rows || c >= cols {
        return CellValue::Empty;
    }
    match &states[r][c] {
        VisitState::Done(v) => return v.clone(),
        VisitState::Visiting => {
            let err = CellValue::Error("#ZIRKEL!".into());
            states[r][c] = VisitState::Done(err.clone());
            return err;
        }
        VisitState::Unvisited => {}
    }

    let raw = cells
        .get(r)
        .and_then(|row| row.get(c))
        .map(|cell| cell.raw.trim())
        .unwrap_or("");

    if raw.is_empty() {
        states[r][c] = VisitState::Done(CellValue::Empty);
        return CellValue::Empty;
    }

    if !raw.starts_with('=') {
        let val = if let Some(v) = parse_plain_number(raw) {
            CellValue::Number(v)
        } else {
            CellValue::Text(raw.to_string())
        };
        states[r][c] = VisitState::Done(val.clone());
        return val;
    }

    states[r][c] = VisitState::Visiting;
    let formula_body = raw[1..].trim();
    let computed = match eval_formula_expr(formula_body, cells, rows, cols, base_env, states) {
        Ok(v) => {
            if v.is_infinite() {
                CellValue::Error("#DIV/0!".into())
            } else if v.is_nan() {
                CellValue::Error("#WERT!".into())
            } else {
                CellValue::Number(v)
            }
        }
        Err(CellEvalErr::TextResult(t)) => CellValue::Text(t),
        Err(CellEvalErr::Code(code)) => CellValue::Error(code),
    };
    states[r][c] = VisitState::Done(computed.clone());
    computed
}

enum CellEvalErr {
    Code(String),
    TextResult(String),
}

fn split_top_level_args(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut in_quotes = false;
    let mut last = 0;
    for (idx, ch) in s.char_indices() {
        match ch {
            '"' => in_quotes = !in_quotes,
            '(' if !in_quotes => depth += 1,
            ')' if !in_quotes => depth -= 1,
            ';' | ',' if !in_quotes && depth == 0 => {
                parts.push(s[last..idx].trim());
                last = idx + ch.len_utf8();
            }
            _ => {}
        }
    }
    let tail = s[last..].trim();
    if !tail.is_empty() || !parts.is_empty() {
        parts.push(tail);
    }
    parts
}

fn collect_range_numbers(
    arg: &str,
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
    states: &mut [Vec<VisitState>],
    out: &mut Vec<f64>,
) -> Result<(), CellEvalErr> {
    if let Some(((r1, c1), (r2, c2))) = parse_range_ref(arg) {
        for rr in r1..=r2 {
            for cc in c1..=c2 {
                let cv = eval_cell_recursive(rr, cc, cells, rows, cols, base_env, states);
                match cv {
                    CellValue::Number(v) => out.push(v),
                    CellValue::Error(e) => return Err(CellEvalErr::Code(e)),
                    CellValue::Empty | CellValue::Text(_) => {}
                }
            }
        }
        Ok(())
    } else if let Some((rr, cc)) = parse_cell_ref(arg) {
        let cv = eval_cell_recursive(rr, cc, cells, rows, cols, base_env, states);
        match cv {
            CellValue::Number(v) => {
                out.push(v);
                Ok(())
            }
            CellValue::Empty => Ok(()),
            CellValue::Error(e) => Err(CellEvalErr::Code(e)),
            CellValue::Text(_) => Err(CellEvalErr::Code("#WERT!".into())),
        }
    } else {
        let v = eval_formula_expr(arg, cells, rows, cols, base_env, states)?;
        out.push(v);
        Ok(())
    }
}

fn is_excel_special_fn(upper_name: &str) -> bool {
    matches!(
        upper_name,
        "SUM"
            | "SUMME"
            | "AVERAGE"
            | "AVG"
            | "MITTELWERT"
            | "MIN"
            | "MAX"
            | "COUNT"
            | "ANZAHL"
            | "MEDIAN"
            | "STDEV"
            | "STABW"
            | "VAR"
            | "VARIANZ"
            | "PRODUCT"
            | "PRODUKT"
            | "SUMSQ"
            | "QUADRATESUMME"
            | "SUMPRODUCT"
            | "SUMMENPRODUKT"
            | "CORREL"
            | "KORREL"
            | "SLOPE"
            | "STEIGUNG"
            | "INTERCEPT"
            | "ACHSENABSCHNITT"
            | "IF"
            | "WENN"
            | "ROUND"
            | "RUNDEN"
            | "WURZEL"
            | "POTENZ"
            | "NPV"
            | "NBW"
            | "PMT"
            | "RMZ"
            | "PI"
    )
}

fn eval_excel_fn(
    upper_name: &str,
    inner_args: &str,
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
    states: &mut [Vec<VisitState>],
) -> Result<f64, CellEvalErr> {
    let args = split_top_level_args(inner_args);

    match upper_name {
        "PI" => Ok(std::f64::consts::PI),
        "IF" | "WENN" => {
            if args.len() < 2 {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let cond_true = eval_condition(args[0], cells, rows, cols, base_env, states)?;
            let branch = if cond_true {
                args[1]
            } else {
                args.get(2).copied().unwrap_or("0")
            };
            let b_trim = branch.trim();
            if b_trim.starts_with('"') && b_trim.ends_with('"') && b_trim.len() >= 2 {
                return Err(CellEvalErr::TextResult(b_trim[1..b_trim.len() - 1].to_string()));
            }
            eval_formula_expr(b_trim, cells, rows, cols, base_env, states)
        }
        "ROUND" | "RUNDEN" => {
            if args.is_empty() {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let val = eval_formula_expr(args[0], cells, rows, cols, base_env, states)?;
            let digits = if let Some(d_arg) = args.get(1) {
                eval_formula_expr(d_arg, cells, rows, cols, base_env, states)?.round() as i32
            } else {
                0
            };
            let factor = 10.0_f64.powi(digits);
            Ok((val * factor).round() / factor)
        }
        "WURZEL" => {
            if args.len() != 1 {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let val = eval_formula_expr(args[0], cells, rows, cols, base_env, states)?;
            if val < 0.0 {
                Err(CellEvalErr::Code("#WERT!".into()))
            } else {
                Ok(val.sqrt())
            }
        }
        "POTENZ" => {
            if args.len() != 2 {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let a = eval_formula_expr(args[0], cells, rows, cols, base_env, states)?;
            let b = eval_formula_expr(args[1], cells, rows, cols, base_env, states)?;
            Ok(a.powf(b))
        }
        "NPV" | "NBW" => {
            if args.len() < 2 {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let rate = eval_formula_expr(args[0], cells, rows, cols, base_env, states)?;
            let mut flows = Vec::new();
            for &a in &args[1..] {
                collect_range_numbers(a, cells, rows, cols, base_env, states, &mut flows)?;
            }
            let mut npv = 0.0;
            for (t, &cf) in flows.iter().enumerate() {
                npv += cf / (1.0 + rate).powi((t + 1) as i32);
            }
            Ok(npv)
        }
        "PMT" | "RMZ" => {
            if args.len() < 3 {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let rate = eval_formula_expr(args[0], cells, rows, cols, base_env, states)?;
            let nper = eval_formula_expr(args[1], cells, rows, cols, base_env, states)?;
            let pv = eval_formula_expr(args[2], cells, rows, cols, base_env, states)?;
            if nper.abs() < 1e-12 {
                return Err(CellEvalErr::Code("#DIV/0!".into()));
            }
            if rate.abs() < 1e-12 {
                Ok(-pv / nper)
            } else {
                let factor = (1.0 + rate).powf(nper);
                Ok(-pv * (rate * factor) / (factor - 1.0))
            }
        }
        "SUMPRODUCT" | "SUMMENPRODUKT" | "CORREL" | "KORREL" | "SLOPE" | "STEIGUNG"
        | "INTERCEPT" | "ACHSENABSCHNITT" => {
            if args.len() != 2 {
                return Err(CellEvalErr::Code("#FEHLER!".into()));
            }
            let mut v1 = Vec::new();
            let mut v2 = Vec::new();
            collect_range_numbers(args[0], cells, rows, cols, base_env, states, &mut v1)?;
            collect_range_numbers(args[1], cells, rows, cols, base_env, states, &mut v2)?;
            if v1.len() != v2.len() || v1.is_empty() {
                return Err(CellEvalErr::Code("#WERT!".into()));
            }
            if matches!(upper_name, "SUMPRODUCT" | "SUMMENPRODUKT") {
                return Ok(v1.iter().zip(v2.iter()).map(|(a, b)| a * b).sum());
            }
            if v1.len() < 2 {
                return Err(CellEvalErr::Code("#DIV/0!".into()));
            }
            let n = v1.len() as f64;
            let m1 = v1.iter().sum::<f64>() / n;
            let m2 = v2.iter().sum::<f64>() / n;
            let cov: f64 = v1
                .iter()
                .zip(v2.iter())
                .map(|(a, b)| (a - m1) * (b - m2))
                .sum();
            let s1: f64 = v1.iter().map(|a| (a - m1).powi(2)).sum();
            let s2: f64 = v2.iter().map(|b| (b - m2).powi(2)).sum();
            match upper_name {
                "CORREL" | "KORREL" => {
                    let denom = (s1 * s2).sqrt();
                    if denom < 1e-15 {
                        Err(CellEvalErr::Code("#DIV/0!".into()))
                    } else {
                        Ok(cov / denom)
                    }
                }
                // Excel SLOPE(known_y, known_x)
                "SLOPE" | "STEIGUNG" => {
                    if s2 < 1e-15 {
                        Err(CellEvalErr::Code("#DIV/0!".into()))
                    } else {
                        Ok(cov / s2)
                    }
                }
                _ => {
                    if s2 < 1e-15 {
                        Err(CellEvalErr::Code("#DIV/0!".into()))
                    } else {
                        let slope = cov / s2;
                        Ok(m1 - slope * m2)
                    }
                }
            }
        }
        _ => {
            let mut vals = Vec::new();
            for &a in &args {
                collect_range_numbers(a, cells, rows, cols, base_env, states, &mut vals)?;
            }
            match upper_name {
                "SUM" | "SUMME" => Ok(vals.iter().sum()),
                "COUNT" | "ANZAHL" => Ok(vals.len() as f64),
                "PRODUCT" | "PRODUKT" => {
                    if vals.is_empty() {
                        Ok(0.0)
                    } else {
                        Ok(vals.iter().product())
                    }
                }
                "SUMSQ" | "QUADRATESUMME" => Ok(vals.iter().map(|v| v * v).sum()),
                "AVERAGE" | "AVG" | "MITTELWERT" => {
                    if vals.is_empty() {
                        Err(CellEvalErr::Code("#DIV/0!".into()))
                    } else {
                        Ok(vals.iter().sum::<f64>() / (vals.len() as f64))
                    }
                }
                "MIN" => vals
                    .into_iter()
                    .reduce(f64::min)
                    .ok_or_else(|| CellEvalErr::Code("#WERT!".into())),
                "MAX" => vals
                    .into_iter()
                    .reduce(f64::max)
                    .ok_or_else(|| CellEvalErr::Code("#WERT!".into())),
                "MEDIAN" => {
                    if vals.is_empty() {
                        return Err(CellEvalErr::Code("#WERT!".into()));
                    }
                    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                    let mid = vals.len() / 2;
                    if vals.len() % 2 == 1 {
                        Ok(vals[mid])
                    } else {
                        Ok(0.5 * (vals[mid - 1] + vals[mid]))
                    }
                }
                "VAR" | "VARIANZ" => {
                    if vals.len() < 2 {
                        return Err(CellEvalErr::Code("#DIV/0!".into()));
                    }
                    let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
                    let ss: f64 = vals.iter().map(|v| (v - mean).powi(2)).sum();
                    Ok(ss / ((vals.len() - 1) as f64))
                }
                "STDEV" | "STABW" => {
                    if vals.len() < 2 {
                        return Err(CellEvalErr::Code("#DIV/0!".into()));
                    }
                    let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
                    let ss: f64 = vals.iter().map(|v| (v - mean).powi(2)).sum();
                    Ok((ss / ((vals.len() - 1) as f64)).sqrt())
                }
                _ => Err(CellEvalErr::Code("#NAME?".into())),
            }
        }
    }
}

fn eval_condition(
    cond_str: &str,
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
    states: &mut [Vec<VisitState>],
) -> Result<bool, CellEvalErr> {
    let normalized = cond_str.replace("<>", "!=").replace("==", "=");
    if let Some((lhs, rhs)) = normalized.split_once("!=") {
        let lv = eval_formula_expr(lhs, cells, rows, cols, base_env, states)?;
        let rv = eval_formula_expr(rhs, cells, rows, cols, base_env, states)?;
        return Ok((lv - rv).abs() > 1e-12);
    }

    let resolved = resolve_excel_calls_and_refs(&normalized, cells, rows, cols, base_env, states)?;
    match parse_statement(&resolved) {
        Ok(Statement::Comparison { lhs, op, rhs }) => {
            let lv = base_env
                .eval_real(&lhs)
                .map_err(|_| CellEvalErr::Code("#FEHLER!".into()))?;
            let rv = base_env
                .eval_real(&rhs)
                .map_err(|_| CellEvalErr::Code("#FEHLER!".into()))?;
            let res = match op {
                CompOp::Eq => (lv - rv).abs() <= 1e-12,
                CompOp::Lt => lv < rv,
                CompOp::Le => lv <= rv + 1e-12,
                CompOp::Gt => lv > rv,
                CompOp::Ge => lv >= rv - 1e-12,
            };
            Ok(res)
        }
        Ok(Statement::Expr(e)) => {
            let v = base_env
                .eval_real(&e)
                .map_err(|_| CellEvalErr::Code("#FEHLER!".into()))?;
            Ok(v.abs() > 1e-12)
        }
        _ => Err(CellEvalErr::Code("#FEHLER!".into())),
    }
}

fn resolve_excel_calls_and_refs(
    expr_str: &str,
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
    states: &mut [Vec<VisitState>],
) -> Result<String, CellEvalErr> {
    // 1. Resolve Excel function calls (outermost-left scan with recursive evaluation inside)
    let mut work = expr_str.trim().to_string();
    if work.starts_with('"') && work.ends_with('"') && work.len() >= 2 {
        return Err(CellEvalErr::TextResult(work[1..work.len() - 1].to_string()));
    }

    let mut cursor = 0;
    while cursor < work.len() {
        let bytes = work.as_bytes();
        if bytes[cursor].is_ascii_alphabetic() {
            let start = cursor;
            let mut end_ident = cursor;
            while end_ident < bytes.len()
                && (bytes[end_ident].is_ascii_alphanumeric() || bytes[end_ident] == b'_')
            {
                end_ident += 1;
            }
            if end_ident < bytes.len() && bytes[end_ident] == b'(' {
                let ident = &work[start..end_ident];
                let upper = ident.to_ascii_uppercase();
                // Find matching ')'
                let mut depth = 0_i32;
                let mut in_q = false;
                let mut close_idx = None;
                for (k, ch) in work[end_ident..].char_indices() {
                    match ch {
                        '"' => in_q = !in_q,
                        '(' if !in_q => depth += 1,
                        ')' if !in_q => {
                            depth -= 1;
                            if depth == 0 {
                                close_idx = Some(end_ident + k);
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                let close = close_idx.ok_or_else(|| CellEvalErr::Code("#FEHLER!".into()))?;
                if is_excel_special_fn(&upper) {
                    let inner = &work[end_ident + 1..close];
                    let val = eval_excel_fn(&upper, inner, cells, rows, cols, base_env, states)?;
                    let repl = format!("({:.15})", val);
                    work.replace_range(start..=close, &repl);
                    cursor = start + repl.len();
                    continue;
                }
            }
            cursor = end_ident;
            continue;
        }
        let ch = work[cursor..].chars().next().unwrap();
        cursor += ch.len_utf8();
    }

    // 2. Replace semicolons in regular math calls (e.g., `ncr(5; 2)`) with commas
    let work = work.replace(';', ", ");

    // 3. Substitute standalone cell references (`A1`, `$B$2`) with numeric values
    let bytes = work.as_bytes();
    let mut out = String::with_capacity(work.len() + 16);
    let mut i = 0;
    while i < bytes.len() {
        let prev = if i > 0 { Some(bytes[i - 1]) } else { None };
        let prev_is_ident = prev
            .map(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
            .unwrap_or(false);

        if !prev_is_ident && (bytes[i] == b'$' || bytes[i].is_ascii_alphabetic()) {
            let start = i;
            let mut j = i;
            if j < bytes.len() && bytes[j] == b'$' {
                j += 1;
            }
            let c_start = j;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            let c_len = j - c_start;
            let mut valid_cell = false;
            if (1..=2).contains(&c_len) {
                if j < bytes.len() && bytes[j] == b'$' {
                    j += 1;
                }
                let r_start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > r_start {
                    let next = bytes.get(j).copied();
                    let next_is_ident = next
                        .map(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'(' || b == b':')
                        .unwrap_or(false);
                    if !next_is_ident {
                        valid_cell = true;
                    }
                }
            }

            if valid_cell {
                let tok = &work[start..j];
                if let Some((rr, cc)) = parse_cell_ref(tok) {
                    let cv = eval_cell_recursive(rr, cc, cells, rows, cols, base_env, states);
                    let num = match cv {
                        CellValue::Empty => 0.0,
                        CellValue::Number(v) => v,
                        CellValue::Error(e) => return Err(CellEvalErr::Code(e)),
                        CellValue::Text(_) => return Err(CellEvalErr::Code("#WERT!".into())),
                    };
                    out.push_str(&format!("({:.15})", num));
                    i = j;
                    continue;
                }
            }
        }
        let ch = work[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    Ok(out)
}

fn eval_formula_expr(
    expr_str: &str,
    cells: &[Vec<SheetCell>],
    rows: usize,
    cols: usize,
    base_env: &EvalEnv,
    states: &mut [Vec<VisitState>],
) -> Result<f64, CellEvalErr> {
    let resolved = resolve_excel_calls_and_refs(expr_str, cells, rows, cols, base_env, states)?;
    match parse_statement(&resolved) {
        Ok(Statement::Expr(expr)) => base_env.eval_real(&expr).map_err(|e| {
            if e.to_lowercase().contains("division") {
                CellEvalErr::Code("#DIV/0!".into())
            } else {
                CellEvalErr::Code("#FEHLER!".into())
            }
        }),
        _ => Err(CellEvalErr::Code("#FEHLER!".into())),
    }
}

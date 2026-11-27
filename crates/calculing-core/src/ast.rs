use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnaryOp {
    Neg,
    Pos,
    Factorial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompOp {
    Eq,
    Lt,
    Le,
    Gt,
    Ge,
}

impl CompOp {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::Lt => "<",
            Self::Le => "≤",
            Self::Gt => ">",
            Self::Ge => "≥",
        }
    }

    pub fn check(self, lhs: f64, rhs: f64) -> bool {
        match self {
            Self::Eq => (lhs - rhs).abs() <= 1e-7,
            Self::Lt => lhs < rhs,
            Self::Le => lhs <= rhs,
            Self::Gt => lhs > rhs,
            Self::Ge => lhs >= rhs,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Number(f64),
    Var(String),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Compare {
        op: CompOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Tuple(Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Statement {
    FuncDef {
        name: String,
        params: Vec<String>,
        body: Expr,
    },
    Comparison {
        lhs: Expr,
        op: CompOp,
        rhs: Expr,
    },
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Bang,
    Degree,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Pipe,
    Comma,
    Sqrt,
    Cbrt,
    Comp(CompOp),
}

pub fn is_non_callable_coord_or_const(name: &str) -> bool {
    matches!(
        name,
        "x" | "y"
            | "z"
            | "t"
            | "u"
            | "v"
            | "pi"
            | "tau"
            | "e"
            | "phi"
            | "theta"
            | "alpha"
            | "beta"
            | "gamma_c"
            | "i"
            | "ans"
    )
}

pub fn is_builtin_constant(name: &str) -> bool {
    matches!(
        name,
        "pi" | "tau" | "e" | "phi" | "i" | "c_light" | "g_earth" | "avogadro" | "planck" | "boltzmann"
    )
}

pub fn is_builtin_function(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "sin"
            | "cos"
            | "tan"
            | "sec"
            | "csc"
            | "cot"
            | "asin"
            | "arcsin"
            | "acos"
            | "arccos"
            | "atan"
            | "arctan"
            | "atan2"
            | "sinh"
            | "cosh"
            | "tanh"
            | "asinh"
            | "acosh"
            | "atanh"
            | "sqrt"
            | "cbrt"
            | "root"
            | "abs"
            | "ln"
            | "log"
            | "log10"
            | "log2"
            | "exp"
            | "floor"
            | "ceil"
            | "round"
            | "fract"
            | "sign"
            | "sgn"
            | "sinc"
            | "fact"
            | "gamma"
            | "ncr"
            | "npr"
            | "gcd"
            | "ggt"
            | "lcm"
            | "kgv"
            | "mod"
            | "min"
            | "max"
            | "clamp"
            | "hypot"
            | "deg"
            | "rad"
            | "re"
            | "im"
            | "arg"
            | "conj"
            | "if"
            | "wenn"
            | "diff"
            | "ableitung"
            | "derivative"
            | "integrate"
            | "integral"
            | "int"
            | "stammfunktion"
            | "solve"
            | "loese"
            | "nullstelle"
            | "root_fn"
            | "roots"
            | "extremum"
            | "wendepunkt"
            | "inflectionpoint"
            | "tangente"
            | "tangent"
            | "taylor"
            | "taylorpolynom"
            | "limit"
            | "lim"
            | "grenzwert"
            | "sum"
            | "summe"
            | "prod"
            | "produkt"
            | "factor"
            | "frac"
            | "erf"
            | "normpdf"
            | "normcdf"
            | "binompdf"
            | "binomcdf"
            | "kreis"
            | "circle"
            | "abstand"
            | "distance"
            | "mittelpunkt"
            | "midpoint"
            | "schnittpunkt"
            | "intersect"
    )
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let mut chars = input.chars().peekable();
    let mut raw = Vec::new();

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        match ch {
            '+' => {
                chars.next();
                raw.push(Token::Plus);
            }
            '-' | '−' | '–' => {
                chars.next();
                raw.push(Token::Minus);
            }
            '*' | '×' | '·' | '⋅' => {
                chars.next();
                raw.push(Token::Star);
            }
            '/' | '÷' => {
                chars.next();
                raw.push(Token::Slash);
            }
            '%' => {
                chars.next();
                raw.push(Token::Percent);
            }
            '^' => {
                chars.next();
                raw.push(Token::Caret);
            }
            '!' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    return Err("Ungleich '!=' wird in Gleichungen nicht direkt geplottet".into());
                }
                raw.push(Token::Bang);
            }
            '°' => {
                chars.next();
                raw.push(Token::Degree);
            }
            '(' => {
                chars.next();
                raw.push(Token::LParen);
            }
            ')' => {
                chars.next();
                raw.push(Token::RParen);
            }
            '[' => {
                chars.next();
                raw.push(Token::LBracket);
            }
            ']' => {
                chars.next();
                raw.push(Token::RBracket);
            }
            '|' => {
                chars.next();
                raw.push(Token::Pipe);
            }
            ',' | ';' => {
                chars.next();
                raw.push(Token::Comma);
            }
            '√' => {
                chars.next();
                raw.push(Token::Sqrt);
            }
            '∛' => {
                chars.next();
                raw.push(Token::Cbrt);
            }
            '⁰' | '¹' | '²' | '³' | '⁴' | '⁵' | '⁶' | '⁷' | '⁸' | '⁹' => {
                let mut exp_val = 0.0;
                while let Some(&sc) = chars.peek() {
                    let digit = match sc {
                        '⁰' => Some(0.0),
                        '¹' => Some(1.0),
                        '²' => Some(2.0),
                        '³' => Some(3.0),
                        '⁴' => Some(4.0),
                        '⁵' => Some(5.0),
                        '⁶' => Some(6.0),
                        '⁷' => Some(7.0),
                        '⁸' => Some(8.0),
                        '⁹' => Some(9.0),
                        _ => None,
                    };
                    if let Some(d) = digit {
                        exp_val = exp_val * 10.0 + d;
                        chars.next();
                    } else {
                        break;
                    }
                }
                raw.push(Token::Caret);
                raw.push(Token::Number(exp_val));
            }
            '=' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                }
                raw.push(Token::Comp(CompOp::Eq));
            }
            '<' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    raw.push(Token::Comp(CompOp::Le));
                } else {
                    raw.push(Token::Comp(CompOp::Lt));
                }
            }
            '>' => {
                chars.next();
                if chars.peek() == Some(&'=') {
                    chars.next();
                    raw.push(Token::Comp(CompOp::Ge));
                } else {
                    raw.push(Token::Comp(CompOp::Gt));
                }
            }
            '≤' => {
                chars.next();
                raw.push(Token::Comp(CompOp::Le));
            }
            '≥' => {
                chars.next();
                raw.push(Token::Comp(CompOp::Ge));
            }
            'π' => {
                chars.next();
                raw.push(Token::Ident("pi".into()));
            }
            'τ' => {
                chars.next();
                raw.push(Token::Ident("tau".into()));
            }
            'φ' | 'ϕ' => {
                chars.next();
                raw.push(Token::Ident("phi".into()));
            }
            'θ' => {
                chars.next();
                raw.push(Token::Ident("theta".into()));
            }
            'α' => {
                chars.next();
                raw.push(Token::Ident("alpha".into()));
            }
            'β' => {
                chars.next();
                raw.push(Token::Ident("beta".into()));
            }
            '∞' => {
                chars.next();
                raw.push(Token::Number(f64::INFINITY));
            }
            c if c.is_ascii_digit() || c == '.' => {
                let mut s = String::new();
                let mut seen_dot = false;
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() {
                        s.push(d);
                        chars.next();
                    } else if d == '.' && !seen_dot {
                        seen_dot = true;
                        s.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if let Some(&e_ch) = chars.peek() {
                    if e_ch == 'e' || e_ch == 'E' {
                        let mut clone_it = chars.clone();
                        clone_it.next();
                        let next_valid = match clone_it.peek() {
                            Some(&c2) if c2.is_ascii_digit() => true,
                            Some(&c2) if c2 == '+' || c2 == '-' => {
                                clone_it.next();
                                matches!(clone_it.peek(), Some(&c3) if c3.is_ascii_digit())
                            }
                            _ => false,
                        };
                        if next_valid {
                            s.push(e_ch);
                            chars.next();
                            if let Some(&sign) = chars.peek() {
                                if sign == '+' || sign == '-' {
                                    s.push(sign);
                                    chars.next();
                                }
                            }
                            while let Some(&d) = chars.peek() {
                                if d.is_ascii_digit() {
                                    s.push(d);
                                    chars.next();
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                }
                let val: f64 = s
                    .parse()
                    .map_err(|_| format!("Ungültige Zahl: '{}'", s))?;
                raw.push(Token::Number(val));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut ident = String::new();
                while let Some(&ic) = chars.peek() {
                    if ic.is_alphanumeric() || ic == '_' {
                        ident.push(ic);
                        chars.next();
                    } else {
                        break;
                    }
                }
                raw.push(Token::Ident(ident));
            }
            other => {
                return Err(format!("Unerwartetes Zeichen: '{}'", other));
            }
        }
    }

    let resolved = resolve_pipes(&raw);
    Ok(insert_implicit_multiplication(resolved))
}

fn resolve_pipes(tokens: &[Token]) -> Vec<Token> {
    let total_pipes = tokens.iter().filter(|t| **t == Token::Pipe).count();
    if total_pipes == 0 || total_pipes % 2 != 0 {
        return tokens.to_vec();
    }
    let mut out = Vec::with_capacity(tokens.len() + total_pipes * 2);
    let mut open_pipes = 0usize;

    for (idx, tok) in tokens.iter().enumerate() {
        if *tok == Token::Pipe {
            let prev_is_value = if idx == 0 {
                false
            } else {
                matches!(
                    tokens[idx - 1],
                    Token::Number(_)
                        | Token::Ident(_)
                        | Token::RParen
                        | Token::RBracket
                        | Token::Bang
                        | Token::Degree
                )
            };

            if open_pipes > 0 && prev_is_value {
                out.push(Token::RParen);
                open_pipes -= 1;
            } else {
                out.push(Token::Ident("abs".into()));
                out.push(Token::LParen);
                open_pipes += 1;
            }
        } else {
            out.push(tok.clone());
        }
    }
    while open_pipes > 0 {
        out.push(Token::RParen);
        open_pipes -= 1;
    }
    out
}

fn insert_implicit_multiplication(tokens: Vec<Token>) -> Vec<Token> {
    let mut out = Vec::with_capacity(tokens.len() * 2);
    for i in 0..tokens.len() {
        let cur = &tokens[i];
        out.push(cur.clone());
        if i + 1 >= tokens.len() {
            break;
        }
        let next = &tokens[i + 1];

        let should_mul = match (cur, next) {
            (
                Token::Number(_),
                Token::Ident(_) | Token::LParen | Token::Sqrt | Token::Cbrt | Token::Number(_),
            ) => !matches!(next, Token::Number(_)),
            (
                Token::RParen | Token::RBracket | Token::Bang | Token::Degree,
                Token::Number(_) | Token::Ident(_) | Token::LParen | Token::Sqrt | Token::Cbrt,
            ) => true,
            (Token::Ident(_), Token::Sqrt | Token::Cbrt | Token::Number(_)) => true,
            (Token::Ident(_), Token::Ident(_)) => true,
            (Token::Ident(name), Token::LParen) => is_non_callable_coord_or_const(name),
            _ => false,
        };

        if should_mul {
            out.push(Token::Star);
        }
    }
    out
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let t = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(t)
        } else {
            None
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        if self.tokens.is_empty() {
            return Err("Leerer Ausdruck".into());
        }

        let mut depth = 0i32;
        let mut comp_idx = None;
        for (i, tok) in self.tokens.iter().enumerate() {
            match tok {
                Token::LParen | Token::LBracket => depth += 1,
                Token::RParen | Token::RBracket => depth -= 1,
                Token::Comp(op) if depth == 0 => {
                    comp_idx = Some((i, *op));
                    break;
                }
                _ => {}
            }
        }

        if let Some((idx, op)) = comp_idx {
            if idx == 0 || idx + 1 >= self.tokens.len() {
                return Err("Unvollständige Gleichung / Ungleichung".into());
            }
            let lhs_tokens = self.tokens[..idx].to_vec();
            let rhs_tokens = self.tokens[idx + 1..].to_vec();

            if op == CompOp::Eq {
                if let Some((fname, params)) = try_parse_func_header(&lhs_tokens) {
                    if !is_non_callable_coord_or_const(&fname) && !is_builtin_function(&fname) {
                        let mut rhs_parser = Parser::new(rhs_tokens);
                        let body = rhs_parser.parse_full_expr()?;
                        return Ok(Statement::FuncDef {
                            name: fname,
                            params,
                            body,
                        });
                    }
                }
            }

            let mut lp = Parser::new(lhs_tokens);
            let lhs = lp.parse_full_expr()?;
            let mut rp = Parser::new(rhs_tokens);
            let rhs = rp.parse_full_expr()?;
            return Ok(Statement::Comparison { lhs, op, rhs });
        }

        let expr = self.parse_full_expr()?;
        Ok(Statement::Expr(expr))
    }

    fn parse_full_expr(&mut self) -> Result<Expr, String> {
        let expr = self.parse_add_sub()?;
        if let Some(tok) = self.peek() {
            return Err(format!("Unerwartetes Token: {:?}", tok));
        }
        Ok(expr)
    }

    fn parse_add_sub(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_mul_div()?;
        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Plus => BinaryOp::Add,
                Token::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.next();
            let right = self.parse_mul_div()?;
            node = Expr::Binary {
                op,
                left: Box::new(node),
                right: Box::new(right),
            };
        }
        Ok(node)
    }

    fn parse_mul_div(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            let op = match tok {
                Token::Star => BinaryOp::Mul,
                Token::Slash => BinaryOp::Div,
                _ => break,
            };
            self.next();
            let right = self.parse_unary()?;
            node = Expr::Binary {
                op,
                left: Box::new(node),
                right: Box::new(right),
            };
        }
        Ok(node)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Minus) => {
                self.next();
                let inner = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(inner),
                })
            }
            Some(Token::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Token::Sqrt) => {
                self.next();
                let inner = self.parse_unary()?;
                Ok(Expr::Call {
                    name: "sqrt".into(),
                    args: vec![inner],
                })
            }
            Some(Token::Cbrt) => {
                self.next();
                let inner = self.parse_unary()?;
                Ok(Expr::Call {
                    name: "cbrt".into(),
                    args: vec![inner],
                })
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exp = self.parse_unary()?;
            Ok(Expr::Binary {
                op: BinaryOp::Pow,
                left: Box::new(base),
                right: Box::new(exp),
            })
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut node = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(Token::Bang) => {
                    self.next();
                    node = Expr::Unary {
                        op: UnaryOp::Factorial,
                        expr: Box::new(node),
                    };
                }
                Some(Token::Degree) => {
                    self.next();
                    node = Expr::Binary {
                        op: BinaryOp::Mul,
                        left: Box::new(node),
                        right: Box::new(Expr::Binary {
                            op: BinaryOp::Div,
                            left: Box::new(Expr::Var("pi".into())),
                            right: Box::new(Expr::Number(180.0)),
                        }),
                    };
                }
                Some(Token::Percent) => {
                    self.next();
                    node = Expr::Binary {
                        op: BinaryOp::Div,
                        left: Box::new(node),
                        right: Box::new(Expr::Number(100.0)),
                    };
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Token::Number(v)) => Ok(Expr::Number(v)),
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_inner_arg(&name)?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err(format!("Schließende Klammer ')' nach '{}(...' erwartet", name));
                    }
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Token::LParen) => {
                let first = self.parse_add_sub()?;
                if matches!(self.peek(), Some(Token::Comma)) {
                    let mut items = vec![first];
                    while matches!(self.peek(), Some(Token::Comma)) {
                        self.next();
                        items.push(self.parse_add_sub()?);
                    }
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err("Schließende Klammer ')' für Punkt/Tupel erwartet".into());
                    }
                    Ok(Expr::Tuple(items))
                } else {
                    if !matches!(self.next(), Some(Token::RParen)) {
                        return Err("Schließende Klammer ')' erwartet".into());
                    }
                    Ok(first)
                }
            }
            Some(Token::LBracket) => {
                let mut items = Vec::new();
                if !matches!(self.peek(), Some(Token::RBracket)) {
                    loop {
                        items.push(self.parse_add_sub()?);
                        if matches!(self.peek(), Some(Token::Comma)) {
                            self.next();
                        } else {
                            break;
                        }
                    }
                }
                if !matches!(self.next(), Some(Token::RBracket)) {
                    return Err("Schließende Klammer ']' erwartet".into());
                }
                Ok(Expr::Tuple(items))
            }
            Some(tok) => Err(format!("Unerwartetes Token im Ausdruck: {:?}", tok)),
            None => Err("Unerwartetes Ende des Ausdrucks".into()),
        }
    }

    /// Parses an argument inside a function call, supporting both `solve(lhs = rhs, x)` and
    /// GeoGebra piecewise conditions `Wenn(x < 0, -x, x^2)` / `Wenn(-2 <= x <= 3, x^2)`.
    fn parse_inner_arg(&mut self, fn_name: &str) -> Result<Expr, String> {
        let lhs = self.parse_add_sub()?;
        if let Some(Token::Comp(op)) = self.peek().cloned() {
            self.next();
            let mid = self.parse_add_sub()?;
            let lname = fn_name.to_ascii_lowercase();
            if matches!(lname.as_str(), "if" | "wenn") {
                // Support chained interval condition `-2 <= x <= 3`!
                if let Some(Token::Comp(op2)) = self.peek().cloned() {
                    self.next();
                    let rhs2 = self.parse_add_sub()?;
                    let c1 = Expr::Compare {
                        op,
                        left: Box::new(lhs),
                        right: Box::new(mid.clone()),
                    };
                    let c2 = Expr::Compare {
                        op: op2,
                        left: Box::new(mid),
                        right: Box::new(rhs2),
                    };
                    return Ok(Expr::Binary {
                        op: BinaryOp::Mul,
                        left: Box::new(c1),
                        right: Box::new(c2),
                    });
                }
                return Ok(Expr::Compare {
                    op,
                    left: Box::new(lhs),
                    right: Box::new(mid),
                });
            }
            if op == CompOp::Eq {
                return Ok(Expr::Binary {
                    op: BinaryOp::Sub,
                    left: Box::new(lhs),
                    right: Box::new(mid),
                });
            }
            return Ok(Expr::Compare {
                op,
                left: Box::new(lhs),
                right: Box::new(mid),
            });
        }
        Ok(lhs)
    }
}

fn try_parse_func_header(tokens: &[Token]) -> Option<(String, Vec<String>)> {
    if tokens.len() < 4 {
        return None;
    }
    let name = match &tokens[0] {
        Token::Ident(s) => s.clone(),
        _ => return None,
    };
    if tokens[1] != Token::LParen || *tokens.last()? != Token::RParen {
        return None;
    }
    let inner = &tokens[2..tokens.len() - 1];
    let mut params = Vec::new();
    for (idx, tok) in inner.iter().enumerate() {
        if idx % 2 == 0 {
            match tok {
                Token::Ident(p) => params.push(p.clone()),
                _ => return None,
            }
        } else if *tok != Token::Comma {
            return None;
        }
    }
    if params.is_empty() {
        None
    } else {
        Some((name, params))
    }
}

pub fn parse_statement(input: &str) -> Result<Statement, String> {
    let tokens = tokenize(input)?;
    let mut parser = Parser::new(tokens);
    parser.parse_statement()
}

pub fn parse_expr(input: &str) -> Result<Expr, String> {
    let tokens = tokenize(input)?;
    let mut parser = Parser::new(tokens);
    parser.parse_full_expr()
}

impl Expr {
    pub fn collect_free_vars(&self, out: &mut BTreeSet<String>) {
        match self {
            Expr::Number(_) => {}
            Expr::Var(v) => {
                if !is_builtin_constant(v) {
                    out.insert(v.clone());
                }
            }
            Expr::Unary { expr, .. } => expr.collect_free_vars(out),
            Expr::Binary { left, right, .. } | Expr::Compare { left, right, .. } => {
                left.collect_free_vars(out);
                right.collect_free_vars(out);
            }
            Expr::Call { args, .. } | Expr::Tuple(args) => {
                for a in args {
                    a.collect_free_vars(out);
                }
            }
        }
    }

    pub fn precedence(&self) -> u8 {
        match self {
            Expr::Compare { .. } => 0,
            Expr::Binary { op, .. } => match op {
                BinaryOp::Add | BinaryOp::Sub => 1,
                BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => 2,
                BinaryOp::Pow => 4,
            },
            Expr::Unary { op, .. } => match op {
                UnaryOp::Neg | UnaryOp::Pos => 3,
                UnaryOp::Factorial => 5,
            },
            _ => 6,
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Number(n) => {
                if (n.fract()).abs() < 1e-12 && n.abs() < 1e15 {
                    write!(f, "{:.0}", n)
                } else {
                    write!(f, "{}", format_clean_f64(*n))
                }
            }
            Expr::Var(v) => match v.as_str() {
                "pi" => write!(f, "π"),
                "tau" => write!(f, "τ"),
                "theta" => write!(f, "θ"),
                "phi" => write!(f, "φ"),
                "alpha" => write!(f, "α"),
                "beta" => write!(f, "β"),
                _ => write!(f, "{}", v),
            },
            Expr::Unary { op, expr } => match op {
                UnaryOp::Neg => {
                    if expr.precedence() <= 2 {
                        write!(f, "-({})", expr)
                    } else {
                        write!(f, "-{}", expr)
                    }
                }
                UnaryOp::Pos => write!(f, "{}", expr),
                UnaryOp::Factorial => {
                    if expr.precedence() < 6 {
                        write!(f, "({})!", expr)
                    } else {
                        write!(f, "{}!", expr)
                    }
                }
            },
            Expr::Compare { op, left, right } => {
                write!(f, "{} {} {}", left, op.as_str(), right)
            }
            Expr::Binary { op, left, right } => {
                let my_prec = self.precedence();
                let l_str = if left.precedence() < my_prec {
                    format!("({})", left)
                } else {
                    format!("{}", left)
                };
                let r_needs_paren = match op {
                    BinaryOp::Sub | BinaryOp::Div => right.precedence() <= my_prec,
                    BinaryOp::Pow => right.precedence() < my_prec,
                    _ => right.precedence() < my_prec,
                };
                let r_str = if r_needs_paren {
                    format!("({})", right)
                } else {
                    format!("{}", right)
                };
                let sym = match op {
                    BinaryOp::Add => " + ",
                    BinaryOp::Sub => " - ",
                    BinaryOp::Mul => " · ",
                    BinaryOp::Div => " / ",
                    BinaryOp::Rem => " % ",
                    BinaryOp::Pow => "^",
                };
                write!(f, "{}{}{}", l_str, sym, r_str)
            }
            Expr::Call { name, args } => {
                let joined: Vec<String> = args.iter().map(|a| format!("{}", a)).collect();
                write!(f, "{}({})", name, joined.join(", "))
            }
            Expr::Tuple(items) => {
                let joined: Vec<String> = items.iter().map(|a| format!("{}", a)).collect();
                write!(f, "({})", joined.join(", "))
            }
        }
    }
}

pub fn format_clean_f64(v: f64) -> String {
    if v.is_nan() {
        return "undefiniert".into();
    }
    if v.is_infinite() {
        return if v.is_sign_positive() {
            "∞".into()
        } else {
            "-∞".into()
        };
    }
    if v.abs() < 1e-13 {
        return "0".into();
    }
    if v.abs() >= 1e10 || (v.abs() < 1e-4 && v != 0.0) {
        return format!("{:.6e}", v);
    }
    let rounded = (v * 1e10).round() / 1e10;
    if (rounded - rounded.round()).abs() < 1e-11 {
        format!("{:.0}", rounded.round())
    } else {
        let s = format!("{:.8}", rounded);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

use crate::theme::{ACCENT_GOLD, ACCENT_TEAL};
use egui::{Button, Color32, RichText, Ui, Vec2};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeypadAction {
    None,
    Insert(&'static str),
    Backspace,
    Clear,
    Submit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeypadTab {
    #[default]
    Main,
    Functions,
    CalculusCas,
    GreekConsts,
}

pub fn render_math_keypad(ui: &mut Ui, tab: &mut KeypadTab, dark_mode: bool) -> KeypadAction {
    let mut action = KeypadAction::None;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Mathematische Tastatur")
                .strong()
                .size(12.5)
                .color(if dark_mode { ACCENT_GOLD } else { Color32::from_rgb(15, 118, 110) }),
        );
        ui.separator();
        ui.selectable_value(tab, KeypadTab::Main, "123 & Algebra");
        ui.selectable_value(tab, KeypadTab::Functions, "sin / log / hyp");
        ui.selectable_value(tab, KeypadTab::CalculusCas, "∫  d/dx  CAS");
        ui.selectable_value(tab, KeypadTab::GreekConsts, "π  θ  Konstanten");
    });

    ui.add_space(4.0);

    let key_size = Vec2::new(54.0, 30.0);
    let wide_size = Vec2::new(82.0, 30.0);

    match tab {
        KeypadTab::Main => {
            let rows: [&[(&str, &str)]; 4] = [
                &[
                    ("x", "x"),
                    ("y", "y"),
                    ("z", "z"),
                    ("x²", "^2"),
                    ("x^n", "^"),
                    ("√", "sqrt("),
                    ("|x|", "|"),
                    ("7", "7"),
                    ("8", "8"),
                    ("9", "9"),
                    ("÷", "/"),
                    ("(", "("),
                    (")", ")"),
                ],
                &[
                    ("π", "π"),
                    ("e", "e"),
                    ("i", "i"),
                    ("x³", "^3"),
                    ("1/x", "^(-1)"),
                    ("∛", "cbrt("),
                    ("n!", "!"),
                    ("4", "4"),
                    ("5", "5"),
                    ("6", "6"),
                    ("×", "*"),
                    ("<", "<"),
                    (">", ">"),
                ],
                &[
                    ("sin", "sin("),
                    ("cos", "cos("),
                    ("tan", "tan("),
                    ("ln", "ln("),
                    ("log", "log10("),
                    ("e^x", "exp("),
                    ("°", "°"),
                    ("1", "1"),
                    ("2", "2"),
                    ("3", "3"),
                    ("−", "-"),
                    ("≤", "<="),
                    ("≥", ">="),
                ],
                &[
                    ("ans", "ans"),
                    ("t", "t"),
                    ("θ", "θ"),
                    (",", ", "),
                    ("=", " = "),
                    ("%", "%"),
                    ("±", "-"),
                    ("0", "0"),
                    (".", "."),
                    ("10^x", "10^"),
                    ("+", "+"),
                ],
            ];

            for (r_idx, row) in rows.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    for &(label, insert) in *row {
                        let is_num = label.chars().all(|c| c.is_ascii_digit() || c == '.');
                        let btn = if is_num {
                            Button::new(RichText::new(label).strong().monospace().size(14.0))
                        } else {
                            Button::new(RichText::new(label).monospace().size(13.0))
                        };
                        if ui.add_sized(key_size, btn).clicked() {
                            action = KeypadAction::Insert(insert);
                        }
                    }
                    if r_idx == 3 {
                        if ui
                            .add_sized(
                                key_size,
                                Button::new(RichText::new("AC").strong()),
                            )
                            .clicked()
                        {
                            action = KeypadAction::Clear;
                        }
                        if ui
                            .add_sized(
                                key_size,
                                Button::new(RichText::new("Del").strong()),
                            )
                            .clicked()
                        {
                            action = KeypadAction::Backspace;
                        }
                        if ui
                            .add_sized(
                                key_size,
                                Button::new(
                                    RichText::new("Enter")
                                        .strong()
                                        .color(if dark_mode { Color32::BLACK } else { Color32::WHITE }),
                                )
                                .fill(if dark_mode { ACCENT_GOLD } else { ACCENT_TEAL }),
                            )
                            .clicked()
                        {
                            action = KeypadAction::Submit;
                        }
                    }
                });
            }
        }
        KeypadTab::Functions => {
            let groups: &[(&str, &str)] = &[
                ("sin(x)", "sin("),
                ("cos(x)", "cos("),
                ("tan(x)", "tan("),
                ("cot(x)", "cot("),
                ("sec(x)", "sec("),
                ("csc(x)", "csc("),
                ("arcsin", "asin("),
                ("arccos", "acos("),
                ("arctan", "atan("),
                ("atan2", "atan2("),
                ("sinh(x)", "sinh("),
                ("cosh(x)", "cosh("),
                ("tanh(x)", "tanh("),
                ("asinh", "asinh("),
                ("acosh", "acosh("),
                ("atanh", "atanh("),
                ("sinc(x)", "sinc("),
                ("ln(x)", "ln("),
                ("log₁₀", "log10("),
                ("log₂", "log2("),
                ("floor", "floor("),
                ("ceil", "ceil("),
                ("round", "round("),
                ("sgn(x)", "sgn("),
                ("nCr", "ncr("),
                ("nPr", "npr("),
                ("ggT", "gcd("),
                ("kgV", "lcm("),
                ("mod", "mod("),
                ("erf(x)", "erf("),
                ("Re(z)", "re("),
                ("Im(z)", "im("),
                ("conj(z)", "conj("),
            ];
            ui.horizontal_wrapped(|ui| {
                for &(lbl, ins) in groups {
                    if ui
                        .add_sized(wide_size, Button::new(RichText::new(lbl).monospace()))
                        .clicked()
                    {
                        action = KeypadAction::Insert(ins);
                    }
                }
            });
        }
        KeypadTab::CalculusCas => {
            let cas_items: &[(&str, &str)] = &[
                ("d/dx Ableitung", "diff(x^3 + sin(x), x)"),
                ("d²/dx² 2. Abl.", "diff(sin(x^2), x, 2)"),
                ("∫ Integral [a,b]", "integrate(x^2, x, 0, 3)"),
                ("solve(...) Lösen", "solve(x^2 - 5x + 6 = 0, x)"),
                ("Taylor-Polynom", "taylor(sin(x), x, 0, 5)"),
                ("lim Grenzwert", "limit(sin(x)/x, x, 0)"),
                ("∑ Summe", "sum(k^2, k, 1, 10)"),
                ("∏ Produkt", "prod(k, k, 1, 6)"),
                ("Primfaktoren", "factor(2520)"),
                ("Exakter Bruch", "frac(0.375)"),
                ("f(x) definieren", "f(x) = x^2 - 2x + 1"),
                ("Normalverteilung Φ", "normcdf(1.96, 0, 1)"),
            ];
            ui.horizontal_wrapped(|ui| {
                for &(lbl, ins) in cas_items {
                    if ui
                        .add_sized(
                            Vec2::new(148.0, 30.0),
                            Button::new(RichText::new(lbl).size(12.5)),
                        )
                        .clicked()
                    {
                        action = KeypadAction::Insert(ins);
                    }
                }
            });
        }
        KeypadTab::GreekConsts => {
            let items: &[(&str, &str)] = &[
                ("π (Pi)", "π"),
                ("τ (2π)", "τ"),
                ("e (Euler)", "e"),
                ("φ (Goldener Schnitt)", "φ"),
                ("θ (Theta)", "θ"),
                ("α (Alpha)", "α"),
                ("β (Beta)", "β"),
                ("∞ (Unendlich)", "∞"),
                ("c (Licht m/s)", "c_light"),
                ("g (Erde m/s²)", "g_earth"),
                ("h (Planck)", "planck"),
                ("N_A (Avogadro)", "avogadro"),
                ("k_B (Boltzmann)", "boltzmann"),
            ];
            ui.horizontal_wrapped(|ui| {
                for &(lbl, ins) in items {
                    if ui
                        .add_sized(Vec2::new(132.0, 30.0), Button::new(RichText::new(lbl).size(12.5)))
                        .clicked()
                    {
                        action = KeypadAction::Insert(ins);
                    }
                }
            });
        }
    }

    action
}

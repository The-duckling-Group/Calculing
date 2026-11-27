use crate::theme::{accent_fill, border_hairline, text_muted};
use egui::{Button, Color32, CornerRadius, Frame, Grid, Margin, RichText, Stroke, Ui, Vec2};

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
    NumAlgebra,
    Functions,
    CalculusGeo,
    GreekSymbols,
}

/// Renders a clean, hardware-structured Desmos/GeoGebra 3-Zone Virtual Mathematical Keyboard.
pub fn render_math_keypad(ui: &mut Ui, tab: &mut KeypadTab, dark_mode: bool) -> KeypadAction {
    let mut action = KeypadAction::None;

    ui.horizontal(|ui| {
        ui.selectable_value(tab, KeypadTab::NumAlgebra, "123  Algebra");
        ui.selectable_value(tab, KeypadTab::Functions, "f(x)  Funktionen");
        ui.selectable_value(tab, KeypadTab::CalculusGeo, "∫  Analysis & GeoGebra");
        ui.selectable_value(tab, KeypadTab::GreekSymbols, "αβγ  Symbole & Konstanten");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("Strg+K zum Ausblenden")
                    .size(11.0)
                    .color(text_muted(dark_mode)),
            );
        });
    });

    ui.add_space(4.0);

    let alg_bg = if dark_mode {
        Color32::from_rgb(30, 34, 44)
    } else {
        Color32::from_rgb(241, 245, 249)
    };
    let num_bg = if dark_mode {
        Color32::from_rgb(39, 45, 58)
    } else {
        Color32::from_rgb(255, 255, 255)
    };
    let op_bg = if dark_mode {
        Color32::from_rgb(33, 39, 52)
    } else {
        Color32::from_rgb(233, 239, 248)
    };
    let stroke = Stroke::new(1.0, border_hairline(dark_mode));

    let k_alg = Vec2::new(52.0, 32.0);
    let k_num = Vec2::new(56.0, 32.0);
    let k_ctrl = Vec2::new(56.0, 32.0);

    match tab {
        KeypadTab::NumAlgebra => {
            ui.horizontal_top(|ui| {
                // ZONE 1: Left Algebra & Variables Pad (5x4)
                Grid::new("kp_zone_algebra")
                    .spacing([5.0, 5.0])
                    .show(ui, |ui| {
                        let alg_rows: [[(&str, &str); 5]; 4] = [
                            [("x", "x"), ("y", "y"), ("z", "z"), ("t", "t"), ("π", "π")],
                            [
                                ("a²", "^2"),
                                ("a³", "^3"),
                                ("aⁿ", "^"),
                                ("√", "sqrt("),
                                ("³√", "cbrt("),
                            ],
                            [
                                ("|a|", "|"),
                                ("1/x", "^(-1)"),
                                ("(", "("),
                                (")", ")"),
                                (",", ", "),
                            ],
                            [
                                ("<", " < "),
                                (">", " > "),
                                ("≤", " <= "),
                                ("≥", " >= "),
                                ("°", "°"),
                            ],
                        ];
                        for row in alg_rows {
                            for (lbl, ins) in row {
                                let btn = Button::new(RichText::new(lbl).size(13.5))
                                    .fill(alg_bg)
                                    .stroke(stroke)
                                    .corner_radius(CornerRadius::same(6));
                                if ui.add_sized(k_alg, btn).clicked() {
                                    action = KeypadAction::Insert(ins);
                                }
                            }
                            ui.end_row();
                        }
                    });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                // ZONE 2: Center High-Contrast Numpad & Basic Operators (4x4)
                Grid::new("kp_zone_numpad")
                    .spacing([5.0, 5.0])
                    .show(ui, |ui| {
                        let num_rows: [[(&str, &str, bool); 4]; 4] = [
                            [("7", "7", true), ("8", "8", true), ("9", "9", true), ("÷", " / ", false)],
                            [("4", "4", true), ("5", "5", true), ("6", "6", true), ("×", " * ", false)],
                            [("1", "1", true), ("2", "2", true), ("3", "3", true), ("−", " - ", false)],
                            [("0", "0", true), (".", ".", true), ("=", " = ", false), ("+", " + ", false)],
                        ];
                        for row in num_rows {
                            for (lbl, ins, is_digit) in row {
                                let fill = if is_digit { num_bg } else { op_bg };
                                let btn = Button::new(RichText::new(lbl).strong().size(14.5))
                                    .fill(fill)
                                    .stroke(stroke)
                                    .corner_radius(CornerRadius::same(6));
                                if ui.add_sized(k_num, btn).clicked() {
                                    action = KeypadAction::Insert(ins);
                                }
                            }
                            ui.end_row();
                        }
                    });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                // ZONE 3: Right Constants, Edit & Primary Enter Action (3x4 Grid — pixel-aligned!)
                Grid::new("kp_zone_ctrl")
                    .spacing([5.0, 5.0])
                    .show(ui, |ui| {
                        for (lbl, ins) in [("e", "e"), ("i", "i"), ("ans", "ans")] {
                            let b = Button::new(RichText::new(lbl).size(13.0))
                                .fill(alg_bg)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(6));
                            if ui.add_sized(k_ctrl, b).clicked() {
                                action = KeypadAction::Insert(ins);
                            }
                        }
                        ui.end_row();

                        for (lbl, ins) in [("sin", "sin("), ("cos", "cos("), ("tan", "tan(")] {
                            let b = Button::new(RichText::new(lbl).size(13.0))
                                .fill(alg_bg)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(6));
                            if ui.add_sized(k_ctrl, b).clicked() {
                                action = KeypadAction::Insert(ins);
                            }
                        }
                        ui.end_row();

                        for (lbl, ins) in [("ln", "ln("), ("n!", "!"), ("%", "%")] {
                            let b = Button::new(RichText::new(lbl).size(13.0))
                                .fill(alg_bg)
                                .stroke(stroke)
                                .corner_radius(CornerRadius::same(6));
                            if ui.add_sized(k_ctrl, b).clicked() {
                                action = KeypadAction::Insert(ins);
                            }
                        }
                        ui.end_row();

                        let ac_btn = Button::new(RichText::new("AC").strong().size(13.0))
                            .fill(op_bg)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(6));
                        if ui.add_sized(k_ctrl, ac_btn).clicked() {
                            action = KeypadAction::Clear;
                        }
                        let bs_btn = Button::new(RichText::new("⌫").strong().size(14.0))
                            .fill(op_bg)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(6));
                        if ui.add_sized(k_ctrl, bs_btn).clicked() {
                            action = KeypadAction::Backspace;
                        }
                        let enter_btn = Button::new(
                            RichText::new("⏎")
                                .strong()
                                .size(14.5)
                                .color(Color32::WHITE),
                        )
                        .fill(accent_fill(dark_mode))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add_sized(k_ctrl, enter_btn).clicked() {
                            action = KeypadAction::Submit;
                        }
                        ui.end_row();
                    });
            });
        }

        KeypadTab::Functions => {
            let fn_size = Vec2::new(78.0, 31.0);
            let rows: [&[(&str, &str)]; 4] = [
                &[
                    ("sin(x)", "sin("),
                    ("cos(x)", "cos("),
                    ("tan(x)", "tan("),
                    ("cot(x)", "cot("),
                    ("sec(x)", "sec("),
                    ("csc(x)", "csc("),
                    ("sinc(x)", "sinc("),
                    ("sgn(x)", "sgn("),
                ],
                &[
                    ("arcsin", "asin("),
                    ("arccos", "acos("),
                    ("arctan", "atan("),
                    ("atan2", "atan2("),
                    ("sinh(x)", "sinh("),
                    ("cosh(x)", "cosh("),
                    ("tanh(x)", "tanh("),
                    ("erf(x)", "erf("),
                ],
                &[
                    ("ln(x)", "ln("),
                    ("log₁₀", "log10("),
                    ("log₂", "log2("),
                    ("eˣ", "exp("),
                    ("10ˣ", "10^"),
                    ("ⁿ√x", "root("),
                    ("floor", "floor("),
                    ("ceil", "ceil("),
                ],
                &[
                    ("nCr", "ncr("),
                    ("nPr", "npr("),
                    ("ggT", "gcd("),
                    ("kgV", "lcm("),
                    ("mod", "mod("),
                    ("Re(z)", "re("),
                    ("Im(z)", "im("),
                    ("conj(z)", "conj("),
                ],
            ];
            Grid::new("kp_fns_grid").spacing([6.0, 5.0]).show(ui, |ui| {
                for row in rows {
                    for &(lbl, ins) in row {
                        let b = Button::new(RichText::new(lbl).size(12.8))
                            .fill(alg_bg)
                            .stroke(stroke);
                        if ui.add_sized(fn_size, b).clicked() {
                            action = KeypadAction::Insert(ins);
                        }
                    }
                    ui.end_row();
                }
            });
        }

        KeypadTab::CalculusGeo => {
            let cmd_size = Vec2::new(152.0, 31.0);
            let rows: [&[(&str, &str)]; 4] = [
                &[
                    ("Ableitung(f)", "Ableitung("),
                    ("Stammfunktion(f)", "Stammfunktion("),
                    ("Integral(f, a, b)", "Integral(x^2, 0, 2)"),
                    ("Tangente(x₀, f)", "Tangente(1, f)"),
                ],
                &[
                    ("Nullstelle(f)", "Nullstelle("),
                    ("Extremum(f)", "Extremum("),
                    ("Wendepunkt(f)", "Wendepunkt("),
                    ("Schnittpunkt(f, g)", "Schnittpunkt(f, g)"),
                ],
                &[
                    ("Gleichung lösen", "solve("),
                    ("Taylorpolynom", "Taylorpolynom(sin(x), 0, 5)"),
                    ("Grenzwert lim", "Grenzwert(sin(x)/x, 0)"),
                    ("Wenn(Bed, Dann, Sonst)", "Wenn(x < 0, -x, x^2)"),
                ],
                &[
                    ("Summe ∑", "Summe(k^2, k, 1, 10)"),
                    ("Produkt ∏", "Produkt(k, k, 1, 6)"),
                    ("Kreis((m_x, m_y), r)", "Kreis((0, 0), 3)"),
                    ("Primfaktoren", "factor("),
                ],
            ];
            Grid::new("kp_cas_grid").spacing([6.0, 5.0]).show(ui, |ui| {
                for row in rows {
                    for &(lbl, ins) in row {
                        let b = Button::new(RichText::new(lbl).size(12.5))
                            .fill(alg_bg)
                            .stroke(stroke);
                        if ui.add_sized(cmd_size, b).clicked() {
                            action = KeypadAction::Insert(ins);
                        }
                    }
                    ui.end_row();
                }
            });
        }

        KeypadTab::GreekSymbols => {
            let sym_size = Vec2::new(118.0, 31.0);
            let items: &[(&str, &str)] = &[
                ("π  Pi", "π"),
                ("τ  2π", "τ"),
                ("e  Euler", "e"),
                ("φ  Goldener Schn.", "φ"),
                ("θ  Theta", "θ"),
                ("α  Alpha", "α"),
                ("β  Beta", "β"),
                ("∞  Unendlich", "∞"),
                ("c  Lichtgeschw.", "c_light"),
                ("g  Erdbeschl.", "g_earth"),
                ("h  Planck", "planck"),
                ("N_A  Avogadro", "avogadro"),
            ];
            Frame::NONE.inner_margin(Margin::ZERO).show(ui, |ui| {
                Grid::new("kp_sym_grid").spacing([6.0, 5.0]).show(ui, |ui| {
                    for (idx, &(lbl, ins)) in items.iter().enumerate() {
                        let b = Button::new(RichText::new(lbl).size(12.5))
                            .fill(alg_bg)
                            .stroke(stroke);
                        if ui.add_sized(sym_size, b).clicked() {
                            action = KeypadAction::Insert(ins);
                        }
                        if (idx + 1) % 6 == 0 {
                            ui.end_row();
                        }
                    }
                });
            });
        }
    }

    action
}

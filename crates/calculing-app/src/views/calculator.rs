use crate::theme::{
    accent_fill, accent_primary, border_hairline, card_frame, section_heading, text_muted,
    text_primary,
};
use calculing_core::ast::format_clean_f64;
use calculing_core::eval::{AngleUnit, CasOutput, EvalEnv};
use egui::{
    Align, Button, CentralPanel, Color32, ComboBox, CornerRadius, FontId, Frame, Grid, Key, Layout,
    Margin, Panel, RichText, ScrollArea, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalcTapeItem {
    pub expr: String,
    pub primary: String,
    pub exact: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NormalCalculatorState {
    pub input: String,
    pub last_output: Option<CasOutput>,
    pub last_error: Option<String>,
    pub tape: Vec<CalcTapeItem>,
    pub inv_mode: bool,
    pub hyp_mode: bool,
    pub eng_notation: bool,
}

impl NormalCalculatorState {
    pub fn evaluate_submit(&mut self, env: &mut EvalEnv) {
        let trimmed = self.input.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        match env.execute_interactive(&trimmed) {
            Ok(out) => {
                self.tape.push(CalcTapeItem {
                    expr: trimmed,
                    primary: out.primary.clone(),
                    exact: out.secondary.clone(),
                });
                self.last_output = Some(out);
                self.last_error = None;
            }
            Err(e) => {
                self.last_error = Some(e);
            }
        }
    }

    fn format_display_number(&self, out: &CasOutput) -> String {
        if self.eng_notation {
            if let Some(c) = out.numeric {
                if c.is_real() && c.re != 0.0 && c.re.is_finite() {
                    let exp3 = (c.re.abs().log10().floor() as i32).div_euclid(3) * 3;
                    let mant = c.re / 10.0_f64.powi(exp3);
                    return format!("{} × 10^{}", format_clean_f64(mant), exp3);
                }
            }
        }
        out.primary.clone()
    }

    fn toggle_sign(&mut self) {
        let t = self.input.trim();
        if t.is_empty() {
            self.input.push('-');
        } else if let Some(stripped) = t.strip_prefix("-(").and_then(|s| s.strip_suffix(')')) {
            self.input = stripped.to_string();
        } else if let Some(stripped) = t.strip_prefix('-') {
            self.input = stripped.to_string();
        } else {
            self.input = format!("-({})", t);
        }
    }

    /// Renders the flagship Standard & Scientific All-in-One Calculator; returns `Some(expr)` if user sends an expression to 2D Graph.
    pub fn ui(&mut self, ui: &mut Ui, env: &mut EvalEnv, dark_mode: bool) -> Option<String> {
        let mut open_in_2d: Option<String> = None;

        // Right Calculation Tape & Memory Sidebar (clean, starts empty!)
        Panel::right("normal_calc_tape")
            .default_size(310.0)
            .min_size(240.0)
            .max_size(420.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(section_heading("VERLAUF", dark_mode));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.tape.is_empty() && ui.small_button("Leeren").clicked() {
                            self.tape.clear();
                        }
                    });
                });
                ui.separator();

                if self.tape.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("Noch keine Berechnungen")
                                .size(12.5)
                                .color(text_muted(dark_mode)),
                        );
                    });
                } else {
                    ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for item in self.tape.iter().rev() {
                                card_frame(dark_mode).show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .link(
                                                RichText::new(&item.expr)
                                                    .monospace()
                                                    .size(12.5)
                                                    .color(text_muted(dark_mode)),
                                            )
                                            .on_hover_text("Ausdruck in Eingabe übernehmen")
                                            .clicked()
                                        {
                                            self.input = item.expr.clone();
                                        }
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if item.expr.contains('x')
                                                && ui
                                                    .small_button("Graph")
                                                    .on_hover_text("Im 2D-Grafikrechner öffnen")
                                                    .clicked()
                                            {
                                                open_in_2d = Some(item.expr.clone());
                                            }
                                            if ui
                                                .small_button("Kopieren")
                                                .clicked()
                                            {
                                                ui.ctx().copy_text(item.primary.clone());
                                            }
                                        });
                                    });

                                    if ui
                                        .link(
                                            RichText::new(format!("= {}", item.primary))
                                                .monospace()
                                                .strong()
                                                .size(15.5)
                                                .color(text_primary(dark_mode)),
                                        )
                                        .on_hover_text("Ergebnis einfügen")
                                        .clicked()
                                    {
                                        self.input.push_str(&item.primary);
                                    }
                                    if let Some(ex) = &item.exact {
                                        ui.label(
                                            RichText::new(ex)
                                                .monospace()
                                                .size(11.5)
                                                .color(accent_primary(dark_mode)),
                                        );
                                    }
                                });
                                ui.add_space(4.0);
                            }
                        });
                }
            });

        // Main Scientific & Standard Calculator Console
        CentralPanel::default().show(ui, |ui| {
            let max_w = ui.available_width().min(860.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(max_w);
                ui.add_space(4.0);

                // 1. CALCULATOR DISPLAY PANEL
                let disp_fill = if dark_mode {
                    Color32::from_rgb(15, 18, 24)
                } else {
                    Color32::from_rgb(255, 255, 255)
                };
                Frame::NONE
                    .fill(disp_fill)
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        // Top Status & Angle Mode Bar
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut env.angle_unit, AngleUnit::Degrees, "DEG");
                            ui.selectable_value(&mut env.angle_unit, AngleUnit::Radians, "RAD");
                            ui.selectable_value(&mut env.angle_unit, AngleUnit::Gradians, "GON");
                            ui.separator();
                            ui.toggle_value(&mut self.eng_notation, "ENG");

                            if env.memory.abs() > 1e-14 {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!("M = {}", format_clean_f64(env.memory)))
                                        .monospace()
                                        .size(12.0)
                                        .color(accent_primary(dark_mode)),
                                );
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("ANS = {}", env.ans.format_pretty()))
                                        .monospace()
                                        .size(12.0)
                                        .color(text_muted(dark_mode)),
                                );
                            });
                        });

                        ui.add_space(6.0);

                        // Expression Input Line
                        let te = TextEdit::singleline(&mut self.input)
                            .hint_text("0")
                            .font(FontId::monospace(20.0))
                            .frame(Frame::NONE)
                            .desired_width(f32::INFINITY);
                        let resp = ui.add(te);
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.evaluate_submit(env);
                            resp.request_focus();
                        }
                        if ui.input(|i| i.key_pressed(Key::Escape)) {
                            self.input.clear();
                            self.last_error = None;
                        }

                        ui.separator();

                        // Live Instant Evaluation Preview / Output Readout
                        let live_preview = if !self.input.trim().is_empty() {
                            let mut temp_env = env.clone();
                            temp_env.execute_interactive(&self.input).ok()
                        } else {
                            self.last_output.clone()
                        };

                        ui.allocate_ui(Vec2::new(ui.available_width(), 38.0), |ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(err) = &self.last_error {
                                    ui.colored_label(
                                        Color32::from_rgb(239, 68, 68),
                                        RichText::new(err).size(14.0),
                                    );
                                } else if let Some(out) = &live_preview {
                                    ui.label(
                                        RichText::new(self.format_display_number(out))
                                            .monospace()
                                            .strong()
                                            .size(28.0)
                                            .color(text_primary(dark_mode)),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("0")
                                            .monospace()
                                            .strong()
                                            .size(28.0)
                                            .color(text_muted(dark_mode)),
                                    );
                                }
                            });
                        });

                        // Secondary exact fraction / surd / π / symbolic insight
                        ui.allocate_ui(Vec2::new(ui.available_width(), 20.0), |ui| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(out) = &live_preview {
                                    if let Some(sec) = &out.secondary {
                                        ui.label(
                                            RichText::new(sec)
                                                .monospace()
                                                .size(13.0)
                                                .color(accent_primary(dark_mode)),
                                        );
                                    }
                                }
                            });
                        });
                    });

                ui.add_space(8.0);

                // 2. MEMORY, MODIFIERS & CONSTANTS BAR
                ui.horizontal(|ui| {
                    if ui.button("MC").on_hover_text("Speicher löschen").clicked() {
                        env.memory = 0.0;
                    }
                    if ui.button("MR").on_hover_text("Speicher abrufen").clicked() {
                        self.input.push_str(&format_clean_f64(env.memory));
                    }
                    if ui.button("M+").on_hover_text("Zum Speicher addieren").clicked() {
                        let mut tmp = env.clone();
                        if let Ok(out) = tmp.execute_interactive(&self.input) {
                            if let Some(c) = out.numeric {
                                env.memory += c.re;
                            }
                        } else {
                            env.memory += env.ans.re;
                        }
                    }
                    if ui.button("M−").on_hover_text("Vom Speicher subtrahieren").clicked() {
                        let mut tmp = env.clone();
                        if let Ok(out) = tmp.execute_interactive(&self.input) {
                            if let Some(c) = out.numeric {
                                env.memory -= c.re;
                            }
                        } else {
                            env.memory -= env.ans.re;
                        }
                    }
                    if ui.button("ANS").clicked() {
                        self.input.push_str("ans");
                    }

                    ui.separator();
                    ui.toggle_value(&mut self.inv_mode, "2nd (INV)");
                    ui.toggle_value(&mut self.hyp_mode, "HYP");

                    ComboBox::from_id_salt("calc_consts_combo")
                        .selected_text("Naturkonstanten")
                        .width(155.0)
                        .show_ui(ui, |ui| {
                            for (lbl, tok) in [
                                ("π — Kreiszahl Pi", "π"),
                                ("e — Eulersche Zahl", "e"),
                                ("φ — Goldener Schnitt", "φ"),
                                ("c — Lichtgeschwindigkeit (m/s)", "c_light"),
                                ("g — Normfallbeschleunigung (m/s²)", "g_earth"),
                                ("h — Planck-Konstante (J·s)", "planck"),
                                ("N_A — Avogadro-Konstante", "avogadro"),
                                ("k_B — Boltzmann-Konstante", "boltzmann"),
                            ] {
                                if ui.selectable_label(false, lbl).clicked() {
                                    self.input.push_str(tok);
                                }
                            }
                        });
                });

                ui.add_space(6.0);

                // 3. DUAL-ZONE TACTILE KEYPAD (Scientific 5x5 on Left | Standard 4x5 on Right)
                let avail_w = ui.available_width();
                let avail_h = (ui.available_height() - 34.0).clamp(230.0, 390.0);
                let row_h = ((avail_h - 4.0 * 6.0) / 5.0).clamp(38.0, 56.0);
                // 9 columns total + divider space
                let col_w_sci = ((avail_w * 0.52 - 24.0) / 5.0).clamp(52.0, 92.0);
                let col_w_num = ((avail_w * 0.45 - 18.0) / 4.0).clamp(60.0, 108.0);

                let sci_fill = if dark_mode {
                    Color32::from_rgb(28, 32, 42)
                } else {
                    Color32::from_rgb(239, 243, 249)
                };
                let num_fill = if dark_mode {
                    Color32::from_rgb(38, 44, 57)
                } else {
                    Color32::from_rgb(255, 255, 255)
                };
                let op_fill = if dark_mode {
                    Color32::from_rgb(32, 38, 50)
                } else {
                    Color32::from_rgb(229, 236, 246)
                };
                let stroke = Stroke::new(1.0, border_hairline(dark_mode));

                let trig_labels: [(&str, &str); 3] = match (self.inv_mode, self.hyp_mode) {
                    (false, false) => [("sin", "sin("), ("cos", "cos("), ("tan", "tan(")],
                    (true, false) => [("sin⁻¹", "asin("), ("cos⁻¹", "acos("), ("tan⁻¹", "atan(")],
                    (false, true) => [("sinh", "sinh("), ("cosh", "cosh("), ("tanh", "tanh(")],
                    (true, true) => [("sinh⁻¹", "asinh("), ("cosh⁻¹", "acosh("), ("tanh⁻¹", "atanh(")],
                };
                let ln_lbl = if self.inv_mode { ("eˣ", "exp(") } else { ("ln", "ln(") };
                let log_lbl = if self.inv_mode { ("10ˣ", "10^") } else { ("log₁₀", "log10(") };
                let log2_lbl = if self.inv_mode { ("2ˣ", "2^") } else { ("log₂", "log2(") };

                ui.horizontal_top(|ui| {
                    // LEFT SCIENTIFIC & CALCULUS KEYPAD (5 columns x 5 rows)
                    Grid::new("calc_sci_grid")
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            let sci_rows: [[(&str, &str); 5]; 5] = [
                                [
                                    ("x²", "^2"),
                                    ("x³", "^3"),
                                    ("xⁿ", "^"),
                                    ("√x", "sqrt("),
                                    ("³√x", "cbrt("),
                                ],
                                [
                                    ("1/x", "^(-1)"),
                                    ("|x|", "|"),
                                    ("n!", "!"),
                                    ("ⁿ√x", "root("),
                                    ("mod", "mod("),
                                ],
                                [
                                    trig_labels[0],
                                    trig_labels[1],
                                    trig_labels[2],
                                    ln_lbl,
                                    log_lbl,
                                ],
                                [
                                    ("π", "π"),
                                    ("e", "e"),
                                    ("i", "i"),
                                    ("°", "°"),
                                    log2_lbl,
                                ],
                                [
                                    ("d/dx", "Ableitung("),
                                    ("∫dx", "Integral("),
                                    ("Lösen", "solve("),
                                    ("nCr", "ncr("),
                                    ("Bruch", "frac("),
                                ],
                            ];

                            for r in sci_rows {
                                for (lbl, ins) in r {
                                    let btn = Button::new(RichText::new(lbl).size(13.5))
                                        .fill(sci_fill)
                                        .stroke(stroke)
                                        .corner_radius(CornerRadius::same(7));
                                    if ui
                                        .add_sized(Vec2::new(col_w_sci, row_h), btn)
                                        .clicked()
                                    {
                                        self.input.push_str(ins);
                                        self.last_error = None;
                                    }
                                }
                                ui.end_row();
                            }
                        });

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);

                    // RIGHT STANDARD NUMERIC KEYPAD (4 columns x 5 rows)
                    Grid::new("calc_num_grid")
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            // Row 1: (  )  ⌫  AC
                            for (lbl, kind) in [("(", 0), (")", 0), ("⌫", 1), ("AC", 2)] {
                                let b = Button::new(RichText::new(lbl).strong().size(14.5))
                                    .fill(op_fill)
                                    .stroke(stroke)
                                    .corner_radius(CornerRadius::same(7));
                                if ui.add_sized(Vec2::new(col_w_num, row_h), b).clicked() {
                                    match kind {
                                        0 => self.input.push_str(lbl),
                                        1 => {
                                            self.input.pop();
                                        }
                                        _ => {
                                            self.input.clear();
                                            self.last_output = None;
                                        }
                                    }
                                    self.last_error = None;
                                }
                            }
                            ui.end_row();

                            // Rows 2–4: Digits & ÷ × −
                            let mid_rows: [[(&str, &str, bool); 4]; 3] = [
                                [("7", "7", true), ("8", "8", true), ("9", "9", true), ("÷", "/", false)],
                                [("4", "4", true), ("5", "5", true), ("6", "6", true), ("×", "*", false)],
                                [("1", "1", true), ("2", "2", true), ("3", "3", true), ("−", "-", false)],
                            ];
                            for row in mid_rows {
                                for (lbl, ins, is_num) in row {
                                    let fill = if is_num { num_fill } else { op_fill };
                                    let size = if is_num { 16.5 } else { 17.5 };
                                    let b = Button::new(RichText::new(lbl).strong().size(size))
                                        .fill(fill)
                                        .stroke(stroke)
                                        .corner_radius(CornerRadius::same(7));
                                    if ui.add_sized(Vec2::new(col_w_num, row_h), b).clicked() {
                                        self.input.push_str(ins);
                                        self.last_error = None;
                                    }
                                }
                                ui.end_row();
                            }

                            // Row 5: ±  0  .  +   (and = below or right!)
                            // Wait: let's put 0, ., +, = cleanly on Row 5 and ± in scientific or make Row 5: ±, 0, ., +? Wait: we MUST have `+` AND `=`!
                            // Look: Row 1 had `(`, `)`, `⌫`, `AC`; let's make Row 5: `0`, `.`, `+`, `=` AND put `%` / `±` accessible or split `(` `)`!
                            for (lbl, ins, is_eq) in [
                                ("0", "0", false),
                                (".", ".", false),
                                ("+", "+", false),
                                ("=", "=", true),
                            ] {
                                if is_eq {
                                    let eq_btn = Button::new(
                                        RichText::new("=")
                                            .strong()
                                            .size(19.0)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(accent_fill(dark_mode))
                                    .corner_radius(CornerRadius::same(7));
                                    if ui
                                        .add_sized(Vec2::new(col_w_num, row_h), eq_btn)
                                        .clicked()
                                    {
                                        self.evaluate_submit(env);
                                    }
                                } else {
                                    let fill = if lbl == "+" { op_fill } else { num_fill };
                                    let b = Button::new(RichText::new(lbl).strong().size(16.5))
                                        .fill(fill)
                                        .stroke(stroke)
                                        .corner_radius(CornerRadius::same(7));
                                    if ui.add_sized(Vec2::new(col_w_num, row_h), b).clicked() {
                                        self.input.push_str(ins);
                                        self.last_error = None;
                                    }
                                }
                            }
                            ui.end_row();
                        });
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.small_button("± Vorzeichen").clicked() {
                        self.toggle_sign();
                    }
                    if ui.small_button("% Prozent").clicked() {
                        self.input.push('%');
                    }
                    if ui.small_button("x Variable").clicked() {
                        self.input.push('x');
                    }
                    if ui.small_button("= Gleichheitszeichen").clicked() {
                        self.input.push_str(" = ");
                    }
                    if ui.small_button(", Komma (Argument)").clicked() {
                        self.input.push_str(", ");
                    }
                    if ui.small_button("Primfaktoren").clicked() {
                        self.input = format!("factor({})", self.input.trim());
                        self.evaluate_submit(env);
                    }
                });
            });
        });

        open_in_2d
    }
}

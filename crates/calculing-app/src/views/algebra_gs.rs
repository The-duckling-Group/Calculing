use crate::keypad::KeypadAction;
use crate::theme::{
    accent_fill, accent_primary, border_hairline, card_frame, section_heading, text_muted,
    text_primary,
};
use calculing_core::eval::EvalEnv;
use calculing_core::step_solver::{
    solve_equation_system_steps, solve_term_or_equation_steps, StepSolution, SystemMethod,
    TermTaskKind,
};
use egui::{
    Align, Button, CentralPanel, Color32, CornerRadius, DragValue, FontId, Frame, Key, Layout,
    Margin, Panel, RichText, ScrollArea, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AlgebraGsSubMode {
    #[default]
    TermAndEquation,
    SystemOfEquations,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VarAssignmentRow {
    pub name: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlgebraGsState {
    pub sub_mode: AlgebraGsSubMode,
    // Sub-Mode 1: Term & Single Equation
    pub term_input: String,
    pub term_task: TermTaskKind,
    pub var_rows: Vec<VarAssignmentRow>,
    pub term_solution: Option<StepSolution>,
    pub term_error: Option<String>,

    // Sub-Mode 2: System of Equations (GS / LGS)
    pub gs_equations: Vec<String>,
    pub active_gs_row: usize,
    pub gs_method: SystemMethod,
    pub gs_solution: Option<StepSolution>,
    pub gs_error: Option<String>,
}

impl Default for AlgebraGsState {
    fn default() -> Self {
        // Starts 100% clean — no pre-loaded demo clutter!
        Self {
            sub_mode: AlgebraGsSubMode::TermAndEquation,
            term_input: String::new(),
            term_task: TermTaskKind::Auto,
            var_rows: Vec::new(),
            term_solution: None,
            term_error: None,
            gs_equations: vec![String::new(), String::new()],
            active_gs_row: 0,
            gs_method: SystemMethod::Gauss,
            gs_solution: None,
            gs_error: None,
        }
    }
}

impl AlgebraGsState {
    pub fn apply_keypad(&mut self, action: &KeypadAction, env: &EvalEnv) {
        match self.sub_mode {
            AlgebraGsSubMode::TermAndEquation => match action {
                KeypadAction::None => {}
                KeypadAction::Insert(s) => self.term_input.push_str(s),
                KeypadAction::Backspace => {
                    self.term_input.pop();
                }
                KeypadAction::Clear => {
                    self.term_input.clear();
                    self.term_solution = None;
                    self.term_error = None;
                }
                KeypadAction::Submit => self.run_term_solver(env),
            },
            AlgebraGsSubMode::SystemOfEquations => {
                if self.gs_equations.is_empty() {
                    self.gs_equations = vec![String::new(), String::new()];
                }
                let idx = self.active_gs_row.min(self.gs_equations.len() - 1);
                match action {
                    KeypadAction::None => {}
                    KeypadAction::Insert(s) => self.gs_equations[idx].push_str(s),
                    KeypadAction::Backspace => {
                        self.gs_equations[idx].pop();
                    }
                    KeypadAction::Clear => self.gs_equations[idx].clear(),
                    KeypadAction::Submit => self.run_gs_solver(),
                }
            }
        }
    }

    pub fn run_term_solver(&mut self, env: &EvalEnv) {
        let mut subs = BTreeMap::new();
        for r in &self.var_rows {
            let n = r.name.trim();
            if !n.is_empty() {
                subs.insert(n.to_string(), r.value);
            }
        }
        match solve_term_or_equation_steps(&self.term_input, self.term_task, &subs, env) {
            Ok(sol) => {
                self.term_solution = Some(sol);
                self.term_error = None;
            }
            Err(e) => {
                self.term_error = Some(e);
            }
        }
    }

    pub fn run_gs_solver(&mut self) {
        match solve_equation_system_steps(&self.gs_equations, self.gs_method) {
            Ok(sol) => {
                self.gs_solution = Some(sol);
                self.gs_error = None;
            }
            Err(e) => {
                self.gs_error = Some(e);
            }
        }
    }

    /// Returns `Some(expressions_for_2d_graph)` if user clicks "In Grafik 2D zeichnen".
    pub fn ui(&mut self, ui: &mut Ui, env: &EvalEnv, dark_mode: bool) -> Option<Vec<String>> {
        let mut open_in_2d: Option<Vec<String>> = None;

        // TOP SUB-NAVIGATION BAR
        Panel::top("algebra_gs_subbar")
            .frame(
                Frame::NONE
                    .fill(if dark_mode {
                        Color32::from_rgb(20, 24, 32)
                    } else {
                        Color32::from_rgb(248, 250, 252)
                    })
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                    .inner_margin(Margin::symmetric(14, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.sub_mode,
                        AlgebraGsSubMode::TermAndEquation,
                        "Term- & Gleichungsrechner (Schritt für Schritt)",
                    );
                    ui.selectable_value(
                        &mut self.sub_mode,
                        AlgebraGsSubMode::SystemOfEquations,
                        "Gleichungssystem-Rechner / GS (Schritt für Schritt)",
                    );
                });
            });

        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let max_w = ui.available_width().min(1040.0);
                    ui.vertical_centered(|ui| {
                        ui.set_max_width(max_w);
                        ui.add_space(6.0);

                        match self.sub_mode {
                            AlgebraGsSubMode::TermAndEquation => {
                                self.render_term_section(ui, env, dark_mode, &mut open_in_2d);
                            }
                            AlgebraGsSubMode::SystemOfEquations => {
                                self.render_gs_section(ui, dark_mode, &mut open_in_2d);
                            }
                        }
                    });
                });
        });

        open_in_2d
    }

    fn render_term_section(
        &mut self,
        ui: &mut Ui,
        env: &EvalEnv,
        dark_mode: bool,
        open_in_2d: &mut Option<Vec<String>>,
    ) {
        card_frame(dark_mode).show(ui, |ui| {
            ui.label(section_heading(
                "TERM VEREINFACHEN, FAKTORISIEREN ODER GLEICHUNG SCHRITT FÜR SCHRITT LÖSEN",
                dark_mode,
            ));
            ui.add_space(3.0);

            // Task Mode Selector
            ui.horizontal_wrapped(|ui| {
                ui.small("Aufgabe:");
                for tk in TermTaskKind::ALL {
                    if ui
                        .selectable_value(&mut self.term_task, tk, tk.label_de())
                        .clicked()
                        && !self.term_input.trim().is_empty()
                    {
                        self.run_term_solver(env);
                    }
                }
            });

            ui.add_space(4.0);

            // Main Expression / Equation Input Row
            ui.horizontal(|ui| {
                let input_w = (ui.available_width() - 175.0).max(180.0);
                let resp = ui.add_sized(
                    Vec2::new(input_w, 34.0),
                    TextEdit::singleline(&mut self.term_input)
                        .font(FontId::monospace(15.5))
                        .hint_text(
                            "z.B.  3(2x - 4) - (x + 2)^2   oder   (x^2 - 9)/(x + 3)   oder   2x^2 - 8x + 6 = 0",
                        ),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    self.run_term_solver(env);
                }

                let solve_btn = Button::new(
                    RichText::new("Rechenweg zeigen")
                        .strong()
                        .size(13.5)
                        .color(Color32::WHITE),
                )
                .fill(accent_fill(dark_mode))
                .corner_radius(CornerRadius::same(6));
                if ui.add_sized(Vec2::new(162.0, 34.0), solve_btn).clicked() {
                    self.run_term_solver(env);
                }
            });

            ui.add_space(4.0);

            // Quick Structural Insert Helpers + Optional Variable Substitution
            ui.horizontal_wrapped(|ui| {
                ui.small("Einfügen:");
                for (lbl, tok) in [
                    ("x²", "^2"),
                    ("x³", "^3"),
                    ("(a+b)²", "(x + 1)^2"),
                    ("(a-b)²", "(x - 1)^2"),
                    ("(a+b)(a-b)", "(x + 2)(x - 2)"),
                    ("= 0", " = 0"),
                    ("Bruch ( )/( )", "() / ()"),
                ] {
                    if ui.small_button(lbl).clicked() {
                        if lbl == "(a+b)²"
                            || lbl == "(a-b)²"
                            || lbl == "(a+b)(a-b)"
                            || lbl == "Bruch ( )/( )"
                        {
                            if self.term_input.trim().is_empty() {
                                self.term_input = tok.to_string();
                            } else {
                                self.term_input.push_str(" + ");
                                self.term_input.push_str(tok);
                            }
                        } else {
                            self.term_input.push_str(tok);
                        }
                    }
                }

                ui.separator();
                if ui
                    .small_button("+ Variable für Termwert setzen")
                    .on_hover_text("Setzt Zahlenwerte in den Term ein (z.B. x = 2)")
                    .clicked()
                {
                    let default_name = match self.var_rows.len() {
                        0 => "x",
                        1 => "y",
                        2 => "z",
                        _ => "a",
                    };
                    self.var_rows.push(VarAssignmentRow {
                        name: default_name.into(),
                        value: 2.0,
                    });
                }
                if !self.term_input.is_empty() && ui.small_button("Leeren").clicked() {
                    self.term_input.clear();
                    self.term_solution = None;
                    self.term_error = None;
                }
            });

            if !self.var_rows.is_empty() {
                ui.separator();
                let mut del_v = None;
                ui.horizontal_wrapped(|ui| {
                    ui.small("Einsetzen:");
                    for (vi, vr) in self.var_rows.iter_mut().enumerate() {
                        ui.add_sized(
                            Vec2::new(34.0, 22.0),
                            TextEdit::singleline(&mut vr.name).font(FontId::monospace(12.5)),
                        );
                        ui.small("=");
                        ui.add(DragValue::new(&mut vr.value).speed(0.1));
                        if ui.small_button("×").clicked() {
                            del_v = Some(vi);
                        }
                        ui.add_space(6.0);
                    }
                });
                if let Some(di) = del_v {
                    self.var_rows.remove(di);
                }
            }
        });

        ui.add_space(10.0);

        if let Some(err) = &self.term_error {
            render_error_card(ui, err, dark_mode);
        } else if let Some(sol) = &self.term_solution {
            render_step_solution(ui, sol, dark_mode, open_in_2d);
        } else {
            render_empty_hint(
                ui,
                "Gib oben einen beliebigen Term (z.B. Klammerterme, Binomische Formeln, Bruchterme) oder eine Gleichung ein, um jeden Umformungsschritt einzeln anzuzeigen.",
                dark_mode,
            );
        }
    }

    fn render_gs_section(
        &mut self,
        ui: &mut Ui,
        dark_mode: bool,
        open_in_2d: &mut Option<Vec<String>>,
    ) {
        card_frame(dark_mode).show(ui, |ui| {
            ui.label(section_heading(
                "GLEICHUNGSSYSTEM (GS / LGS) MIT SCHRITT-FÜR-SCHRITT-LÖSUNGSWEG",
                dark_mode,
            ));
            ui.add_space(3.0);

            // Method Picker
            ui.horizontal_wrapped(|ui| {
                ui.small("Verfahren:");
                for m in SystemMethod::ALL {
                    if ui
                        .selectable_value(&mut self.gs_method, m, m.label_de())
                        .clicked()
                    {
                        let non_empty = self
                            .gs_equations
                            .iter()
                            .filter(|s| !s.trim().is_empty())
                            .count();
                        if non_empty >= 2 {
                            self.run_gs_solver();
                        }
                    }
                }
            });

            ui.add_space(6.0);

            // Dynamic Equation Rows (I), (II), (III)...
            let mut remove_idx: Option<usize> = None;
            let mut trigger_solve = false;
            for i in 0..self.gs_equations.len() {
                let roman: String = match i + 1 {
                    1 => "(I)".into(),
                    2 => "(II)".into(),
                    3 => "(III)".into(),
                    4 => "(IV)".into(),
                    5 => "(V)".into(),
                    6 => "(VI)".into(),
                    k => format!("({})", k),
                };
                let hint = match i {
                    0 => "1. Gleichung eingeben, z.B.  2x + 3y = 12   oder   x + y + z = 6",
                    1 => "2. Gleichung eingeben, z.B.  4x - y = 5    oder   2x - y + z = 3",
                    2 => "3. Gleichung eingeben, z.B.  x + 2y - z = 2",
                    _ => "Weitere Gleichung eingeben…",
                };

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{:<5}", roman))
                            .monospace()
                            .strong()
                            .size(13.5)
                            .color(accent_primary(dark_mode)),
                    );
                    let can_remove = self.gs_equations.len() > 2;
                    let w = (ui.available_width() - if can_remove { 38.0 } else { 8.0 }).max(160.0);
                    let resp = ui.add_sized(
                        Vec2::new(w, 30.0),
                        TextEdit::singleline(&mut self.gs_equations[i])
                            .font(FontId::monospace(14.5))
                            .hint_text(hint),
                    );
                    if resp.gained_focus() || resp.changed() {
                        self.active_gs_row = i;
                    }
                    if resp.lost_focus() && ui.input(|inp| inp.key_pressed(Key::Enter)) {
                        trigger_solve = true;
                    }
                    if can_remove && ui.small_button("×").on_hover_text("Gleichung entfernen").clicked() {
                        remove_idx = Some(i);
                    }
                });
                ui.add_space(3.0);
            }

            if let Some(ri) = remove_idx {
                self.gs_equations.remove(ri);
                self.active_gs_row = self.active_gs_row.min(self.gs_equations.len() - 1);
            }
            if trigger_solve {
                self.run_gs_solver();
            }

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let solve_btn = Button::new(
                    RichText::new("Gleichungssystem Schritt für Schritt lösen")
                        .strong()
                        .size(13.5)
                        .color(Color32::WHITE),
                )
                .fill(accent_fill(dark_mode))
                .corner_radius(CornerRadius::same(6));
                if ui.add_sized(Vec2::new(305.0, 32.0), solve_btn).clicked() {
                    self.run_gs_solver();
                }

                if self.gs_equations.len() < 6 && ui.button("+ Gleichung hinzufügen (3×3 / 4×4)").clicked() {
                    self.gs_equations.push(String::new());
                    self.active_gs_row = self.gs_equations.len() - 1;
                }

                if self.gs_equations.iter().any(|s| !s.is_empty())
                    && ui.button("Alle leeren").clicked()
                {
                    for s in &mut self.gs_equations {
                        s.clear();
                    }
                    self.gs_solution = None;
                    self.gs_error = None;
                }
            });
        });

        ui.add_space(10.0);

        if let Some(err) = &self.gs_error {
            render_error_card(ui, err, dark_mode);
        } else if let Some(sol) = &self.gs_solution {
            render_step_solution(ui, sol, dark_mode, open_in_2d);
        } else {
            render_empty_hint(
                ui,
                "Gib mindestens zwei Gleichungen mit Unbekannten (z.B. x, y, z) ein und wähle dein gewünschtes Verfahren (Gauß/Addition, Einsetzen, Gleichsetzen oder Cramer).",
                dark_mode,
            );
        }
    }
}

fn render_error_card(ui: &mut Ui, err: &str, dark_mode: bool) {
    let bg = if dark_mode {
        Color32::from_rgb(42, 20, 24)
    } else {
        Color32::from_rgb(254, 242, 242)
    };
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, Color32::from_rgb(239, 68, 68)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.colored_label(
                Color32::from_rgb(248, 113, 113),
                RichText::new(err).size(13.0),
            );
        });
}

fn render_empty_hint(ui: &mut Ui, msg: &str, dark_mode: bool) {
    card_frame(dark_mode).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(msg).size(12.8).color(text_muted(dark_mode)));
    });
}

fn render_step_solution(
    ui: &mut Ui,
    sol: &StepSolution,
    dark_mode: bool,
    open_in_2d: &mut Option<Vec<String>>,
) {
    // 1. Highlighted Final Answer Banner
    let banner_bg = if dark_mode {
        Color32::from_rgb(20, 29, 44)
    } else {
        Color32::from_rgb(239, 246, 255)
    };
    Frame::NONE
        .fill(banner_bg)
        .stroke(Stroke::new(1.4, accent_primary(dark_mode)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(sol.heading.to_uppercase())
                        .strong()
                        .size(11.5)
                        .color(accent_primary(dark_mode)),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !sol.plot_expressions_2d.is_empty()
                        && ui
                            .small_button("In Grafik 2D zeichnen")
                            .on_hover_text("Zeichnet die Funktionen / Geraden im 2D-Koordinatensystem")
                            .clicked()
                    {
                        *open_in_2d = Some(sol.plot_expressions_2d.clone());
                    }
                    if ui.small_button("Rechenweg kopieren").clicked() {
                        let mut full = format!("{}\nErgebnis: {}\n\n", sol.heading, sol.final_result);
                        for (i, st) in sol.steps.iter().enumerate() {
                            full.push_str(&format!(
                                "Schritt {} — {}\n{}\n\n",
                                i + 1,
                                st.title,
                                st.math
                            ));
                        }
                        ui.ctx().copy_text(full);
                    }
                    if ui.small_button("Ergebnis kopieren").clicked() {
                        ui.ctx().copy_text(sol.final_result.clone());
                    }
                });
            });

            ui.add_space(4.0);
            ui.label(
                RichText::new(&sol.final_result)
                    .monospace()
                    .strong()
                    .size(20.0)
                    .color(text_primary(dark_mode)),
            );
            if let Some(sec) = &sol.secondary_result {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(sec)
                        .monospace()
                        .size(13.0)
                        .color(text_muted(dark_mode)),
                );
            }
        });

    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label(section_heading(
            &format!("SCHRITT-FÜR-SCHRITT-LÖSUNGSWEG ({} SCHRITTE)", sol.steps.len()),
            dark_mode,
        ));
    });
    ui.add_space(4.0);

    // 2. Step-by-Step Cards
    let math_box_bg = if dark_mode {
        Color32::from_rgb(15, 18, 24)
    } else {
        Color32::from_rgb(248, 250, 252)
    };

    for (idx, step) in sol.steps.iter().enumerate() {
        card_frame(dark_mode).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                Frame::NONE
                    .fill(accent_fill(dark_mode).gamma_multiply(0.22))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(7, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("Schritt {}", idx + 1))
                                .strong()
                                .size(11.5)
                                .color(accent_primary(dark_mode)),
                        );
                    });
                ui.label(
                    RichText::new(&step.title)
                        .strong()
                        .size(13.5)
                        .color(text_primary(dark_mode)),
                );
            });

            ui.add_space(4.0);
            Frame::NONE
                .fill(math_box_bg)
                .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(&step.math)
                            .monospace()
                            .size(14.0)
                            .color(text_primary(dark_mode)),
                    );
                });

            if let Some(expl) = &step.explanation {
                ui.add_space(3.0);
                ui.label(RichText::new(expl).size(12.0).color(text_muted(dark_mode)));
            }
        });
        ui.add_space(6.0);
    }
}

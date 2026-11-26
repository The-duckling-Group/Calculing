use crate::keypad::KeypadAction;
use crate::theme::{card_frame, ACCENT_CORAL, ACCENT_GOLD, ACCENT_SKY, ACCENT_TEAL};
use calculing_core::ast::format_clean_f64;
use calculing_core::eval::{AngleUnit, CasOutput, EvalEnv};
use egui::{
    Button, CentralPanel, Color32, FontId, Key, Panel, RichText, ScrollArea, TextEdit, Ui,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasEntry {
    pub input: String,
    pub result: Result<CasOutput, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasSciState {
    pub current_input: String,
    pub history: Vec<CasEntry>,
}

impl Default for CasSciState {
    fn default() -> Self {
        Self {
            current_input: String::new(),
            history: Vec::new(),
        }
    }
}

impl CasSciState {
    pub fn seed_welcome_examples(&mut self, env: &mut EvalEnv) {
        if !self.history.is_empty() {
            return;
        }
        for sample in [
            "diff(x^3 * sin(x), x)",
            "integrate(sin(x), x, 0, π)",
            "solve(x^3 - 6x^2 + 11x - 6 = 0, x)",
            "taylor(cos(x), x, 0, 6)",
            "sqrt(-25) + (2 + 3i) * (1 - i)",
            "factor(2026 * 36)",
        ] {
            let res = env.execute_interactive(sample);
            self.history.push(CasEntry {
                input: sample.into(),
                result: res,
            });
        }
    }

    pub fn submit_current(&mut self, env: &mut EvalEnv) {
        let trimmed = self.current_input.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let res = env.execute_interactive(&trimmed);
        self.history.push(CasEntry {
            input: trimmed,
            result: res,
        });
        self.current_input.clear();
    }

    pub fn apply_keypad(&mut self, action: &KeypadAction, env: &mut EvalEnv) {
        match action {
            KeypadAction::None => {}
            KeypadAction::Insert(s) => self.current_input.push_str(s),
            KeypadAction::Backspace => {
                self.current_input.pop();
            }
            KeypadAction::Clear => self.current_input.clear(),
            KeypadAction::Submit => self.submit_current(env),
        }
    }

    /// Returns an optional expression string if the user clicked "In 2D plotten".
    pub fn ui(&mut self, ui: &mut Ui, env: &mut EvalEnv, dark_mode: bool) -> Option<String> {
        let mut send_to_graph2d: Option<String> = None;

        // Right Inspector Sidebar: Angle Unit, Stored Variables, Custom Functions & Quick CAS Templates
        Panel::right("cas_inspector")
            .default_size(310.0)
            .min_size(240.0)
            .max_size(420.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                card_frame(dark_mode).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Winkelmaß:").strong());
                        ui.selectable_value(&mut env.angle_unit, AngleUnit::Radians, "RAD (Bogen)");
                        ui.selectable_value(&mut env.angle_unit, AngleUnit::Degrees, "DEG (Grad °)");
                    });
                    ui.small("Tipp: 45° funktioniert dank °-Operator auch im RAD-Modus!");
                });

                ui.add_space(6.0);
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(
                        RichText::new("Symbolische CAS-Befehle")
                            .strong()
                            .color(ACCENT_GOLD),
                    );
                    let templates: &[(&str, &str)] = &[
                        ("Ableitung d/dx", "diff(x^4 - 3x^2 + cos(2x), x)"),
                        ("2. Ableitung d²/dx²", "diff(exp(-x^2), x, 2)"),
                        ("Bestimmtes Integral ∫", "integrate(x^2 * exp(-x), x, 0, 5)"),
                        ("Gleichung lösen", "solve(x^2 - 4x - 5 = 0, x)"),
                        ("Taylor-Entwicklung", "taylor(sin(x), x, 0, 7)"),
                        ("Grenzwert lim", "limit((1 - cos(x))/x^2, x, 0)"),
                        ("Endliche Summe ∑", "sum(1/k^2, k, 1, 1000)"),
                        ("Primfaktorzerlegung", "factor(360360)"),
                        ("Exakter Bruch / π", "frac(0.875)"),
                    ];
                    for &(label, tpl) in templates {
                        if ui
                            .add_sized(
                                [ui.available_width(), 25.0],
                                Button::new(RichText::new(label).size(12.5)),
                            )
                            .on_hover_text(tpl)
                            .clicked()
                        {
                            self.current_input = tpl.into();
                        }
                    }
                });

                ui.add_space(6.0);
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(
                        RichText::new("Speicher & Funktionen")
                            .strong()
                            .color(ACCENT_TEAL),
                    );
                    ui.monospace(format!("ans = {}", env.ans.format_pretty()));
                    ScrollArea::vertical().max_height(190.0).show(ui, |ui| {
                        let mut keys: Vec<&String> = env
                            .vars
                            .keys()
                            .filter(|k| {
                                !calculing_core::ast::is_builtin_constant(k)
                            })
                            .collect();
                        keys.sort();
                        for k in keys {
                            if let Some(val) = env.vars.get(k) {
                                ui.monospace(format!("{} = {}", k, format_clean_f64(*val)));
                            }
                        }
                        for (fname, uf) in &env.funcs {
                            ui.monospace(format!(
                                "{}({}) = {}",
                                fname,
                                uf.params.join(", "),
                                uf.body
                            ));
                        }
                    });
                });
            });

        // Main CAS Notebook History & Live Expression Input Bar
        CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Wissenschaftlicher & Symbolischer CAS-Rechner");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Verlauf leeren").clicked() {
                        self.history.clear();
                    }
                });
            });
            ui.separator();

            let bottom_reserve = 88.0;
            let hist_height = (ui.available_height() - bottom_reserve).max(120.0);

            ScrollArea::vertical()
                .max_height(hist_height)
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (idx, item) in self.history.iter().enumerate() {
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    ACCENT_SKY,
                                    RichText::new(format!("[{}]", idx + 1)).monospace().size(12.0),
                                );
                                if ui
                                    .link(RichText::new(&item.input).monospace().size(14.0))
                                    .on_hover_text("Klicken, um Eingabe zu übernehmen")
                                    .clicked()
                                {
                                    self.current_input = item.input.clone();
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("-> 2D-Plot")
                                            .on_hover_text("Im 2D-Grafikrechner zeichnen")
                                            .clicked()
                                        {
                                            send_to_graph2d = Some(item.input.clone());
                                        }
                                    },
                                );
                            });

                            match &item.result {
                                Ok(out) => {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("=  {}", out.primary))
                                                .monospace()
                                                .strong()
                                                .size(16.5)
                                                .color(ACCENT_GOLD),
                                        );
                                        if ui
                                            .small_button("Kopieren")
                                            .on_hover_text("Ergebnis in Zwischenablage kopieren")
                                            .clicked()
                                        {
                                            ui.ctx().copy_text(out.primary.clone());
                                        }
                                    });
                                    if let Some(sec) = &out.secondary {
                                        ui.colored_label(
                                            ACCENT_TEAL,
                                            RichText::new(sec).monospace().size(12.0),
                                        );
                                    }
                                }
                                Err(err) => {
                                    ui.colored_label(
                                        ACCENT_CORAL,
                                        RichText::new(format!("! {}", err)).size(13.0),
                                    );
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                });

            ui.separator();

            // Live instant evaluation preview before hitting Enter!
            if !self.current_input.trim().is_empty() {
                let mut preview_env = env.clone();
                if let Ok(prev) = preview_env.execute_interactive(&self.current_input) {
                    ui.horizontal(|ui| {
                        ui.small("Live-Vorschau:");
                        ui.colored_label(
                            ACCENT_TEAL,
                            RichText::new(&prev.primary).monospace().strong(),
                        );
                        if let Some(sec) = prev.secondary {
                            ui.small(format!("({})", sec));
                        }
                    });
                }
            }

            ui.horizontal(|ui| {
                let edit = TextEdit::singleline(&mut self.current_input)
                    .hint_text(
                        "Ausdruck, Variable (a = 5), Funktion f(x) = ... oder CAS-Befehl eingeben...",
                    )
                    .font(FontId::monospace(15.5))
                    .desired_width(ui.available_width() - 115.0);
                let resp = ui.add(edit);
                let enter_pressed =
                    resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if enter_pressed {
                    self.submit_current(env);
                    resp.request_focus();
                }

                if ui
                    .add_sized(
                        [105.0, 32.0],
                        Button::new(
                            RichText::new("Berechnen")
                                .strong()
                                .color(if dark_mode { Color32::BLACK } else { Color32::WHITE }),
                        )
                        .fill(if dark_mode { ACCENT_GOLD } else { ACCENT_TEAL }),
                    )
                    .clicked()
                {
                    self.submit_current(env);
                }
            });
        });

        send_to_graph2d
    }
}

use crate::keypad::KeypadAction;
use crate::theme::{
    accent_fill, accent_primary, card_frame, section_heading, text_muted, text_primary,
};
use calculing_core::ast::format_clean_f64;
use calculing_core::eval::{AngleUnit, CasOutput, EvalEnv};
use egui::{
    Align, Button, CentralPanel, Color32, FontId, Key, Layout, Panel, RichText, ScrollArea,
    TextEdit, Ui,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasEntry {
    pub input: String,
    pub result: Result<CasOutput, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CasSciState {
    pub current_input: String,
    pub history: Vec<CasEntry>,
}

impl CasSciState {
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

    pub fn ui(&mut self, ui: &mut Ui, env: &mut EvalEnv, dark_mode: bool) -> Option<String> {
        let mut send_to_graph2d: Option<String> = None;

        // Right CAS Inspector: Commands & Active Definitions
        Panel::right("cas_studio_inspector")
            .default_size(300.0)
            .min_size(240.0)
            .max_size(400.0)
            .show(ui, |ui| {
                ui.add_space(4.0);
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(section_heading("WINKELMASS", dark_mode));
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut env.angle_unit, AngleUnit::Radians, "RAD");
                        ui.selectable_value(&mut env.angle_unit, AngleUnit::Degrees, "DEG");
                        ui.selectable_value(&mut env.angle_unit, AngleUnit::Gradians, "GON");
                    });
                });

                ui.add_space(6.0);
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(section_heading("CAS-BEFEHLE EINFÜGEN", dark_mode));
                    let cmds: &[(&str, &str)] = &[
                        ("Ableitung d/dx", "Ableitung("),
                        ("n-te Ableitung", "Ableitung( , x, 2)"),
                        ("Stammfunktion ∫", "Stammfunktion("),
                        ("Bestimmtes Integral", "Integral( , 0, 1)"),
                        ("Gleichung lösen", "solve("),
                        ("Extrema bestimmen", "Extremum("),
                        ("Wendepunkte bestimmen", "Wendepunkt("),
                        ("Taylorpolynom", "Taylorpolynom( , 0, 5)"),
                        ("Grenzwert lim", "Grenzwert( , 0)"),
                        ("Primfaktorzerlegung", "factor("),
                        ("Exakter Bruch", "frac("),
                    ];
                    for &(label, snippet) in cmds {
                        if ui
                            .add_sized([ui.available_width(), 25.0], Button::new(label))
                            .clicked()
                        {
                            self.current_input = snippet.into();
                        }
                    }
                });

                ui.add_space(6.0);
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(section_heading("DEFINIERTE VARIABLEN & FUNKTIONEN", dark_mode));
                    ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                        let mut keys: Vec<&String> = env
                            .vars
                            .keys()
                            .filter(|k| !calculing_core::ast::is_builtin_constant(k))
                            .collect();
                        keys.sort();
                        if keys.is_empty() && env.funcs.is_empty() {
                            ui.small("Keine benutzerdefinierten Symbole");
                        }
                        for k in keys {
                            if let Some(val) = env.vars.get(k) {
                                ui.monospace(format!("{} := {}", k, format_clean_f64(*val)));
                            }
                        }
                        for (fname, uf) in &env.funcs {
                            ui.monospace(format!(
                                "{}({}) := {}",
                                fname,
                                uf.params.join(", "),
                                uf.body
                            ));
                        }
                    });
                });
            });

        // Main CAS Cell Worksheet (Starts clean!)
        CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("CAS — Computer-Algebra-System").strong().size(15.5));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.history.is_empty() && ui.small_button("Arbeitsblatt leeren").clicked()
                    {
                        self.history.clear();
                    }
                });
            });
            ui.separator();

            let bottom_reserve = 82.0;
            let hist_height = (ui.available_height() - bottom_reserve).max(120.0);

            ScrollArea::vertical()
                .max_height(hist_height)
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if self.history.is_empty() {
                        ui.add_space(28.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Leeres CAS-Arbeitsblatt — gib unten eine Gleichung, Funktion oder symbolische Operation ein.")
                                    .size(13.0)
                                    .color(text_muted(dark_mode)),
                            );
                        });
                    }

                    for (idx, item) in self.history.iter().enumerate() {
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("#{}", idx + 1))
                                        .monospace()
                                        .size(12.0)
                                        .color(text_muted(dark_mode)),
                                );
                                if ui
                                    .link(RichText::new(&item.input).monospace().size(13.8))
                                    .clicked()
                                {
                                    self.current_input = item.input.clone();
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.small_button("In 2D plotten").clicked() {
                                        send_to_graph2d = Some(item.input.clone());
                                    }
                                });
                            });

                            match &item.result {
                                Ok(out) => {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!("→  {}", out.primary))
                                                .monospace()
                                                .strong()
                                                .size(15.5)
                                                .color(text_primary(dark_mode)),
                                        );
                                        if ui.small_button("Kopieren").clicked() {
                                            ui.ctx().copy_text(out.primary.clone());
                                        }
                                    });
                                    if let Some(sec) = &out.secondary {
                                        ui.label(
                                            RichText::new(sec)
                                                .monospace()
                                                .size(11.5)
                                                .color(accent_primary(dark_mode)),
                                        );
                                    }
                                }
                                Err(err) => {
                                    ui.colored_label(
                                        Color32::from_rgb(239, 68, 68),
                                        RichText::new(err).size(12.5),
                                    );
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                });

            ui.separator();

            if !self.current_input.trim().is_empty() {
                let mut preview_env = env.clone();
                if let Ok(prev) = preview_env.execute_interactive(&self.current_input) {
                    ui.horizontal(|ui| {
                        ui.small("Vorschau:");
                        ui.label(
                            RichText::new(&prev.primary)
                                .monospace()
                                .color(accent_primary(dark_mode)),
                        );
                    });
                }
            }

            ui.horizontal(|ui| {
                let edit = TextEdit::singleline(&mut self.current_input)
                    .hint_text("CAS-Eingabe (z.B. f(x) = x^3 - 3x, Ableitung(f), Stammfunktion(f), solve(x^2 = 2))")
                    .font(FontId::monospace(15.0))
                    .desired_width(ui.available_width() - 108.0);
                let resp = ui.add(edit);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    self.submit_current(env);
                    resp.request_focus();
                }

                let run_btn = Button::new(RichText::new("Auswerten").strong().color(Color32::WHITE))
                    .fill(accent_fill(dark_mode));
                if ui.add_sized([100.0, 31.0], run_btn).clicked() {
                    self.submit_current(env);
                }
            });
        });

        send_to_graph2d
    }
}

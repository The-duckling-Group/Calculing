use crate::theme::{card_frame, ACCENT_CORAL, ACCENT_GOLD, ACCENT_SKY, ACCENT_TEAL};
use calculing_core::ast::format_clean_f64;
use calculing_core::linalg::Matrix;
use egui::{CentralPanel, DragValue, Grid, RichText, ScrollArea, Ui};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixState {
    pub mat_a: Matrix,
    pub mat_b: Matrix,
    pub rhs_b: Vec<f64>,
    pub scalar: f64,
    pub result_title: String,
    pub result_matrix: Option<Matrix>,
    pub result_lines: Vec<String>,
    pub error_msg: Option<String>,
}

impl Default for MatrixState {
    fn default() -> Self {
        let mut mat_a = Matrix::zeros(3, 3);
        mat_a.data = vec![2.0, 1.0, -1.0, -3.0, -1.0, 2.0, -2.0, 1.0, 2.0];

        let mut mat_b = Matrix::zeros(3, 3);
        mat_b.data = vec![1.0, 0.0, 2.0, -1.0, 3.0, 1.0, 0.0, 2.0, 1.0];

        let rhs_b = vec![8.0, -11.0, -3.0];

        let mut s = Self {
            mat_a,
            mat_b,
            rhs_b,
            scalar: 2.0,
            result_title: "Lösung A · x = b (Gauß-Jordan)".into(),
            result_matrix: None,
            result_lines: Vec::new(),
            error_msg: None,
        };
        s.run_solve_ax_b();
        s
    }
}

impl MatrixState {
    fn clear_output(&mut self, title: impl Into<String>) {
        self.result_title = title.into();
        self.result_matrix = None;
        self.result_lines.clear();
        self.error_msg = None;
    }

    fn run_solve_ax_b(&mut self) {
        self.clear_output("Lineares Gleichungssystem A · x = b");
        self.rhs_b.resize(self.mat_a.rows, 0.0);
        match self.mat_a.solve_linear_system(&self.rhs_b) {
            Ok(sol) => {
                for (i, val) in sol.iter().enumerate() {
                    self.result_lines
                        .push(format!("x{} = {}", i + 1, format_clean_f64(*val)));
                }
            }
            Err(e) => self.error_msg = Some(e),
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) {
        CentralPanel::default().show(ui, |ui| {
            ui.heading("Matrizen-Rechner, Determinante, Inverse & LGS-Löser");
            ui.separator();

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.columns(2, |cols| {
                        // Matrix A + Vector b
                        card_frame(dark_mode).show(&mut cols[0], |ui| {
                            matrix_editor_ui(ui, "Matrix A", &mut self.mat_a, ACCENT_GOLD);
                            if self.rhs_b.len() != self.mat_a.rows {
                                self.rhs_b.resize(self.mat_a.rows, 0.0);
                            }
                            ui.separator();
                            ui.label(
                                RichText::new("Rechte Seite Vektor b (für A · x = b):")
                                    .size(12.5)
                                    .color(ACCENT_SKY),
                            );
                            ui.horizontal_wrapped(|ui| {
                                for (i, bv) in self.rhs_b.iter_mut().enumerate() {
                                    ui.add(
                                        DragValue::new(bv)
                                            .speed(0.2)
                                            .prefix(format!("b{}: ", i + 1)),
                                    );
                                }
                            });
                        });

                        // Matrix B
                        card_frame(dark_mode).show(&mut cols[1], |ui| {
                            matrix_editor_ui(ui, "Matrix B", &mut self.mat_b, ACCENT_TEAL);
                            ui.separator();
                            ui.horizontal(|ui| {
                                if ui.small_button("A <-> B tauschen").clicked() {
                                    std::mem::swap(&mut self.mat_a, &mut self.mat_b);
                                }
                                if ui.small_button("A = Einheitsmatrix I").clicked() {
                                    let n = self.mat_a.rows.max(2);
                                    self.mat_a = Matrix::identity(n);
                                }
                                ui.small("Skalar k:");
                                ui.add(DragValue::new(&mut self.scalar).speed(0.25));
                            });
                        });
                    });

                    ui.add_space(8.0);
                    // Matrix Operations Action Bar
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(RichText::new("Operationen ausführen").strong());
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("A + B").clicked() {
                                self.clear_output("Summe A + B");
                                match self.mat_a.add(&self.mat_b) {
                                    Ok(m) => self.result_matrix = Some(m),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("A − B").clicked() {
                                self.clear_output("Differenz A − B");
                                match self.mat_a.sub(&self.mat_b) {
                                    Ok(m) => self.result_matrix = Some(m),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("A · B").clicked() {
                                self.clear_output("Matrizenprodukt A · B");
                                match self.mat_a.mul(&self.mat_b) {
                                    Ok(m) => self.result_matrix = Some(m),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("k · A").clicked() {
                                self.clear_output(format!(
                                    "Skalarmultiplikation {} · A",
                                    format_clean_f64(self.scalar)
                                ));
                                self.result_matrix = Some(self.mat_a.scale(self.scalar));
                            }
                            if ui.button("Transponierte A^T").clicked() {
                                self.clear_output("Transponierte Matrix A^T");
                                self.result_matrix = Some(self.mat_a.transpose());
                            }
                            if ui.button("A²").clicked() {
                                self.clear_output("Potenz A²");
                                match self.mat_a.pow(2) {
                                    Ok(m) => self.result_matrix = Some(m),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("A³").clicked() {
                                self.clear_output("Potenz A³");
                                match self.mat_a.pow(3) {
                                    Ok(m) => self.result_matrix = Some(m),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("det(A) & Spur").clicked() {
                                self.clear_output("Determinante, Spur & Rang von A");
                                match (self.mat_a.det(), self.mat_a.trace()) {
                                    (Ok(d), Ok(tr)) => {
                                        let (_, rank, _) = self.mat_a.rref_with_steps();
                                        self.result_lines.push(format!(
                                            "Determinante det(A) = {}",
                                            format_clean_f64(d)
                                        ));
                                        self.result_lines.push(format!(
                                            "Spur tr(A) = {}",
                                            format_clean_f64(tr)
                                        ));
                                        self.result_lines.push(format!("Rang rg(A) = {}", rank));
                                    }
                                    (Err(e), _) | (_, Err(e)) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("Inverse A^-1").clicked() {
                                self.clear_output("Inverse Matrix A^-1");
                                match self.mat_a.inverse() {
                                    Ok(inv) => self.result_matrix = Some(inv),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("Gauß-Jordan RREF(A)").clicked() {
                                self.clear_output("Reduzierte Zeilenstufenform RREF(A) inkl. Schritte");
                                let (rref, rank, steps) = self.mat_a.rref_with_steps();
                                self.result_matrix = Some(rref);
                                self.result_lines.push(format!("Rang rg(A) = {}", rank));
                                for s in steps {
                                    self.result_lines.push(format!("- {}", s));
                                }
                            }
                            if ui.button("Eigenwerte λ(A)").clicked() {
                                self.clear_output("Eigenwerte von Matrix A");
                                match self.mat_a.eigenvalues_summary() {
                                    Ok(evs) => self.result_lines = evs,
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui
                                .button(RichText::new("LGS lösen: A · x = b").strong().color(ACCENT_GOLD))
                                .clicked()
                            {
                                self.run_solve_ax_b();
                            }
                        });
                    });

                    ui.add_space(8.0);
                    // Result Display Card
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&self.result_title)
                                    .strong()
                                    .size(15.0)
                                    .color(ACCENT_GOLD),
                            );
                            if let Some(rm) = &self.result_matrix {
                                if ui.small_button("Ergebnis -> Matrix A").clicked() {
                                    self.mat_a = rm.clone();
                                }
                            }
                        });
                        ui.separator();

                        if let Some(err) = &self.error_msg {
                            ui.colored_label(ACCENT_CORAL, format!("! {}", err));
                        }

                        if let Some(rm) = &self.result_matrix {
                            Grid::new("matrix_result_grid")
                                .striped(true)
                                .spacing([18.0, 6.0])
                                .show(ui, |ui| {
                                    for r in 0..rm.rows {
                                        for c in 0..rm.cols {
                                            ui.monospace(format!(
                                                "{:>10}",
                                                format_clean_f64(rm.get(r, c))
                                            ));
                                        }
                                        ui.end_row();
                                    }
                                });
                        }

                        for line in &self.result_lines {
                            ui.colored_label(ACCENT_TEAL, RichText::new(line).monospace().size(14.0));
                        }
                    });
                });
        });
    }
}

fn matrix_editor_ui(ui: &mut Ui, title: &str, mat: &mut Matrix, color: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong().size(15.0).color(color));
        let mut r = mat.rows;
        let mut c = mat.cols;
        ui.small("Zeilen:");
        if ui.add(DragValue::new(&mut r).range(1..=6)).changed() {
            mat.resize(r, c);
        }
        ui.small("Spalten:");
        if ui.add(DragValue::new(&mut c).range(1..=6)).changed() {
            mat.resize(r, c);
        }
    });
    ui.add_space(4.0);
    Grid::new(title).spacing([6.0, 6.0]).show(ui, |ui| {
        for r in 0..mat.rows {
            for c in 0..mat.cols {
                let mut v = mat.get(r, c);
                if ui.add(DragValue::new(&mut v).speed(0.2)).changed() {
                    mat.set(r, c, v);
                }
            }
            ui.end_row();
        }
    });
}

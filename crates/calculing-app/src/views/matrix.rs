use crate::theme::{accent_primary, card_frame, section_heading, text_muted, text_primary};
use calculing_core::ast::format_clean_f64;
use calculing_core::linalg::Matrix;
use egui::{CentralPanel, Color32, DragValue, Grid, RichText, ScrollArea, Ui};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixState {
    pub mat_a: Matrix,
    pub mat_b: Matrix,
    pub rhs_b: Vec<f64>,
    pub scalar: f64,
    pub result_title: Option<String>,
    pub result_matrix: Option<Matrix>,
    pub result_lines: Vec<String>,
    pub error_msg: Option<String>,
}

impl Default for MatrixState {
    fn default() -> Self {
        // Clean identity initialization — no pre-loaded arbitrary numbers!
        Self {
            mat_a: Matrix::identity(3),
            mat_b: Matrix::identity(3),
            rhs_b: vec![0.0, 0.0, 0.0],
            scalar: 2.0,
            result_title: None,
            result_matrix: None,
            result_lines: Vec::new(),
            error_msg: None,
        }
    }
}

impl MatrixState {
    fn clear_output(&mut self, title: impl Into<String>) {
        self.result_title = Some(title.into());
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
                        .push(format!("x_{} = {}", i + 1, format_clean_f64(*val)));
                }
            }
            Err(e) => self.error_msg = Some(e),
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) {
        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.columns(2, |cols| {
                        card_frame(dark_mode).show(&mut cols[0], |ui| {
                            matrix_editor_ui(ui, "MATRIX A", &mut self.mat_a, dark_mode);
                            if self.rhs_b.len() != self.mat_a.rows {
                                self.rhs_b.resize(self.mat_a.rows, 0.0);
                            }
                            ui.separator();
                            ui.label(section_heading("VEKTOR B (FÜR LGS A · X = B)", dark_mode));
                            ui.horizontal_wrapped(|ui| {
                                for (i, bv) in self.rhs_b.iter_mut().enumerate() {
                                    ui.add(
                                        DragValue::new(bv)
                                            .speed(0.2)
                                            .prefix(format!("b_{}: ", i + 1)),
                                    );
                                }
                            });
                        });

                        card_frame(dark_mode).show(&mut cols[1], |ui| {
                            matrix_editor_ui(ui, "MATRIX B", &mut self.mat_b, dark_mode);
                            ui.separator();
                            ui.horizontal(|ui| {
                                if ui.small_button("A ↔ B tauschen").clicked() {
                                    std::mem::swap(&mut self.mat_a, &mut self.mat_b);
                                }
                                if ui.small_button("Nullmatrix").clicked() {
                                    self.mat_a = Matrix::zeros(self.mat_a.rows, self.mat_a.cols);
                                }
                                if ui.small_button("Einheitsmatrix I").clicked() {
                                    let n = self.mat_a.rows.max(2);
                                    self.mat_a = Matrix::identity(n);
                                }
                                ui.small("k =");
                                ui.add(DragValue::new(&mut self.scalar).speed(0.25));
                            });
                        });
                    });

                    ui.add_space(8.0);
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(section_heading("MATRIZENOPERATIONEN", dark_mode));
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
                                    "Skalarprodukt {} · A",
                                    format_clean_f64(self.scalar)
                                ));
                                self.result_matrix = Some(self.mat_a.scale(self.scalar));
                            }
                            if ui.button("Transponierte Aᵀ").clicked() {
                                self.clear_output("Transponierte Matrix Aᵀ");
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
                            if ui.button("det(A), Spur & Rang").clicked() {
                                self.clear_output("Determinante, Spur & Rang von A");
                                match (self.mat_a.det(), self.mat_a.trace()) {
                                    (Ok(d), Ok(tr)) => {
                                        let (_, rank, _) = self.mat_a.rref_with_steps();
                                        self.result_lines
                                            .push(format!("det(A) = {}", format_clean_f64(d)));
                                        self.result_lines
                                            .push(format!("Spur tr(A) = {}", format_clean_f64(tr)));
                                        self.result_lines.push(format!("Rang rg(A) = {}", rank));
                                    }
                                    (Err(e), _) | (_, Err(e)) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("Inverse A⁻¹").clicked() {
                                self.clear_output("Inverse Matrix A⁻¹");
                                match self.mat_a.inverse() {
                                    Ok(inv) => self.result_matrix = Some(inv),
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("Gauß-Jordan RREF(A)").clicked() {
                                self.clear_output("Reduzierte Zeilenstufenform RREF(A)");
                                let (rref, rank, steps) = self.mat_a.rref_with_steps();
                                self.result_matrix = Some(rref);
                                self.result_lines.push(format!("Rang rg(A) = {}", rank));
                                for s in steps {
                                    self.result_lines.push(format!("• {}", s));
                                }
                            }
                            if ui.button("Eigenwerte λ(A)").clicked() {
                                self.clear_output("Eigenwerte von Matrix A");
                                match self.mat_a.eigenvalues_summary() {
                                    Ok(evs) => self.result_lines = evs,
                                    Err(e) => self.error_msg = Some(e),
                                }
                            }
                            if ui.button("LGS lösen: A · x = b").clicked() {
                                self.run_solve_ax_b();
                            }
                        });
                    });

                    if let Some(title) = &self.result_title {
                        let title_owned = title.clone();
                        ui.add_space(8.0);
                        card_frame(dark_mode).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(title_owned)
                                        .strong()
                                        .color(text_primary(dark_mode)),
                                );
                                if let Some(rm) = &self.result_matrix {
                                    if ui.small_button("In Matrix A übernehmen").clicked() {
                                        self.mat_a = rm.clone();
                                    }
                                }
                            });
                            ui.separator();

                            if let Some(err) = &self.error_msg {
                                ui.colored_label(Color32::from_rgb(239, 68, 68), err);
                            }

                            if let Some(rm) = &self.result_matrix {
                                Grid::new("matrix_result_clean")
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
                                ui.label(
                                    RichText::new(line)
                                        .monospace()
                                        .color(accent_primary(dark_mode)),
                                );
                            }
                        });
                    } else {
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Bearbeite oben die Einträge von Matrix A / B und wähle eine Operation.")
                                .size(12.5)
                                .color(text_muted(dark_mode)),
                        );
                    }
                });
        });
    }
}

fn matrix_editor_ui(ui: &mut Ui, title: &str, mat: &mut Matrix, dark_mode: bool) {
    ui.horizontal(|ui| {
        ui.label(section_heading(title, dark_mode));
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

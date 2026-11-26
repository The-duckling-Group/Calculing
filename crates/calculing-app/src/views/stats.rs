use crate::theme::{card_frame, ACCENT_CORAL, ACCENT_GOLD, ACCENT_SKY, ACCENT_TEAL};
use calculing_core::ast::format_clean_f64;
use calculing_core::stats::{
    compute_descriptive, fit_regression, RegressionKind, UnitCategory,
};
use calculing_render::camera2d::Camera2D;
use egui::{
    CentralPanel, Color32, ComboBox, DragValue, FontId, Grid, Pos2, RichText, ScrollArea, Sense,
    Shape, Stroke, TextEdit, Ui,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolsSubTab {
    StatsRegression,
    UnitConverter,
    Programmer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsToolsState {
    pub sub_tab: ToolsSubTab,
    pub x_data_str: String,
    pub y_data_str: String,
    pub reg_kind: RegressionKind,
    pub plot_cam: Camera2D,
    // Unit converter
    pub unit_cat: UnitCategory,
    pub unit_from: usize,
    pub unit_to: usize,
    pub unit_val: f64,
    // Programmer base calculator
    pub prog_val: i64,
    pub prog_rhs: i64,
}

impl Default for StatsToolsState {
    fn default() -> Self {
        let mut cam = Camera2D::default();
        cam.center_x = 3.5;
        cam.center_y = 5.5;
        cam.scale = 38.0;

        Self {
            sub_tab: ToolsSubTab::StatsRegression,
            x_data_str: "1, 2, 3, 4, 5, 6, 7".into(),
            y_data_str: "1.8, 3.5, 4.9, 7.2, 8.8, 10.7, 12.6".into(),
            reg_kind: RegressionKind::Linear,
            plot_cam: cam,
            unit_cat: UnitCategory::Length,
            unit_from: 2, // m
            unit_to: 3,   // km
            unit_val: 1500.0,
            prog_val: 2026,
            prog_rhs: 255,
        }
    }
}

impl StatsToolsState {
    /// Returns optional regression curve expression if the user clicks "In 2D-Grafik übernehmen".
    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) -> Option<String> {
        let mut export_to_2d: Option<String> = None;

        CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.sub_tab,
                    ToolsSubTab::StatsRegression,
                    "Statistik & Regression",
                );
                ui.selectable_value(
                    &mut self.sub_tab,
                    ToolsSubTab::UnitConverter,
                    "Einheiten & Konstanten",
                );
                ui.selectable_value(
                    &mut self.sub_tab,
                    ToolsSubTab::Programmer,
                    "Programmierer (HEX / BIN)",
                );
            });
            ui.separator();

            match self.sub_tab {
                ToolsSubTab::StatsRegression => {
                    let xs = parse_num_list(&self.x_data_str);
                    let ys = parse_num_list(&self.y_data_str);
                    let pairs: Vec<(f64, f64)> =
                        xs.iter().copied().zip(ys.iter().copied()).collect();

                    ui.columns(2, |cols| {
                        ScrollArea::vertical().show(&mut cols[0], |ui| {
                            card_frame(dark_mode).show(ui, |ui| {
                                ui.label(RichText::new("Datensatz X:").strong());
                                ui.add(
                                    TextEdit::singleline(&mut self.x_data_str)
                                        .font(FontId::monospace(13.5))
                                        .desired_width(f32::INFINITY),
                                );
                                ui.label(RichText::new("Datensatz Y (für Regression):").strong());
                                ui.add(
                                    TextEdit::singleline(&mut self.y_data_str)
                                        .font(FontId::monospace(13.5))
                                        .desired_width(f32::INFINITY),
                                );

                                ComboBox::from_label("Regressions-Modell")
                                    .selected_text(self.reg_kind.label())
                                    .show_ui(ui, |ui| {
                                        for k in RegressionKind::ALL {
                                            ui.selectable_value(&mut self.reg_kind, k, k.label());
                                        }
                                    });
                            });

                            ui.add_space(6.0);
                            if let Some(st) = compute_descriptive(&xs) {
                                card_frame(dark_mode).show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Kennwerte für X")
                                            .strong()
                                            .color(ACCENT_GOLD),
                                    );
                                    Grid::new("stats_desc_grid")
                                        .num_columns(4)
                                        .spacing([14.0, 5.0])
                                        .show(ui, |ui| {
                                            ui.label("Anzahl n:");
                                            ui.monospace(format!("{}", st.count));
                                            ui.label("Summe ∑x:");
                                            ui.monospace(format_clean_f64(st.sum));
                                            ui.end_row();

                                            ui.label("Mittelwert:");
                                            ui.monospace(format_clean_f64(st.mean));
                                            ui.label("Median:");
                                            ui.monospace(format_clean_f64(st.median));
                                            ui.end_row();

                                            ui.label("StdAbw σ (Pop):");
                                            ui.monospace(format_clean_f64(st.pop_std_dev));
                                            ui.label("StdAbw s (Stichpr.):");
                                            ui.monospace(format_clean_f64(st.sample_std_dev));
                                            ui.end_row();

                                            ui.label("Min / Max:");
                                            ui.monospace(format!(
                                                "{} / {}",
                                                format_clean_f64(st.min),
                                                format_clean_f64(st.max)
                                            ));
                                            ui.label("Q1 / Q3 (IQR):");
                                            ui.monospace(format!(
                                                "{} / {} ({})",
                                                format_clean_f64(st.q1),
                                                format_clean_f64(st.q3),
                                                format_clean_f64(st.iqr)
                                            ));
                                            ui.end_row();
                                        });
                                });
                            }

                            ui.add_space(6.0);
                            card_frame(dark_mode).show(ui, |ui| {
                                ui.label(
                                    RichText::new("Regressions-Ergebnis")
                                        .strong()
                                        .color(ACCENT_TEAL),
                                );
                                match fit_regression(&pairs, self.reg_kind) {
                                    Ok(reg) => {
                                        ui.label(
                                            RichText::new(&reg.equation)
                                                .monospace()
                                                .strong()
                                                .size(15.0)
                                                .color(ACCENT_GOLD),
                                        );
                                        ui.monospace(format!(
                                            "Bestimmtheitsmaß R² = {:.6}",
                                            reg.r_squared
                                        ));
                                        if ui
                                            .button("-> Regressionskurve in 2D-Grafik übernehmen")
                                            .clicked()
                                        {
                                            export_to_2d = Some(format!("y = {}", reg.expr_str));
                                        }
                                    }
                                    Err(e) => {
                                        ui.colored_label(ACCENT_CORAL, e);
                                    }
                                }
                            });
                        });

                        // Right Column: Live Scatter & Fitted Regression Curve Canvas
                        let avail = cols[1].available_size();
                        let (rect, resp) =
                            cols[1].allocate_exact_size(avail, Sense::click_and_drag());
                        if resp.dragged() {
                            self.plot_cam.pan_pixels(resp.drag_delta());
                        }
                        if resp.hovered() {
                            let sc = cols[1].input(|i| i.smooth_scroll_delta.y);
                            if sc.abs() > 0.1 {
                                if let Some(ptr) = cols[1].input(|i| i.pointer.hover_pos()) {
                                    self.plot_cam
                                        .zoom_at(rect, ptr, (sc as f64 * 0.002).exp());
                                }
                            }
                        }

                        let painter = cols[1].painter_at(rect);
                        self.plot_cam.draw_axes_and_grid(&painter, rect, dark_mode);

                        if let Ok(reg) = fit_regression(&pairs, self.reg_kind) {
                            let (x_min, x_max, _, _) = self.plot_cam.world_bounds(rect);
                            let mut strip = Vec::with_capacity(250);
                            for i in 0..=250 {
                                let wx = x_min + (x_max - x_min) * (i as f64) / 250.0;
                                let wy = reg.eval(wx);
                                if wy.is_finite() {
                                    strip.push(self.plot_cam.world_to_screen(rect, wx, wy));
                                }
                            }
                            if strip.len() >= 2 {
                                painter.add(Shape::line(strip, Stroke::new(2.5, ACCENT_TEAL)));
                            }
                        }

                        for &(px, py) in &pairs {
                            let sp = self.plot_cam.world_to_screen(rect, px, py);
                            if rect.contains(sp) {
                                painter.circle_filled(sp, 5.2, ACCENT_GOLD);
                                painter.circle_stroke(sp, 5.2, Stroke::new(1.3, Color32::WHITE));
                            }
                        }
                        let _ = Pos2::ZERO;
                    });
                }

                ToolsSubTab::UnitConverter => {
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(
                            RichText::new("Präzisions-Einheitenumrechner")
                                .strong()
                                .size(16.0)
                                .color(ACCENT_GOLD),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for cat in UnitCategory::ALL {
                                if ui
                                    .selectable_label(self.unit_cat == cat, cat.label_de())
                                    .clicked()
                                {
                                    self.unit_cat = cat;
                                    self.unit_from = 0;
                                    self.unit_to = 1.min(cat.units().len().saturating_sub(1));
                                }
                            }
                        });
                        ui.separator();

                        let units = self.unit_cat.units();
                        self.unit_from = self.unit_from.min(units.len() - 1);
                        self.unit_to = self.unit_to.min(units.len() - 1);

                        ui.horizontal(|ui| {
                            ui.add(DragValue::new(&mut self.unit_val).speed(1.0));
                            ComboBox::from_id_salt("u_from")
                                .selected_text(units[self.unit_from].0)
                                .show_ui(ui, |ui| {
                                    for (i, &(name, _)) in units.iter().enumerate() {
                                        ui.selectable_value(&mut self.unit_from, i, name);
                                    }
                                });
                            if ui.button("<->").clicked() {
                                std::mem::swap(&mut self.unit_from, &mut self.unit_to);
                            }
                            let converted =
                                self.unit_cat
                                    .convert(self.unit_val, self.unit_from, self.unit_to);
                            ui.label(
                                RichText::new(format!("=  {}", format_clean_f64(converted)))
                                    .monospace()
                                    .strong()
                                    .size(18.0)
                                    .color(ACCENT_TEAL),
                            );
                            ComboBox::from_id_salt("u_to")
                                .selected_text(units[self.unit_to].0)
                                .show_ui(ui, |ui| {
                                    for (i, &(name, _)) in units.iter().enumerate() {
                                        ui.selectable_value(&mut self.unit_to, i, name);
                                    }
                                });
                        });
                    });

                    ui.add_space(10.0);
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(
                            RichText::new("Physikalische Naturkonstanten (CODATA)")
                                .strong()
                                .color(ACCENT_SKY),
                        );
                        let consts = [
                            ("Lichtgeschwindigkeit c", "299 792 458 m/s"),
                            ("Gravitationskonstante G", "6.67430e-11 m³/(kg·s²)"),
                            ("Plancksches Wirkungsquantum h", "6.62607015e-34 J·s"),
                            ("Elementarladung e", "1.602176634e-19 C"),
                            ("Avogadro-Konstante N_A", "6.02214076e23 mol^-1"),
                            ("Boltzmann-Konstante k_B", "1.380649e-23 J/K"),
                            ("Universelle Gaskonstante R", "8.314462618 J/(mol·K)"),
                            ("Normfallbeschleunigung g", "9.80665 m/s²"),
                        ];
                        Grid::new("codata_grid")
                            .striped(true)
                            .spacing([24.0, 6.0])
                            .show(ui, |ui| {
                                for (name, val) in consts {
                                    ui.label(name);
                                    ui.monospace(val);
                                    ui.end_row();
                                }
                            });
                    });
                }

                ToolsSubTab::Programmer => {
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(
                            RichText::new("64-Bit Programmierer- & Zahlensystem-Rechner")
                                .strong()
                                .size(16.0)
                                .color(ACCENT_GOLD),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Wert A (DEC):");
                            ui.add(DragValue::new(&mut self.prog_val).speed(1.0));
                            ui.label("Wert B (DEC):");
                            ui.add(DragValue::new(&mut self.prog_rhs).speed(1.0));
                        });
                        ui.separator();

                        let u = self.prog_val as u64;
                        Grid::new("prog_bases_grid")
                            .spacing([18.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("HEX (Basis 16):");
                                ui.colored_label(
                                    ACCENT_GOLD,
                                    RichText::new(format!("0x{:X}", u)).monospace().strong(),
                                );
                                ui.end_row();

                                ui.label("DEC (Basis 10):");
                                ui.monospace(format!("{}", self.prog_val));
                                ui.end_row();

                                ui.label("OCT (Basis 8):");
                                ui.monospace(format!("0o{:o}", u));
                                ui.end_row();

                                ui.label("BIN (Basis 2):");
                                ui.colored_label(
                                    ACCENT_TEAL,
                                    RichText::new(format!("{:016b}", (u & 0xFFFF)))
                                        .monospace(),
                                );
                                ui.end_row();
                            });

                        ui.add_space(6.0);
                        ui.label(RichText::new("Interaktive 16-Bit Schalter (Klicken zum Umschalten):").small());
                        ui.horizontal_wrapped(|ui| {
                            for bit in (0..16).rev() {
                                let is_on = ((self.prog_val >> bit) & 1) == 1;
                                if ui
                                    .selectable_label(is_on, if is_on { "1" } else { "0" })
                                    .on_hover_text(format!("Bit {}", bit))
                                    .clicked()
                                {
                                    self.prog_val ^= 1 << bit;
                                }
                            }
                        });

                        ui.separator();
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("A AND B").clicked() {
                                self.prog_val &= self.prog_rhs;
                            }
                            if ui.button("A OR B").clicked() {
                                self.prog_val |= self.prog_rhs;
                            }
                            if ui.button("A XOR B").clicked() {
                                self.prog_val ^= self.prog_rhs;
                            }
                            if ui.button("NOT A").clicked() {
                                self.prog_val = !self.prog_val;
                            }
                            if ui.button("A << 1").clicked() {
                                self.prog_val <<= 1;
                            }
                            if ui.button("A >> 1").clicked() {
                                self.prog_val >>= 1;
                            }
                        });
                    });
                }
            }
        });

        export_to_2d
    }
}

fn parse_num_list(s: &str) -> Vec<f64> {
    s.split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter_map(|tok| {
            let t = tok.trim();
            if t.is_empty() {
                None
            } else {
                t.parse::<f64>().ok()
            }
        })
        .collect()
}

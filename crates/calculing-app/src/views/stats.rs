use crate::theme::{
    accent_primary, card_frame, section_heading, text_muted, text_primary, PLOT_PALETTE,
};
use calculing_core::ast::format_clean_f64;
use calculing_core::eval::{binomial_coeff, erf_approx};
use calculing_core::stats::{compute_descriptive, fit_regression, RegressionKind, UnitCategory};
use calculing_render::camera2d::Camera2D;
use egui::{
    CentralPanel, Color32, ComboBox, CornerRadius, DragValue, FontId, Grid, Pos2, Rect, RichText,
    ScrollArea, Sense, Shape, Stroke, TextEdit, Ui,
};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, SQRT_2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolsSubTab {
    Probability,
    StatsRegression,
    UnitConverter,
    Programmer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DistKind {
    Normal,
    Binomial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsToolsState {
    pub sub_tab: ToolsSubTab,
    // GeoGebra Probability Distribution Visualizer
    pub dist_kind: DistKind,
    pub norm_mu: f64,
    pub norm_sigma: f64,
    pub norm_a: f64,
    pub norm_b: f64,
    pub binom_n: usize,
    pub binom_p: f64,
    pub binom_k1: usize,
    pub binom_k2: usize,
    // Stats & Regression (starts clean!)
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
        Self {
            sub_tab: ToolsSubTab::Probability,
            dist_kind: DistKind::Normal,
            norm_mu: 0.0,
            norm_sigma: 1.0,
            norm_a: -1.0,
            norm_b: 1.0,
            binom_n: 20,
            binom_p: 0.5,
            binom_k1: 8,
            binom_k2: 12,
            x_data_str: String::new(),
            y_data_str: String::new(),
            reg_kind: RegressionKind::Linear,
            plot_cam: Camera2D::default(),
            unit_cat: UnitCategory::Length,
            unit_from: 2,
            unit_to: 3,
            unit_val: 1.0,
            prog_val: 0,
            prog_rhs: 0,
        }
    }
}

impl StatsToolsState {
    pub fn ui(&mut self, ui: &mut Ui, dark_mode: bool) -> Option<String> {
        let mut export_to_2d: Option<String> = None;

        CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.sub_tab,
                    ToolsSubTab::Probability,
                    "Wahrscheinlichkeitsrechner",
                );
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
                ToolsSubTab::Probability => {
                    self.render_probability_calculator(ui, dark_mode);
                }
                ToolsSubTab::StatsRegression => {
                    export_to_2d = self.render_stats_regression(ui, dark_mode);
                }
                ToolsSubTab::UnitConverter => {
                    self.render_unit_converter(ui, dark_mode);
                }
                ToolsSubTab::Programmer => {
                    self.render_programmer_calc(ui, dark_mode);
                }
            }
        });

        export_to_2d
    }

    fn render_probability_calculator(&mut self, ui: &mut Ui, dark_mode: bool) {
        ui.columns(2, |cols| {
            card_frame(dark_mode).show(&mut cols[0], |ui| {
                ui.label(section_heading("VERTEILUNG WÄHLEN", dark_mode));
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.dist_kind, DistKind::Normal, "Normalverteilung");
                    ui.selectable_value(
                        &mut self.dist_kind,
                        DistKind::Binomial,
                        "Binomialverteilung",
                    );
                });
                ui.separator();

                match self.dist_kind {
                    DistKind::Normal => {
                        Grid::new("norm_cfg")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Erwartungswert μ:");
                                ui.add(DragValue::new(&mut self.norm_mu).speed(0.1));
                                ui.end_row();

                                ui.label("Standardabweichung σ:");
                                ui.add(
                                    DragValue::new(&mut self.norm_sigma)
                                        .speed(0.05)
                                        .range(0.05..=1000.0),
                                );
                                ui.end_row();

                                ui.label("Untere Grenze a:");
                                ui.add(DragValue::new(&mut self.norm_a).speed(0.1));
                                ui.end_row();

                                ui.label("Obere Grenze b:");
                                ui.add(DragValue::new(&mut self.norm_b).speed(0.1));
                                ui.end_row();
                            });

                        let (lo, hi) = if self.norm_a <= self.norm_b {
                            (self.norm_a, self.norm_b)
                        } else {
                            (self.norm_b, self.norm_a)
                        };
                        let cdf = |x: f64| -> f64 {
                            0.5 * (1.0 + erf_approx((x - self.norm_mu) / (self.norm_sigma * SQRT_2)))
                        };
                        let prob = (cdf(hi) - cdf(lo)).clamp(0.0, 1.0);
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "P({} ≤ X ≤ {}) = {:.6}   ({:.2} %)",
                                format_clean_f64(lo),
                                format_clean_f64(hi),
                                prob,
                                prob * 100.0
                            ))
                            .monospace()
                            .strong()
                            .size(15.0)
                            .color(accent_primary(dark_mode)),
                        );
                        ui.monospace(format!("P(X ≤ b) = {:.6}", cdf(hi)));
                        ui.monospace(format!("P(X ≥ a) = {:.6}", 1.0 - cdf(lo)));
                    }
                    DistKind::Binomial => {
                        Grid::new("binom_cfg")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Versuchsanzahl n:");
                                ui.add(DragValue::new(&mut self.binom_n).range(1..=120));
                                ui.end_row();

                                ui.label("Trefferwahrscheinlichkeit p:");
                                ui.add(
                                    DragValue::new(&mut self.binom_p)
                                        .speed(0.01)
                                        .range(0.0..=1.0),
                                );
                                ui.end_row();

                                ui.label("Von k₁:");
                                ui.add(DragValue::new(&mut self.binom_k1).range(0..=self.binom_n));
                                ui.end_row();

                                ui.label("Bis k₂:");
                                ui.add(DragValue::new(&mut self.binom_k2).range(0..=self.binom_n));
                                ui.end_row();
                            });

                        let (k_lo, k_hi) = if self.binom_k1 <= self.binom_k2 {
                            (self.binom_k1, self.binom_k2)
                        } else {
                            (self.binom_k2, self.binom_k1)
                        };
                        let nf = self.binom_n as f64;
                        let p = self.binom_p;
                        let mut sum_p = 0.0;
                        for k in k_lo..=k_hi.min(self.binom_n) {
                            let kf = k as f64;
                            sum_p += binomial_coeff(nf, kf) * p.powf(kf) * (1.0 - p).powf(nf - kf);
                        }
                        let mu = nf * p;
                        let sigma = (nf * p * (1.0 - p)).sqrt();
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "P({} ≤ X ≤ {}) = {:.6}   ({:.2} %)",
                                k_lo,
                                k_hi,
                                sum_p,
                                sum_p * 100.0
                            ))
                            .monospace()
                            .strong()
                            .size(15.0)
                            .color(accent_primary(dark_mode)),
                        );
                        ui.monospace(format!(
                            "μ = n·p = {}   |   σ = √(n·p·(1−p)) = {}",
                            format_clean_f64(mu),
                            format_clean_f64(sigma)
                        ));
                    }
                }
            });

            // Right Column: Live GeoGebra Probability Curve / Histogram Canvas!
            let (rect, _) = cols[1].allocate_exact_size(cols[1].available_size(), Sense::hover());
            let painter = cols[1].painter_at(rect);
            let bg = if dark_mode {
                Color32::from_rgb(18, 20, 26)
            } else {
                Color32::from_rgb(255, 255, 255)
            };
            painter.rect_filled(rect, CornerRadius::same(7), bg);

            let pad_l = 42.0;
            let pad_r = 20.0;
            let pad_t = 24.0;
            let pad_b = 34.0;
            let plot_r = Rect::from_min_max(
                Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
                Pos2::new(rect.right() - pad_r, rect.bottom() - pad_b),
            );
            let axis_col = text_muted(dark_mode);
            painter.line_segment(
                [plot_r.left_bottom(), plot_r.right_bottom()],
                Stroke::new(1.4, axis_col),
            );

            let col_main = PLOT_PALETTE[0];
            let col_fill = Color32::from_rgba_unmultiplied(col_main.r(), col_main.g(), col_main.b(), 72);

            match self.dist_kind {
                DistKind::Normal => {
                    let x_min = self.norm_mu - 4.0 * self.norm_sigma;
                    let x_max = self.norm_mu + 4.0 * self.norm_sigma;
                    let y_peak = 1.0 / (self.norm_sigma * (2.0 * PI).sqrt());
                    let map_pt = |x: f64, y: f64| -> Pos2 {
                        let u = ((x - x_min) / (x_max - x_min)) as f32;
                        let v = (y / (y_peak * 1.12)) as f32;
                        Pos2::new(
                            plot_r.left() + u * plot_r.width(),
                            plot_r.bottom() - v * plot_r.height(),
                        )
                    };

                    let (lo, hi) = if self.norm_a <= self.norm_b {
                        (self.norm_a.max(x_min), self.norm_b.min(x_max))
                    } else {
                        (self.norm_b.max(x_min), self.norm_a.min(x_max))
                    };
                    if hi > lo {
                        let segs = 120usize;
                        for i in 0..segs {
                            let xa = lo + (hi - lo) * (i as f64) / (segs as f64);
                            let xb = lo + (hi - lo) * ((i + 1) as f64) / (segs as f64);
                            let za = (xa - self.norm_mu) / self.norm_sigma;
                            let zb = (xb - self.norm_mu) / self.norm_sigma;
                            let ya = (-0.5 * za * za).exp() * y_peak;
                            let yb = (-0.5 * zb * zb).exp() * y_peak;
                            let p0 = map_pt(xa, 0.0);
                            let p1 = map_pt(xa, ya);
                            let p2 = map_pt(xb, yb);
                            let p3 = map_pt(xb, 0.0);
                            painter.add(Shape::convex_polygon(
                                vec![p0, p1, p2, p3],
                                col_fill,
                                Stroke::NONE,
                            ));
                        }
                    }

                    let mut curve = Vec::with_capacity(201);
                    for i in 0..=200 {
                        let x = x_min + (x_max - x_min) * (i as f64) / 200.0;
                        let z = (x - self.norm_mu) / self.norm_sigma;
                        let y = (-0.5 * z * z).exp() * y_peak;
                        curve.push(map_pt(x, y));
                    }
                    painter.add(Shape::line(curve, Stroke::new(2.4, col_main)));

                    for s_mult in -3..=3 {
                        let xv = self.norm_mu + (s_mult as f64) * self.norm_sigma;
                        let sp = map_pt(xv, 0.0);
                        painter.text(
                            Pos2::new(sp.x, plot_r.bottom() + 6.0),
                            egui::Align2::CENTER_TOP,
                            format_clean_f64(xv),
                            FontId::proportional(11.0),
                            axis_col,
                        );
                    }
                }
                DistKind::Binomial => {
                    let n = self.binom_n;
                    let nf = n as f64;
                    let p = self.binom_p;
                    let mut probs = Vec::with_capacity(n + 1);
                    let mut max_p = 1e-6_f64;
                    for k in 0..=n {
                        let kf = k as f64;
                        let pk = binomial_coeff(nf, kf) * p.powf(kf) * (1.0 - p).powf(nf - kf);
                        max_p = max_p.max(pk);
                        probs.push(pk);
                    }
                    let (k_lo, k_hi) = if self.binom_k1 <= self.binom_k2 {
                        (self.binom_k1, self.binom_k2)
                    } else {
                        (self.binom_k2, self.binom_k1)
                    };
                    let bar_step = plot_r.width() / ((n + 1) as f32);
                    let bar_w = (bar_step * 0.76).max(2.0);
                    for (k, &pk) in probs.iter().enumerate() {
                        let h = ((pk / (max_p * 1.12)) as f32) * plot_r.height();
                        let cx = plot_r.left() + ((k as f32) + 0.5) * bar_step;
                        let r_bar = Rect::from_min_max(
                            Pos2::new(cx - bar_w * 0.5, plot_r.bottom() - h),
                            Pos2::new(cx + bar_w * 0.5, plot_r.bottom()),
                        );
                        let selected = k >= k_lo && k <= k_hi;
                        painter.rect(
                            r_bar,
                            CornerRadius::same(2),
                            if selected {
                                col_main
                            } else {
                                Color32::from_rgba_unmultiplied(100, 116, 139, 85)
                            },
                            Stroke::new(1.0, if selected { col_main } else { axis_col }),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            }
        });
    }

    fn render_stats_regression(&mut self, ui: &mut Ui, dark_mode: bool) -> Option<String> {
        let mut export_to_2d = None;
        let xs = parse_num_list(&self.x_data_str);
        let ys = parse_num_list(&self.y_data_str);
        let pairs: Vec<(f64, f64)> = xs.iter().copied().zip(ys.iter().copied()).collect();

        ui.columns(2, |cols| {
            ScrollArea::vertical().show(&mut cols[0], |ui| {
                card_frame(dark_mode).show(ui, |ui| {
                    ui.label(section_heading("STICHPROBENDATEN EINGEBEN", dark_mode));
                    ui.small("Werte durch Komma oder Leerzeichen trennen:");
                    ui.label("X-Werte:");
                    ui.add(
                        TextEdit::singleline(&mut self.x_data_str)
                            .hint_text("z.B. 1, 2, 3, 4, 5")
                            .font(FontId::monospace(13.5))
                            .desired_width(f32::INFINITY),
                    );
                    ui.label("Y-Werte (optional für Regression):");
                    ui.add(
                        TextEdit::singleline(&mut self.y_data_str)
                            .hint_text("z.B. 2.1, 3.9, 6.2, 8.0, 9.8")
                            .font(FontId::monospace(13.5))
                            .desired_width(f32::INFINITY),
                    );

                    ComboBox::from_label("Regressionsmodell")
                        .selected_text(self.reg_kind.label())
                        .show_ui(ui, |ui| {
                            for k in RegressionKind::ALL {
                                ui.selectable_value(&mut self.reg_kind, k, k.label());
                            }
                        });
                });

                if let Some(st) = compute_descriptive(&xs) {
                    ui.add_space(6.0);
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(section_heading("DESKRIPTIVE STATISTIK (X)", dark_mode));
                        Grid::new("stats_desc_clean")
                            .num_columns(4)
                            .striped(true)
                            .spacing([14.0, 5.0])
                            .show(ui, |ui| {
                                ui.label("n:");
                                ui.monospace(format!("{}", st.count));
                                ui.label("∑x:");
                                ui.monospace(format_clean_f64(st.sum));
                                ui.end_row();

                                ui.label("Mittelwert x̄:");
                                ui.monospace(format_clean_f64(st.mean));
                                ui.label("Median:");
                                ui.monospace(format_clean_f64(st.median));
                                ui.end_row();

                                ui.label("σ (Pop.):");
                                ui.monospace(format_clean_f64(st.pop_std_dev));
                                ui.label("s (Stichpr.):");
                                ui.monospace(format_clean_f64(st.sample_std_dev));
                                ui.end_row();

                                ui.label("Min / Max:");
                                ui.monospace(format!(
                                    "{} / {}",
                                    format_clean_f64(st.min),
                                    format_clean_f64(st.max)
                                ));
                                ui.label("Q₁ / Q₃:");
                                ui.monospace(format!(
                                    "{} / {}",
                                    format_clean_f64(st.q1),
                                    format_clean_f64(st.q3)
                                ));
                                ui.end_row();
                            });
                    });
                }

                if pairs.len() >= 2 {
                    ui.add_space(6.0);
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.label(section_heading("REGRESSIONSANALYSE", dark_mode));
                        match fit_regression(&pairs, self.reg_kind) {
                            Ok(reg) => {
                                ui.label(
                                    RichText::new(&reg.equation)
                                        .monospace()
                                        .strong()
                                        .size(14.5)
                                        .color(text_primary(dark_mode)),
                                );
                                ui.monospace(format!("Bestimmtheitsmaß R² = {:.6}", reg.r_squared));
                                if ui.button("In 2D-Grafikrechner öffnen").clicked() {
                                    export_to_2d = Some(format!("y = {}", reg.expr_str));
                                }
                            }
                            Err(e) => {
                                ui.colored_label(Color32::from_rgb(239, 68, 68), e);
                            }
                        }
                    });
                }
            });

            let avail = cols[1].available_size();
            let (rect, resp) = cols[1].allocate_exact_size(avail, Sense::click_and_drag());
            if resp.dragged() {
                self.plot_cam.pan_pixels(resp.drag_delta());
            }
            if resp.hovered() {
                let sc = cols[1].input(|i| i.smooth_scroll_delta.y);
                if sc.abs() > 0.1 {
                    if let Some(ptr) = cols[1].input(|i| i.pointer.hover_pos()) {
                        let f = (sc as f64 * 0.002).exp();
                        self.plot_cam.zoom_at(rect, ptr, f, f);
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
                    painter.add(Shape::line(strip, Stroke::new(2.4, PLOT_PALETTE[0])));
                }
            }

            for &(px, py) in &pairs {
                let sp = self.plot_cam.world_to_screen(rect, px, py);
                if rect.contains(sp) {
                    painter.circle_filled(sp, 5.0, PLOT_PALETTE[1]);
                    painter.circle_stroke(sp, 5.0, Stroke::new(1.3, Color32::WHITE));
                }
            }
        });
        export_to_2d
    }

    fn render_unit_converter(&mut self, ui: &mut Ui, dark_mode: bool) {
        card_frame(dark_mode).show(ui, |ui| {
            ui.label(section_heading("EINHEITENUMRECHNER", dark_mode));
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
                if ui.button("⇄").clicked() {
                    std::mem::swap(&mut self.unit_from, &mut self.unit_to);
                }
                let converted =
                    self.unit_cat
                        .convert(self.unit_val, self.unit_from, self.unit_to);
                ui.label(
                    RichText::new(format!("=  {}", format_clean_f64(converted)))
                        .monospace()
                        .strong()
                        .size(17.0)
                        .color(accent_primary(dark_mode)),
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
            ui.label(section_heading("PHYSIKALISCHE KONSTANTEN (CODATA)", dark_mode));
            let consts = [
                ("Lichtgeschwindigkeit c", "299 792 458 m/s"),
                ("Gravitationskonstante G", "6.67430 × 10⁻¹¹ m³/(kg·s²)"),
                ("Plancksches Wirkungsquantum h", "6.62607015 × 10⁻³⁴ J·s"),
                ("Elementarladung e", "1.602176634 × 10⁻¹⁹ C"),
                ("Avogadro-Konstante N_A", "6.02214076 × 10²³ mol⁻¹"),
                ("Boltzmann-Konstante k_B", "1.380649 × 10⁻²³ J/K"),
                ("Universelle Gaskonstante R", "8.314462618 J/(mol·K)"),
                ("Normfallbeschleunigung g", "9.80665 m/s²"),
            ];
            Grid::new("codata_grid_pro")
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

    fn render_programmer_calc(&mut self, ui: &mut Ui, dark_mode: bool) {
        card_frame(dark_mode).show(ui, |ui| {
            ui.label(section_heading("64-BIT ZAHLENSYSTEME & BITOPERATIONEN", dark_mode));
            ui.horizontal(|ui| {
                ui.label("Wert A (DEC):");
                ui.add(DragValue::new(&mut self.prog_val).speed(1.0));
                ui.label("Wert B (DEC):");
                ui.add(DragValue::new(&mut self.prog_rhs).speed(1.0));
            });
            ui.separator();

            let u = self.prog_val as u64;
            Grid::new("prog_bases_pro")
                .striped(true)
                .spacing([18.0, 6.0])
                .show(ui, |ui| {
                    ui.label("HEX (16):");
                    ui.monospace(format!("0x{:X}", u));
                    ui.end_row();

                    ui.label("DEC (10):");
                    ui.monospace(format!("{}", self.prog_val));
                    ui.end_row();

                    ui.label("OCT (8):");
                    ui.monospace(format!("0o{:o}", u));
                    ui.end_row();

                    ui.label("BIN (2):");
                    ui.monospace(format!("{:016b}", (u & 0xFFFF)));
                    ui.end_row();
                });

            ui.add_space(6.0);
            ui.small("16-Bit Register (zum Umschalten einzelner Bits anklicken):");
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
                if ui.button("AND").clicked() {
                    self.prog_val &= self.prog_rhs;
                }
                if ui.button("OR").clicked() {
                    self.prog_val |= self.prog_rhs;
                }
                if ui.button("XOR").clicked() {
                    self.prog_val ^= self.prog_rhs;
                }
                if ui.button("NOT").clicked() {
                    self.prog_val = !self.prog_val;
                }
                if ui.button("<< 1").clicked() {
                    self.prog_val <<= 1;
                }
                if ui.button(">> 1").clicked() {
                    self.prog_val >>= 1;
                }
            });
        });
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

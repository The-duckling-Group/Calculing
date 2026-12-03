use crate::keypad::KeypadAction;
use crate::theme::{
    accent_fill, accent_primary, border_hairline, card_frame, section_heading, text_muted,
    text_primary, PLOT_PALETTE,
};
use calculing_core::ast::format_clean_f64;
use calculing_core::eval::EvalEnv;
use calculing_core::spreadsheet::{
    cell_address, col_to_letters, evaluate_grid, shift_formula_references, CellFormat, CellValue,
    SheetCell,
};
use calculing_core::stats::{fit_regression, RegressionKind};
use egui::{
    Align, CentralPanel, Color32, ComboBox, CornerRadius, DragValue, FontId, Frame, Grid, Key,
    Layout, Margin, Panel, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SheetChartKind {
    #[default]
    Columns,
    Line,
    ScatterXY,
}

impl SheetChartKind {
    pub fn label_de(self) -> &'static str {
        match self {
            Self::Columns => "Säulendiagramm",
            Self::Line => "Liniendiagramm",
            Self::ScatterXY => "XY-Punktdiagramm",
        }
    }
}

pub enum SpreadsheetAction {
    None,
    OpenIn2D(String),
    SendToCoordTable(Vec<(String, f64, f64)>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpreadsheetState {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<Vec<SheetCell>>,
    pub sel_row: usize,
    pub sel_col: usize,
    pub sel_end_row: usize,
    pub sel_end_col: usize,
    pub editing_inline: bool,
    pub fill_down_count: usize,
    pub series_start: f64,
    pub series_step: f64,
    pub show_chart_panel: bool,
    pub chart_kind: SheetChartKind,
    pub chart_col_x: usize,
    pub chart_col_y: usize,
    pub csv_import_open: bool,
    pub csv_buffer: String,
}

impl Default for SpreadsheetState {
    fn default() -> Self {
        let rows = 25;
        let cols = 10;
        Self {
            rows,
            cols,
            cells: vec![vec![SheetCell::default(); cols]; rows],
            sel_row: 0,
            sel_col: 0,
            sel_end_row: 0,
            sel_end_col: 0,
            editing_inline: false,
            fill_down_count: 8,
            series_start: 1.0,
            series_step: 1.0,
            show_chart_panel: false,
            chart_kind: SheetChartKind::Columns,
            chart_col_x: 0,
            chart_col_y: 1,
            csv_import_open: false,
            csv_buffer: String::new(),
        }
    }
}

impl SpreadsheetState {
    fn ensure_dimensions(&mut self) {
        self.rows = self.rows.clamp(5, 200);
        self.cols = self.cols.clamp(3, 26);
        if self.cells.len() < self.rows {
            self.cells
                .resize_with(self.rows, || vec![SheetCell::default(); self.cols]);
        } else if self.cells.len() > self.rows {
            self.cells.truncate(self.rows);
        }
        for row in &mut self.cells {
            if row.len() < self.cols {
                row.resize_with(self.cols, SheetCell::default);
            } else if row.len() > self.cols {
                row.truncate(self.cols);
            }
        }
        self.sel_row = self.sel_row.min(self.rows - 1);
        self.sel_col = self.sel_col.min(self.cols - 1);
        self.sel_end_row = self.sel_end_row.min(self.rows - 1);
        self.sel_end_col = self.sel_end_col.min(self.cols - 1);
        self.chart_col_x = self.chart_col_x.min(self.cols - 1);
        self.chart_col_y = self.chart_col_y.min(self.cols - 1);
    }

    pub fn load_xy_pairs(&mut self, pairs: &[(String, f64, f64)]) {
        self.ensure_dimensions();
        let needed = (pairs.len() + 2).max(self.rows).min(200);
        self.rows = needed;
        self.ensure_dimensions();
        self.cells[0][0] = SheetCell {
            raw: "Punkt".into(),
            bold: true,
            ..Default::default()
        };
        self.cells[0][1] = SheetCell {
            raw: "X".into(),
            bold: true,
            ..Default::default()
        };
        self.cells[0][2] = SheetCell {
            raw: "Y".into(),
            bold: true,
            ..Default::default()
        };
        for (i, (lbl, x, y)) in pairs.iter().enumerate() {
            if i + 1 >= self.rows {
                break;
            }
            self.cells[i + 1][0].raw = lbl.clone();
            self.cells[i + 1][1].raw = format_clean_f64(*x);
            self.cells[i + 1][2].raw = format_clean_f64(*y);
        }
        self.sel_row = 1;
        self.sel_col = 1;
        self.sel_end_row = pairs.len().min(self.rows - 1);
        self.sel_end_col = 2;
        self.chart_col_x = 1;
        self.chart_col_y = 2;
    }

    pub fn apply_keypad(&mut self, action: &KeypadAction) {
        self.ensure_dimensions();
        let cell = &mut self.cells[self.sel_row][self.sel_col];
        match action {
            KeypadAction::None => {}
            KeypadAction::Insert(s) => cell.raw.push_str(s),
            KeypadAction::Backspace => {
                cell.raw.pop();
            }
            KeypadAction::Clear => cell.raw.clear(),
            KeypadAction::Submit => {
                if self.sel_row + 1 < self.rows {
                    self.sel_row += 1;
                    self.sel_end_row = self.sel_row;
                    self.sel_end_col = self.sel_col;
                }
            }
        }
    }

    fn selection_bounds(&self) -> ((usize, usize), (usize, usize)) {
        (
            (
                self.sel_row.min(self.sel_end_row),
                self.sel_col.min(self.sel_end_col),
            ),
            (
                self.sel_row.max(self.sel_end_row),
                self.sel_col.max(self.sel_end_col),
            ),
        )
    }

    fn apply_selection_format<F: FnMut(&mut SheetCell)>(&mut self, mut f: F) {
        let ((r1, c1), (r2, c2)) = self.selection_bounds();
        for r in r1..=r2 {
            for c in c1..=c2 {
                f(&mut self.cells[r][c]);
            }
        }
    }

    fn fill_formula_down(&mut self) {
        let src = self.cells[self.sel_row][self.sel_col].clone();
        let max_r = (self.sel_row + self.fill_down_count).min(self.rows - 1);
        for target_r in (self.sel_row + 1)..=max_r {
            let dr = (target_r as isize) - (self.sel_row as isize);
            let shifted = shift_formula_references(&src.raw, dr, 0);
            self.cells[target_r][self.sel_col] = SheetCell {
                raw: shifted,
                format: src.format,
                bold: src.bold,
            };
        }
        self.sel_end_row = max_r;
    }

    fn fill_series_down(&mut self) {
        let max_r = (self.sel_row + self.fill_down_count.saturating_sub(1)).min(self.rows - 1);
        for (k, r) in (self.sel_row..=max_r).enumerate() {
            let v = self.series_start + (k as f64) * self.series_step;
            self.cells[r][self.sel_col].raw = format_clean_f64(v);
        }
        self.sel_end_row = max_r;
    }

    fn sort_by_active_col(&mut self, ascending: bool, env: &EvalEnv) {
        let evaluated = evaluate_grid(&self.cells, self.rows, self.cols, env);
        // Find non-empty rows; if row 0 is pure text header while row 1 has numbers, preserve row 0 header!
        let has_header = matches!(evaluated[0][self.sel_col], CellValue::Text(_))
            && self.rows > 1
            && matches!(evaluated[1][self.sel_col], CellValue::Number(_));
        let start_r = if has_header { 1 } else { 0 };

        let mut non_empty: Vec<(Vec<SheetCell>, CellValue)> = Vec::new();
        let mut empty_rows: Vec<Vec<SheetCell>> = Vec::new();

        for r in start_r..self.rows {
            let any_content = self.cells[r].iter().any(|c| !c.raw.trim().is_empty());
            if any_content {
                non_empty.push((self.cells[r].clone(), evaluated[r][self.sel_col].clone()));
            } else {
                empty_rows.push(self.cells[r].clone());
            }
        }

        non_empty.sort_by(|(_, va), (_, vb)| {
            let ord = match (va, vb) {
                (CellValue::Number(a), CellValue::Number(b)) => {
                    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
                }
                (CellValue::Number(_), _) => std::cmp::Ordering::Less,
                (_, CellValue::Number(_)) => std::cmp::Ordering::Greater,
                (CellValue::Text(a), CellValue::Text(b)) => a.cmp(b),
                _ => std::cmp::Ordering::Equal,
            };
            if ascending {
                ord
            } else {
                ord.reverse()
            }
        });

        let mut idx = start_r;
        for (row_cells, _) in non_empty {
            self.cells[idx] = row_cells;
            idx += 1;
        }
        for row_cells in empty_rows {
            self.cells[idx] = row_cells;
            idx += 1;
        }
    }

    fn export_csv_string(&self, evaluated: &[Vec<CellValue>]) -> String {
        let mut max_r = 0;
        let mut max_c = 0;
        for r in 0..self.rows {
            for c in 0..self.cols {
                if !self.cells[r][c].raw.trim().is_empty() {
                    max_r = max_r.max(r + 1);
                    max_c = max_c.max(c + 1);
                }
            }
        }
        if max_r == 0 || max_c == 0 {
            return String::new();
        }
        let mut lines = Vec::with_capacity(max_r);
        for r in 0..max_r {
            let mut row_s = Vec::with_capacity(max_c);
            for c in 0..max_c {
                row_s.push(evaluated[r][c].display(self.cells[r][c].format));
            }
            lines.push(row_s.join(";"));
        }
        lines.join("\n")
    }

    fn import_csv_string(&mut self, csv: &str) {
        let lines: Vec<&str> = csv.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.is_empty() {
            return;
        }
        let sep = if lines[0].contains(';') {
            ';'
        } else if lines[0].contains('\t') {
            '\t'
        } else {
            ','
        };
        let req_r = (self.sel_row + lines.len()).max(self.rows).min(200);
        self.rows = req_r;
        self.ensure_dimensions();

        for (dr, line) in lines.iter().enumerate() {
            let r = self.sel_row + dr;
            if r >= self.rows {
                break;
            }
            for (dc, part) in line.split(sep).enumerate() {
                let c = self.sel_col + dc;
                if c >= self.cols {
                    break;
                }
                self.cells[r][c].raw = part.trim().trim_matches('"').to_string();
            }
        }
    }

    pub fn ui(&mut self, ui: &mut Ui, env: &EvalEnv, dark_mode: bool) -> SpreadsheetAction {
        self.ensure_dimensions();
        let mut action = SpreadsheetAction::None;
        let evaluated = evaluate_grid(&self.cells, self.rows, self.cols, env);

        // TOP EXCEL RIBBON + FORMULA BAR (`fx`)
        Panel::top("spreadsheet_top_ribbon")
            .frame(
                Frame::NONE
                    .fill(if dark_mode {
                        Color32::from_rgb(20, 24, 32)
                    } else {
                        Color32::from_rgb(248, 250, 252)
                    })
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ui, |ui| {
                // Row 1: Formatting, Functions, Fill, Sort & Chart Ribbon
                ui.horizontal_wrapped(|ui| {
                    let cur_bold = self.cells[self.sel_row][self.sel_col].bold;
                    if ui
                        .selectable_label(cur_bold, RichText::new("B").strong())
                        .on_hover_text("Fettschrift für Auswahl umschalten")
                        .clicked()
                    {
                        let next_b = !cur_bold;
                        self.apply_selection_format(|c| c.bold = next_b);
                    }

                    let mut cur_fmt = self.cells[self.sel_row][self.sel_col].format;
                    ComboBox::from_id_salt("sheet_cell_fmt")
                        .selected_text(cur_fmt.label_de())
                        .width(138.0)
                        .show_ui(ui, |ui| {
                            for fmt in CellFormat::ALL {
                                if ui
                                    .selectable_value(&mut cur_fmt, fmt, fmt.label_de())
                                    .clicked()
                                {
                                    self.apply_selection_format(|c| c.format = cur_fmt);
                                }
                            }
                        });

                    ui.separator();

                    // Quick Excel Formula Insertion
                    let ((r1, c1), (r2, c2)) = self.selection_bounds();
                    let default_range = if r1 != r2 || c1 != c2 {
                        format!("{}:{}", cell_address(r1, c1), cell_address(r2, c2))
                    } else if self.sel_row > 0 {
                        format!(
                            "{}:{}",
                            cell_address(0, self.sel_col),
                            cell_address(self.sel_row - 1, self.sel_col)
                        )
                    } else {
                        "A1:A5".to_string()
                    };

                    ui.menu_button("Σ Funktion einfügen", |ui| {
                        ui.set_min_width(210.0);
                        for (lbl, tpl) in [
                            ("Σ  SUMME(Bereich)", format!("=SUMME({})", default_range)),
                            (
                                "Ø  MITTELWERT(Bereich)",
                                format!("=MITTELWERT({})", default_range),
                            ),
                            ("↓  MIN(Bereich)", format!("=MIN({})", default_range)),
                            ("↑  MAX(Bereich)", format!("=MAX({})", default_range)),
                            ("#  ANZAHL(Bereich)", format!("=ANZAHL({})", default_range)),
                            ("M  MEDIAN(Bereich)", format!("=MEDIAN({})", default_range)),
                            (
                                "σ  STABW(Bereich)",
                                format!("=STABW({})", default_range),
                            ),
                            (
                                "σ² VARIANZ(Bereich)",
                                format!("=VARIANZ({})", default_range),
                            ),
                            (
                                "?  WENN(Bedingung; Dann; Sonst)",
                                "=WENN(A1>0; A1; 0)".to_string(),
                            ),
                            (
                                "≈  RUNDEN(Zahl; Stellen)",
                                "=RUNDEN(A1; 2)".to_string(),
                            ),
                            (
                                "∑· SUMMENPRODUKT(A; B)",
                                "=SUMMENPRODUKT(A1:A5; B1:B5)".to_string(),
                            ),
                            (
                                "r  KORREL(Y_Bereich; X_Bereich)",
                                "=KORREL(B1:B5; A1:A5)".to_string(),
                            ),
                            (
                                "€  RMZ(Zins; Zzr; Barwert)",
                                "=RMZ(0.04/12; 120; -10000)".to_string(),
                            ),
                        ] {
                            if ui.button(lbl).clicked() {
                                self.cells[self.sel_row][self.sel_col].raw = tpl;
                                ui.close();
                            }
                        }
                    });

                    ui.menu_button("Ausfüllen & Reihe", |ui| {
                        ui.set_min_width(220.0);
                        ui.label(section_heading("FORMEL RELATIV KOPIEREN", dark_mode));
                        ui.horizontal(|ui| {
                            ui.small("Zeilen nach unten:");
                            ui.add(DragValue::new(&mut self.fill_down_count).range(1..=100));
                        });
                        if ui
                            .button("↓ Aktive Zelle / Formel nach unten ziehen")
                            .clicked()
                        {
                            self.fill_formula_down();
                            ui.close();
                        }
                        ui.separator();
                        ui.label(section_heading("ZAHLENREIHE ERZEUGEN", dark_mode));
                        ui.horizontal(|ui| {
                            ui.small("Start:");
                            ui.add(DragValue::new(&mut self.series_start).speed(0.5));
                            ui.small("Schritt:");
                            ui.add(DragValue::new(&mut self.series_step).speed(0.5));
                        });
                        if ui.button("Reihe in Spalte eintragen").clicked() {
                            self.fill_series_down();
                            ui.close();
                        }
                    });

                    if ui
                        .small_button("A→Z")
                        .on_hover_text("Nach aktiver Spalte aufsteigend sortieren")
                        .clicked()
                    {
                        self.sort_by_active_col(true, env);
                    }
                    if ui
                        .small_button("Z→A")
                        .on_hover_text("Nach aktiver Spalte absteigend sortieren")
                        .clicked()
                    {
                        self.sort_by_active_col(false, env);
                    }

                    ui.separator();

                    if ui.small_button("+ Zeile").clicked() && self.rows < 200 {
                        self.rows += 5;
                        self.ensure_dimensions();
                    }
                    if ui.small_button("+ Spalte").clicked() && self.cols < 26 {
                        self.cols += 1;
                        self.ensure_dimensions();
                    }
                    if ui.small_button("Auswahl leeren").clicked() {
                        self.apply_selection_format(|c| c.raw.clear());
                    }
                    if ui.small_button("Tabelle leeren").clicked() {
                        for row in &mut self.cells {
                            for c in row {
                                *c = SheetCell::default();
                            }
                        }
                    }

                    ui.separator();

                    ui.menu_button("CSV", |ui| {
                        ui.set_min_width(185.0);
                        if ui.button("CSV in Zwischenablage kopieren").clicked() {
                            let csv = self.export_csv_string(&evaluated);
                            ui.ctx().copy_text(csv);
                            ui.close();
                        }
                        if ui.button("CSV-Daten ab Zelle einfügen…").clicked() {
                            self.csv_import_open = true;
                            ui.close();
                        }
                    });
                    ui.toggle_value(&mut self.show_chart_panel, "Diagramm & Analyse");
                });

                if self.csv_import_open {
                    ui.add_space(4.0);
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(section_heading(
                                "CSV / TABELLENDATEN AB AKTIVER ZELLE EINFÜGEN",
                                dark_mode,
                            ));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Schließen").clicked() {
                                    self.csv_import_open = false;
                                }
                                if ui.small_button("Übernehmen").clicked() {
                                    let buf = self.csv_buffer.clone();
                                    self.import_csv_string(&buf);
                                    self.csv_import_open = false;
                                }
                            });
                        });
                        ui.add(
                            TextEdit::multiline(&mut self.csv_buffer)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .font(FontId::monospace(12.0))
                                .hint_text("z.B.\nMonat;Umsatz;Kosten\n1;1200;850\n2;1450;900"),
                        );
                    });
                }

                ui.add_space(4.0);

                // Row 2: Excel Cell Address Box + `fx` Formula Bar + Live Value Badge
                let ((r1, c1), (r2, c2)) = self.selection_bounds();
                let addr_str = if r1 == r2 && c1 == c2 {
                    cell_address(self.sel_row, self.sel_col)
                } else {
                    format!("{}:{}", cell_address(r1, c1), cell_address(r2, c2))
                };

                ui.horizontal(|ui| {
                    Frame::NONE
                        .fill(if dark_mode {
                            Color32::from_rgb(30, 35, 46)
                        } else {
                            Color32::from_rgb(238, 242, 248)
                        })
                        .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                        .corner_radius(CornerRadius::same(5))
                        .inner_margin(Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(58.0);
                            ui.label(
                                RichText::new(addr_str)
                                    .monospace()
                                    .strong()
                                    .size(13.0)
                                    .color(accent_primary(dark_mode)),
                            );
                        });

                    ui.label(
                        RichText::new("fx")
                            .italics()
                            .strong()
                            .size(14.0)
                            .color(text_muted(dark_mode)),
                    );

                    let live_str =
                        evaluated[self.sel_row][self.sel_col].display(self.cells[self.sel_row][self.sel_col].format);

                    let bar_w = (ui.available_width() - 170.0).max(160.0);
                    let f_resp = ui.add_sized(
                        Vec2::new(bar_w, 26.0),
                        TextEdit::singleline(&mut self.cells[self.sel_row][self.sel_col].raw)
                            .font(FontId::monospace(13.5))
                            .hint_text(
                                "Wert oder Excel-Formel eingeben (z.B. =SUMME(A1:A10), =MITTELWERT(B1:B5), =WENN(A1>0; A1*1.19; 0))",
                            ),
                    );
                    if f_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        if self.sel_row + 1 < self.rows {
                            self.sel_row += 1;
                            self.sel_end_row = self.sel_row;
                            self.sel_end_col = self.sel_col;
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !live_str.is_empty() {
                            ui.label(
                                RichText::new(format!("= {}", live_str))
                                    .monospace()
                                    .strong()
                                    .size(13.0)
                                    .color(accent_primary(dark_mode)),
                            );
                        }
                    });
                });
            });

        // BOTTOM EXCEL SUMMARY STATUS BAR (Sum, Average, Min, Max, Count of selection / active column)
        Panel::bottom("spreadsheet_status_bar")
            .frame(
                Frame::NONE
                    .fill(if dark_mode {
                        Color32::from_rgb(19, 22, 29)
                    } else {
                        Color32::from_rgb(241, 245, 249)
                    })
                    .stroke(Stroke::new(1.0, border_hairline(dark_mode)))
                    .inner_margin(Margin::symmetric(14, 5)),
            )
            .show(ui, |ui| {
                let ((r1, c1), (r2, c2)) = self.selection_bounds();
                let mut nums = Vec::new();
                let mut non_empty_cnt = 0usize;

                let (sr1, sc1, sr2, sc2, scope_lbl) = if r1 == r2 && c1 == c2 {
                    (
                        0,
                        self.sel_col,
                        self.rows - 1,
                        self.sel_col,
                        format!("Spalte {}", col_to_letters(self.sel_col)),
                    )
                } else {
                    (
                        r1,
                        c1,
                        r2,
                        c2,
                        format!("Auswahl {}:{}", cell_address(r1, c1), cell_address(r2, c2)),
                    )
                };

                for rr in sr1..=sr2 {
                    for cc in sc1..=sc2 {
                        if !self.cells[rr][cc].raw.trim().is_empty() {
                            non_empty_cnt += 1;
                        }
                        if let Some(v) = evaluated[rr][cc].as_f64() {
                            nums.push(v);
                        }
                    }
                }

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}  |  Belegte Zellen: {}",
                            scope_lbl, non_empty_cnt
                        ))
                        .size(12.0)
                        .color(text_muted(dark_mode)),
                    );

                    if !nums.is_empty() {
                        let sum: f64 = nums.iter().sum();
                        let mean = sum / (nums.len() as f64);
                        let min = nums.iter().copied().fold(f64::INFINITY, f64::min);
                        let max = nums.iter().copied().fold(f64::NEG_INFINITY, f64::max);

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Anzahl (Zahlen): {}    Min: {}    Max: {}    Mittelwert: {}    Summe: {}",
                                    nums.len(),
                                    format_clean_f64(min),
                                    format_clean_f64(max),
                                    format_clean_f64(mean),
                                    format_clean_f64(sum),
                                ))
                                .monospace()
                                .size(12.0)
                                .color(text_primary(dark_mode)),
                            );
                        });
                    }
                });
            });

        // OPTIONAL RIGHT LIVE CHART & BRIDGE SIDEBAR
        if self.show_chart_panel {
            Panel::right("spreadsheet_chart_panel")
                .default_size(390.0)
                .min_size(310.0)
                .max_size(520.0)
                .show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.label(section_heading("DIAGRAMM & DATENBRÜCKE", dark_mode));
                    card_frame(dark_mode).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for k in [
                                SheetChartKind::Columns,
                                SheetChartKind::Line,
                                SheetChartKind::ScatterXY,
                            ] {
                                ui.selectable_value(&mut self.chart_kind, k, k.label_de());
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.small("X / Kategorie:");
                            ComboBox::from_id_salt("sheet_cx")
                                .selected_text(format!("Spalte {}", col_to_letters(self.chart_col_x)))
                                .width(95.0)
                                .show_ui(ui, |ui| {
                                    for c in 0..self.cols {
                                        ui.selectable_value(
                                            &mut self.chart_col_x,
                                            c,
                                            format!("Spalte {}", col_to_letters(c)),
                                        );
                                    }
                                });
                            ui.small("Y / Werte:");
                            ComboBox::from_id_salt("sheet_cy")
                                .selected_text(format!("Spalte {}", col_to_letters(self.chart_col_y)))
                                .width(95.0)
                                .show_ui(ui, |ui| {
                                    for c in 0..self.cols {
                                        ui.selectable_value(
                                            &mut self.chart_col_y,
                                            c,
                                            format!("Spalte {}", col_to_letters(c)),
                                        );
                                    }
                                });
                        });

                        let mut pairs: Vec<(String, f64, f64)> = Vec::new();
                        for r in 0..self.rows {
                            if let Some(vy) = evaluated[r][self.chart_col_y].as_f64() {
                                let vx = evaluated[r][self.chart_col_x]
                                    .as_f64()
                                    .unwrap_or((pairs.len() + 1) as f64);
                                let lbl = match &evaluated[r][self.chart_col_x] {
                                    CellValue::Text(s) if !s.is_empty() => s.clone(),
                                    _ => format!("P{}", pairs.len() + 1),
                                };
                                pairs.push((lbl, vx, vy));
                            }
                        }

                        ui.horizontal_wrapped(|ui| {
                            if !pairs.is_empty()
                                && ui
                                    .button("An Koordinaten-Rechner senden")
                                    .on_hover_text("Überträgt die X/Y-Spalten direkt in den Koordinaten-Tabellen-Rechner")
                                    .clicked()
                            {
                                action = SpreadsheetAction::SendToCoordTable(pairs.clone());
                            }
                            if pairs.len() >= 2 {
                                let xy: Vec<(f64, f64)> =
                                    pairs.iter().map(|(_, x, y)| (*x, *y)).collect();
                                if let Ok(reg) = fit_regression(&xy, RegressionKind::Linear) {
                                    if ui
                                        .button("Trendgerade in Grafik 2D")
                                        .on_hover_text(&reg.equation)
                                        .clicked()
                                    {
                                        action = SpreadsheetAction::OpenIn2D(reg.expr_str.clone());
                                    }
                                }
                            }
                        });

                        ui.add_space(6.0);
                        let chart_h = (ui.available_height() - 16.0).max(210.0);
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), chart_h),
                            Sense::hover(),
                        );
                        draw_sheet_chart(ui.painter_at(rect), rect, &pairs, self.chart_kind, dark_mode);
                    });
                });
        }

        // MAIN INTERACTIVE EXCEL GRID
        CentralPanel::default()
            .frame(Frame::NONE.fill(if dark_mode {
                Color32::from_rgb(16, 19, 25)
            } else {
                Color32::WHITE
            }))
            .show(ui, |ui| {
                // Keyboard navigation when not typing inside a TextEdit
                if !ui.ctx().egui_wants_keyboard_input() {
                    ui.input(|i| {
                        if i.key_pressed(Key::ArrowDown) && self.sel_row + 1 < self.rows {
                            self.sel_row += 1;
                            if !i.modifiers.shift {
                                self.sel_end_row = self.sel_row;
                                self.sel_end_col = self.sel_col;
                            }
                        } else if i.key_pressed(Key::ArrowUp) && self.sel_row > 0 {
                            self.sel_row -= 1;
                            if !i.modifiers.shift {
                                self.sel_end_row = self.sel_row;
                                self.sel_end_col = self.sel_col;
                            }
                        } else if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::Tab) {
                            if self.sel_col + 1 < self.cols {
                                self.sel_col += 1;
                                if !i.modifiers.shift {
                                    self.sel_end_row = self.sel_row;
                                    self.sel_end_col = self.sel_col;
                                }
                            }
                        } else if i.key_pressed(Key::ArrowLeft) && self.sel_col > 0 {
                            self.sel_col -= 1;
                            if !i.modifiers.shift {
                                self.sel_end_row = self.sel_row;
                                self.sel_end_col = self.sel_col;
                            }
                        } else if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                            self.apply_selection_format(|c| c.raw.clear());
                        } else if i.key_pressed(Key::Enter) {
                            self.editing_inline = true;
                        }
                    });
                }

                let ((r1, c1), (r2, c2)) = self.selection_bounds();
                let hdr_bg = if dark_mode {
                    Color32::from_rgb(26, 31, 41)
                } else {
                    Color32::from_rgb(236, 240, 246)
                };
                let grid_line = border_hairline(dark_mode);
                let sel_tint = Color32::from_rgba_unmultiplied(59, 130, 246, if dark_mode { 36 } else { 28 });

                ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Grid::new("duckling_excel_grid")
                            .spacing([0.0, 0.0])
                            .show(ui, |ui| {
                                // Top-Left Corner Button (Select All)
                                let (corner_r, corner_resp) =
                                    ui.allocate_exact_size(Vec2::new(42.0, 26.0), Sense::click());
                                ui.painter().rect(
                                    corner_r,
                                    CornerRadius::ZERO,
                                    hdr_bg,
                                    Stroke::new(1.0, grid_line),
                                    egui::StrokeKind::Inside,
                                );
                                let tri = vec![
                                    Pos2::new(corner_r.right() - 7.0, corner_r.bottom() - 13.0),
                                    Pos2::new(corner_r.right() - 7.0, corner_r.bottom() - 5.0),
                                    Pos2::new(corner_r.right() - 15.0, corner_r.bottom() - 5.0),
                                ];
                                ui.painter().add(egui::Shape::convex_polygon(
                                    tri,
                                    text_muted(dark_mode),
                                    Stroke::NONE,
                                ));
                                if corner_resp.on_hover_text("Gesamte Tabelle markieren").clicked()
                                {
                                    self.sel_row = 0;
                                    self.sel_col = 0;
                                    self.sel_end_row = self.rows - 1;
                                    self.sel_end_col = self.cols - 1;
                                    self.editing_inline = false;
                                }

                                // Column Headers A, B, C...
                                for c in 0..self.cols {
                                    let col_active = c >= c1 && c <= c2;
                                    let (hr, hresp) = ui.allocate_exact_size(
                                        Vec2::new(108.0, 26.0),
                                        Sense::click(),
                                    );
                                    let bg = if col_active {
                                        accent_fill(dark_mode).gamma_multiply(0.28)
                                    } else {
                                        hdr_bg
                                    };
                                    ui.painter().rect(
                                        hr,
                                        CornerRadius::ZERO,
                                        bg,
                                        Stroke::new(1.0, grid_line),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        hr.center(),
                                        egui::Align2::CENTER_CENTER,
                                        col_to_letters(c),
                                        FontId::monospace(12.5),
                                        if col_active {
                                            accent_primary(dark_mode)
                                        } else {
                                            text_primary(dark_mode)
                                        },
                                    );
                                    if hresp.on_hover_text("Ganze Spalte auswählen").clicked() {
                                        self.sel_col = c;
                                        self.sel_end_col = c;
                                        self.sel_row = 0;
                                        self.sel_end_row = self.rows - 1;
                                        self.editing_inline = false;
                                    }
                                }
                                ui.end_row();

                                // Data Rows 1..=rows
                                for r in 0..self.rows {
                                    let row_active = r >= r1 && r <= r2;
                                    let (rr_rect, rr_resp) = ui.allocate_exact_size(
                                        Vec2::new(42.0, 26.0),
                                        Sense::click(),
                                    );
                                    let r_bg = if row_active {
                                        accent_fill(dark_mode).gamma_multiply(0.28)
                                    } else {
                                        hdr_bg
                                    };
                                    ui.painter().rect(
                                        rr_rect,
                                        CornerRadius::ZERO,
                                        r_bg,
                                        Stroke::new(1.0, grid_line),
                                        egui::StrokeKind::Inside,
                                    );
                                    ui.painter().text(
                                        rr_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        format!("{}", r + 1),
                                        FontId::monospace(11.5),
                                        if row_active {
                                            accent_primary(dark_mode)
                                        } else {
                                            text_muted(dark_mode)
                                        },
                                    );
                                    if rr_resp.on_hover_text("Ganze Zeile auswählen").clicked() {
                                        self.sel_row = r;
                                        self.sel_end_row = r;
                                        self.sel_col = 0;
                                        self.sel_end_col = self.cols - 1;
                                        self.editing_inline = false;
                                    }

                                    for c in 0..self.cols {
                                        let is_primary = r == self.sel_row && c == self.sel_col;
                                        let in_range =
                                            r >= r1 && r <= r2 && c >= c1 && c <= c2;

                                        if is_primary && self.editing_inline {
                                            let te = TextEdit::singleline(
                                                &mut self.cells[r][c].raw,
                                            )
                                            .font(FontId::monospace(12.5))
                                            .desired_width(102.0);
                                            let resp =
                                                ui.add_sized(Vec2::new(108.0, 26.0), te);
                                            if resp.lost_focus() {
                                                if ui.input(|i| i.key_pressed(Key::Enter))
                                                    && self.sel_row + 1 < self.rows
                                                {
                                                    self.sel_row += 1;
                                                    self.sel_end_row = self.sel_row;
                                                }
                                                self.editing_inline = false;
                                            } else {
                                                resp.request_focus();
                                            }
                                        } else {
                                            let (cell_r, cell_resp) = ui.allocate_exact_size(
                                                Vec2::new(108.0, 26.0),
                                                Sense::click_and_drag(),
                                            );
                                            let cell_bg = if in_range && !is_primary {
                                                sel_tint
                                            } else if dark_mode {
                                                Color32::from_rgb(16, 19, 25)
                                            } else {
                                                Color32::WHITE
                                            };
                                            let border_st = if is_primary {
                                                Stroke::new(2.0, accent_primary(dark_mode))
                                            } else {
                                                Stroke::new(1.0, grid_line)
                                            };
                                            ui.painter().rect(
                                                cell_r,
                                                CornerRadius::ZERO,
                                                cell_bg,
                                                border_st,
                                                egui::StrokeKind::Inside,
                                            );

                                            let cv = &evaluated[r][c];
                                            let disp = cv.display(self.cells[r][c].format);
                                            if !disp.is_empty() {
                                                let is_num = matches!(cv, CellValue::Number(_));
                                                let is_err = matches!(cv, CellValue::Error(_));
                                                let fg = if is_err {
                                                    Color32::from_rgb(239, 68, 68)
                                                } else {
                                                    text_primary(dark_mode)
                                                };
                                                let font = if self.cells[r][c].bold {
                                                    FontId::proportional(13.0)
                                                } else {
                                                    FontId::monospace(12.5)
                                                };
                                                let clip = ui.painter().with_clip_rect(
                                                    cell_r.shrink2(Vec2::new(5.0, 2.0)),
                                                );
                                                if is_num {
                                                    clip.text(
                                                        Pos2::new(
                                                            cell_r.right() - 6.0,
                                                            cell_r.center().y,
                                                        ),
                                                        egui::Align2::RIGHT_CENTER,
                                                        disp,
                                                        font,
                                                        fg,
                                                    );
                                                } else {
                                                    clip.text(
                                                        Pos2::new(
                                                            cell_r.left() + 6.0,
                                                            cell_r.center().y,
                                                        ),
                                                        egui::Align2::LEFT_CENTER,
                                                        disp,
                                                        font,
                                                        fg,
                                                    );
                                                }
                                            }

                                            if cell_resp.clicked() {
                                                let shift = ui.input(|i| i.modifiers.shift);
                                                if shift {
                                                    self.sel_end_row = r;
                                                    self.sel_end_col = c;
                                                } else {
                                                    self.sel_row = r;
                                                    self.sel_col = c;
                                                    self.sel_end_row = r;
                                                    self.sel_end_col = c;
                                                }
                                                self.editing_inline = false;
                                            }
                                            if cell_resp.double_clicked() {
                                                self.sel_row = r;
                                                self.sel_col = c;
                                                self.sel_end_row = r;
                                                self.sel_end_col = c;
                                                self.editing_inline = true;
                                            }
                                            if cell_resp.dragged() {
                                                self.sel_end_row = r;
                                                self.sel_end_col = c;
                                            }
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
            });

        action
    }
}

fn draw_sheet_chart(
    painter: egui::Painter,
    rect: Rect,
    pairs: &[(String, f64, f64)],
    kind: SheetChartKind,
    dark_mode: bool,
) {
    let bg = if dark_mode {
        Color32::from_rgb(14, 17, 23)
    } else {
        Color32::WHITE
    };
    painter.rect(
        rect,
        CornerRadius::same(7),
        bg,
        Stroke::new(1.0, border_hairline(dark_mode)),
        egui::StrokeKind::Inside,
    );

    if pairs.is_empty() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Trage Zahlenwerte in die gewählte Y-Spalte ein",
            FontId::proportional(12.5),
            text_muted(dark_mode),
        );
        return;
    }

    let pad_l = 44.0;
    let pad_r = 16.0;
    let pad_t = 18.0;
    let pad_b = 28.0;
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
        Pos2::new(rect.right() - pad_r, rect.bottom() - pad_b),
    );
    if plot.width() < 20.0 || plot.height() < 20.0 {
        return;
    }

    let mut y_min = pairs
        .iter()
        .map(|p| p.2)
        .fold(f64::INFINITY, f64::min)
        .min(0.0);
    let mut y_max = pairs
        .iter()
        .map(|p| p.2)
        .fold(f64::NEG_INFINITY, f64::max);
    if (y_max - y_min).abs() < 1e-9 {
        y_min -= 1.0;
        y_max += 1.0;
    } else {
        let m = 0.08 * (y_max - y_min);
        y_max += m;
        if y_min < 0.0 {
            y_min -= m;
        }
    }

    let map_y = |v: f64| -> f32 {
        let u = (v - y_min) / (y_max - y_min);
        plot.bottom() - (u as f32) * plot.height()
    };

    let grid_c = border_hairline(dark_mode);
    for k in 0..=4 {
        let u = (k as f64) / 4.0;
        let v = y_min + u * (y_max - y_min);
        let py = map_y(v);
        painter.line_segment(
            [Pos2::new(plot.left(), py), Pos2::new(plot.right(), py)],
            Stroke::new(1.0, grid_c),
        );
        painter.text(
            Pos2::new(plot.left() - 5.0, py),
            egui::Align2::RIGHT_CENTER,
            format_clean_f64(v),
            FontId::monospace(10.0),
            text_muted(dark_mode),
        );
    }

    let col = PLOT_PALETTE[0];
    let zero_y = map_y(0.0).clamp(plot.top(), plot.bottom());

    match kind {
        SheetChartKind::Columns => {
            let n = pairs.len();
            let slot_w = plot.width() / (n as f32);
            let bar_w = (slot_w * 0.66).clamp(4.0, 42.0);
            for (i, (lbl, _, vy)) in pairs.iter().enumerate() {
                let cx = plot.left() + ((i as f32) + 0.5) * slot_w;
                let py = map_y(*vy);
                let top = py.min(zero_y);
                let bot = py.max(zero_y).max(top + 2.0);
                let bar = Rect::from_min_max(
                    Pos2::new(cx - bar_w * 0.5, top),
                    Pos2::new(cx + bar_w * 0.5, bot),
                );
                painter.rect_filled(bar, CornerRadius::same(3), col.gamma_multiply(0.85));
                if n <= 12 {
                    painter.text(
                        Pos2::new(cx, plot.bottom() + 11.0),
                        egui::Align2::CENTER_CENTER,
                        lbl,
                        FontId::monospace(9.5),
                        text_muted(dark_mode),
                    );
                }
            }
        }
        SheetChartKind::Line | SheetChartKind::ScatterXY => {
            let mut x_min = pairs.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
            let mut x_max = pairs.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
            if (x_max - x_min).abs() < 1e-9 {
                x_min -= 1.0;
                x_max += 1.0;
            }
            let map_x = |vx: f64| -> f32 {
                let u = (vx - x_min) / (x_max - x_min);
                plot.left() + (u as f32) * plot.width()
            };
            let pts: Vec<Pos2> = pairs
                .iter()
                .map(|(_, vx, vy)| Pos2::new(map_x(*vx), map_y(*vy)))
                .collect();
            if kind == SheetChartKind::Line && pts.len() >= 2 {
                painter.add(egui::Shape::line(pts.clone(), Stroke::new(2.2, col)));
            } else if kind == SheetChartKind::ScatterXY && pairs.len() >= 2 {
                let xy: Vec<(f64, f64)> = pairs.iter().map(|(_, x, y)| (*x, *y)).collect();
                if let Ok(reg) = fit_regression(&xy, RegressionKind::Linear) {
                    let p1 = Pos2::new(map_x(x_min), map_y(reg.eval(x_min)));
                    let p2 = Pos2::new(map_x(x_max), map_y(reg.eval(x_max)));
                    painter.line_segment([p1, p2], Stroke::new(1.6, PLOT_PALETTE[1]));
                }
            }
            for p in pts {
                painter.circle_filled(p, 4.2, col);
            }
        }
    }
}

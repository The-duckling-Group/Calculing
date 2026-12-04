use crate::icons::{paint_nav_icon, studio_tab_button, NavIcon};
use crate::keypad::{render_math_keypad, KeypadAction, KeypadTab};
use crate::theme::{
    accent_primary, apply_duckling_theme, border_hairline, install_embedded_fonts, text_muted,
    text_primary,
};
use crate::views::{
    algebra_gs::AlgebraGsState,
    calculator::NormalCalculatorState,
    cas_sci::CasSciState,
    coord_table::{CoordTableAction, CoordTableState},
    graph2d::Graph2DState,
    space3d::Space3DState,
    spreadsheet::{SpreadsheetAction, SpreadsheetState},
    stats::StatsToolsState,
    vectors::VectorLabState,
};
use calculing_core::eval::EvalEnv;
use egui::{
    Align, Color32, ColorImage, CornerRadius, FontId, Frame, Key, Layout, Margin, Panel, Pos2,
    Rect, RichText, Sense, Stroke, TextEdit, TextureHandle, TextureOptions, Ui, Vec2, Window,
};
use serde::{Deserialize, Serialize};

const STORAGE_KEY: &str = "duckling_calc_v2_state";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuiteMode {
    Calculator,
    Graph2D,
    Space3D,
    AlgebraGs,
    Spreadsheet,
    CoordTable,
    Cas,
    VectorsMatrix,
    StatsTools,
}

impl SuiteMode {
    pub const ALL: [SuiteMode; 9] = [
        Self::Calculator,
        Self::Graph2D,
        Self::Space3D,
        Self::AlgebraGs,
        Self::Spreadsheet,
        Self::CoordTable,
        Self::Cas,
        Self::VectorsMatrix,
        Self::StatsTools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Calculator => "Rechner",
            Self::Graph2D => "Grafik 2D",
            Self::Space3D => "3D-Rechner",
            Self::AlgebraGs => "Terme & GS",
            Self::Spreadsheet => "Tabellen",
            Self::CoordTable => "Koordinaten",
            Self::Cas => "CAS",
            Self::VectorsMatrix => "Vektoren & Matrizen",
            Self::StatsTools => "Statistik",
        }
    }

    pub fn icon(self) -> NavIcon {
        match self {
            Self::Calculator => NavIcon::Calculator,
            Self::Graph2D => NavIcon::Graph2D,
            Self::Space3D => NavIcon::Space3D,
            Self::AlgebraGs => NavIcon::AlgebraGs,
            Self::Spreadsheet => NavIcon::Spreadsheet,
            Self::CoordTable => NavIcon::CoordTable,
            Self::Cas => NavIcon::Cas,
            Self::VectorsMatrix => NavIcon::VectorsMatrix,
            Self::StatsTools => NavIcon::Stats,
        }
    }

    pub fn from_cli(arg: &str) -> Option<Self> {
        match arg.to_ascii_lowercase().as_str() {
            "calc" | "rechner" | "normal" | "sci" => Some(Self::Calculator),
            "2d" | "graph" | "grafik" | "geo" => Some(Self::Graph2D),
            "3d" | "solids" | "koerper" => Some(Self::Space3D),
            "terme" | "term" | "gs" | "lgs" | "algebra" | "steps" => Some(Self::AlgebraGs),
            "sheet" | "sheets" | "excel" | "tabelle" | "tabellen" => Some(Self::Spreadsheet),
            "coord" | "coords" | "koordinaten" | "wertetabelle" => Some(Self::CoordTable),
            "cas" => Some(Self::Cas),
            "vec" | "vectors" | "vektoren" | "mat" | "matrix" => Some(Self::VectorsMatrix),
            "stats" | "tools" | "statistik" | "prob" => Some(Self::StatsTools),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct DucklingCalcApp {
    pub mode: SuiteMode,
    pub dark_mode: bool,
    pub show_keypad: bool,
    pub env: EvalEnv,
    pub calculator: NormalCalculatorState,
    pub graph2d: Graph2DState,
    pub space3d: Space3DState,
    #[serde(default)]
    pub algebra_gs: AlgebraGsState,
    #[serde(default)]
    pub spreadsheet: SpreadsheetState,
    #[serde(default)]
    pub coord_table: CoordTableState,
    pub cas: CasSciState,
    pub vectors: VectorLabState,
    pub stats: StatsToolsState,

    #[serde(skip)]
    pub keypad_tab: KeypadTab,
    #[serde(skip)]
    pub status_toast: Option<(String, f64)>,
    #[serde(skip)]
    pub logo_tex: Option<TextureHandle>,
    #[serde(skip)]
    pub json_modal_open: bool,
    #[serde(skip)]
    pub json_modal_buf: String,
    #[serde(skip)]
    initialized: bool,
}

impl Default for DucklingCalcApp {
    fn default() -> Self {
        Self {
            mode: SuiteMode::Calculator,
            dark_mode: true,
            show_keypad: false,
            env: EvalEnv::default(),
            calculator: NormalCalculatorState::default(),
            graph2d: Graph2DState::default(),
            space3d: Space3DState::default(),
            algebra_gs: AlgebraGsState::default(),
            spreadsheet: SpreadsheetState::default(),
            coord_table: CoordTableState::default(),
            cas: CasSciState::default(),
            vectors: VectorLabState::default(),
            stats: StatsToolsState::default(),
            keypad_tab: KeypadTab::NumAlgebra,
            status_toast: None,
            logo_tex: None,
            json_modal_open: false,
            json_modal_buf: String::new(),
            initialized: false,
        }
    }
}

impl DucklingCalcApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_mode: Option<SuiteMode>,
        fresh_session: bool,
    ) -> Self {
        install_embedded_fonts(&cc.egui_ctx);

        let mut app: Self = if !fresh_session {
            if let Some(storage) = cc.storage {
                eframe::get_value(storage, STORAGE_KEY).unwrap_or_default()
            } else {
                Self::default()
            }
        } else {
            Self::default()
        };

        if let Some(m) = initial_mode {
            app.mode = m;
        }

        apply_duckling_theme(&cc.egui_ctx, app.dark_mode);
        app.logo_tex = load_logo_texture(&cc.egui_ctx);
        app.initialized = true;
        app
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn workspace_file_path() -> std::path::PathBuf {
        let mut base = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        base.push("duckling-calc-workspace.json");
        base
    }

    fn reset_workspace(&mut self, ctx: &egui::Context, now: f64) {
        let keep_dark = self.dark_mode;
        let keep_mode = self.mode;
        let keep_tex = self.logo_tex.take();
        *self = Self::default();
        self.dark_mode = keep_dark;
        self.mode = keep_mode;
        self.logo_tex = keep_tex;
        self.initialized = true;
        apply_duckling_theme(ctx, self.dark_mode);
        self.status_toast = Some(("Arbeitsbereich zurückgesetzt".into(), now + 3.0));
    }

    fn save_workspace_json(&mut self, ctx: &egui::Context, now: f64) {
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _ = ctx;
                    let path = Self::workspace_file_path();
                    match std::fs::write(&path, json) {
                        Ok(_) => {
                            self.status_toast =
                                Some((format!("Gespeichert: {}", path.display()), now + 3.5));
                        }
                        Err(e) => {
                            self.status_toast =
                                Some((format!("Speicherfehler: {}", e), now + 4.0));
                        }
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    ctx.copy_text(json.clone());
                    trigger_web_download("duckling-calc-workspace.json", &json);
                    self.status_toast =
                        Some(("Download gestartet (JSON auch kopiert)".into(), now + 3.5));
                }
            }
            Err(e) => {
                self.status_toast = Some((format!("JSON-Fehler: {}", e), now + 4.0));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_workspace_json(&mut self, ctx: &egui::Context, now: f64) {
        let path = Self::workspace_file_path();
        match std::fs::read_to_string(&path) {
            Ok(raw) => self.apply_loaded_json(&raw, ctx, now),
            Err(_) => {
                self.status_toast = Some((
                    format!("Keine Datei unter {} gefunden", path.display()),
                    now + 4.0,
                ));
            }
        }
    }

    fn apply_loaded_json(&mut self, raw: &str, ctx: &egui::Context, now: f64) {
        match serde_json::from_str::<DucklingCalcApp>(raw) {
            Ok(loaded) => {
                let keep_tex = self.logo_tex.take();
                *self = loaded;
                self.logo_tex = keep_tex;
                self.initialized = true;
                apply_duckling_theme(ctx, self.dark_mode);
                self.status_toast = Some(("Arbeitsbereich geladen".into(), now + 3.5));
            }
            Err(e) => {
                self.status_toast = Some((format!("Ungültiges JSON: {}", e), now + 4.0));
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if i.modifiers.ctrl || i.modifiers.command {
                if i.key_pressed(Key::Num1) {
                    self.mode = SuiteMode::Calculator;
                } else if i.key_pressed(Key::Num2) {
                    self.mode = SuiteMode::Graph2D;
                } else if i.key_pressed(Key::Num3) {
                    self.mode = SuiteMode::Space3D;
                } else if i.key_pressed(Key::Num4) {
                    self.mode = SuiteMode::AlgebraGs;
                } else if i.key_pressed(Key::Num5) {
                    self.mode = SuiteMode::Spreadsheet;
                } else if i.key_pressed(Key::Num6) {
                    self.mode = SuiteMode::CoordTable;
                } else if i.key_pressed(Key::Num7) {
                    self.mode = SuiteMode::Cas;
                } else if i.key_pressed(Key::Num8) {
                    self.mode = SuiteMode::VectorsMatrix;
                } else if i.key_pressed(Key::Num9) {
                    self.mode = SuiteMode::StatsTools;
                } else if i.key_pressed(Key::K) {
                    self.show_keypad = !self.show_keypad;
                }
            }
        });
    }
}

impl eframe::App for DucklingCalcApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, STORAGE_KEY, self);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.initialized {
            install_embedded_fonts(&ctx);
            apply_duckling_theme(&ctx, self.dark_mode);
            self.logo_tex = load_logo_texture(&ctx);
            self.initialized = true;
        }

        self.handle_shortcuts(&ctx);
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        let now = ctx.input(|i| i.time);

        let header_bg = if self.dark_mode {
            Color32::from_rgb(19, 22, 29)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let border = border_hairline(self.dark_mode);

        // TOP STUDIO NAVIGATION HEADER
        Panel::top("duckling_calc_header")
            .frame(
                Frame::NONE
                    .fill(header_bg)
                    .stroke(Stroke::new(1.0, border))
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::splat(22.0))
                                .corner_radius(CornerRadius::same(5)),
                        );
                    }
                    ui.label(
                        RichText::new("Duckling Calc")
                            .strong()
                            .size(15.0)
                            .color(text_primary(self.dark_mode)),
                    );

                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(2.0);

                    // 8 Studio Mode Tabs with Vector Icons
                    for m in SuiteMode::ALL {
                        if studio_tab_button(
                            ui,
                            m.icon(),
                            m.label(),
                            self.mode == m,
                            self.dark_mode,
                        )
                        .clicked()
                        {
                            self.mode = m;
                        }
                    }

                    // Right-Side Utility Controls
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme_lbl = if self.dark_mode { "Hell" } else { "Dunkel" };
                        if ui
                            .small_button(theme_lbl)
                            .on_hover_text("Farbschema umschalten (Obsidian Dark / Studio Light)")
                            .clicked()
                        {
                            self.dark_mode = !self.dark_mode;
                            apply_duckling_theme(&ctx, self.dark_mode);
                        }

                        ui.menu_button("Datei", |ui| {
                            ui.set_min_width(195.0);
                            if ui.button("Neuer leerer Arbeitsbereich").clicked() {
                                self.reset_workspace(&ctx, now);
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Arbeitsbereich speichern").clicked() {
                                self.save_workspace_json(&ctx, now);
                                ui.close();
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            if ui.button("Arbeitsbereich von Datei laden").clicked() {
                                self.load_workspace_json(&ctx, now);
                                ui.close();
                            }
                            if ui.button("Arbeitsbereich per JSON importieren").clicked() {
                                self.json_modal_open = true;
                                ui.close();
                            }
                        });

                        if self.mode != SuiteMode::Calculator {
                            let (kb_rect, kb_resp) =
                                ui.allocate_exact_size(Vec2::new(82.0, 26.0), Sense::click());
                            let kb_col = if self.show_keypad {
                                accent_primary(self.dark_mode)
                            } else {
                                text_muted(self.dark_mode)
                            };
                            if self.show_keypad || kb_resp.hovered() {
                                ui.painter().rect_filled(
                                    kb_rect,
                                    CornerRadius::same(5),
                                    Color32::from_rgba_unmultiplied(59, 130, 246, 28),
                                );
                            }
                            let ic_r = Rect::from_center_size(
                                Pos2::new(kb_rect.left() + 13.0, kb_rect.center().y),
                                Vec2::splat(13.0),
                            );
                            paint_nav_icon(ui.painter(), ic_r, NavIcon::Keyboard, kb_col);
                            ui.painter().text(
                                Pos2::new(kb_rect.left() + 24.0, kb_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                "Tastatur",
                                FontId::proportional(12.2),
                                kb_col,
                            );
                            if kb_resp
                                .on_hover_text("Mathematische Bildschirmtastatur (Strg+K)")
                                .clicked()
                            {
                                self.show_keypad = !self.show_keypad;
                            }
                        }

                        if let Some((msg, until)) = &self.status_toast {
                            if now < *until {
                                ui.label(
                                    RichText::new(msg)
                                        .size(11.5)
                                        .color(accent_primary(self.dark_mode)),
                                );
                            }
                        }
                    });
                });
            });

        if self.json_modal_open {
            let mut open = self.json_modal_open;
            let mut import_clicked = false;
            Window::new("Arbeitsbereich JSON importieren")
                .open(&mut open)
                .collapsible(false)
                .default_width(480.0)
                .show(&ctx, |ui| {
                    ui.small("Füge hier eine gespeicherte Duckling-Calc-JSON-Arbeitsmappe ein:");
                    ui.add(
                        TextEdit::multiline(&mut self.json_modal_buf)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY)
                            .font(FontId::monospace(11.5)),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Laden").clicked() {
                            import_clicked = true;
                        }
                        if ui.button("Abbrechen").clicked() {
                            self.json_modal_buf.clear();
                            import_clicked = false;
                        }
                    });
                });
            self.json_modal_open = open;
            if import_clicked {
                let raw = self.json_modal_buf.clone();
                self.json_modal_open = false;
                self.apply_loaded_json(&raw, &ctx, now);
            }
        }

        // COLLAPSIBLE BOTTOM VIRTUAL MATH KEYPAD
        let mut kp_action = KeypadAction::None;
        if self.show_keypad && self.mode != SuiteMode::Calculator {
            Panel::bottom("duckling_calc_keypad")
                .frame(
                    Frame::NONE
                        .fill(header_bg)
                        .stroke(Stroke::new(1.0, border))
                        .inner_margin(Margin::symmetric(16, 10)),
                )
                .show(ui, |ui| {
                    kp_action = render_math_keypad(ui, &mut self.keypad_tab, self.dark_mode);
                });
        }

        if kp_action != KeypadAction::None {
            match self.mode {
                SuiteMode::Graph2D => self.graph2d.apply_keypad(&kp_action),
                SuiteMode::Space3D => self.space3d.apply_keypad(&kp_action),
                SuiteMode::AlgebraGs => self.algebra_gs.apply_keypad(&kp_action, &self.env),
                SuiteMode::Spreadsheet => self.spreadsheet.apply_keypad(&kp_action),
                SuiteMode::CoordTable => self.coord_table.apply_keypad(&kp_action),
                SuiteMode::Cas => self.cas.apply_keypad(&kp_action, &mut self.env),
                _ => {}
            }
        }

        // ACTIVE SUITE WORKSPACE
        match self.mode {
            SuiteMode::Calculator => {
                if let Some(expr) = self.calculator.ui(ui, &mut self.env, self.dark_mode) {
                    self.graph2d.push_expression(expr);
                    self.mode = SuiteMode::Graph2D;
                }
            }
            SuiteMode::Graph2D => {
                self.graph2d.ui(ui, &self.env, self.dark_mode, dt);
            }
            SuiteMode::Space3D => {
                self.space3d.ui(ui, &self.env, self.dark_mode, dt);
            }
            SuiteMode::AlgebraGs => {
                if let Some(exprs) = self.algebra_gs.ui(ui, &self.env, self.dark_mode) {
                    for ex in exprs {
                        self.graph2d.push_expression(ex);
                    }
                    self.mode = SuiteMode::Graph2D;
                }
            }
            SuiteMode::Spreadsheet => match self.spreadsheet.ui(ui, &self.env, self.dark_mode) {
                SpreadsheetAction::None => {}
                SpreadsheetAction::OpenIn2D(expr) => {
                    self.graph2d.push_expression(expr);
                    self.mode = SuiteMode::Graph2D;
                }
                SpreadsheetAction::SendToCoordTable(pairs) => {
                    self.coord_table.load_xy_pairs(pairs);
                    self.mode = SuiteMode::CoordTable;
                }
            },
            SuiteMode::CoordTable => match self.coord_table.ui(ui, &self.env, self.dark_mode) {
                CoordTableAction::None => {}
                CoordTableAction::OpenExprIn2D(expr) => {
                    self.graph2d.push_expression(expr);
                    self.mode = SuiteMode::Graph2D;
                }
                CoordTableAction::SendPairsToExcel(pairs) => {
                    self.spreadsheet.load_xy_pairs(&pairs);
                    self.mode = SuiteMode::Spreadsheet;
                }
            },
            SuiteMode::Cas => {
                if let Some(expr_to_plot) = self.cas.ui(ui, &mut self.env, self.dark_mode) {
                    self.graph2d.push_expression(expr_to_plot);
                    self.mode = SuiteMode::Graph2D;
                }
            }
            SuiteMode::VectorsMatrix => {
                self.vectors.ui(ui, self.dark_mode);
            }
            SuiteMode::StatsTools => {
                if let Some(reg_expr) = self.stats.ui(ui, self.dark_mode) {
                    self.graph2d.push_expression(reg_expr);
                    self.mode = SuiteMode::Graph2D;
                }
            }
        }
    }
}

fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let png_bytes = include_bytes!("../../../assets/duckling-calc-64.png");
    let img = image::load_from_memory(png_bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("duckling_calc_logo", color_img, TextureOptions::LINEAR))
}

#[cfg(target_arch = "wasm32")]
fn trigger_web_download(filename: &str, content: &str) {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = document.create_element("a") {
        if let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
            anchor.set_href(&url);
            anchor.set_download(filename);
            anchor.click();
        }
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

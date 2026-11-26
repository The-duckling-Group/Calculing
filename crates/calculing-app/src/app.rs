use crate::keypad::{render_math_keypad, KeypadAction, KeypadTab};
use crate::theme::{apply_duckling_theme, ACCENT_GOLD, ACCENT_TEAL};
use crate::views::{
    cas_sci::CasSciState, geo2d::Geo2DViewState, graph2d::Graph2DState, matrix::MatrixState,
    space3d::Space3DState, stats::StatsToolsState, vectors::VectorLabState,
};
use calculing_core::eval::EvalEnv;
use egui::{Button, Color32, CornerRadius, Frame, Key, Margin, Panel, RichText, Stroke, Ui};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuiteMode {
    Graph2D,
    Space3D,
    Vectors,
    CasSci,
    Matrix,
    Geo2D,
    StatsTools,
}

impl SuiteMode {
    pub const ALL: [SuiteMode; 7] = [
        Self::Graph2D,
        Self::Space3D,
        Self::Vectors,
        Self::CasSci,
        Self::Matrix,
        Self::Geo2D,
        Self::StatsTools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Graph2D => "f(x) Grafik 2D",
            Self::Space3D => "3D & Körper",
            Self::Vectors => "Vektoren",
            Self::CasSci => "∫ CAS & Rechner",
            Self::Matrix => "Matrizen",
            Self::Geo2D => "Geometrie 2D",
            Self::StatsTools => "∑ Statistik & Tools",
        }
    }

    pub fn from_cli(arg: &str) -> Option<Self> {
        match arg.to_ascii_lowercase().as_str() {
            "2d" | "graph" | "grafik" => Some(Self::Graph2D),
            "3d" | "solids" | "koerper" => Some(Self::Space3D),
            "vec" | "vectors" | "vektoren" => Some(Self::Vectors),
            "cas" | "sci" | "calc" => Some(Self::CasSci),
            "mat" | "matrix" | "matrizen" => Some(Self::Matrix),
            "geo" | "geo2d" | "geometry" => Some(Self::Geo2D),
            "stats" | "tools" | "statistik" => Some(Self::StatsTools),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct CalculingApp {
    pub mode: SuiteMode,
    pub dark_mode: bool,
    pub show_keypad: bool,
    pub env: EvalEnv,
    pub graph2d: Graph2DState,
    pub space3d: Space3DState,
    pub vectors: VectorLabState,
    pub cas_sci: CasSciState,
    pub matrix: MatrixState,
    pub geo2d: Geo2DViewState,
    pub stats: StatsToolsState,

    #[serde(skip)]
    pub keypad_tab: KeypadTab,
    #[serde(skip)]
    pub status_toast: Option<(String, f64)>,
    #[serde(skip)]
    theme_initialized: bool,
}

impl Default for CalculingApp {
    fn default() -> Self {
        let mut env = EvalEnv::default();
        let mut cas_sci = CasSciState::default();
        cas_sci.seed_welcome_examples(&mut env);

        Self {
            mode: SuiteMode::Graph2D,
            dark_mode: true,
            show_keypad: false,
            env,
            graph2d: Graph2DState::default(),
            space3d: Space3DState::default(),
            vectors: VectorLabState::default(),
            cas_sci,
            matrix: MatrixState::default(),
            geo2d: Geo2DViewState::default(),
            stats: StatsToolsState::default(),
            keypad_tab: KeypadTab::Main,
            status_toast: None,
            theme_initialized: false,
        }
    }
}

impl CalculingApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_mode: Option<SuiteMode>) -> Self {
        let mut app: Self = if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Self::default()
        };
        if let Some(m) = initial_mode {
            app.mode = m;
        }
        apply_duckling_theme(&cc.egui_ctx, app.dark_mode);
        app.theme_initialized = true;
        app
    }

    fn workspace_file_path() -> PathBuf {
        let mut base = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.push("workspace.calculing.json");
        base
    }

    fn save_workspace_json(&mut self, now: f64) {
        let path = Self::workspace_file_path();
        match serde_json::to_string_pretty(self) {
            Ok(json) => match std::fs::write(&path, json) {
                Ok(_) => {
                    self.status_toast = Some((
                        format!("Gespeichert: {}", path.display()),
                        now + 4.0,
                    ));
                }
                Err(e) => {
                    self.status_toast = Some((format!("Speicherfehler: {}", e), now + 4.0));
                }
            },
            Err(e) => {
                self.status_toast = Some((format!("JSON-Fehler: {}", e), now + 4.0));
            }
        }
    }

    fn load_workspace_json(&mut self, ctx: &egui::Context, now: f64) {
        let path = Self::workspace_file_path();
        match std::fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<CalculingApp>(&raw) {
                Ok(loaded) => {
                    *self = loaded;
                    apply_duckling_theme(ctx, self.dark_mode);
                    self.theme_initialized = true;
                    self.status_toast = Some((
                        format!("Geladen: {}", path.display()),
                        now + 4.0,
                    ));
                }
                Err(e) => {
                    self.status_toast = Some((format!("Ungültige Datei: {}", e), now + 4.0));
                }
            },
            Err(_) => {
                self.status_toast = Some((
                    format!("Keine Datei unter {} gefunden", path.display()),
                    now + 4.0,
                ));
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if i.modifiers.ctrl || i.modifiers.command {
                if i.key_pressed(Key::Num1) {
                    self.mode = SuiteMode::Graph2D;
                } else if i.key_pressed(Key::Num2) {
                    self.mode = SuiteMode::Space3D;
                } else if i.key_pressed(Key::Num3) {
                    self.mode = SuiteMode::Vectors;
                } else if i.key_pressed(Key::Num4) {
                    self.mode = SuiteMode::CasSci;
                } else if i.key_pressed(Key::Num5) {
                    self.mode = SuiteMode::Matrix;
                } else if i.key_pressed(Key::Num6) {
                    self.mode = SuiteMode::Geo2D;
                } else if i.key_pressed(Key::Num7) {
                    self.mode = SuiteMode::StatsTools;
                } else if i.key_pressed(Key::K) {
                    self.show_keypad = !self.show_keypad;
                }
            }
        });
    }
}

impl eframe::App for CalculingApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.theme_initialized {
            apply_duckling_theme(&ctx, self.dark_mode);
            self.theme_initialized = true;
        }

        self.handle_shortcuts(&ctx);
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.1);
        let now = ctx.input(|i| i.time);

        // Top GeoGebra/Desmos Suite Navigation Header
        let header_bg = if self.dark_mode {
            Color32::from_rgb(15, 19, 27)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let header_border = if self.dark_mode {
            Color32::from_rgb(38, 46, 62)
        } else {
            Color32::from_rgb(214, 220, 232)
        };

        Panel::top("calculing_top_bar")
            .frame(
                Frame::NONE
                    .fill(header_bg)
                    .stroke(Stroke::new(1.0, header_border))
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    // Brand Pill
                    ui.label(
                        RichText::new("Calculing")
                            .strong()
                            .size(17.5)
                            .color(if self.dark_mode {
                                ACCENT_GOLD
                            } else {
                                Color32::from_rgb(15, 118, 110)
                            }),
                    );
                    ui.small("Suite");
                    ui.separator();

                    // 7 Calculator Suite Mode Tabs
                    for m in SuiteMode::ALL {
                        let active = self.mode == m;
                        let btn = if active {
                            Button::new(
                                RichText::new(m.label())
                                    .strong()
                                    .size(13.2)
                                    .color(if self.dark_mode {
                                        Color32::from_rgb(12, 15, 20)
                                    } else {
                                        Color32::WHITE
                                    }),
                            )
                            .fill(if self.dark_mode { ACCENT_GOLD } else { ACCENT_TEAL })
                            .corner_radius(CornerRadius::same(7))
                        } else {
                            Button::new(RichText::new(m.label()).size(13.0))
                                .corner_radius(CornerRadius::same(7))
                        };
                        if ui.add(btn).clicked() {
                            self.mode = m;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_lbl = if self.dark_mode {
                            "Hell"
                        } else {
                            "Obsidian"
                        };
                        if ui
                            .small_button(theme_lbl)
                            .on_hover_text("Zwischen DucklingOS Obsidian Dark und Paper Light wechseln")
                            .clicked()
                        {
                            self.dark_mode = !self.dark_mode;
                            apply_duckling_theme(&ctx, self.dark_mode);
                        }

                        if ui
                            .small_button("Laden")
                            .on_hover_text("Workspace laden (~/workspace.calculing.json)")
                            .clicked()
                        {
                            self.load_workspace_json(&ctx, now);
                        }
                        if ui
                            .small_button("Speichern")
                            .on_hover_text("Workspace speichern (~/workspace.calculing.json)")
                            .clicked()
                        {
                            self.save_workspace_json(now);
                        }

                        ui.toggle_value(&mut self.show_keypad, "Tastatur")
                            .on_hover_text("Virtuelle Mathe-Tastatur ein-/ausblenden (Strg+K)");

                        if let Some((msg, until)) = &self.status_toast {
                            if now < *until {
                                ui.colored_label(ACCENT_TEAL, RichText::new(msg).size(11.5));
                            }
                        }
                    });
                });
            });

        // Collapsible Bottom Virtual Mathematical Keyboard
        let mut kp_action = KeypadAction::None;
        if self.show_keypad {
            Panel::bottom("calculing_math_keypad")
                .frame(
                    Frame::NONE
                        .fill(header_bg)
                        .stroke(Stroke::new(1.0, header_border))
                        .inner_margin(Margin::symmetric(14, 8)),
                )
                .show(ui, |ui| {
                    kp_action = render_math_keypad(ui, &mut self.keypad_tab, self.dark_mode);
                });
        }

        if kp_action != KeypadAction::None {
            match self.mode {
                SuiteMode::Graph2D => self.graph2d.apply_keypad(&kp_action),
                SuiteMode::Space3D => self.space3d.apply_keypad(&kp_action),
                SuiteMode::CasSci => self.cas_sci.apply_keypad(&kp_action, &mut self.env),
                _ => {
                    self.mode = SuiteMode::CasSci;
                    self.cas_sci.apply_keypad(&kp_action, &mut self.env);
                }
            }
        }

        // Active Calculator Suite Workspace View
        match self.mode {
            SuiteMode::Graph2D => {
                self.graph2d.ui(ui, &self.env, self.dark_mode, dt);
            }
            SuiteMode::Space3D => {
                self.space3d.ui(ui, &self.env, self.dark_mode, dt);
            }
            SuiteMode::Vectors => {
                self.vectors.ui(ui, self.dark_mode);
            }
            SuiteMode::CasSci => {
                if let Some(expr_to_plot) = self.cas_sci.ui(ui, &mut self.env, self.dark_mode) {
                    self.graph2d.push_expression(expr_to_plot);
                    self.mode = SuiteMode::Graph2D;
                }
            }
            SuiteMode::Matrix => {
                self.matrix.ui(ui, self.dark_mode);
            }
            SuiteMode::Geo2D => {
                self.geo2d.ui(ui, self.dark_mode);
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

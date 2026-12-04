pub mod app;
pub mod icons;
pub mod keypad;
pub mod theme;
pub mod views;

#[cfg(target_arch = "wasm32")]
mod web {
    use crate::app::{DucklingCalcApp, SuiteMode};
    use crate::views;
    use wasm_bindgen::prelude::*;

    #[derive(Clone)]
    #[wasm_bindgen]
    pub struct WebHandle {
        runner: eframe::WebRunner,
    }

    #[wasm_bindgen]
    impl WebHandle {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Self {
            Self {
                runner: eframe::WebRunner::new(),
            }
        }

        #[wasm_bindgen]
        pub async fn start(
            &self,
            canvas: web_sys::HtmlCanvasElement,
        ) -> Result<(), wasm_bindgen::JsValue> {
            let (initial_mode, fresh, start_keypad, matrix_sub, gs_sub) = parse_url_query();
            let web_options = eframe::WebOptions::default();
            self.runner
                .start(
                    canvas,
                    web_options,
                    Box::new(move |cc| {
                        let mut app = DucklingCalcApp::new(cc, initial_mode, fresh);
                        if start_keypad {
                            app.show_keypad = true;
                        }
                        if matrix_sub {
                            app.vectors.sub_mode = views::vectors::LinearSubMode::Matrices;
                        }
                        if gs_sub {
                            app.algebra_gs.sub_mode =
                                views::algebra_gs::AlgebraGsSubMode::SystemOfEquations;
                        }
                        Ok(Box::new(app))
                    }),
                )
                .await
        }

        #[wasm_bindgen]
        pub fn destroy(&self) {
            self.runner.destroy();
        }

        #[wasm_bindgen]
        pub fn has_panicked(&self) -> bool {
            self.runner.has_panicked()
        }
    }

    impl Default for WebHandle {
        fn default() -> Self {
            Self::new()
        }
    }

    fn parse_url_query() -> (Option<SuiteMode>, bool, bool, bool, bool) {
        let mut mode = None;
        let mut fresh = false;
        let mut keypad = false;
        let mut matrix_sub = false;
        let mut gs_sub = false;

        if let Some(win) = web_sys::window() {
            if let Ok(search) = win.location().search() {
                let q = search.trim_start_matches('?');
                for pair in q.split('&') {
                    if pair.is_empty() {
                        continue;
                    }
                    let (k, v) = pair.split_once('=').unwrap_or((pair, "1"));
                    match k {
                        "mode" | "m" => {
                            if v.eq_ignore_ascii_case("matrix") || v.eq_ignore_ascii_case("mat") {
                                matrix_sub = true;
                            }
                            if v.eq_ignore_ascii_case("gs") || v.eq_ignore_ascii_case("lgs") {
                                gs_sub = true;
                            }
                            mode = SuiteMode::from_cli(v);
                        }
                        "fresh" => fresh = v != "0",
                        "keypad" => keypad = v != "0",
                        _ => {}
                    }
                }
            }
        }
        (mode, fresh, keypad, matrix_sub, gs_sub)
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::WebHandle;

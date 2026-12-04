#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    use calculing_app::app::{DucklingCalcApp, SuiteMode};
    use calculing_app::{theme, views};
    use calculing_core::eval::EvalEnv;
    use std::sync::Arc;

    fn load_embedded_icon() -> Option<Arc<egui::IconData>> {
        let png_bytes = include_bytes!("../../../assets/duckling-calc-64.png");
        let img = image::load_from_memory(png_bytes).ok()?.into_rgba8();
        let (width, height) = img.dimensions();
        Some(Arc::new(egui::IconData {
            rgba: img.into_raw(),
            width,
            height,
        }))
    }

    fn print_cli_help() {
        println!("Duckling Calc v2.0.1 — Rechner-Suite für DucklingOS (Linux), Windows & Web");
        println!("Entwickelt von The Duckling Group\n");
        println!("Verwendung:");
        println!("  duckling-calc                        Startet Duckling Calc");
        println!("  duckling-calc --mode <MODUS>         Startet direkt in einem Modus:");
        println!("                                       calc | 2d | 3d | terme | gs | sheets | coords | cas | vectors | matrix | stats");
        println!("  duckling-calc --keypad               Startet mit geöffneter Bildschirmtastatur");
        println!("  duckling-calc --fresh                Startet mit leerem Arbeitsbereich");
        println!("  duckling-calc --open <DATEI.json>    Öffnet eine gespeicherte Arbeitsmappe");
        println!("  duckling-calc --eval \"<AUSDRUCK>\"    Berechnet einen Ausdruck direkt im Terminal");
    }

    let args: Vec<String> = std::env::args().collect();
    let mut initial_mode: Option<SuiteMode> = None;
    let mut start_keypad = false;
    let mut fresh_session = false;
    let mut matrix_submode = false;
    let mut gs_submode = false;
    let mut open_json: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_cli_help();
                return Ok(());
            }
            "-v" | "--version" => {
                println!("Duckling Calc 2.0.2");
                return Ok(());
            }
            "--eval" | "-e" => {
                if let Some(expr) = args.get(i + 1) {
                    let mut env = EvalEnv::default();
                    match env.execute_interactive(expr) {
                        Ok(out) => {
                            println!("{}", out.primary);
                            if let Some(sec) = out.secondary {
                                println!("  ({})", sec);
                            }
                            return Ok(());
                        }
                        Err(err) => {
                            eprintln!("Fehler: {}", err);
                            std::process::exit(1);
                        }
                    }
                } else {
                    eprintln!("Fehler: --eval erwartet einen Ausdruck");
                    std::process::exit(1);
                }
            }
            "--mode" | "-m" => {
                if let Some(m_str) = args.get(i + 1) {
                    if m_str.eq_ignore_ascii_case("matrix") || m_str.eq_ignore_ascii_case("mat") {
                        matrix_submode = true;
                    }
                    if m_str.eq_ignore_ascii_case("gs") || m_str.eq_ignore_ascii_case("lgs") {
                        gs_submode = true;
                    }
                    initial_mode = SuiteMode::from_cli(m_str);
                    i += 1;
                }
            }
            "--open" | "-o" => {
                if let Some(p) = args.get(i + 1) {
                    open_json = Some(p.clone());
                    i += 1;
                }
            }
            "--keypad" => start_keypad = true,
            "--fresh" => fresh_session = true,
            other if other.ends_with(".json") => {
                open_json = Some(other.to_string());
            }
            _ => {}
        }
        i += 1;
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Duckling Calc")
        .with_app_id("duckling-calc")
        .with_inner_size([1360.0, 850.0])
        .with_min_inner_size([900.0, 560.0]);

    if let Some(icon) = load_embedded_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Duckling Calc",
        native_options,
        Box::new(move |cc| {
            let mut app = DucklingCalcApp::new(cc, initial_mode, fresh_session);
            if let Some(path) = &open_json {
                if let Ok(raw) = std::fs::read_to_string(path) {
                    if let Ok(loaded) = serde_json::from_str::<DucklingCalcApp>(&raw) {
                        let keep_tex = app.logo_tex.take();
                        app = loaded;
                        app.logo_tex = keep_tex;
                        theme::apply_duckling_theme(&cc.egui_ctx, app.dark_mode);
                    }
                }
            }
            if let Some(m) = initial_mode {
                app.mode = m;
            }
            if start_keypad {
                app.show_keypad = true;
            }
            if matrix_submode {
                app.vectors.sub_mode = views::vectors::LinearSubMode::Matrices;
            }
            if gs_submode {
                app.algebra_gs.sub_mode =
                    views::algebra_gs::AlgebraGsSubMode::SystemOfEquations;
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}

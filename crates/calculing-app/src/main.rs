#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod app;
mod keypad;
mod theme;
mod views;

use app::{CalculingApp, SuiteMode};
use calculing_core::eval::EvalEnv;
use std::sync::Arc;

fn load_embedded_icon() -> Option<Arc<egui::IconData>> {
    let png_bytes = include_bytes!("../../../assets/calculing-64.png");
    let img = image::load_from_memory(png_bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn print_cli_help() {
    println!("Calculing v1.0.0 — All-in-One Graphing, 3D Solids, Vectors & CAS Suite");
    println!("Entwickelt von The Duckling Group für DucklingOS (Linux) & Windows\n");
    println!("Verwendung:");
    println!("  calculing                        Startet die grafische Rechner-Suite");
    println!("  calculing --mode <MODUS>         Startet direkt in einem Modus:");
    println!("                                   2d | 3d | vectors | cas | matrix | geo | stats");
    println!("  calculing --keypad               Startet mit geöffneter Mathe-Tastatur");
    println!("  calculing --eval \"<AUSDRUCK>\"    Berechnet einen Ausdruck / CAS-Befehl direkt im Terminal");
    println!("  calculing --help                 Zeigt diese Hilfe an");
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let mut initial_mode: Option<SuiteMode> = None;
    let mut start_keypad = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_cli_help();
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
                    initial_mode = SuiteMode::from_cli(m_str);
                    i += 1;
                }
            }
            "--keypad" => {
                start_keypad = true;
            }
            _ => {}
        }
        i += 1;
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Calculing — DucklingOS Graphing, 3D, Vector & CAS Suite")
        .with_app_id("calculing")
        .with_inner_size([1340.0, 840.0])
        .with_min_inner_size([860.0, 560.0]);

    if let Some(icon) = load_embedded_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Calculing",
        native_options,
        Box::new(move |cc| {
            let mut app = CalculingApp::new(cc, initial_mode);
            if start_keypad {
                app.show_keypad = true;
            }
            Ok(Box::new(app))
        }),
    )
}

mod hook;
mod open;
mod state;
mod tui;

use std::env;
use std::path::PathBuf;
use std::process;

fn print_usage() {
    eprintln!(
        "token-tracker v{}\n\
         \n\
         Uso:\n\
         \x20 token-tracker open [--size <0.1-0.8>]   Abre el panel lateral en Windows Terminal\n\
         \x20 token-tracker tui [--transcript <ruta>] Ejecuta la TUI en la terminal actual\n\
         \x20 token-tracker hook                      Modo hook para Antigravity (stdin/stdout JSON)\n\
         \x20 token-tracker status                    Imprime el resumen actual en texto plano",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    let result = match cmd {
        "hook" => hook::run(),
        "tui" => {
            let mut transcript: Option<PathBuf> = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--transcript" && i + 1 < args.len() {
                    transcript = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            tui::run(transcript)
        }
        "open" => {
            let mut size: f32 = 0.28;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--size" && i + 1 < args.len() {
                    if let Ok(v) = args[i + 1].parse::<f32>() {
                        size = v.clamp(0.15, 0.80);
                    }
                    i += 2;
                } else {
                    i += 1;
                }
            }
            open::run(size)
        }
        "status" => {
            let summary = state::load_active_summary(None);
            if summary.steps.is_empty() {
                println!("Sin datos de tokens todavía.");
            } else {
                println!(
                    "Modelo: {} | Pasos: {} | Último: in {} / cache {} / out {} | Sesión: in {} / cache {} / out {} (total {})",
                    summary.model.as_deref().unwrap_or("desconocido"),
                    summary.steps.len(),
                    state::format_num(summary.last_in),
                    state::format_num(summary.last_cache),
                    state::format_num(summary.last_out),
                    state::format_num(summary.total_in),
                    state::format_num(summary.total_cache),
                    state::format_num(summary.total_out),
                    state::format_num(summary.grand_total()),
                );
            }
            Ok(())
        }
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            eprintln!("Comando desconocido: {}", other);
            print_usage();
            process::exit(1);
        }
    };

    if let Err(err) = result {
        eprintln!("Error: {}", err);
        process::exit(1);
    }
}

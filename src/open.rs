use std::env;
use std::process::Command;

pub fn run(size: f32) -> Result<(), Box<dyn std::error::Error>> {
    let exe = env::current_exe()?;
    let exe_str = exe.to_string_lossy().to_string();

    #[cfg(windows)]
    {
        let size_str = format!("{:.2}", size);
        let status = Command::new("wt")
            .args([
                "-w",
                "0",
                "split-pane",
                "-V",
                "--size",
                &size_str,
                "--title",
                "Token Tracker",
                &exe_str,
                "tui",
            ])
            .status();

        match status {
            Ok(s) if s.success() => return Ok(()),
            Ok(s) => {
                return Err(format!(
                    "Windows Terminal (wt) terminó con código {:?}. Prueba ejecutar `token-tracker tui` manualmente.",
                    s.code()
                )
                .into());
            }
            Err(e) => {
                return Err(format!(
                    "No se pudo abrir el panel con `wt` ({}). Ejecuta `token-tracker tui` en un panel dividido.",
                    e
                )
                .into());
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = (size, exe_str);
        Err("`token-tracker open` usa Windows Terminal (`wt`). En macOS/Linux ejecuta `token-tracker tui` dentro de un panel dividido (tmux/iTerm2/etc.).".into())
    }
}

use crate::state::{self, ActiveState};
use serde::Deserialize;
use serde_json::json;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct HookPayload {
    conversation_id: Option<String>,
    transcript_path: Option<String>,
    model_name: Option<String>,
    hook_event_name: Option<String>,
}

fn write_empty() -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(b"{}")?;
    out.flush()
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() || raw.trim().is_empty() {
        write_empty()?;
        return Ok(());
    }

    let payload: HookPayload = match serde_json::from_str(&raw) {
        Ok(p) => p,
        Err(_) => {
            write_empty()?;
            return Ok(());
        }
    };

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    // Persist active session state for the side-panel TUI
    if payload.transcript_path.is_some() {
        let active = ActiveState {
            conversation_id: payload.conversation_id.clone(),
            transcript_path: payload.transcript_path.clone(),
            model_name: payload.model_name.clone(),
            updated_at_epoch_ms: Some(now_ms),
        };
        let _ = state::save_state(&active);
    }

    // On SessionStart, just register the session and exit silently
    if payload.hook_event_name.as_deref() == Some("SessionStart") {
        write_empty()?;
        return Ok(());
    }

    let transcript_path = match payload.transcript_path.as_deref() {
        Some(p) if Path::new(p).exists() => Path::new(p),
        _ => {
            write_empty()?;
            return Ok(());
        }
    };

    let summary = state::parse_transcript(transcript_path);
    let grand_total = summary.grand_total();
    if grand_total == 0 {
        write_empty()?;
        return Ok(());
    }

    let md = format!(
        "**Tokens** — Último paso: `in {}` | `cache {}` | `out {}` • Sesión: `in {}` | `cache {}` | `out {}` (`total {}`)",
        state::format_num(summary.last_in),
        state::format_num(summary.last_cache),
        state::format_num(summary.last_out),
        state::format_num(summary.total_in),
        state::format_num(summary.total_cache),
        state::format_num(summary.total_out),
        state::format_num(grand_total),
    );

    let output = json!({
        "injectSteps": [
            {
                "systemMessage": {
                    "systemMessage": "",
                    "metadata": {
                        "user_markdown": md
                    }
                }
            }
        ]
    });

    let mut out = io::stdout().lock();
    out.write_all(output.to_string().as_bytes())?;
    out.flush()?;
    Ok(())
}

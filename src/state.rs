use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActiveState {
    pub conversation_id: Option<String>,
    pub transcript_path: Option<String>,
    pub model_name: Option<String>,
    pub updated_at_epoch_ms: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct StepUsage {
    pub step_index: u64,
    pub input_tokens: u64,
    pub cache_read_tokens: u64,
    pub output_tokens: u64,
    pub model: Option<String>,
}

impl StepUsage {
    pub fn total(&self) -> u64 {
        self.input_tokens + self.cache_read_tokens + self.output_tokens
    }

    pub fn non_cache(&self) -> u64 {
        self.input_tokens + self.output_tokens
    }
}

#[derive(Debug, Clone, Default)]
pub struct SessionSummary {
    pub conversation_id: Option<String>,
    pub transcript_path: Option<PathBuf>,
    pub model: Option<String>,
    pub total_in: u64,
    pub total_cache: u64,
    pub total_out: u64,
    pub last_in: u64,
    pub last_cache: u64,
    pub last_out: u64,
    pub steps: Vec<StepUsage>,
}

impl SessionSummary {
    pub fn grand_total(&self) -> u64 {
        self.total_in + self.total_cache + self.total_out
    }

    pub fn cache_hit_ratio(&self) -> f64 {
        let denom = self.total_in + self.total_cache;
        if denom == 0 {
            0.0
        } else {
            (self.total_cache as f64) / (denom as f64)
        }
    }
}

pub fn home_dir() -> Option<PathBuf> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
}

pub fn state_file_path() -> PathBuf {
    if let Some(root) = env::var_os("PLUGIN_ROOT") {
        return PathBuf::from(root).join("state.json");
    }
    if let Some(home) = home_dir() {
        return home
            .join(".gemini")
            .join("config")
            .join("plugins")
            .join("token-tracker")
            .join("state.json");
    }
    PathBuf::from("state.json")
}

pub fn save_state(state: &ActiveState) -> std::io::Result<()> {
    let path = state_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(state).unwrap_or_else(|_| "{}".to_string());
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

pub fn load_state() -> Option<ActiveState> {
    let path = state_file_path();
    let content = fs::read_to_string(path).ok()?;
    serde_json::from_str(&content).ok()
}

/// Scans Antigravity brain directories for the most recently modified transcript.jsonl.
pub fn find_latest_transcript() -> Option<PathBuf> {
    let home = home_dir()?;
    let gemini = home.join(".gemini");
    let products = ["antigravity-cli", "antigravity", "antigravity-ide"];

    let mut best: Option<(SystemTime, PathBuf)> = None;

    for product in products {
        let brain = gemini.join(product).join("brain");
        let entries = match fs::read_dir(&brain) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let candidate = entry
                .path()
                .join(".system_generated")
                .join("logs")
                .join("transcript.jsonl");
            if let Ok(meta) = fs::metadata(&candidate) {
                if let Ok(mtime) = meta.modified() {
                    if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
                        best = Some((mtime, candidate));
                    }
                }
            }
        }
    }

    best.map(|(_, p)| p)
}

#[derive(Deserialize)]
struct RawStep {
    #[serde(rename = "type")]
    step_type: Option<String>,
    step_index: Option<u64>,
    model: Option<String>,
    input_tokens: Option<u64>,
    cache_read_tokens: Option<u64>,
    output_tokens: Option<u64>,
}

pub fn parse_transcript(path: &Path) -> SessionSummary {
    let mut summary = SessionSummary {
        transcript_path: Some(path.to_path_buf()),
        ..Default::default()
    };

    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return summary,
    };

    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let step: RawStep = match serde_json::from_str(trimmed) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if step.step_type.as_deref() == Some("PLANNER_RESPONSE") {
            let input = step.input_tokens.unwrap_or(0);
            let cache = step.cache_read_tokens.unwrap_or(0);
            let output = step.output_tokens.unwrap_or(0);

            if let Some(m) = step.model.clone() {
                summary.model = Some(m);
            }

            summary.last_in = input;
            summary.last_cache = cache;
            summary.last_out = output;
            summary.total_in += input;
            summary.total_cache += cache;
            summary.total_out += output;

            summary.steps.push(StepUsage {
                step_index: step.step_index.unwrap_or(idx as u64),
                input_tokens: input,
                cache_read_tokens: cache,
                output_tokens: output,
                model: step.model,
            });
        }
    }

    summary
}

pub fn resolve_transcript_path(override_path: Option<&Path>) -> (Option<PathBuf>, Option<ActiveState>) {
    if let Some(p) = override_path {
        return (Some(p.to_path_buf()), None);
    }

    let state = load_state();
    let state_path = state
        .as_ref()
        .and_then(|s| s.transcript_path.as_ref())
        .map(PathBuf::from)
        .filter(|p| p.exists());

    if let Some(p) = state_path {
        return (Some(p), state);
    }

    (find_latest_transcript(), state)
}

pub fn load_active_summary(override_path: Option<&Path>) -> SessionSummary {
    let (path, state) = resolve_transcript_path(override_path);
    let mut summary = match path {
        Some(p) => parse_transcript(&p),
        None => SessionSummary::default(),
    };
    if let Some(st) = state {
        summary.conversation_id = st.conversation_id;
        if summary.model.is_none() {
            summary.model = st.model_name;
        }
    }
    summary
}

pub fn format_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn format_compact(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else if n >= 1_000 {
        format!("{:.2}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

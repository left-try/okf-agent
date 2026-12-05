//! Measure always-on agent context size (beat context-bank style doctor).

use std::path::Path;

use serde::{Deserialize, Serialize};

const LOBBY_LINE_CAP: usize = 45;
const ALWAYS_ON_TOKEN_CAP: usize = 2_500;
const AUTO_LESSON_CAP: usize = 12;
const DECISIONS_CHAR_SOFT_CAP: usize = 40_000;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextHealth {
    pub ok: bool,
    pub lobby_lines: usize,
    pub lobby_chars: usize,
    pub lobby_tokens_est: usize,
    pub decisions_curated: usize,
    pub decisions_auto: usize,
    pub decisions_chars: usize,
    pub decisions_tokens_est: usize,
    pub always_on_tokens_est: usize,
    pub caps: ContextCaps,
    pub issues: Vec<String>,
    pub suggestions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextCaps {
    pub lobby_lines: usize,
    pub always_on_tokens: usize,
    pub auto_lessons: usize,
    pub decisions_chars_soft: usize,
}

impl Default for ContextCaps {
    fn default() -> Self {
        Self {
            lobby_lines: LOBBY_LINE_CAP,
            always_on_tokens: ALWAYS_ON_TOKEN_CAP,
            auto_lessons: AUTO_LESSON_CAP,
            decisions_chars_soft: DECISIONS_CHAR_SOFT_CAP,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompactReport {
    pub pruned_auto: usize,
    pub kept_auto: usize,
    pub lobby_refreshed: bool,
    pub before: ContextHealth,
    pub after: ContextHealth,
}

pub fn estimate_tokens(chars: usize) -> usize {
    // ~4 chars/token heuristic used by Aider-style budget fill.
    chars.div_ceil(4)
}

pub fn measure(root: &Path) -> ContextHealth {
    let caps = ContextCaps::default();
    let lobby_path = root.join(".brief-map/lobby.md");
    let lobby = std::fs::read_to_string(&lobby_path).unwrap_or_default();
    let lobby_lines = if lobby.is_empty() {
        0
    } else {
        lobby.lines().count()
    };
    let lobby_chars = lobby.chars().count();
    let lobby_tokens_est = estimate_tokens(lobby_chars);

    let mut decisions_curated = 0;
    let mut decisions_auto = 0;
    let mut decisions_chars = 0;
    let decisions_dir = root.join(".brief-map/decisions");
    if let Ok(entries) = std::fs::read_dir(&decisions_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".md") {
                continue;
            }
            if name.starts_with("auto-") {
                decisions_auto += 1;
            } else {
                decisions_curated += 1;
            }
            if let Ok(body) = std::fs::read_to_string(entry.path()) {
                decisions_chars += body.chars().count();
            }
        }
    }
    let decisions_tokens_est = estimate_tokens(decisions_chars);
    // Always-on for agents: lobby only (decisions are search-on-demand).
    let always_on_tokens_est = lobby_tokens_est;

    let mut issues = Vec::new();
    let mut suggestions = Vec::new();
    if lobby.is_empty() {
        issues.push("lobby.md missing; run `repo-brief index` or `repo-brief update`".into());
        suggestions.push("Generate lobby before agent sessions".into());
    }
    if lobby_lines > caps.lobby_lines {
        issues.push(format!(
            "lobby has {lobby_lines} lines (cap {})",
            caps.lobby_lines
        ));
        suggestions.push("Re-run index/update; lobby renderer should trim to 45 lines".into());
    }
    if always_on_tokens_est > caps.always_on_tokens {
        issues.push(format!(
            "always-on lobby ~{always_on_tokens_est} tokens (cap {})",
            caps.always_on_tokens
        ));
    }
    if decisions_auto > caps.auto_lessons {
        issues.push(format!(
            "{decisions_auto} auto failure lessons (cap {})",
            caps.auto_lessons
        ));
        suggestions.push("Run `repo-brief compact` to prune auto-*.md".into());
    }
    if decisions_chars > caps.decisions_chars_soft {
        issues.push(format!(
            "decisions/ is {decisions_chars} chars (soft cap {})",
            caps.decisions_chars_soft
        ));
        suggestions.push(
            "Keep decisions searchable; avoid preloading the whole decisions/ folder".into(),
        );
    }

    ContextHealth {
        ok: issues.is_empty(),
        lobby_lines,
        lobby_chars,
        lobby_tokens_est,
        decisions_curated,
        decisions_auto,
        decisions_chars,
        decisions_tokens_est,
        always_on_tokens_est,
        caps,
        issues,
        suggestions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn measure_flags_missing_lobby() {
        let root = std::env::temp_dir().join(format!(
            "repo-brief-health-missing-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let health = measure(&root);
        assert!(!health.ok);
        assert!(health.issues.iter().any(|i| i.contains("lobby.md missing")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn measure_accepts_short_lobby() {
        let root = std::env::temp_dir().join(format!(
            "repo-brief-health-ok-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".brief-map")).unwrap();
        fs::write(
            root.join(".brief-map/lobby.md"),
            "# Lobby\n\n## Start here\n- main\n",
        )
        .unwrap();
        let health = measure(&root);
        assert!(health.ok, "{health:?}");
        assert!(health.lobby_lines <= 45);
        let _ = fs::remove_dir_all(&root);
    }
}

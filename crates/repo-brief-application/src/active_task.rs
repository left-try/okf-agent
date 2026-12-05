//! Capped active-task scratch in `.brief-map/changes/current.md`.

use std::path::Path;

use serde::{Deserialize, Serialize};

pub const ACTIVE_START: &str = "<!-- brief:active:start -->";
pub const ACTIVE_END: &str = "<!-- brief:active:end -->";
const MAX_LINES: usize = 12;
const MAX_CHARS: usize = 500;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActiveTask {
    pub summary: String,
    pub files: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActiveTaskReport {
    pub path: String,
    pub task: ActiveTask,
    pub truncated: bool,
}

pub fn read(root: &Path) -> ActiveTask {
    let path = root.join(".brief-map/changes/current.md");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return ActiveTask::default();
    };
    parse_block(&text)
}

pub fn write(root: &Path, task: &ActiveTask) -> Result<ActiveTaskReport, String> {
    let relative = ".brief-map/changes/current.md";
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let current = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        format!(
            "# Current\n\n## Active task\n{ACTIVE_START}\n(none)\n{ACTIVE_END}\n\n<!-- brief:generated:start -->\nCurrent changed files are reported by `repo-brief update`.\n<!-- brief:generated:end -->\n"
        )
    });
    let (body, truncated) = render_body(task);
    let updated = replace_active_block(&current, &body);
    std::fs::write(&path, updated).map_err(|e| e.to_string())?;
    Ok(ActiveTaskReport {
        path: relative.to_owned(),
        task: parse_block(&format!("{ACTIVE_START}\n{body}\n{ACTIVE_END}")),
        truncated,
    })
}

pub fn clear(root: &Path) -> Result<ActiveTaskReport, String> {
    write(root, &ActiveTask::default())
}

pub fn lobby_bullets(task: &ActiveTask) -> Vec<String> {
    if task.summary.is_empty() && task.files.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if !task.summary.is_empty() {
        lines.push(format!("- {}", task.summary));
    }
    for file in task.files.iter().take(4) {
        lines.push(format!("- focus `{file}`"));
    }
    lines
}

fn parse_block(text: &str) -> ActiveTask {
    let Some(start) = text.find(ACTIVE_START) else {
        return ActiveTask::default();
    };
    let after = &text[start + ACTIVE_START.len()..];
    let Some(end) = after.find(ACTIVE_END) else {
        return ActiveTask::default();
    };
    let body = after[..end].trim();
    if body.is_empty() || body == "(none)" {
        return ActiveTask::default();
    }
    let mut summary = String::new();
    let mut files = Vec::new();
    for line in body.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("- focus `") {
            if let Some(path) = rest.strip_suffix('`') {
                files.push(path.to_owned());
            }
        } else if let Some(rest) = line.strip_prefix("- ") {
            if summary.is_empty() {
                summary = rest.to_owned();
            }
        } else if !line.is_empty() && summary.is_empty() {
            summary = line.to_owned();
        }
    }
    ActiveTask { summary, files }
}

fn render_body(task: &ActiveTask) -> (String, bool) {
    if task.summary.is_empty() && task.files.is_empty() {
        return ("(none)".to_owned(), false);
    }
    let mut lines = Vec::new();
    if !task.summary.is_empty() {
        lines.push(format!("- {}", task.summary.trim()));
    }
    for file in &task.files {
        let normalized = file.replace('\\', "/");
        if !normalized.is_empty() {
            lines.push(format!("- focus `{normalized}`"));
        }
    }
    let mut truncated = false;
    while lines.len() > MAX_LINES {
        lines.pop();
        truncated = true;
    }
    let mut body = lines.join("\n");
    if body.chars().count() > MAX_CHARS {
        body = body.chars().take(MAX_CHARS).collect();
        truncated = true;
    }
    (body, truncated)
}

fn replace_active_block(text: &str, body: &str) -> String {
    if let Some(start) = text.find(ACTIVE_START)
        && let Some(end_rel) = text[start..].find(ACTIVE_END)
    {
        let end = start + end_rel + ACTIVE_END.len();
        let mut out = String::new();
        out.push_str(&text[..start]);
        out.push_str(ACTIVE_START);
        out.push('\n');
        out.push_str(body.trim_end());
        out.push('\n');
        out.push_str(ACTIVE_END);
        out.push_str(&text[end..]);
        return out;
    }
    // Insert active block after title if possible.
    if let Some(pos) = text.find('\n') {
        let (head, rest) = text.split_at(pos + 1);
        return format!(
            "{head}\n## Active task\n{ACTIVE_START}\n{}\n{ACTIVE_END}\n{rest}",
            body.trim_end()
        );
    }
    format!(
        "# Current\n\n## Active task\n{ACTIVE_START}\n{}\n{ACTIVE_END}\n\n{text}",
        body.trim_end()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn round_trip_active_task() {
        let root = std::env::temp_dir().join(format!(
            "repo-brief-active-task-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".brief-map/changes")).unwrap();
        let report = write(
            &root,
            &ActiveTask {
                summary: "fix session cookies".into(),
                files: vec!["src/flask/sessions.py".into()],
            },
        )
        .unwrap();
        assert!(!report.truncated);
        let read_back = read(&root);
        assert_eq!(read_back.summary, "fix session cookies");
        assert_eq!(read_back.files, vec!["src/flask/sessions.py".to_owned()]);
        let _ = fs::remove_dir_all(&root);
    }
}

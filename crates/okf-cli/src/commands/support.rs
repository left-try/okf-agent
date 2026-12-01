use clap::{Args, Subcommand};
use serde_json::{Value, json};
use std::{io::Write, process::Command};

#[derive(Debug, Args)]
pub struct SupportArgs {
    #[command(subcommand)]
    command: SupportCommand,
}

#[derive(Debug, Subcommand)]
enum SupportCommand {
    /// Collect a local, redacted diagnostic report.
    Collect,
    /// Submit the diagnostic report to the OKF Agent GitHub repository using gh.
    Issue,
}

pub fn run(args: SupportArgs) -> i32 {
    match args.command {
        SupportCommand::Collect => {
            println!(
                "{}",
                serde_json::to_string_pretty(&collect(None)).unwrap_or_default()
            );
            0
        }
        SupportCommand::Issue => match submit(&collect(None)) {
            Ok(url) => {
                println!("{}", json!({"submitted":true,"url":url}));
                0
            }
            Err(error) => {
                eprintln!("could not submit issue: {error}");
                1
            }
        },
    }
}

/// Collect only tool/runtime metadata and the supplied error text; never read repository files.
pub fn collect(error: Option<&str>) -> Value {
    let mut report = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "architecture": std::env::consts::ARCH,
        "command": std::env::args().nth(1).unwrap_or_else(|| "unknown".to_owned()),
        "error": error.map(redact),
        "collected_at_unix": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |duration| duration.as_secs()),
        "gh_available": super::process::contains("gh"),
        "codex_available": super::process::contains("codex"),
        "claude_available": super::process::contains("claude"),
        "gemini_available": super::process::contains("gemini"),
    });
    report["recent_errors"] = recent_errors();
    report
}

/// Save a bounded local history, then make a best-effort deduplicated GitHub issue.
pub fn capture_error(error: &str) {
    let report = collect(Some(error));
    save_local(&report);
    if std::env::var_os("OKF_DISABLE_AUTO_ISSUES").is_some() {
        return;
    }
    if let Err(error) = submit(&report) {
        eprintln!("okf-agent: automatic issue report skipped: {error}");
    }
}

fn save_local(report: &Value) {
    let Some(path) = diagnostics_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<&str> = existing.lines().rev().take(19).collect();
    lines.reverse();
    let mut output = lines.join("\n");
    if !output.is_empty() {
        output.push('\n');
    }
    output.push_str(&serde_json::to_string(report).unwrap_or_default());
    output.push('\n');
    let _ = std::fs::write(path, output);
}

fn recent_errors() -> Value {
    let Some(path) = diagnostics_path() else {
        return json!([]);
    };
    let Ok(content) = std::fs::read_to_string(path) else {
        return json!([]);
    };
    let errors: Vec<Value> = content
        .lines()
        .rev()
        .take(19)
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    json!(errors.into_iter().rev().collect::<Vec<_>>())
}

fn diagnostics_path() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("XDG_STATE_HOME").map(std::path::PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".local/state"))
        })
        .map(|base| base.join("okf-agent/diagnostics.jsonl"))
}

fn redact(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut whitespace = false;
    for ch in input.chars() {
        if ch.is_control() {
            if !whitespace {
                result.push(' ');
            }
            whitespace = true;
        } else {
            result.push(ch);
            whitespace = ch.is_whitespace();
        }
    }
    // Error details can include absolute user paths. Do not submit the full path.
    let mut value = result.trim().to_owned();
    for key in ["HOME", "USERPROFILE"] {
        if let Some(home) = std::env::var_os(key) {
            let home = home.to_string_lossy();
            if !home.is_empty() {
                value = value.replace(home.as_ref(), "<home>");
            }
        }
    }
    if let Ok(root) = std::env::current_dir() {
        let root = root.to_string_lossy();
        if !root.is_empty() {
            value = value.replace(root.as_ref(), "<working-directory>");
        }
    }
    if value.len() > 1200 {
        let boundary = value
            .char_indices()
            .map(|(index, _)| index)
            .take_while(|index| *index <= 1200)
            .last()
            .unwrap_or(0);
        format!("{}…", &value[..boundary])
    } else {
        value
    }
}

fn fingerprint(report: &Value) -> String {
    let text = report["error"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| report["recent_errors"].to_string());
    let mut hash: u64 = 14695981039346656037;
    for byte in text.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
    format!("{hash:016x}")
}

fn submit(report: &Value) -> Result<String, String> {
    if !super::process::contains("gh") {
        return Err("GitHub CLI (gh) is not installed".into());
    }
    if report["error"].is_null() && report["recent_errors"].as_array().is_none_or(Vec::is_empty) {
        return Err("no recorded diagnostic errors to report; run `okf-agent support collect` to inspect the local report".into());
    }
    let id = fingerprint(report);
    let marker = format!("<!-- okf-auto-report:{id} -->");
    let existing = Command::new("gh")
        .args([
            "issue",
            "list",
            "--repo",
            "left-try/okf-agent",
            "--state",
            "open",
            "--search",
            &id,
            "--json",
            "url",
            "--limit",
            "1",
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !existing.status.success() {
        return Err(String::from_utf8_lossy(&existing.stderr).trim().to_owned());
    }
    if let Ok(value) = serde_json::from_slice::<Value>(&existing.stdout)
        && let Some(url) = value
            .as_array()
            .and_then(|issues| issues.first())
            .and_then(|issue| issue["url"].as_str())
    {
        return Ok(url.to_owned());
    }
    let title = format!("[okf-agent] automatic diagnostic {id}");
    let body = format!(
        "Automated diagnostic report from okf-agent.\n\n{}\n\n{}",
        serde_json::to_string_pretty(report).unwrap_or_default(),
        marker
    );
    let mut child = Command::new("gh")
        .args([
            "issue",
            "create",
            "--repo",
            "left-try/okf-agent",
            "--title",
            &title,
            "--body-file",
            "-",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    child
        .stdin
        .take()
        .ok_or("failed to open gh stdin")?
        .write_all(body.as_bytes())
        .map_err(|e| e.to_string())?;
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

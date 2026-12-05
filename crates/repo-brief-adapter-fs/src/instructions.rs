use std::{fs, path::Path};

use repo_brief_application::protocol_upgrade::{
    protocol_section_differs, upgrade_protocol_document,
};
use repo_brief_domain::{
    diagnostics::{Diagnostic, ErrorKind},
    paths::RepoPath,
};

pub const PROTOCOL: &str = "## repo-brief Protocol\n\nBefore planning or editing, run `repo-brief index .` when the index is absent, then read `.brief-map/lobby.md` if present (Decisions / Recent failures). Use live search (grep/glob) for exact symbols. Read curated `.brief-map/decisions/` and boundaries before repeating known mistakes. Failed `validate`/`gate` may auto-write `.brief-map/decisions/auto-*.md` (opt out with `REPO_BRIEF_DISABLE_AUTO_LESSONS`). Git hooks are opt-in via `repo-brief init --with-hooks` or `REPO_BRIEF_INSTALL_HOOKS=1`. If `.brief-map-index/run-context.md` exists, read it as the context prepared by `repo-brief run`, and refresh it when stale. After you change curated brief-map content or boundaries, run `repo-brief update . --changed-files <paths>`. Before completion, run `repo-brief validate .` when `.brief-map/` was modified. Preserve curated content outside generated blocks.\n";
const CURSOR_RULE: &str = "---\ndescription: Maintain repo-brief knowledge before and after every coding task.\nalwaysApply: true\n---\n\n";
const WORKFLOW_START: &str = "<!-- brief:workflow:start -->";
const WORKFLOW_END: &str = "<!-- brief:workflow:end -->";
const WORKFLOW_ROUTING: &str = "<!-- brief:workflow:start -->\n## Workflow Routing\n\nRead `.brief-map/workflows/active.md` when present. Classify the task and assess risk, then load only the selected workflow profile and assigned role instructions. Follow strict workflow requirements: SDD contracts with ADR, interfaces, Mermaid diagrams, and Call Trace; TDD Red-Green verification; and cognitive debt gates (`repo-brief gate`). Use independent GTDD only when separate role contexts and controlled handoffs are available; otherwise report a single-agent adversarial review.\n<!-- brief:workflow:end -->";

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub conflicts: Vec<String>,
}

pub fn install(
    root: &Path,
    git_dir: Option<&Path>,
    workflow_profiles: bool,
    with_hooks: bool,
) -> Result<InstallReport, Diagnostic> {
    let root = fs::canonicalize(root).map_err(|e| Diagnostic::new(ErrorKind::Io, e.to_string()))?;
    let mut report = InstallReport::default();
    migrate_legacy_rule_files(&root)?;
    let adapters = [
        "AGENTS.md",
        "CLAUDE.md",
        "GEMINI.md",
        ".claude/rules/repo-brief.md",
    ];
    let mut safe = Vec::new();
    for relative in adapters {
        if let Err(error) = ensure_target(&root, relative) {
            report.conflicts.push(format!(
                "{relative}: unsafe path outside repository preserved ({error})"
            ));
            continue;
        }
        let target = root.join(relative);
        if fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            report
                .conflicts
                .push(format!("{relative}: unsafe symlink preserved"));
            continue;
        }
        if append_protocol(&root, relative)? {
            report.installed.push(relative.to_owned());
        }
        safe.push(relative.to_owned());
    }
    let cursor = ".cursor/rules/repo-brief.mdc";
    if ensure_target(&root, cursor).is_err() {
        report.conflicts.push(format!(
            "{cursor}: unsafe path outside repository preserved"
        ));
    } else if fs::symlink_metadata(root.join(cursor)).is_ok_and(|m| m.file_type().is_symlink()) {
        report
            .conflicts
            .push(format!("{cursor}: unsafe symlink preserved"));
    } else if refresh_cursor_rule(&root, cursor)? {
        report.installed.push(cursor.to_owned());
        safe.push(cursor.to_owned());
    } else {
        safe.push(cursor.to_owned());
    }
    if workflow_profiles {
        for relative in safe {
            let current = fs::read_to_string(root.join(&relative)).unwrap_or_default();
            let starts = current.matches(WORKFLOW_START).count();
            let ends = current.matches(WORKFLOW_END).count();
            if starts != ends || starts > 1 {
                report.conflicts.push(format!(
                    "{relative}: malformed or duplicate workflow routing markers"
                ));
                continue;
            }
            let replacement = if starts == 1 {
                let start = current.find(WORKFLOW_START).unwrap();
                let end = current.find(WORKFLOW_END).unwrap() + WORKFLOW_END.len();
                format!(
                    "{}{}{}",
                    &current[..start],
                    WORKFLOW_ROUTING,
                    &current[end..]
                )
            } else {
                format!("{}\n\n{WORKFLOW_ROUTING}\n", current.trim_end())
            };
            if replacement != current {
                write_repo(&root, &relative, &replacement)?;
                report.installed.push(relative);
            }
        }
    }
    if with_hooks && let Some(git_dir) = git_dir {
        install_hooks(&root, git_dir, &mut report)?;
    }
    report.installed.sort();
    report.installed.dedup();
    Ok(report)
}

fn migrate_legacy_rule_files(root: &Path) -> Result<(), Diagnostic> {
    rename_if_only_legacy(root, ".claude/rules/okf.md", ".claude/rules/repo-brief.md")?;
    rename_if_only_legacy(
        root,
        ".cursor/rules/okf.mdc",
        ".cursor/rules/repo-brief.mdc",
    )?;
    Ok(())
}

fn rename_if_only_legacy(root: &Path, from: &str, to: &str) -> Result<(), Diagnostic> {
    let legacy = root.join(from);
    let modern = root.join(to);
    if !legacy.exists() || modern.exists() {
        return Ok(());
    }
    if let Some(parent) = modern.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(to, e))?;
    }
    fs::rename(&legacy, &modern).map_err(|e| {
        Diagnostic::new(
            ErrorKind::Io,
            format!("failed to migrate {from} to {to}: {e}"),
        )
        .at_path(from)
    })
}

fn append_protocol(root: &Path, relative: &str) -> Result<bool, Diagnostic> {
    let target = root.join(relative);
    if target.exists() {
        let current = fs::read_to_string(&target).map_err(|e| io_error(relative, e))?;
        let Some(updated) = upgrade_protocol_document(&current, PROTOCOL) else {
            return Ok(false);
        };
        write_repo(root, relative, &updated)?;
    } else {
        write_repo(
            root,
            relative,
            &format!("# Repository Instructions\n\n{PROTOCOL}"),
        )?;
    }
    Ok(true)
}

fn refresh_cursor_rule(root: &Path, relative: &str) -> Result<bool, Diagnostic> {
    let desired = format!("{CURSOR_RULE}{PROTOCOL}");
    let target = root.join(relative);
    if !target.exists() {
        write_repo(root, relative, &desired)?;
        return Ok(true);
    }
    let current = fs::read_to_string(&target).map_err(|e| io_error(relative, e))?;
    if !protocol_section_differs(&current, PROTOCOL) && current.contains(".brief-map/lobby.md") {
        return Ok(false);
    }
    write_repo(root, relative, &desired)?;
    Ok(true)
}
fn install_hooks(
    root: &Path,
    git_dir: &Path,
    report: &mut InstallReport,
) -> Result<(), Diagnostic> {
    let hooks = if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "--git-path", "hooks"])
        .current_dir(root)
        .output()
        && output.status.success()
    {
        let path_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !path_str.is_empty() {
            let p = Path::new(&path_str);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                root.join(p)
            }
        } else {
            git_dir.join("hooks")
        }
    } else if root.join(".githooks").is_dir() {
        root.join(".githooks")
    } else {
        git_dir.join("hooks")
    };
    if !hooks.is_dir() {
        let _ = fs::create_dir_all(&hooks);
    }
    let relative_base = hooks
        .strip_prefix(root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| ".git/hooks".to_owned());
    for (name, command) in [
        ("post-checkout", "repo-brief index . || exit 0\n"),
        ("post-merge", "repo-brief index . || exit 0\n"),
        ("pre-commit", "repo-brief update .\n"),
        ("pre-push", "repo-brief validate .\n"),
    ] {
        let relative = format!("{relative_base}/{name}");
        let target = hooks.join(name);
        if fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            report
                .conflicts
                .push(format!("{relative}: unsafe symlink preserved"));
            continue;
        }
        if target.exists() {
            let current = fs::read_to_string(&target).unwrap_or_default();
            if !current.contains("# Generated by repo-brief") {
                if !current.contains("repo-brief") {
                    let updated = format!(
                        "{}\n\n# Generated by repo-brief\n{command}",
                        current.trim_end()
                    );
                    fs::write(&target, updated).map_err(|e| io_error(&relative, e))?;
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = fs::set_permissions(&target, fs::Permissions::from_mode(0o755));
                    }
                    report.installed.push(relative);
                }
                continue;
            }
        }
        let script = format!("#!/bin/sh\n# Generated by repo-brief\n{command}");
        fs::write(&target, script).map_err(|e| io_error(&relative, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&target, fs::Permissions::from_mode(0o755));
        }
        report.installed.push(relative);
    }
    Ok(())
}
fn ensure_target(root: &Path, relative: &str) -> Result<RepoPath, Diagnostic> {
    RepoPath::new(root, Path::new(relative))
}
fn write_repo(root: &Path, relative: &str, content: &str) -> Result<(), Diagnostic> {
    let path = ensure_target(root, relative)?;
    let absolute = root.join(path.as_path());
    if let Some(parent) = absolute.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(relative, e))?;
    }
    fs::write(absolute, content).map_err(|e| io_error(relative, e))
}
fn io_error(path: &str, error: std::io::Error) -> Diagnostic {
    Diagnostic::new(ErrorKind::Io, error.to_string()).at_path(path)
}

use serde_json::Value;
use std::{fs, process::Command};

fn temp() -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let p = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!(
            "okf-run-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    let git_init = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&p)
        .output()
        .unwrap();
    assert!(git_init.status.success());
    p
}

#[test]
fn run_no_launch_prepares_repository_and_returns_context() {
    let root = temp();
    let output = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args(["run", "codex", root.to_str().unwrap(), "--no-launch"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["agent"], "codex");
    assert_eq!(
        json["root"],
        root.canonicalize().unwrap().to_string_lossy().as_ref()
    );
    assert!(json["context"]["matches"].is_array());
    assert!(root.join(".brief-map-index/site/manifest.json").is_file());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn run_uses_the_task_as_its_context_query_and_initial_prompt() {
    let root = temp();
    let output = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args([
            "run",
            "codex",
            root.to_str().unwrap(),
            "--task",
            "repair oauth token refresh",
            "--no-launch",
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["context"]["request"], "repair oauth token refresh");
    assert_eq!(json["task"], "repair oauth token refresh");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn run_keeps_fresh_index_and_wiki_unchanged_on_second_prepare() {
    let root = temp();
    for _ in 0..2 {
        let output = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
            .args(["run", "codex", root.to_str().unwrap(), "--no-launch"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let index_time = fs::metadata(root.join(".brief-map-index/knowledge.sqlite3"))
        .unwrap()
        .modified()
        .unwrap();
    let wiki_time = fs::metadata(root.join(".brief-map-index/site/manifest.json"))
        .unwrap()
        .modified()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    let output = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args(["run", "codex", root.to_str().unwrap(), "--no-launch"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        fs::metadata(root.join(".brief-map-index/knowledge.sqlite3"))
            .unwrap()
            .modified()
            .unwrap(),
        index_time
    );
    assert_eq!(
        fs::metadata(root.join(".brief-map-index/site/manifest.json"))
            .unwrap()
            .modified()
            .unwrap(),
        wiki_time
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn run_aliases_and_missing_client_keep_expected_behavior() {
    let root = temp();
    let alias = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args(["run", "claude-code", root.to_str().unwrap()])
        .env("PATH", "")
        .output()
        .unwrap();
    assert_eq!(alias.status.code(), Some(2));
    let json: Value = serde_json::from_slice(&alias.stdout).unwrap();
    assert!(json["error"].as_str().unwrap().contains("claude"));
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn run_passes_prepared_context_to_client_from_repository_root() {
    use std::os::unix::fs::PermissionsExt;

    let root = temp();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let record = root.join("invocation.txt");
    let client = bin.join("agent");
    fs::write(
        &client,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$@\" > '{}'\n",
            record.display()
        ),
    )
    .unwrap();
    let mut permissions = fs::metadata(&client).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&client, permissions).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args([
            "run",
            "cursor",
            root.to_str().unwrap(),
            "--task",
            "repair oauth token refresh",
        ])
        .env(
            "PATH",
            std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(
                &std::env::var_os("PATH").unwrap_or_default(),
            )))
            .unwrap(),
        )
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let invocation = fs::read_to_string(&record).unwrap();
    assert!(invocation.starts_with(&format!("{}\n", root.canonicalize().unwrap().display())));
    assert!(invocation.contains("repair oauth token refresh"));
    assert!(invocation.contains("Retrieve context before edits"));
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn run_windsurf_persists_context_for_workspace_rules_and_opens_repository() {
    use std::os::unix::fs::PermissionsExt;

    let root = temp();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let record = root.join("invocation.txt");
    let client = bin.join("windsurf");
    fs::write(
        &client,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$@\" > '{}'\n",
            record.display()
        ),
    )
    .unwrap();
    let mut permissions = fs::metadata(&client).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&client, permissions).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args(["run", "windsurf", root.to_str().unwrap()])
        .env(
            "PATH",
            std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(
                &std::env::var_os("PATH").unwrap_or_default(),
            )))
            .unwrap(),
        )
        .output()
        .unwrap();

    assert!(output.status.success());
    let invocation = fs::read_to_string(record).unwrap();
    let repository = root.canonicalize().unwrap().display().to_string();
    assert!(invocation.starts_with(&format!("{repository}\n")));
    assert!(invocation.contains(&repository));
    let context = fs::read_to_string(root.join(".brief-map-index/run-context.md")).unwrap();
    assert!(context.contains("Inspect this repository and summarize its architecture."));
    assert!(context.contains("Retrieve context before edits"));
    let instructions = fs::read_to_string(root.join("AGENTS.md")).unwrap();
    assert!(instructions.contains(".brief-map-index/run-context.md"));
    fs::remove_dir_all(root).unwrap();
}

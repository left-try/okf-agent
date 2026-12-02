use okf_application::insight_setup::{
    Action, Client, CommandOutput, ProcessRunner, execute, metadata_path,
};
use serde_json::Value;
use std::{
    cell::RefCell,
    collections::HashSet,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct Runner {
    available: HashSet<String>,
    commands: RefCell<Vec<(String, Vec<String>)>>,
    installed_servers: RefCell<HashSet<String>>,
    fail_uv: bool,
}

impl ProcessRunner for Runner {
    fn contains(&self, executable: &str) -> bool {
        self.available.contains(executable)
    }

    fn output(&self, executable: &str, args: &[String]) -> Result<CommandOutput, String> {
        self.commands
            .borrow_mut()
            .push((executable.to_owned(), args.to_vec()));
        if executable == "uv" && self.fail_uv {
            return Ok(CommandOutput {
                success: false,
                stdout: String::new(),
                stderr: "package unavailable".into(),
            });
        }
        let output = match (executable, args.first().map(String::as_str)) {
            ("uv", Some("tool")) if args.get(1).is_some_and(|x| x == "list") => {
                "stovo-insight-memory v0.1.0".into()
            }
            ("uv", Some("tool")) if args.get(1).is_some_and(|x| x == "run") => {
                "stovo-insight-memory 0.1.0".into()
            }
            ("codex", Some("mcp")) if args.get(1).is_some_and(|x| x == "list") => self
                .installed_servers
                .borrow()
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
            ("claude", Some("mcp")) if args.get(1).is_some_and(|x| x == "list") => self
                .installed_servers
                .borrow()
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
            ("stovo-insight-memory", Some("--version")) => "stovo-insight-memory 0.1.0".into(),
            _ => String::new(),
        };
        if args.get(1).is_some_and(|x| x == "add") {
            self.installed_servers
                .borrow_mut()
                .insert("stovo-insight-memory".into());
        }
        if args.get(1).is_some_and(|x| x == "remove") {
            self.installed_servers
                .borrow_mut()
                .remove("stovo-insight-memory");
        }
        Ok(CommandOutput {
            success: true,
            stdout: output,
            stderr: String::new(),
        })
    }
}

fn runner(clients: &[&str]) -> Runner {
    Runner {
        available: clients
            .iter()
            .copied()
            .chain(["uv", "stovo-insight-memory"])
            .map(str::to_owned)
            .collect(),
        ..Runner::default()
    }
}

fn temp() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "okf-insight-setup-{}-{}-{}",
        std::process::id(),
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn source_checkout(root: &std::path::Path) -> PathBuf {
    let source = root.join("stovo-insight").join("embedded");
    fs::create_dir_all(&source).unwrap();
    fs::write(
        source.join("pyproject.toml"),
        "[project]\nname = \"stovo-insight-memory\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    source
}

#[test]
fn insight_setup_requires_uv_before_configuring_clients() {
    let root = temp();
    let mut process = runner(&["codex"]);
    process.available.remove("uv");
    let (report, code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(code, 2);
    assert!(report["error"].as_str().unwrap().contains("uv"));
    assert!(process.commands.borrow().is_empty());
    assert!(!metadata_path(&root).exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_install_failure_leaves_client_configuration_untouched() {
    let root = temp();
    let mut process = runner(&["codex"]);
    process.fail_uv = true;
    let (report, code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(code, 2);
    assert!(report["error"].as_str().unwrap().contains("installing"));
    assert!(
        !process
            .commands
            .borrow()
            .iter()
            .any(|(exe, _)| exe == "codex")
    );
    assert!(!metadata_path(&root).exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_uses_official_codex_and_claude_argument_shapes() {
    let root = temp();
    let process = runner(&["codex", "claude"]);
    let (setup_report, setup_code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(setup_code, 0, "setup failed: {setup_report}");
    process.installed_servers.borrow_mut().clear();
    execute(Action::Setup(Client::Claude), &root, &process);
    let calls = process.commands.borrow();
    let codex = calls
        .iter()
        .find(|(exe, args)| {
            exe == "codex"
                && args.first().is_some_and(|arg| arg == "mcp")
                && args.get(1).is_some_and(|arg| arg == "add")
        })
        .unwrap();
    assert_eq!(&codex.1[..4], ["mcp", "add", "stovo-insight-memory", "--"]);
    let claude = calls
        .iter()
        .find(|(exe, args)| {
            exe == "claude"
                && args.first().is_some_and(|arg| arg == "mcp")
                && args.get(1).is_some_and(|arg| arg == "add")
        })
        .unwrap();
    assert_eq!(
        &claude.1[..8],
        [
            "mcp",
            "add",
            "--scope",
            "user",
            "--transport",
            "stdio",
            "stovo-insight-memory",
            "--"
        ]
    );
    assert!(
        claude
            .1
            .iter()
            .any(|arg| arg == "stovo-insight-memory==0.1.0")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_installs_before_mcp_registration() {
    let root = temp();
    let process = runner(&["codex"]);
    let (_, code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(code, 0);
    let calls = process.commands.borrow();
    let install = calls.iter().position(|(exe, _)| exe == "uv").unwrap();
    let register = calls
        .iter()
        .position(|(exe, args)| exe == "codex" && args.get(1).is_some_and(|x| x == "add"))
        .unwrap();
    assert!(install < register);
    assert!(calls[install].1.iter().any(|arg| arg.contains("==0.1.0")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_can_install_and_register_from_a_local_source_checkout() {
    let root = temp();
    let source = source_checkout(&root);
    let process = runner(&["codex"]);

    let (report, code) = execute(
        Action::SetupFromSource(Client::Codex, source.clone()),
        &root,
        &process,
    );

    assert_eq!(code, 0);
    assert_eq!(report["install_mode"], "local-source");
    let source = source
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let calls = process.commands.borrow();
    let install = calls
        .iter()
        .find(|(exe, args)| exe == "uv" && args.get(1).is_some_and(|x| x == "install"))
        .unwrap();
    assert!(install.1.iter().any(|arg| arg == "--editable"));
    assert!(install.1.iter().any(|arg| arg == &source));
    let registration = calls
        .iter()
        .find(|(exe, args)| exe == "codex" && args.get(1).is_some_and(|x| x == "add"))
        .unwrap();
    assert!(registration.1.iter().any(|arg| arg == "--from"));
    assert!(registration.1.iter().any(|arg| arg == &source));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_refreshes_owned_registration_when_source_mode_changes() {
    let root = temp();
    let source = source_checkout(&root);
    let canonical_source = source
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let process = runner(&["codex"]);

    let (_, registry_code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(registry_code, 0);
    let (local_report, local_code) = execute(
        Action::SetupFromSource(Client::Codex, source.clone()),
        &root,
        &process,
    );
    assert_eq!(local_code, 0, "local setup failed: {local_report}");
    assert_eq!(local_report["configured"], serde_json::json!(["codex"]));

    let calls_after_local = process.commands.borrow().clone();
    let remove = calls_after_local
        .iter()
        .position(|(exe, args)| exe == "codex" && args.get(1).is_some_and(|x| x == "remove"))
        .unwrap();
    let add = calls_after_local
        .iter()
        .rposition(|(exe, args)| exe == "codex" && args.get(1).is_some_and(|x| x == "add"))
        .unwrap();
    assert!(remove < add);
    assert!(
        calls_after_local[add]
            .1
            .iter()
            .any(|arg| arg == &canonical_source)
    );

    let (same_report, same_code) = execute(
        Action::SetupFromSource(Client::Codex, source),
        &root,
        &process,
    );
    assert_eq!(same_code, 0);
    assert_eq!(same_report["unchanged"], serde_json::json!(["codex"]));
    assert_eq!(
        process
            .commands
            .borrow()
            .iter()
            .filter(|(exe, args)| {
                exe == "codex"
                    && (args.get(1).is_some_and(|x| x == "remove")
                        || args.get(1).is_some_and(|x| x == "add"))
            })
            .count(),
        3
    );

    let (registry_report, registry_again_code) =
        execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(
        registry_again_code, 0,
        "registry setup failed: {registry_report}"
    );
    let calls = process.commands.borrow();
    let last_add = calls
        .iter()
        .rposition(|(exe, args)| exe == "codex" && args.get(1).is_some_and(|x| x == "add"))
        .unwrap();
    assert!(!calls[last_add].1.iter().any(|arg| arg == &canonical_source));
    assert_eq!(
        calls[last_add]
            .1
            .iter()
            .find(|arg| *arg == "--from")
            .unwrap(),
        "--from"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_rejects_invalid_local_source_before_running_processes() {
    let root = temp();
    let process = runner(&["codex"]);
    let (report, code) = execute(
        Action::SetupFromSource(Client::Codex, root.join("missing")),
        &root,
        &process,
    );
    assert_eq!(code, 2);
    assert!(
        report["error"]
            .as_str()
            .unwrap()
            .contains("resolve local Insight source")
    );
    assert!(process.commands.borrow().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_rejects_unrelated_source_before_running_processes() {
    let root = temp();
    let source = root.join("unrelated");
    fs::create_dir_all(&source).unwrap();
    fs::write(
        source.join("pyproject.toml"),
        r#"[project]
name = "some-other-package"
version = "1.0.0"
"#,
    )
    .unwrap();
    let process = runner(&["codex"]);
    let (report, code) = execute(
        Action::SetupFromSource(Client::Codex, source),
        &root,
        &process,
    );
    assert_eq!(code, 2);
    assert!(report["error"].as_str().unwrap().contains("must declare"));
    assert!(process.commands.borrow().is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_targets_only_installed_clients() {
    let root = temp();
    let process = runner(&["codex"]);
    let (report, code) = execute(Action::Setup(Client::All), &root, &process);
    assert_eq!(code, 0);
    assert_eq!(report["configured"], serde_json::json!(["codex"]));
    assert!(
        process
            .commands
            .borrow()
            .iter()
            .all(|(exe, _)| exe != "claude")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_is_idempotent_for_owned_server() {
    let root = temp();
    let process = runner(&["codex"]);
    execute(Action::Setup(Client::Codex), &root, &process);
    let before = process.commands.borrow().len();
    let (report, code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(code, 0);
    assert!(
        report["unchanged"]
            .as_array()
            .unwrap()
            .contains(&Value::from("codex"))
    );
    assert!(
        !process.commands.borrow()[before..]
            .iter()
            .any(|(exe, args)| exe == "codex" && args.get(1).is_some_and(|x| x == "add"))
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_treats_legacy_owned_metadata_as_registry_source() {
    let root = temp();
    let path = metadata_path(&root);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, r#"{"version":"0.1.0","clients":["codex"]}"#).unwrap();
    let process = runner(&["codex"]);
    process
        .installed_servers
        .borrow_mut()
        .insert("stovo-insight-memory".into());

    let (report, code) = execute(Action::Setup(Client::Codex), &root, &process);

    assert_eq!(code, 0, "legacy metadata setup failed: {report}");
    assert_eq!(report["unchanged"], serde_json::json!(["codex"]));
    assert!(!process.commands.borrow().iter().any(|(exe, args)| {
        exe == "codex"
            && (args.get(1).is_some_and(|arg| arg == "remove")
                || args.get(1).is_some_and(|arg| arg == "add"))
    }));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_setup_preserves_unowned_name_conflicts() {
    let root = temp();
    let process = runner(&["codex"]);
    process
        .installed_servers
        .borrow_mut()
        .insert("stovo-insight-memory".into());
    let (report, code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(code, 2);
    assert!(report["error"].as_str().unwrap().contains("already exists"));
    assert!(!metadata_path(&root).exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_status_reports_install_and_client_state() {
    let root = temp();
    let process = runner(&["codex", "claude"]);
    execute(Action::Setup(Client::Codex), &root, &process);
    let (report, code) = execute(Action::Status, &root, &process);
    assert_eq!(code, 0);
    assert_eq!(report["version"], "0.1.0");
    assert_eq!(report["clients"]["codex"]["configured"], true);
    assert_eq!(report["clients"]["claude"]["available"], true);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn insight_remove_keeps_memory_database() {
    let root = temp();
    let database = root.join("memory.sqlite3");
    fs::write(&database, b"memory remains").unwrap();
    let process = runner(&["codex"]);
    let (setup_report, setup_code) = execute(Action::Setup(Client::Codex), &root, &process);
    assert_eq!(setup_code, 0, "setup failed: {setup_report}");
    let (report, code) = execute(Action::Remove(Client::All), &root, &process);
    assert_eq!(code, 0);
    assert_eq!(report["removed"], serde_json::json!(["codex"]));
    assert!(database.is_file());
    assert!(!metadata_path(&root).exists());
    fs::remove_dir_all(root).unwrap();
}

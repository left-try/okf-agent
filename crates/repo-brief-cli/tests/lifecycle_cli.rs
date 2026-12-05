use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let temp = std::env::var_os("CARGO_TARGET_TMPDIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let path = temp.join(format!(
            "okf-lifecycle-cli-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join(".git")).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_repo-brief"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn gate_checks_committed_pr_diff_and_rejects_missing_base() {
    let scratch = Scratch::new();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .args(args)
            .current_dir(&scratch.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "user.name", "Test"]);
    fs::write(scratch.0.join("app.rs"), "fn main() {}\n").unwrap();
    git(&["add", "app.rs"]);
    git(&["commit", "-qm", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    fs::write(scratch.0.join("app.rs"), "fn main() { todo!() }\n").unwrap();
    git(&["commit", "-qam", "change"]);
    let root = scratch.0.to_str().unwrap();
    let output = run(&["gate", root, "--base", &base, "--head", "HEAD"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        report["escape_hatches"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains("todo!"))
    );
    let invalid = run(&["gate", root, "--base", "missing-ref", "--head", "HEAD"]);
    assert!(!invalid.status.success());
}

#[test]
fn gate_excludes_changes_only_on_the_base_branch() {
    let scratch = Scratch::new();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .args(args)
            .current_dir(&scratch.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    git(&["init", "-q"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "user.name", "Test"]);
    fs::write(scratch.0.join("app.rs"), "fn main() {}\n").unwrap();
    git(&["add", "app.rs"]);
    git(&["commit", "-qm", "common"]);
    git(&["checkout", "-qb", "feature"]);
    fs::write(scratch.0.join("feature.rs"), "fn feature() {}\n").unwrap();
    git(&["add", "feature.rs"]);
    git(&["commit", "-qm", "feature"]);
    let head = git(&["rev-parse", "HEAD"]);
    git(&["checkout", "-q", "--detach", "HEAD^"]);
    fs::write(scratch.0.join("app.rs"), "fn main() { todo!() }\n").unwrap();
    git(&["commit", "-qam", "base-only"]);
    let base = git(&["rev-parse", "HEAD"]);
    let output = run(&[
        "gate",
        scratch.0.to_str().unwrap(),
        "--base",
        &base,
        "--head",
        &head,
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["diff_loc"], 1);
}

#[test]
fn update_then_validate_refreshes_repository_files_and_index() {
    let scratch = Scratch::new();
    fs::write(scratch.0.join("Cargo.toml"), "[package]\nname='sample'\n").unwrap();
    fs::write(scratch.0.join("main.rs"), "fn main() {}\n").unwrap();
    let root = scratch.0.to_str().unwrap();
    let update = run(&["update", root, "--changed-files", "main.rs"]);
    assert!(
        update.status.success(),
        "status: {}; stdout: {}; stderr: {}",
        update.status,
        String::from_utf8_lossy(&update.stdout),
        String::from_utf8_lossy(&update.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&update.stdout).unwrap();
    assert_eq!(result["changed_files"][0], "main.rs");
    assert_eq!(result["facts"]["languages"][0], "Rust");
    assert!(scratch.0.join(".brief-map/changes/current.md").is_file());
    assert!(scratch.0.join(".brief-map/lobby.md").is_file());
    let current = scratch.0.join(".brief-map/changes/current.md");
    let first = fs::read_to_string(&current).unwrap();
    fs::write(&current, format!("{first}\nCurated note.\n")).unwrap();
    assert!(
        run(&["update", root, "--changed-files", "other.rs"])
            .status
            .success()
    );
    assert_eq!(
        fs::read_to_string(&current).unwrap(),
        format!("{first}\nCurated note.\n")
    );
    assert!(
        scratch
            .0
            .join(".brief-map-index/knowledge.sqlite3")
            .is_file()
    );
    let validate = run(&["validate", root]);
    assert!(
        validate.status.success(),
        "{}",
        String::from_utf8_lossy(&validate.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&validate.stdout).unwrap();
    assert!(result["ok"].as_bool().unwrap());
}

#[test]
fn init_builds_knowledge_index_docs_and_optional_profiles() {
    let scratch = Scratch::new();
    fs::write(scratch.0.join("src.rs"), "fn sample() {}\n").unwrap();
    let root = scratch.0.to_str().unwrap();
    let output = run(&["init", root, "--profiles", "sdd,tdd"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        result["root"],
        scratch.0.canonicalize().unwrap().to_string_lossy().as_ref()
    );
    assert!(result["index"]["files"].as_u64().unwrap() > 0);
    assert!(result["docs"]["pages"].as_u64().unwrap() > 2);
    assert!(result["artifacts"].is_array());
    assert!(scratch.0.join(".brief-map/workflows/config.json").is_file());
    assert!(scratch.0.join(".brief-map/lobby.md").is_file());
    assert!(
        scratch
            .0
            .join(".brief-map-index/site/manifest.json")
            .is_file()
    );
    assert!(
        fs::read_to_string(scratch.0.join(".gitignore"))
            .unwrap()
            .contains(".brief-map-index/")
    );
}

#[test]
fn install_and_record_decision_return_machine_readable_paths() {
    let scratch = Scratch::new();
    let skills = scratch.0.join("skills");
    let install = run(&["install", "--skills-dir", skills.to_str().unwrap()]);
    assert!(install.status.success());
    let report: serde_json::Value = serde_json::from_slice(&install.stdout).unwrap();
    let skill = PathBuf::from(report["skill"].as_str().unwrap());
    assert!(skill.join("SKILL.md").is_file());
    let decision = run(&[
        "record-decision",
        scratch.0.to_str().unwrap(),
        "--title",
        "Use Rust",
        "--rationale",
        "Native implementation",
    ]);
    assert!(decision.status.success());
    let report: serde_json::Value = serde_json::from_slice(&decision.stdout).unwrap();
    let path = report["path"].as_str().unwrap();
    assert!(scratch.0.join(path).is_file());
    assert!(
        fs::read_to_string(scratch.0.join(path))
            .unwrap()
            .contains("Native implementation")
    );
    let decision_alias = run(&[
        "record-decision",
        scratch.0.to_str().unwrap(),
        "--title",
        "Use Slint",
        "--summary",
        "Declarative native UI",
    ]);
    assert!(decision_alias.status.success());
    let report_alias: serde_json::Value = serde_json::from_slice(&decision_alias.stdout).unwrap();
    let path_alias = report_alias["path"].as_str().unwrap();
    assert!(scratch.0.join(path_alias).is_file());
    assert!(
        fs::read_to_string(scratch.0.join(path_alias))
            .unwrap()
            .contains("Declarative native UI")
    );
}

#[test]
fn validate_warns_when_generated_facts_are_stale() {
    let scratch = Scratch::new();
    let root = scratch.0.to_str().unwrap();
    assert!(run(&["update", root]).status.success());
    fs::write(scratch.0.join("pubspec.yaml"), "name: app\n").unwrap();
    fs::write(scratch.0.join("main.dart"), "void main() {}\n").unwrap();
    assert!(run(&["index", root]).status.success());
    let output = run(&["validate", root]);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        report["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().contains("facts")),
        "{report}"
    );
    assert!(run(&["update", root]).status.success());
    let output = run(&["validate", root]);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        !report["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().contains("facts")),
        "{report}"
    );
}

#[test]
fn gate_checks_diff_and_boundary_rules() {
    let scratch = Scratch::new();
    let root = scratch.0.to_str().unwrap();
    assert!(run(&["init", root]).status.success());

    // Configure boundary rule: domain cannot import adapter
    let boundaries = r#"rules:
  - from: "domain"
    disallow: ["adapter"]
"#;
    fs::write(scratch.0.join(".brief-map/boundaries.yaml"), boundaries).unwrap();

    // Create violating edge: domain imports adapter
    fs::create_dir_all(scratch.0.join("domain")).unwrap();
    fs::write(
        scratch.0.join("domain/mod.rs"),
        "use adapter::db;\nfn core() {}\n",
    )
    .unwrap();
    assert!(run(&["index", root]).status.success());

    let gate_res = run(&["gate", root]);
    assert_eq!(gate_res.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&gate_res.stdout).unwrap();
    assert!(!report["ok"].as_bool().unwrap());
    assert!(
        report["boundary_violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains("domain/mod.rs"))
    );

    // Validate also picks up the boundary violation
    let val_res = run(&["validate", root]);
    assert_eq!(val_res.status.code(), Some(1));
    let val_report: serde_json::Value = serde_json::from_slice(&val_res.stdout).unwrap();
    assert!(!val_report["ok"].as_bool().unwrap());
    assert!(
        val_report["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e.as_str().unwrap().contains("Boundary violation"))
    );
}

#[test]
fn distill_extracts_routes_models_and_writes_artifacts() {
    let scratch = Scratch::new();
    let root = scratch.0.to_str().unwrap();
    assert!(run(&["init", root]).status.success());

    fs::create_dir_all(scratch.0.join("src")).unwrap();
    fs::write(
        scratch.0.join("src/main.rs"),
        r#"
pub struct UserProfile {
    pub id: String,
    pub email: String,
}

fn routes() {
    let app = router.route("/api/users", get(get_users));
}
"#,
    )
    .unwrap();

    assert!(run(&["index", root]).status.success());

    let distill_res = run(&["distill", root]);
    assert!(distill_res.status.success());
    let report: serde_json::Value = serde_json::from_slice(&distill_res.stdout).unwrap();
    assert!(report["ok"].as_bool().unwrap());
    assert!(report["endpoints"].as_u64().unwrap() >= 1);
    assert!(report["models"].as_u64().unwrap() >= 1);

    assert!(
        scratch
            .0
            .join(".brief-map/domains/api-inventory.md")
            .is_file()
    );
    assert!(
        scratch
            .0
            .join(".brief-map/domains/data-models.md")
            .is_file()
    );
    assert!(
        scratch
            .0
            .join(".brief-map/generated/topology.json")
            .is_file()
    );

    let context_res = run(&["context", root]);
    assert!(context_res.status.success());
    let capsule: serde_json::Value = serde_json::from_slice(&context_res.stdout).unwrap();
    assert!(
        capsule["summary_markdown"]
            .as_str()
            .unwrap()
            .contains("Repository Context Capsule")
    );
}

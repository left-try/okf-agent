use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use repo_brief_application::{
    lifecycle::{self, GitPort, InstallReport, LifecycleFs, ValidationReport},
    repository_index::{
        DetectedFacts, IndexReport, IndexStore, IndexedContent, SearchHit, SourceCatalog,
        SourceDocument,
    },
};
use repo_brief_domain::diagnostics::{Diagnostic, ErrorKind};

#[derive(Default)]
struct Fs {
    writes: Mutex<Vec<(String, String)>>,
    fail_lobby_write: bool,
}
impl LifecycleFs for Fs {
    fn initialize_files(&self, _: &Path, _: &[String]) -> Result<Vec<String>, Diagnostic> {
        Ok(vec![".brief-map/manifest.yaml".into()])
    }
    fn replace_generated(&self, _: &Path, path: &str, body: &str) -> Result<(), Diagnostic> {
        self.writes.lock().unwrap().push((path.into(), body.into()));
        Ok(())
    }
    fn write_lobby(&self, _: &Path, markdown: &str) -> Result<(), Diagnostic> {
        if self.fail_lobby_write {
            return Err(Diagnostic::new(ErrorKind::Io, "lobby write failed"));
        }
        self.writes
            .lock()
            .unwrap()
            .push((".brief-map/lobby.md".into(), markdown.into()));
        Ok(())
    }
    fn install_adapters(
        &self,
        _: &Path,
        _: Option<&Path>,
        _: bool,
        _: bool,
    ) -> Result<InstallReport, Diagnostic> {
        Ok(InstallReport {
            installed: vec!["AGENTS.md".into()],
            conflicts: vec![],
        })
    }
    fn validate_files(&self, _: &Path) -> Result<ValidationReport, Diagnostic> {
        Ok(ValidationReport {
            ok: true,
            ..Default::default()
        })
    }
    fn record_decision(
        &self,
        _: &Path,
        _: &str,
        _: &str,
        _: &[String],
    ) -> Result<String, Diagnostic> {
        Ok(".brief-map/decisions/example.md".into())
    }
    fn install_codex_skill(&self, _: Option<&Path>) -> Result<String, Diagnostic> {
        Ok("skills/repo-brief".into())
    }
}
struct Git;
impl GitPort for Git {
    fn changed_files(&self, _: &Path) -> Vec<String> {
        vec!["src/main.rs".into()]
    }
    fn git_dir(&self, _: &Path) -> Option<PathBuf> {
        None
    }
}
struct Catalog;
impl SourceCatalog for Catalog {
    fn detect(&self, _: &Path) -> Result<DetectedFacts, Diagnostic> {
        Ok(DetectedFacts {
            languages: vec!["Rust".into()],
            manifests: vec!["Cargo.toml".into()],
            framework_hints: vec![],
        })
    }
    fn discover(&self, _: &Path) -> Result<Vec<SourceDocument>, Diagnostic> {
        Ok(vec![SourceDocument {
            path: "src/main.rs".into(),
            content: "fn main() {}".into(),
        }])
    }
}
struct Store;
impl IndexStore for Store {
    fn rebuild(&self, _: &Path, docs: &[SourceDocument]) -> Result<IndexReport, Diagnostic> {
        Ok(IndexReport {
            files: docs.len(),
            symbols: 1,
        })
    }
    fn search(&self, _: &Path, _: &str, _: usize) -> Result<Vec<SearchHit>, Diagnostic> {
        Ok(vec![])
    }
    fn indexed_content(&self, _: &Path) -> Result<IndexedContent, Diagnostic> {
        Ok(IndexedContent {
            documents: vec![],
            symbols: vec![],
            edges: vec![],
        })
    }
}

#[test]
fn initialize_and_update_refresh_generated_facts_and_index_through_ports() {
    let fs = Fs::default();
    let root = Path::new(".");
    let initialized = lifecycle::initialize(root, &[], &fs, &Git, &Catalog, &Store).unwrap();
    assert_eq!(initialized.created, vec![".brief-map/manifest.yaml"]);
    assert_eq!(initialized.index.files, 1);
    assert_eq!(initialized.adapter_conflicts, Vec::<String>::new());
    let update = lifecycle::update(
        root,
        Some(&["README.md".into()]),
        &fs,
        &Git,
        &Catalog,
        &Store,
    )
    .unwrap();
    assert_eq!(update.changed_files, vec!["README.md"]);
    assert_eq!(update.facts.languages, vec!["Rust"]);
    assert_eq!(update.index.files, 1);
    assert_eq!(
        fs.writes
            .lock()
            .unwrap()
            .iter()
            .filter(|(path, body)| path == ".brief-map/lobby.md" && body.contains("Lobby"))
            .count(),
        2
    );
    assert!(
        fs.writes
            .lock()
            .unwrap()
            .iter()
            .any(|(path, body)| path == ".brief-map/changes/current.md"
                && body.contains("repo-brief update")
                && !body.contains("README.md"))
    );
}

#[test]
fn write_lobby_from_index_propagates_write_failure() {
    let fs = Fs {
        fail_lobby_write: true,
        ..Default::default()
    };

    let error = lifecycle::write_lobby_from_index(Path::new("."), &fs, &Store).unwrap_err();

    assert_eq!(error, Diagnostic::new(ErrorKind::Io, "lobby write failed"));
}

#[test]
fn validate_auto_records_lesson_on_errors() {
    struct FailFs;
    impl LifecycleFs for FailFs {
        fn initialize_files(&self, _: &Path, _: &[String]) -> Result<Vec<String>, Diagnostic> {
            unreachable!()
        }
        fn replace_generated(&self, _: &Path, _: &str, _: &str) -> Result<(), Diagnostic> {
            unreachable!()
        }
        fn write_lobby(&self, _: &Path, _: &str) -> Result<(), Diagnostic> {
            unreachable!()
        }
        fn install_adapters(
            &self,
            _: &Path,
            _: Option<&Path>,
            _: bool,
            _: bool,
        ) -> Result<InstallReport, Diagnostic> {
            unreachable!()
        }
        fn validate_files(&self, _: &Path) -> Result<ValidationReport, Diagnostic> {
            Ok(ValidationReport {
                ok: false,
                errors: vec!["Missing required knowledge file: .brief-map/manifest.yaml".into()],
                ..Default::default()
            })
        }
        fn record_decision(
            &self,
            _: &Path,
            _: &str,
            _: &str,
            _: &[String],
        ) -> Result<String, Diagnostic> {
            unreachable!()
        }
        fn install_codex_skill(&self, _: Option<&Path>) -> Result<String, Diagnostic> {
            unreachable!()
        }
    }
    struct MissingStore;
    impl IndexStore for MissingStore {
        fn rebuild(&self, _: &Path, _: &[SourceDocument]) -> Result<IndexReport, Diagnostic> {
            unreachable!()
        }
        fn search(&self, _: &Path, _: &str, _: usize) -> Result<Vec<SearchHit>, Diagnostic> {
            unreachable!()
        }
        fn indexed_content(&self, _: &Path) -> Result<IndexedContent, Diagnostic> {
            Err(Diagnostic::new(ErrorKind::NotFound, "no index"))
        }
    }

    let root = std::env::temp_dir().join(format!(
        "repo-brief-validate-auto-lesson-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();

    let report = lifecycle::validate(&root, &FailFs, &Catalog, &MissingStore).unwrap();
    assert!(!report.ok);
    let lesson = report.auto_lesson.expect("auto lesson path");
    assert!(lesson.contains("auto-validate-"));
    assert!(root.join(&lesson).is_file());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn validate_keeps_missing_index_as_a_warning() {
    struct MissingStore;
    impl IndexStore for MissingStore {
        fn rebuild(&self, _: &Path, _: &[SourceDocument]) -> Result<IndexReport, Diagnostic> {
            unreachable!()
        }
        fn search(&self, _: &Path, _: &str, _: usize) -> Result<Vec<SearchHit>, Diagnostic> {
            unreachable!()
        }
        fn indexed_content(&self, _: &Path) -> Result<IndexedContent, Diagnostic> {
            Err(Diagnostic::new(ErrorKind::NotFound, "no index"))
        }
    }
    let report =
        lifecycle::validate(Path::new("."), &Fs::default(), &Catalog, &MissingStore).unwrap();
    assert!(report.ok);
    assert!(
        report
            .warnings
            .iter()
            .any(|warning| warning.contains("Index is absent"))
    );
}

#[test]
fn update_excludes_current_md_and_generated_docs_from_changed_files() {
    let fs = Fs::default();
    let root =
        std::env::temp_dir().join(format!("okf-test-lifecycle-exclude-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/reference")).unwrap();
    std::fs::write(
        root.join("docs/reference/manifest.json"),
        r#"{"schema_version":1,"sources":{},"outputs":{}}"#,
    )
    .unwrap();

    let input_changes = vec![
        "src/lib.rs".to_string(),
        ".brief-map/changes/current.md".to_string(),
        "docs/reference/code-map.md".to_string(),
        "docs/reference/manifest.json".to_string(),
        "docs/reference/source/.brief-map/changes/current.md".to_string(),
    ];

    let update =
        lifecycle::update(&root, Some(&input_changes), &fs, &Git, &Catalog, &Store).unwrap();

    assert_eq!(update.changed_files, vec!["src/lib.rs"]);
    assert!(
        fs.writes
            .lock()
            .unwrap()
            .iter()
            .any(|(path, body)| path == ".brief-map/changes/current.md"
                && !body.contains("src/lib.rs")
                && !body.contains("docs/reference"))
    );

    let _ = std::fs::remove_dir_all(&root);
}

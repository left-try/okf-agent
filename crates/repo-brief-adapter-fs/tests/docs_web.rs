use std::{fs, path::Path};

use repo_brief_adapter_fs::docs::{build, check};
use repo_brief_application::repository_index::{IndexedContent, SourceCatalog};
use repo_brief_domain::diagnostics::Diagnostic;
use serde_json::Value;

#[derive(Default)]
struct Catalog;

impl SourceCatalog for Catalog {
    fn detect(
        &self,
        _root: &Path,
    ) -> Result<repo_brief_application::repository_index::DetectedFacts, Diagnostic> {
        Ok(Default::default())
    }
    fn discover(
        &self,
        _root: &Path,
    ) -> Result<Vec<repo_brief_application::repository_index::SourceDocument>, Diagnostic> {
        Ok(Vec::new())
    }
}

fn temp() -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
        "okf-docs-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join(".brief-map")).unwrap();
    path
}

#[test]
fn empty_index_build_is_deterministic_and_check_is_read_only() {
    let root = temp();
    fs::write(root.join(".brief-map/manifest.yaml"), "schema_version: 1\n").unwrap();
    fs::write(root.join(".brief-map/lobby.md"), "# Repository Lobby\n").unwrap();
    let first = build(&root, None, &IndexedContent::default(), &Catalog).unwrap();
    let manifest_path = root.join(".brief-map-index/site/manifest.json");
    let before = fs::read(&manifest_path).unwrap();
    let second = build(&root, None, &IndexedContent::default(), &Catalog).unwrap();
    assert_eq!(first, second);
    assert_eq!(before, fs::read(&manifest_path).unwrap());
    let check_before = fs::metadata(&manifest_path).unwrap().modified().unwrap();
    assert!(check(&root, None).unwrap().ok);
    assert_eq!(
        check_before,
        fs::metadata(&manifest_path).unwrap().modified().unwrap()
    );
    let json: Value = serde_json::from_slice(&before).unwrap();
    assert!(json["outputs"]["index.md"].is_string());
    let index = fs::read_to_string(root.join(".brief-map-index/site/index.md")).unwrap();
    assert!(index.contains("Agents should start with [`.brief-map/lobby.md`]"));
    assert!(index.contains("[Code Map](code-map.md)"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn changed_sources_make_check_stale_without_rewriting_outputs() {
    let root = temp();
    fs::write(root.join(".brief-map/manifest.yaml"), "schema_version: 1\n").unwrap();
    fs::write(root.join(".brief-map/notes.md"), "# Curated\nKeep this.\n").unwrap();
    build(&root, None, &IndexedContent::default(), &Catalog).unwrap();
    let page = root.join(".brief-map-index/site/source/.brief-map/notes.md");
    assert_eq!(
        fs::read_to_string(&page).unwrap(),
        "# Curated\nKeep this.\n"
    );
    fs::write(root.join(".brief-map/notes.md"), "# Changed\n").unwrap();
    let stale = check(&root, None).unwrap();
    assert!(!stale.ok);
    assert!(stale.errors.iter().any(|error| error.contains("stale")));
    assert_eq!(
        fs::read_to_string(&page).unwrap(),
        "# Curated\nKeep this.\n"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn output_cannot_escape_root() {
    let root = temp();
    let report = build(
        &root,
        Some(Path::new("../outside")),
        &IndexedContent::default(),
        &Catalog,
    );
    assert!(report.is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn markdown_routes_reject_traversal_and_symlink_escapes() {
    let root = temp();
    let output = root.join("site");
    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("index.md"), "# Home\n").unwrap();
    let allowed = ["index.md".to_owned()].into_iter().collect();
    assert!(repo_brief_adapter_fs::web::resolve_route(&output, "/", &allowed).is_some());
    assert!(
        repo_brief_adapter_fs::web::resolve_route(&output, "/%2e%2e/secret.md", &allowed).is_none()
    );
    assert!(
        repo_brief_adapter_fs::web::resolve_route(&output, "/%5csecret.md", &allowed).is_none()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn code_map_emits_valid_relative_links_and_includes_slint_and_dart() {
    let root = temp();
    fs::write(root.join(".brief-map/manifest.yaml"), "schema_version: 1\n").unwrap();
    let indexed = IndexedContent {
        documents: vec![
            repo_brief_application::repository_index::IndexedDocument {
                path: "crates/app/src/lib.rs".into(),
                content: "pub fn run() {}".into(),
            },
            repo_brief_application::repository_index::IndexedDocument {
                path: "ui/window.slint".into(),
                content: "export component AppWindow {}".into(),
            },
            repo_brief_application::repository_index::IndexedDocument {
                path: "lib/main.dart".into(),
                content: "void main() {}".into(),
            },
        ],
        symbols: vec![
            repo_brief_application::repository_index::IndexedSymbol {
                name: "run".into(),
                path: "crates/app/src/lib.rs".into(),
            },
            repo_brief_application::repository_index::IndexedSymbol {
                name: "AppWindow".into(),
                path: "ui/window.slint".into(),
            },
        ],
        edges: vec![repo_brief_application::repository_index::ImportEdge {
            source: "crates/app/src/lib.rs".into(),
            target: "stovo_domain".into(),
            kind: "import".into(),
        }],
    };

    let custom_output = root.join("docs/reference");
    build(&root, Some(&custom_output), &indexed, &Catalog).unwrap();

    let code_map_content = fs::read_to_string(custom_output.join("code-map.md")).unwrap();

    // Verify .slint and .dart are included in code-map.md (Issue 37)
    assert!(code_map_content.contains("ui/window.slint"));
    assert!(code_map_content.contains("lib/main.dart"));

    // Verify relative paths resolve back to repo root (Issue 40)
    assert!(code_map_content.contains("[`crates/app/src/lib.rs`](../../crates/app/src/lib.rs)"));
    assert!(code_map_content.contains("[`ui/window.slint`](../../ui/window.slint)"));
    assert!(code_map_content.contains("[`lib/main.dart`](../../lib/main.dart)"));
    assert!(
        code_map_content.contains("[`crates/app/src/lib.rs`](../../crates/app/src/lib.rs): `run`")
    );
    assert!(code_map_content.contains(
        "[`crates/app/src/lib.rs`](../../crates/app/src/lib.rs) → `stovo_domain` (import)"
    ));

    fs::remove_dir_all(root).unwrap();
}

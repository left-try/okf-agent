use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use okf_adapter_sqlite::repository::SqliteIndexStore;
use okf_application::repository_index::{IndexStore, SourceDocument};

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "okf-sqlite-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn rebuild_preserves_schema_and_searches_documents_symbols_and_import_edges() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    let docs = [
        SourceDocument {
            path: "src/a.py".into(),
            content:
                "from app.core import run\ndef searchable_symbol():\n    return 'needle phrase'\n"
                    .into(),
        },
        SourceDocument {
            path: "src/b.rs".into(),
            content: "use crate::module;\nstruct RustThing;\n".into(),
        },
    ];
    let report = store.rebuild(&scratch.0, &docs).unwrap();
    assert_eq!(report.files, 2);
    assert_eq!(report.symbols, 2);
    let indexed = store.indexed_content(&scratch.0).unwrap();
    assert_eq!(indexed.documents.len(), 2);
    assert!(
        indexed
            .symbols
            .iter()
            .any(|symbol| symbol.name == "searchable_symbol")
    );
    assert!(indexed.edges.iter().any(|edge| edge.target == "app.core"));
    assert_eq!(
        store.search(&scratch.0, "needle", 8).unwrap()[0].path,
        "src/a.py"
    );
    assert!(
        store
            .search(&scratch.0, "searchable_symbol", 8)
            .unwrap()
            .iter()
            .any(|hit| hit.excerpt == "symbol: searchable_symbol")
    );
}

#[test]
fn rebuilding_a_smaller_index_reclaims_unused_database_pages() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    let docs: Vec<_> = (0..24)
        .map(|i| SourceDocument {
            path: format!("cache/{i}.rs"),
            content: format!("struct Cache{i};\n{}", "indexable content ".repeat(25_000)),
        })
        .collect();
    store.rebuild(&scratch.0, &docs).unwrap();
    let path = scratch.0.join(".okf-index/knowledge.sqlite3");
    let before = fs::metadata(&path).unwrap().len();
    store
        .rebuild(
            &scratch.0,
            &[SourceDocument {
                path: "src/main.rs".into(),
                content: "struct Kept;".into(),
            }],
        )
        .unwrap();
    let after = fs::metadata(&path).unwrap().len();
    assert!(after < before / 4, "before: {before}, after: {after}");
    assert!(!store.search(&scratch.0, "Kept", 5).unwrap().is_empty());
}

#[test]
fn failed_rebuild_rolls_back_and_keeps_the_previous_index() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    store
        .rebuild(
            &scratch.0,
            &[SourceDocument {
                path: "old.py".into(),
                content: "old content".into(),
            }],
        )
        .unwrap();
    let failed = store.rebuild(
        &scratch.0,
        &[
            SourceDocument {
                path: "duplicate.py".into(),
                content: "first".into(),
            },
            SourceDocument {
                path: "duplicate.py".into(),
                content: "second".into(),
            },
        ],
    );
    assert!(failed.is_err());
    assert_eq!(
        store.indexed_content(&scratch.0).unwrap().documents[0].path,
        "old.py"
    );
}

#[test]
fn malformed_fts_query_falls_back_to_like_search() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    store
        .rebuild(
            &scratch.0,
            &[SourceDocument {
                path: "a.md".into(),
                content: "text with bracket [ marker".into(),
            }],
        )
        .unwrap();
    assert_eq!(store.search(&scratch.0, "[", 8).unwrap()[0].path, "a.md");
}

#[test]
fn search_ranks_stronger_full_text_matches_before_path_order() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    store
        .rebuild(
            &scratch.0,
            &[
                SourceDocument {
                    path: "a-generic.md".into(),
                    content: "alpha beta are mentioned once".into(),
                },
                SourceDocument {
                    path: "z-relevant.md".into(),
                    content: "alpha beta implementation alpha beta behavior alpha beta tests"
                        .into(),
                },
            ],
        )
        .unwrap();

    let results = store.search(&scratch.0, "alpha beta", 8).unwrap();

    assert_eq!(results[0].path, "z-relevant.md");
}

#[test]
fn repository_search_ranks_relevant_documents_before_applying_limit() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    store
        .rebuild(
            &scratch.0,
            &[
                SourceDocument {
                    path: "a-noisy.rs".into(),
                    content: "backup restore backup restore unrelated filler".into(),
                },
                SourceDocument {
                    path: "z-relevant.rs".into(),
                    content: "backup restore backup restore backup restore backup restore".into(),
                },
            ],
        )
        .unwrap();

    let hits = store.search(&scratch.0, "backup restore", 1).unwrap();
    assert_eq!(hits[0].path, "z-relevant.rs");
}

#[test]
fn rebuild_rejects_an_index_directory_symlink_that_escapes_the_repository() {
    let scratch = Scratch::new();
    let outside = Scratch::new();
    let link = scratch.0.join(".okf-index");
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&outside.0, &link);
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside.0, &link);
    #[cfg(not(any(windows, unix)))]
    let linked: std::io::Result<()> = Err(std::io::Error::other("directory symlinks unsupported"));
    if linked.is_err() {
        eprintln!("skipping symlink escape assertion because symlink creation is unavailable");
        return;
    }

    let error = SqliteIndexStore
        .rebuild(
            &scratch.0,
            &[SourceDocument {
                path: "source.rs".into(),
                content: "fn safe() {}".into(),
            }],
        )
        .unwrap_err();

    assert!(error.to_string().contains("outside the repository root"));
    assert!(!outside.0.join("knowledge.sqlite3").exists());
}

#[test]
fn rebuild_indexes_go_rust_and_ts_symbols_and_imports() {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    let docs = [
        SourceDocument {
            path: "server.go".into(),
            content: "package main\nimport (\n\t\"fmt\"\n\t\"net/http\"\n)\nimport \"os\"\nfunc (s *Server) HandleReq() {}\nfunc FreeFunc() {}\n".into(),
        },
        SourceDocument {
            path: "lib.rs".into(),
            content: "use crate::model;\nuse serde::Deserialize;\nenum Color { Red }\ntrait Worker {}\nimpl Worker for Service {}\nfn compute() {}\n".into(),
        },
        SourceDocument {
            path: "client.ts".into(),
            content: "import { api } from './api';\nexport { helper } from './helper';\nexport function run() {}\n".into(),
        },
    ];

    let report = store.rebuild(&scratch.0, &docs).unwrap();
    assert_eq!(report.files, 3);

    let indexed = store.indexed_content(&scratch.0).unwrap();
    let symbol_names: Vec<_> = indexed.symbols.iter().map(|s| s.name.as_str()).collect();
    assert!(
        symbol_names.contains(&"HandleReq"),
        "symbols: {symbol_names:?}"
    );
    assert!(
        symbol_names.contains(&"FreeFunc"),
        "symbols: {symbol_names:?}"
    );
    assert!(symbol_names.contains(&"Color"), "symbols: {symbol_names:?}");
    assert!(
        symbol_names.contains(&"Worker"),
        "symbols: {symbol_names:?}"
    );
    assert!(
        symbol_names.contains(&"Service"),
        "symbols: {symbol_names:?}"
    );
    assert!(
        symbol_names.contains(&"compute"),
        "symbols: {symbol_names:?}"
    );
    assert!(symbol_names.contains(&"run"), "symbols: {symbol_names:?}");

    let edge_targets: Vec<_> = indexed.edges.iter().map(|e| e.target.as_str()).collect();
    assert!(edge_targets.contains(&"fmt"), "edges: {edge_targets:?}");
    assert!(
        edge_targets.contains(&"net/http"),
        "edges: {edge_targets:?}"
    );
    assert!(edge_targets.contains(&"os"), "edges: {edge_targets:?}");
    assert!(
        edge_targets.contains(&"crate::model"),
        "edges: {edge_targets:?}"
    );
    assert!(
        edge_targets.contains(&"serde::Deserialize"),
        "edges: {edge_targets:?}"
    );
    assert!(edge_targets.contains(&"./api"), "edges: {edge_targets:?}");
    assert!(
        edge_targets.contains(&"./helper"),
        "edges: {edge_targets:?}"
    );
}

#[test]
fn index_extracts_rust_declarations_and_slint_without_false_positives_from_comments_strings_or_manifests()
 {
    let scratch = Scratch::new();
    let store = SqliteIndexStore;
    let docs = vec![
        SourceDocument {
            path: "crates/stovo-desktop-app/src/app/reducer.rs".into(),
            content: "/// Pure state transition function delegating to `stovo_application::reduce`.\npub fn reduce(state: &mut State, event: AppEvent) -> bool {\n    false\n}\n".into(),
        },
        SourceDocument {
            path: "crates/stovo-application/src/lib.rs".into(),
            content: "use stovo_domain::Model;\npub fn run() {\n    let _ = reduce(&mut state, AppEvent::UpdateComposerDraft(\"Hello from Slint native!\".to_string()));\n}\n".into(),
        },
        SourceDocument {
            path: "crates/stovo-application/src/onboarding.rs".into(),
            content: "/// Builds a `ServerProfile` from a validated normalized URL and optional family/space name.\npub struct ServerProfile;\n".into(),
        },
        SourceDocument {
            path: "crates/stovo-shared-utils/Cargo.toml".into(),
            content: "[package]\ndescription = \"Reusable pure-Rust utilities ported 1:1 from stovo-messenger/frontend/src\"\n".into(),
        },
        SourceDocument {
            path: "crates/stovo-shared-utils/src/lib.rs".into(),
            content: "//! Smaller models MUST import these functions rather than re-implementing them per screen.\npub mod utils;\npub enum Route { Home }\npub trait Handler {}\n".into(),
        },
        SourceDocument {
            path: "ui/app.slint".into(),
            content: "import { Button } from \"std-widgets.slint\";\nexport component MainWindow {}\nexport global AppTheme {}\nexport struct User {}\n".into(),
        },
    ];

    store.rebuild(&scratch.0, &docs).unwrap();
    let indexed = store.indexed_content(&scratch.0).unwrap();

    let symbol_names: Vec<&str> = indexed.symbols.iter().map(|s| s.name.as_str()).collect();
    let edge_targets: Vec<&str> = indexed.edges.iter().map(|e| e.target.as_str()).collect();

    // Verify absence of false-positive symbols and import edges (Issue 35)
    assert!(
        !symbol_names.contains(&"delegating"),
        "comments must not generate symbols"
    );
    assert!(
        !edge_targets.contains(&"Slint"),
        "strings must not generate import edges"
    );
    assert!(
        !edge_targets.contains(&"a"),
        "doc comments must not generate import edges"
    );
    assert!(
        !edge_targets.contains(&"stovo"),
        "manifest prose must not generate import edges"
    );
    assert!(
        !edge_targets.contains(&"these"),
        "doc comments must not generate import edges"
    );

    // Verify Rust fn, enum, trait, mod symbols and use/mod edges (Issue 36)
    assert!(
        symbol_names.contains(&"reduce"),
        "Rust fn symbol must be indexed"
    );
    assert!(
        symbol_names.contains(&"Route"),
        "Rust enum symbol must be indexed"
    );
    assert!(
        symbol_names.contains(&"Handler"),
        "Rust trait symbol must be indexed"
    );
    assert!(
        symbol_names.contains(&"utils"),
        "Rust mod symbol must be indexed"
    );
    assert!(
        symbol_names.contains(&"ServerProfile"),
        "Rust struct symbol must be indexed"
    );
    assert!(
        edge_targets.contains(&"stovo_domain::Model"),
        "Rust use edge must be indexed"
    );
    assert!(
        edge_targets.contains(&"utils"),
        "Rust mod edge must be indexed"
    );

    // Verify Slint symbols and imports (Issue 37)
    assert!(
        symbol_names.contains(&"MainWindow"),
        "Slint component must be indexed"
    );
    assert!(
        symbol_names.contains(&"AppTheme"),
        "Slint global must be indexed"
    );
    assert!(
        symbol_names.contains(&"User"),
        "Slint struct must be indexed"
    );
    assert!(
        edge_targets.contains(&"std-widgets.slint"),
        "Slint import edge must be indexed"
    );
}

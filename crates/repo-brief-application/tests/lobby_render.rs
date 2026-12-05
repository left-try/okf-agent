use repo_brief_application::lobby::{
    LessonBuckets, LobbyOptions, is_noise_path, render, render_with_lesson_buckets,
    render_with_lessons, render_with_options,
};
use repo_brief_application::repository_index::{
    ImportEdge, IndexedContent, IndexedDocument, IndexedSymbol,
};

#[test]
fn noise_paths_detected() {
    assert!(is_noise_path("tests/test_basic.py"));
    assert!(is_noise_path(
        ".worktrees/okf-lean-review/crates/repo-brief-cli/src/main.rs"
    ));
    assert!(is_noise_path("examples/tutorial/flaskr/__init__.py"));
    assert!(!is_noise_path("src/flask/sessions.py"));
    assert!(!is_noise_path("crates/repo-brief-cli/src/main.rs"));
}

#[test]
fn lobby_includes_entrypoint_hub_and_topic_within_45_lines() {
    let indexed = IndexedContent {
        documents: vec![
            IndexedDocument {
                path: "src/flask/app.py".into(),
                content: String::new(),
            },
            IndexedDocument {
                path: "src/flask/sessions.py".into(),
                content: String::new(),
            },
            IndexedDocument {
                path: "tests/test_basic.py".into(),
                content: String::new(),
            },
        ],
        symbols: vec![
            IndexedSymbol {
                name: "main".into(),
                path: "src/flask/cli.py".into(),
            },
            IndexedSymbol {
                name: "create_app".into(),
                path: "examples/tutorial/flaskr/__init__.py".into(),
            },
            IndexedSymbol {
                name: "helper".into(),
                path: "tests/test_basic.py".into(),
            },
        ],
        edges: vec![
            ImportEdge {
                source: "src/flask/app.py".into(),
                target: "src/flask/sessions.py".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "src/flask/cli.py".into(),
                target: "src/flask/app.py".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "src/flask/sessions.py".into(),
                target: "src/flask/config.py".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "tests/test_basic.py".into(),
                target: "src/flask/app.py".into(),
                kind: "import".into(),
            },
        ],
    };
    let text = render(&indexed);
    let lines = text.lines().count();
    assert!(lines <= 45, "lines={lines}\n{text}");
    assert!(text.contains("src/flask/cli.py"), "{text}");
    assert!(text.contains("src/flask/app.py"), "{text}");
    assert!(text.contains("sessions/cookies"), "{text}");
    assert!(text.contains("src/flask/sessions.py"), "{text}");
    assert!(text.contains("hub "), "{text}");
    assert!(!text.contains("examples/tutorial"), "{text}");
    assert!(!text.contains("tests/test_basic"), "{text}");
    assert!(text.contains("How to search next"), "{text}");
}

#[test]
fn lobby_includes_lessons_section_when_provided() {
    let text = render_with_lessons(
        &IndexedContent::default(),
        &["- Example lesson → `.brief-map/decisions/example.md`".into()],
    );
    assert!(text.contains("## Decisions (read if relevant)"), "{text}");
    assert!(text.contains("Example lesson"), "{text}");
    assert!(text.contains("Skim Decisions / Recent failures"), "{text}");
    assert!(text.lines().count() <= 45, "{text}");
}

#[test]
fn lobby_splits_decisions_and_auto_failures() {
    let text = render_with_lesson_buckets(
        &IndexedContent::default(),
        &LessonBuckets {
            decisions: vec!["- Curated → `.brief-map/decisions/a.md`".into()],
            failures: vec![
                "- Auto lesson: validate failed → `.brief-map/decisions/auto-validate-1.md`".into(),
            ],
        },
    );
    assert!(text.contains("## Decisions (read if relevant)"), "{text}");
    assert!(text.contains("## Recent failures (auto)"), "{text}");
    assert!(text.contains("Curated"), "{text}");
    assert!(text.contains("auto-validate-1.md"), "{text}");
}

#[test]
fn lobby_topic_hints_cover_mcp_fts_and_boundaries() {
    let indexed = IndexedContent {
        documents: vec![
            IndexedDocument {
                path: ".brief-map/boundaries.yaml".into(),
                content: String::new(),
            },
            IndexedDocument {
                path: "crates/repo-brief-adapter-mcp/src/repository.rs".into(),
                content: String::new(),
            },
            IndexedDocument {
                path: "crates/repo-brief-adapter-sqlite/src/repository.rs".into(),
                content: String::new(),
            },
        ],
        symbols: vec![
            IndexedSymbol {
                name: "get_change_context".into(),
                path: "crates/repo-brief-adapter-mcp/src/repository.rs".into(),
            },
            IndexedSymbol {
                name: "rebuild".into(),
                path: "crates/repo-brief-adapter-sqlite/src/repository.rs".into(),
            },
        ],
        ..IndexedContent::default()
    };
    let text = render(&indexed);
    assert!(text.contains("MCP get_change_context"), "{text}");
    assert!(text.contains("FTS5/BM25"), "{text}");
    assert!(text.contains("crate boundary rules"), "{text}");
}

#[test]
fn lobby_focus_surfaces_focus_section_and_symbols() {
    let indexed = IndexedContent {
        symbols: vec![
            IndexedSymbol {
                name: "SecureCookieSession".into(),
                path: "src/flask/sessions.py".into(),
            },
            IndexedSymbol {
                name: "create_app".into(),
                path: "src/flask/app.py".into(),
            },
            IndexedSymbol {
                name: "helper".into(),
                path: "src/flask/helpers.py".into(),
            },
        ],
        edges: vec![
            ImportEdge {
                source: "src/flask/app.py".into(),
                target: "src/flask/sessions.py".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "src/flask/sessions.py".into(),
                target: "src/flask/helpers.py".into(),
                kind: "import".into(),
            },
        ],
        ..IndexedContent::default()
    };
    let text = render_with_options(
        &indexed,
        &LessonBuckets::default(),
        &LobbyOptions {
            focus: vec!["src/flask/sessions.py".into()],
            map_tokens: 400,
            active_task: vec!["- fix cookie defaults".into()],
        },
    );
    assert!(text.contains("## Active task"), "{text}");
    assert!(text.contains("fix cookie defaults"), "{text}");
    assert!(text.contains("## Key symbols (budget)"), "{text}");
    assert!(text.contains("SecureCookieSession"), "{text}");
    assert!(text.lines().count() <= 45, "{text}");
}

#[test]
fn lobby_dedupes_command_run_flood() {
    let indexed = IndexedContent {
        symbols: vec![
            IndexedSymbol {
                name: "main".into(),
                path: "crates/repo-brief-cli/src/main.rs".into(),
            },
            IndexedSymbol {
                name: "run".into(),
                path: "crates/repo-brief-cli/src/commands.rs".into(),
            },
            IndexedSymbol {
                name: "run".into(),
                path: "crates/repo-brief-cli/src/commands/bundle.rs".into(),
            },
            IndexedSymbol {
                name: "run".into(),
                path: "crates/repo-brief-cli/src/commands/docs.rs".into(),
            },
            IndexedSymbol {
                name: "run".into(),
                path: "crates/repo-brief-cli/src/commands/index.rs".into(),
            },
        ],
        ..IndexedContent::default()
    };
    let text = render(&indexed);
    let run_lines = text
        .lines()
        .filter(|line| line.contains("`run` in `crates/repo-brief-cli"))
        .count();
    assert!(run_lines <= 1, "run flood still present:\n{text}");
    assert!(
        text.contains("`main` in `crates/repo-brief-cli/src/main.rs`"),
        "{text}"
    );
}

#[test]
fn empty_index_still_renders_minimal_lobby() {
    let text = render(&IndexedContent::default());
    assert!(text.contains("Lobby"));
    assert!(text.lines().count() <= 45);
}

#[test]
fn frequently_imported_names_ignore_noise_sources() {
    let indexed = IndexedContent {
        edges: vec![
            ImportEdge {
                source: "tests/test_app.py".into(),
                target: "flask.sessions".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "src/flask/app.py".into(),
                target: "flask.config".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "src/flask/app.py".into(),
                target: "src/flask/config.py".into(),
                kind: "import".into(),
            },
        ],
        ..IndexedContent::default()
    };

    let text = render(&indexed);
    assert!(!text.contains("flask.sessions"), "{text}");
    assert!(text.contains("flask.config ×1"), "{text}");
    assert!(text.contains("hub "), "{text}");
}

#[test]
fn entry_ranking_prefers_src_or_crates_for_equal_ranked_entries() {
    let indexed = IndexedContent {
        symbols: vec![
            IndexedSymbol {
                name: "run".into(),
                path: "aaa/run.rs".into(),
            },
            IndexedSymbol {
                name: "run".into(),
                path: r"crates\zeta\src\run.rs".into(),
            },
        ],
        ..IndexedContent::default()
    };

    let text = render(&indexed);
    let preferred = text
        .find("crates/zeta/src/run.rs")
        .expect("preferred entry");
    let other = text.find("aaa/run.rs").expect("other entry");
    assert!(preferred < other, "{text}");
}

#[test]
fn entry_ranking_preserves_semantic_order_within_preferred_roots() {
    let indexed = IndexedContent {
        symbols: vec![
            IndexedSymbol {
                name: "run".into(),
                path: "src/a/run.rs".into(),
            },
            IndexedSymbol {
                name: "create_app".into(),
                path: "src/b/app.py".into(),
            },
        ],
        ..IndexedContent::default()
    };

    let text = render(&indexed);
    let create_app = text.find("src/b/app.py").expect("create_app entry");
    let run = text.find("src/a/run.rs").expect("run entry");
    assert!(create_app < run, "{text}");
}

#[test]
fn interesting_basename_admits_at_most_one_synthetic_entry() {
    let indexed = IndexedContent {
        symbols: vec![
            IndexedSymbol {
                name: "helper".into(),
                path: "src/flask/cli.py".into(),
            },
            IndexedSymbol {
                name: "parse_args".into(),
                path: "src/flask/cli.py".into(),
            },
            IndexedSymbol {
                name: "load_config".into(),
                path: "src/flask/cli.py".into(),
            },
            IndexedSymbol {
                name: "boot".into(),
                path: "crates/repo-brief-cli/src/main.rs".into(),
            },
            IndexedSymbol {
                name: "util".into(),
                path: "crates/repo-brief-cli/src/main.rs".into(),
            },
            IndexedSymbol {
                name: "create_app".into(),
                path: "src/flask/app.py".into(),
            },
        ],
        ..IndexedContent::default()
    };

    let text = render(&indexed);
    assert_eq!(
        text.lines()
            .filter(|line| line.contains("src/flask/cli.py"))
            .count(),
        1,
        "{text}"
    );
    assert_eq!(
        text.lines()
            .filter(|line| line.contains("crates/repo-brief-cli/src/main.rs"))
            .count(),
        1,
        "{text}"
    );
    assert!(text.contains("`cli.py` in `src/flask/cli.py`"), "{text}");
    assert!(
        text.contains("`main.rs` in `crates/repo-brief-cli/src/main.rs`"),
        "{text}"
    );
    assert!(
        text.contains("`create_app` in `src/flask/app.py`"),
        "{text}"
    );
    assert!(!text.contains("`helper`"), "{text}");
    assert!(!text.contains("`parse_args`"), "{text}");
    assert!(!text.contains("`load_config`"), "{text}");
}

#[test]
fn interesting_symbol_suppresses_synthetic_basename_entry() {
    let indexed = IndexedContent {
        symbols: vec![
            IndexedSymbol {
                name: "main".into(),
                path: "src/flask/cli.py".into(),
            },
            IndexedSymbol {
                name: "helper".into(),
                path: "src/flask/cli.py".into(),
            },
        ],
        ..IndexedContent::default()
    };

    let text = render(&indexed);
    assert!(text.contains("`main` in `src/flask/cli.py`"), "{text}");
    assert!(!text.contains("`helper`"), "{text}");
    assert!(!text.contains("`cli.py` in"), "{text}");
}

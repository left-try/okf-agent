use okf_application::lobby::{is_noise_path, render};
use okf_application::repository_index::{
    ImportEdge, IndexedContent, IndexedDocument, IndexedSymbol,
};

#[test]
fn noise_paths_detected() {
    assert!(is_noise_path("tests/test_basic.py"));
    assert!(is_noise_path(
        ".worktrees/okf-lean-review/crates/okf-cli/src/main.rs"
    ));
    assert!(is_noise_path("examples/tutorial/flaskr/__init__.py"));
    assert!(!is_noise_path("src/flask/sessions.py"));
    assert!(!is_noise_path("crates/okf-cli/src/main.rs"));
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
                target: "flask.sessions".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "src/flask/app.py".into(),
                target: ".helpers".into(),
                kind: "import".into(),
            },
            ImportEdge {
                source: "tests/test_basic.py".into(),
                target: "flask".into(),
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
    assert!(!text.contains("examples/tutorial"), "{text}");
    assert!(!text.contains("tests/test_basic"), "{text}");
    assert!(text.contains("How to search next"), "{text}");
}

#[test]
fn empty_index_still_renders_minimal_lobby() {
    let text = render(&IndexedContent::default());
    assert!(text.contains("Lobby"));
    assert!(text.lines().count() <= 45);
}

use std::collections::{BTreeMap, BTreeSet};

use crate::repository_index::IndexedContent;

const MAX_LINES: usize = 45;
const MAX_ENTRIES: usize = 8;
const MAX_HUBS: usize = 8;
const MAX_TOPICS: usize = 6;
const MAX_IMPORTS: usize = 8;
const MAX_LESSONS: usize = 5;

pub fn is_noise_path(path: &str) -> bool {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    path.split('/').any(|segment| {
        matches!(
            segment,
            ".worktrees" | "tests" | "test" | "examples" | "benches" | "docs"
        )
    })
}

pub fn render(indexed: &IndexedContent) -> String {
    render_with_lessons(indexed, &[])
}

/// `lessons` are short bullets like `- title → \`.brief-map/decisions/foo.md\``.
pub fn render_with_lessons(indexed: &IndexedContent, lessons: &[String]) -> String {
    let mut entries = entry_lines(indexed);
    let mut hubs = hub_lines(indexed);
    let topics = topic_lines(indexed);
    let mut imports = import_lines(indexed);
    let mut lesson_lines = lessons.iter().cloned().take(MAX_LESSONS).collect::<Vec<_>>();

    let mut lines = assemble(&entries, &hubs, &topics, &imports, &lesson_lines);
    if lines.len() > MAX_LINES {
        imports.clear();
        lines = assemble(&entries, &hubs, &topics, &imports, &lesson_lines);
    }
    while lines.len() > MAX_LINES && !entries.is_empty() {
        entries.pop();
        lines = assemble(&entries, &hubs, &topics, &imports, &lesson_lines);
    }
    while lines.len() > MAX_LINES && !hubs.is_empty() {
        hubs.pop();
        lines = assemble(&entries, &hubs, &topics, &imports, &lesson_lines);
    }
    while lines.len() > MAX_LINES && lesson_lines.len() > 1 {
        lesson_lines.pop();
        lines = assemble(&entries, &hubs, &topics, &imports, &lesson_lines);
    }

    format!("{}\n", lines.join("\n"))
}

fn entry_lines(indexed: &IndexedContent) -> Vec<String> {
    let mut entries = Vec::new();
    let mut paths_with_interesting_symbol = BTreeSet::new();
    let mut synthetic_by_path = BTreeMap::<String, (usize, usize, String)>::new();

    for symbol in &indexed.symbols {
        if is_noise_path(&symbol.path) {
            continue;
        }
        let path = normalize_path(&symbol.path);
        let file_name = basename(&path).to_ascii_lowercase();
        let interesting_symbol = matches!(
            symbol.name.as_str(),
            "main" | "cli" | "app" | "create_app" | "run"
        );
        let interesting_file = matches!(
            file_name.as_str(),
            "__main__.py" | "main.rs" | "cli.py" | "main.py"
        );
        let preferred_root =
            usize::from(!path.starts_with("src/") && !path.starts_with("crates/"));

        if interesting_symbol {
            let semantic_rank = if file_name == "__main__.py" {
                0
            } else if symbol.name == "create_app" {
                1
            } else if symbol.name == "main" {
                2
            } else {
                3
            };
            paths_with_interesting_symbol.insert(path.clone());
            entries.push((semantic_rank, preferred_root, path, symbol.name.clone()));
        } else if interesting_file {
            let semantic_rank = if file_name == "__main__.py" { 0 } else { 4 };
            synthetic_by_path.entry(path).or_insert((
                semantic_rank,
                preferred_root,
                file_name,
            ));
        }
    }

    for (path, (semantic_rank, preferred_root, file_name)) in synthetic_by_path {
        if !paths_with_interesting_symbol.contains(&path) {
            entries.push((semantic_rank, preferred_root, path, file_name));
        }
    }

    entries.sort();
    entries.dedup();
    entries
        .into_iter()
        .take(MAX_ENTRIES)
        .map(|(_, _, path, symbol)| format!("- `{symbol}` in `{path}`"))
        .collect()
}

fn hub_lines(indexed: &IndexedContent) -> Vec<String> {
    let mut counts = BTreeMap::<String, usize>::new();
    for edge in &indexed.edges {
        let source = normalize_path(&edge.source);
        if !is_noise_path(&source) && (source.starts_with("src/") || source.starts_with("crates/"))
        {
            *counts.entry(source).or_default() += 1;
        }
    }

    let mut hubs = counts.into_iter().collect::<Vec<_>>();
    hubs.sort_by(|(left_path, left_count), (right_path, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_path.cmp(right_path))
    });
    hubs.into_iter()
        .take(MAX_HUBS)
        .map(|(path, count)| format!("- {path} (imports {count})"))
        .collect()
}

fn topic_lines(indexed: &IndexedContent) -> Vec<String> {
    let paths = indexed
        .symbols
        .iter()
        .map(|symbol| symbol.path.as_str())
        .chain(
            indexed
                .documents
                .iter()
                .map(|document| document.path.as_str()),
        )
        .filter(|path| !is_noise_path(path))
        .map(normalize_path)
        .collect::<BTreeSet<_>>();

    let mut topics = Vec::new();
    let mut seen_topics = BTreeSet::new();
    for path in paths {
        let base = basename(&path).to_ascii_lowercase();
        let label = if matches!(base.as_str(), "session.py" | "sessions.py") {
            Some("sessions/cookies")
        } else if base == "config.py" {
            Some("config")
        } else if base == "stdio.py" {
            Some("stdio transport")
        } else if base == "sse.py" {
            Some("SSE transport")
        } else if base.starts_with("streamable_http") && base.ends_with(".py") {
            Some("HTTP transport")
        } else if base == "instructions.rs" {
            Some("agent instruction writers")
        } else if base == "web.rs" {
            Some("local docs/wiki server")
        } else if base == "gate.rs" {
            Some("quality/boundary gates")
        } else {
            None
        };
        if let Some(label) = label {
            let topic = format!("- {label} → `{path}`");
            if seen_topics.insert(topic.clone()) {
                topics.push(topic);
            }
        }
    }
    topics.into_iter().take(MAX_TOPICS).collect()
}

fn import_lines(indexed: &IndexedContent) -> Vec<String> {
    let mut counts = BTreeMap::<String, usize>::new();
    for edge in &indexed.edges {
        if is_noise_path(&edge.source) {
            continue;
        }
        let target = edge.target.as_str();
        if target.contains('.') && !is_stdlib_like(target) && is_project_like(target) {
            *counts.entry(target.to_owned()).or_default() += 1;
        }
    }

    let mut imports = counts.into_iter().collect::<Vec<_>>();
    imports.sort_by(|(left_name, left_count), (right_name, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_name.cmp(right_name))
    });
    imports
        .into_iter()
        .take(MAX_IMPORTS)
        .map(|(name, count)| format!("- {name} ×{count}"))
        .collect()
}

fn is_stdlib_like(target: &str) -> bool {
    matches!(
        target,
        "__future__"
            | "typing"
            | "annotations"
            | "os"
            | "sys"
            | "pathlib"
            | "re"
            | "json"
            | "pytest"
            | "collections.abc"
    ) || target.starts_with("typing")
        || target.starts_with("importlib")
}

fn is_project_like(target: &str) -> bool {
    target.starts_with('.')
        || ["flask", "gitingest", "mcp", "okf", "server", "werkzeug"]
            .iter()
            .any(|prefix| {
                target == *prefix
                    || target
                        .strip_prefix(prefix)
                        .is_some_and(|rest| rest.starts_with('.'))
            })
}

fn assemble(
    entries: &[String],
    hubs: &[String],
    topics: &[String],
    imports: &[String],
    lessons: &[String],
) -> Vec<String> {
    let mut lines = vec![
        "# Lobby".to_owned(),
        String::new(),
        "Short orientation map for agents. Prefer this over dumping the whole index.".to_owned(),
        String::new(),
        "## Start here".to_owned(),
    ];
    if entries.is_empty() {
        lines.push("- (no obvious entry symbols indexed)".to_owned());
    } else {
        lines.extend_from_slice(entries);
    }

    lines.push(String::new());
    lines.push("## High fan-out files (likely hubs)".to_owned());
    if hubs.is_empty() {
        lines.push("- (no src/crates hubs)".to_owned());
    } else {
        lines.extend_from_slice(hubs);
    }

    if !topics.is_empty() {
        lines.push(String::new());
        lines.push("## Topic hints".to_owned());
        lines.extend_from_slice(topics);
    }
    if !imports.is_empty() {
        lines.push(String::new());
        lines.push("## Frequently imported names".to_owned());
        lines.extend_from_slice(imports);
    }
    if !lessons.is_empty() {
        lines.push(String::new());
        lines.push("## Lessons (read if relevant)".to_owned());
        lines.extend_from_slice(lessons);
    }

    lines.push(String::new());
    lines.push("## How to search next".to_owned());
    lines.push("1. Grep for the exact symbol or config key.".to_owned());
    lines.push("2. Open one hub file from above before broad exploration.".to_owned());
    lines.push(
        "3. Skim `.brief-map/decisions/` lessons before repeating a known mistake.".to_owned(),
    );
    lines
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

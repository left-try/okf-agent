use std::collections::{BTreeMap, BTreeSet};

use crate::context_health::estimate_tokens;
use crate::repository_index::IndexedContent;

const MAX_LINES: usize = 45;
const MAX_ENTRIES: usize = 5;
const MAX_HUBS: usize = 6;
const MAX_TOPICS: usize = 8;
const MAX_IMPORTS: usize = 6;
const MAX_DECISIONS: usize = 4;
const MAX_FAILURES: usize = 3;
const DEFAULT_MAP_TOKENS: usize = 400;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LessonBuckets {
    pub decisions: Vec<String>,
    pub failures: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LobbyOptions {
    pub focus: Vec<String>,
    /// Token budget for the optional Key symbols strip (Aider `--map-tokens` analog).
    pub map_tokens: usize,
    pub active_task: Vec<String>,
}

impl Default for LobbyOptions {
    fn default() -> Self {
        Self {
            focus: Vec::new(),
            map_tokens: DEFAULT_MAP_TOKENS,
            active_task: Vec::new(),
        }
    }
}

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
    render_with_options(indexed, &LessonBuckets::default(), &LobbyOptions::default())
}

/// `lessons` are short bullets like `- title → \`.brief-map/decisions/foo.md\``.
pub fn render_with_lessons(indexed: &IndexedContent, lessons: &[String]) -> String {
    render_with_lesson_buckets(
        indexed,
        &LessonBuckets {
            decisions: lessons.to_vec(),
            failures: Vec::new(),
        },
    )
}

pub fn render_with_lesson_buckets(indexed: &IndexedContent, lessons: &LessonBuckets) -> String {
    render_with_options(indexed, lessons, &LobbyOptions::default())
}

pub fn render_with_options(
    indexed: &IndexedContent,
    lessons: &LessonBuckets,
    options: &LobbyOptions,
) -> String {
    let focus = options
        .focus
        .iter()
        .map(|path| path.replace('\\', "/"))
        .collect::<Vec<_>>();
    let mut entries = entry_lines(indexed);
    let hub_scores = hub_scores(indexed, &focus);
    let mut hubs = hub_scores
        .iter()
        .take(MAX_HUBS)
        .map(|(path, score, imports)| format!("- {path} (imports {imports}, hub {score:.2})"))
        .collect::<Vec<_>>();
    let topics = topic_lines(indexed);
    let mut imports = import_lines(indexed);
    let mut decisions = lessons
        .decisions
        .iter()
        .take(MAX_DECISIONS)
        .cloned()
        .collect::<Vec<_>>();
    let mut failures = lessons
        .failures
        .iter()
        .take(MAX_FAILURES)
        .cloned()
        .collect::<Vec<_>>();
    let active = options.active_task.clone();
    let mut symbols = symbol_lines(indexed, &hub_scores, options.map_tokens);

    let mut lines = assemble(LobbyParts {
        entries: &entries,
        hubs: &hubs,
        topics: &topics,
        imports: &imports,
        symbols: &symbols,
        active: &active,
        decisions: &decisions,
        failures: &failures,
        focus: &focus,
    });
    if lines.len() > MAX_LINES {
        imports.clear();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }
    while lines.len() > MAX_LINES && symbols.len() > 2 {
        symbols.pop();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }
    while lines.len() > MAX_LINES && !entries.is_empty() {
        entries.pop();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }
    while lines.len() > MAX_LINES && !hubs.is_empty() {
        hubs.pop();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }
    while lines.len() > MAX_LINES && failures.len() > 1 {
        failures.pop();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }
    while lines.len() > MAX_LINES && decisions.len() > 1 {
        decisions.pop();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }
    while lines.len() > MAX_LINES && !symbols.is_empty() {
        symbols.pop();
        lines = assemble(LobbyParts {
            entries: &entries,
            hubs: &hubs,
            topics: &topics,
            imports: &imports,
            symbols: &symbols,
            active: &active,
            decisions: &decisions,
            failures: &failures,
            focus: &focus,
        });
    }

    format!("{}\n", lines.join("\n"))
}

fn entry_lines(indexed: &IndexedContent) -> Vec<String> {
    let mut entries = Vec::new();
    let mut paths_with_interesting_symbol = BTreeSet::new();
    let mut synthetic_by_path = BTreeMap::<String, (usize, usize, usize, String)>::new();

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
        let preferred_root = usize::from(!path.starts_with("src/") && !path.starts_with("crates/"));
        let commands_penalty = usize::from(path.contains("/commands/") && symbol.name == "run");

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
            entries.push((
                semantic_rank,
                commands_penalty,
                preferred_root,
                path,
                symbol.name.clone(),
            ));
        } else if interesting_file {
            let semantic_rank = if file_name == "__main__.py" { 0 } else { 4 };
            synthetic_by_path
                .entry(path)
                .or_insert((semantic_rank, 0, preferred_root, file_name));
        }
    }

    for (path, (semantic_rank, commands_penalty, preferred_root, file_name)) in synthetic_by_path {
        if !paths_with_interesting_symbol.contains(&path) {
            entries.push((
                semantic_rank,
                commands_penalty,
                preferred_root,
                path,
                file_name,
            ));
        }
    }

    entries.sort();
    entries.dedup();
    diversify_entries(entries)
        .into_iter()
        .map(|(_, _, _, path, symbol)| format!("- `{symbol}` in `{path}`"))
        .collect()
}

fn diversify_entries(
    entries: Vec<(usize, usize, usize, String, String)>,
) -> Vec<(usize, usize, usize, String, String)> {
    let mut kept = Vec::new();
    let mut seen_parents = BTreeSet::new();
    let mut seen_run_roots = BTreeSet::new();

    for entry in entries {
        let path = &entry.3;
        let symbol = &entry.4;
        let parent = path.rsplit_once('/').map(|(p, _)| p).unwrap_or(path);
        let root = path.split('/').take(2).collect::<Vec<_>>().join("/");

        if symbol == "run" {
            if !seen_run_roots.insert(root) {
                continue;
            }
            if !seen_parents.insert(parent.to_owned()) {
                continue;
            }
        }

        kept.push(entry);
        if kept.len() >= MAX_ENTRIES {
            break;
        }
    }
    kept
}

fn hub_scores(indexed: &IndexedContent, focus: &[String]) -> Vec<(String, f64, usize)> {
    let mut out_degree = BTreeMap::<String, usize>::new();
    let mut path_edges = Vec::new();
    for edge in &indexed.edges {
        let source = normalize_path(&edge.source);
        let target = normalize_path(&edge.target);
        if is_noise_path(&source) {
            continue;
        }
        let source_ok = source.starts_with("src/") || source.starts_with("crates/");
        if !source_ok {
            continue;
        }
        *out_degree.entry(source.clone()).or_default() += 1;
        if !is_noise_path(&target) && (target.starts_with("src/") || target.starts_with("crates/"))
        {
            path_edges.push((source, target));
        }
    }

    if out_degree.is_empty() {
        return Vec::new();
    }

    let focus_set: BTreeSet<_> = focus.iter().cloned().collect();
    let mut neighbor_boost = BTreeSet::new();
    let mut pagerank = BTreeMap::<String, f64>::new();
    if !path_edges.is_empty() {
        let graph = repo_brief_domain::graph::DependencyGraph::from_edges(path_edges.clone());
        for (path, score, _) in graph.pagerank_hubs_focused(MAX_HUBS * 8, focus) {
            pagerank.insert(path, score);
        }
        for (source, target) in &path_edges {
            if focus_set.contains(source) {
                neighbor_boost.insert(target.clone());
            }
            if focus_set.contains(target) {
                neighbor_boost.insert(source.clone());
            }
        }
    }

    let mut scored = out_degree
        .into_iter()
        .map(|(path, imports)| {
            let pr = pagerank.get(&path).copied().unwrap_or(0.0);
            let mut combined = (imports as f64) * 10.0 + pr;
            if focus_set.contains(&path) {
                combined *= 12.0;
            } else if neighbor_boost.contains(&path) {
                combined *= 4.0;
            }
            (path, combined, imports)
        })
        .collect::<Vec<_>>();
    scored.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| right.2.cmp(&left.2))
            .then_with(|| left.0.cmp(&right.0))
    });
    scored.truncate(MAX_HUBS * 2);
    scored
}

fn symbol_lines(
    indexed: &IndexedContent,
    hub_scores: &[(String, f64, usize)],
    map_tokens: usize,
) -> Vec<String> {
    if map_tokens == 0 || hub_scores.is_empty() {
        return Vec::new();
    }
    let hub_rank: BTreeMap<&str, usize> = hub_scores
        .iter()
        .enumerate()
        .map(|(idx, (path, _, _))| (path.as_str(), idx))
        .collect();

    let mut symbols = indexed
        .symbols
        .iter()
        .filter_map(|symbol| {
            if is_noise_path(&symbol.path) {
                return None;
            }
            let path = normalize_path(&symbol.path);
            let rank = *hub_rank.get(path.as_str())?;
            let name = symbol.name.as_str();
            if name.len() < 2 || name.starts_with('_') {
                return None;
            }
            Some((rank, path, name.to_owned()))
        })
        .collect::<Vec<_>>();
    symbols.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| left.2.cmp(&right.2))
    });
    symbols.dedup_by(|left, right| left.1 == right.1 && left.2 == right.2);

    let mut lines = Vec::new();
    let mut chars = 0usize;
    for (_, path, name) in symbols {
        let line = format!("- `{name}` · `{path}`");
        let next = chars + line.chars().count() + 1;
        if estimate_tokens(next) > map_tokens {
            break;
        }
        chars = next;
        lines.push(line);
        if lines.len() >= 12 {
            break;
        }
    }
    lines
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

    let mut ranked = Vec::new();
    let mut seen_labels = BTreeSet::new();
    for path in paths {
        let base = basename(&path).to_ascii_lowercase();
        let lower_path = path.to_ascii_lowercase();
        let (priority, label) = if lower_path.contains("adapter-mcp") && base == "repository.rs" {
            (0, "MCP get_change_context / tools")
        } else if lower_path.contains("adapter-sqlite") && base == "repository.rs" {
            (1, "FTS5/BM25 repository index")
        } else if base == "boundaries.yaml" || lower_path.ends_with("/boundaries.yaml") {
            (2, "crate boundary rules")
        } else if matches!(base.as_str(), "session.py" | "sessions.py") {
            (3, "sessions/cookies")
        } else if base == "config.py" {
            (4, "config")
        } else if base == "stdio.py" {
            (5, "stdio transport")
        } else if base == "sse.py" {
            (6, "SSE transport")
        } else if base.starts_with("streamable_http") && base.ends_with(".py") {
            (7, "HTTP transport")
        } else if base == "instructions.rs" {
            (8, "agent instruction writers")
        } else if base == "web.rs" {
            (9, "local docs/wiki server")
        } else if base == "gate.rs" {
            (10, "quality/boundary gates")
        } else if base == "ingestion.py" {
            (11, "ingestion pipeline")
        } else if base == "notebook.py" {
            (12, "notebook conversion")
        } else {
            continue;
        };
        if seen_labels.insert(label) {
            ranked.push((priority, format!("- {label} → `{path}`")));
        }
    }
    ranked.sort_by_key(|(priority, _)| *priority);
    ranked
        .into_iter()
        .take(MAX_TOPICS)
        .map(|(_, line)| line)
        .collect()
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
        || [
            "flask",
            "gitingest",
            "mcp",
            "okf",
            "repo_brief",
            "server",
            "werkzeug",
        ]
        .iter()
        .any(|prefix| {
            target == *prefix
                || target
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with('.'))
        })
}

struct LobbyParts<'a> {
    entries: &'a [String],
    hubs: &'a [String],
    topics: &'a [String],
    imports: &'a [String],
    symbols: &'a [String],
    active: &'a [String],
    decisions: &'a [String],
    failures: &'a [String],
    focus: &'a [String],
}

fn assemble(parts: LobbyParts<'_>) -> Vec<String> {
    let LobbyParts {
        entries,
        hubs,
        topics,
        imports,
        symbols,
        active,
        decisions,
        failures,
        focus,
    } = parts;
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

    if !active.is_empty() {
        lines.push(String::new());
        lines.push("## Active task".to_owned());
        lines.extend_from_slice(active);
    } else if !focus.is_empty() {
        lines.push(String::new());
        lines.push("## Focus".to_owned());
        for path in focus.iter().take(4) {
            lines.push(format!("- `{path}`"));
        }
    }

    lines.push(String::new());
    lines.push("## High fan-out files (likely hubs)".to_owned());
    if hubs.is_empty() {
        lines.push("- (no src/crates hubs)".to_owned());
    } else {
        lines.extend_from_slice(hubs);
    }

    if !symbols.is_empty() {
        lines.push(String::new());
        lines.push("## Key symbols (budget)".to_owned());
        lines.extend_from_slice(symbols);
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
    if !decisions.is_empty() {
        lines.push(String::new());
        lines.push("## Decisions (read if relevant)".to_owned());
        lines.extend_from_slice(decisions);
    }
    if !failures.is_empty() {
        lines.push(String::new());
        lines.push("## Recent failures (auto)".to_owned());
        lines.extend_from_slice(failures);
    }

    lines.push(String::new());
    lines.push("## How to search next".to_owned());
    lines.push("1. Grep for the exact symbol or config key.".to_owned());
    lines.push("2. Open one hub file from above before broad exploration.".to_owned());
    lines.push("3. Skim Decisions / Recent failures before repeating a known mistake.".to_owned());
    lines
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

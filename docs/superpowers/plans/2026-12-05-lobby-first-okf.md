# Lobby-first OKF Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make cold `init`/`index` produce a ≤45-line `.brief-map/lobby.md` and point agents at lobby + live grep + sparse curated rules instead of facts stubs and flat code-map dumps.

**Architecture:** Pure lobby renderer in `repo-brief-application` over `IndexedContent`; filesystem write through existing lifecycle FS patterns; call after every successful index rebuild (`index`, `init`, `update`). Update instruction templates to lobby-first protocol. Keep bundle profile and workflows unchanged.

**Tech Stack:** Rust workspace (`repo-brief-application`, `repo-brief-adapter-fs`, `repo-brief-cli`), existing SQLite index / `IndexedContent`, cargo test.

**Spec:** `docs/superpowers/specs/2026-12-05-lobby-first-okf-design.md`

## Global Constraints

- Lobby target ≤45 lines; deterministic ordering; UTF-8 Markdown.
- Exclude noise paths: `.worktrees/`, `tests/`, `test/`, `examples/`, `benches/`, `docs/` (path segment match, case-insensitive, `/`-normalized).
- Prefer hubs/entries under `src/` or `crates/`.
- Entire `.brief-map/lobby.md` is machine-owned and fully overwritten on each rebuild.
- Do not depend on the eval PowerShell script at runtime.
- Bundle profile unchanged; no product rename in this plan.
- Preserve curated content outside OKF-generated blocks elsewhere; lobby has no curated section.
- After source changes in this repo, run `repo-brief update . --changed-files <paths>` and `repo-brief validate .` before claiming done.

## File map

| File | Responsibility |
|---|---|
| Create: `crates/repo-brief-application/src/lobby.rs` | Pure `render(&IndexedContent) -> String` + filters/limits |
| Modify: `crates/repo-brief-application/src/lib.rs` | `pub mod lobby` |
| Create: `crates/repo-brief-application/tests/lobby_render.rs` | Unit/golden tests for renderer |
| Modify: `crates/repo-brief-application/src/lifecycle.rs` | `LifecycleFs::write_lobby`; call after index in `initialize`/`update` |
| Modify: `crates/repo-brief-adapter-fs/src/lifecycle.rs` | Implement `write_lobby` |
| Modify: `crates/repo-brief-cli/src/commands/index.rs` | Write lobby after index rebuild |
| Modify: `crates/repo-brief-adapter-fs/src/instructions.rs` | Lobby-first `PROTOCOL` |
| Modify: `crates/repo-brief-adapter-fs/src/templates.rs` | `index.md` lists lobby; soften Codex skill; optional curated placeholder note |
| Modify: `crates/repo-brief-adapter-fs/src/lifecycle.rs` validate path | Warn when curated still placeholder |
| Modify: `crates/repo-brief-cli/tests/index_cli.rs` + `lifecycle_cli.rs` | Assert lobby created |
| Modify: `crates/repo-brief-adapter-fs/tests/generated_files.rs` | Protocol / index template expectations |
| Modify: `README.md` | Short lobby-first note + link to before/after stories |

---

### Task 1: Pure lobby renderer (TDD)

**Files:**
- Create: `crates/repo-brief-application/src/lobby.rs`
- Modify: `crates/repo-brief-application/src/lib.rs`
- Test: `crates/repo-brief-application/tests/lobby_render.rs`

**Interfaces:**
- Consumes: `crate::repository_index::{IndexedContent, IndexedSymbol, ImportEdge, IndexedDocument}`
- Produces: `pub fn render(indexed: &IndexedContent) -> String`  
  `pub fn is_noise_path(path: &str) -> bool` (pub for tests)

- [ ] **Step 1: Write the failing test file**

```rust
use repo_brief_application::lobby::{is_noise_path, render};
use repo_brief_application::repository_index::{
    ImportEdge, IndexedContent, IndexedDocument, IndexedSymbol,
};

#[test]
fn noise_paths_detected() {
    assert!(is_noise_path("tests/test_basic.py"));
    assert!(is_noise_path(".worktrees/okf-lean-review/crates/repo-brief-cli/src/main.rs"));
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p repo-brief-application --test lobby_render`

Expected: FAIL (module `lobby` missing)

- [ ] **Step 3: Implement `lobby.rs`**

Add `pub mod lobby;` to `lib.rs`.

Implement in `lobby.rs` (port heuristics from `docs/superpowers/plans/scripts/gen-lobby.ps1`):

```rust
use crate::repository_index::IndexedContent;

const MAX_LINES: usize = 45;
const MAX_ENTRIES: usize = 8;
const MAX_HUBS: usize = 8;
const MAX_TOPICS: usize = 6;
const MAX_IMPORTS: usize = 8;

pub fn is_noise_path(path: &str) -> bool {
    let p = path.replace('\\', "/").to_ascii_lowercase();
    p.split('/')
        .any(|seg| matches!(seg, ".worktrees" | "tests" | "test" | "examples" | "benches" | "docs"))
}

pub fn render(indexed: &IndexedContent) -> String {
    // 1. entries from symbols: main/cli/app/create_app/run or basename __main__.py/main.rs/cli.py/main.py
    //    skip noise; rank __main__.py < create_app-in-src < main < other; unique path|sym; take MAX_ENTRIES
    // 2. hubs: count edges by source where !noise && (starts with src/ or crates/); top MAX_HUBS
    // 3. topics: unique non-noise symbol/document paths; match basename:
    //      sessions?.py -> sessions/cookies
    //      config.py -> config
    //      stdio.py -> stdio transport
    //      sse.py -> SSE transport
    //      streamable_http*.py -> HTTP transport
    //      instructions.rs -> agent instruction writers
    //      web.rs -> local docs/wiki server
    //      gate.rs -> quality/boundary gates
    // 4. frequently imported: edge targets with '.' , exclude stdlib-ish set, prefer flask|gitingest|mcp|okf|server|werkzeug|^\\.
    // 5. footer How to search next (3 lines)
    // 6. if total lines > MAX_LINES, drop Frequently imported section first, then trim entries/hubs
    // Title: "# Lobby\n\nShort orientation map..."
}
```

Keep output deterministic: sort ties by path ascending.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p repo-brief-application --test lobby_render`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/repo-brief-application/src/lobby.rs crates/repo-brief-application/src/lib.rs crates/repo-brief-application/tests/lobby_render.rs
git commit -m "$(cat <<'EOF'
feat: add pure lobby renderer for orientation maps

EOF
)"
```

---

### Task 2: Persist lobby after index / init / update

**Files:**
- Modify: `crates/repo-brief-application/src/lifecycle.rs`
- Modify: `crates/repo-brief-adapter-fs/src/lifecycle.rs`
- Modify: `crates/repo-brief-cli/src/commands/index.rs`
- Modify: `crates/repo-brief-application/tests/lifecycle.rs` (mock `write_lobby`)
- Test: `crates/repo-brief-cli/tests/index_cli.rs`
- Test: `crates/repo-brief-cli/tests/lifecycle_cli.rs`

**Interfaces:**
- Consumes: `lobby::render`, `IndexStore::indexed_content`, `repository_index::build`
- Produces: `LifecycleFs::write_lobby(&self, root: &Path, markdown: &str) -> Result<(), Diagnostic>`  
  Writes `.brief-map/lobby.md` (create `.brief-map/` if needed via existing path helpers)

- [ ] **Step 1: Extend `LifecycleFs` and failing application test**

In `lifecycle.rs` trait add:

```rust
fn write_lobby(&self, root: &Path, markdown: &str) -> Result<(), Diagnostic>;
```

Update every mock `LifecycleFs` in `crates/repo-brief-application/tests/lifecycle.rs` and any other impls to record/write lobby.

Add helper:

```rust
pub fn write_lobby_from_index(
    root: &Path,
    fs: &impl LifecycleFs,
    index: &impl IndexStore,
) -> Result<(), Diagnostic> {
    let indexed = repository_index::indexed_content(root, index)?;
    fs.write_lobby(root, &crate::lobby::render(&indexed))
}
```

Call it at end of `initialize` (after `repository_index::build`) and `update` (after rebuild).

- [ ] **Step 2: Implement FS write**

In `repo_brief_adapter_fs::lifecycle::FsLifecycle::write_lobby`:

```rust
fn write_lobby(&self, root: &Path, markdown: &str) -> Result<(), Diagnostic> {
    // use RepoPath / write helpers consistent with replace_generated
    // write root.join(".brief-map/lobby.md") fully overwritten
}
```

- [ ] **Step 3: Wire CLI `index`**

In `crates/repo-brief-cli/src/commands/index.rs` after successful `repository_index::build`:

```rust
let _ = repo_brief_application::lifecycle::write_lobby_from_index(
    &root,
    &repo_brief_adapter_fs::lifecycle::FsLifecycle,
    &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
);
// Better: propagate Err into JSON error like build failures
```

Prefer: if lobby write fails, return error JSON exit 2 (index without lobby is incomplete per spec).

- [ ] **Step 4: CLI tests**

Extend `index_cli.rs`:

```rust
assert!(scratch.join(".brief-map/lobby.md").is_file());
let lobby = std::fs::read_to_string(scratch.join(".brief-map/lobby.md")).unwrap();
assert!(lobby.contains("Lobby"));
assert!(lobby.lines().count() <= 45);
```

Ensure test fixture creates enough `src/` files that index runs; if `.brief-map/` missing before index, `write_lobby` must create `.brief-map/` **or** tests call init first. Spec allows lobby on index even without full init — create parent `.brief-map` when writing.

Extend `lifecycle_cli.rs` init test: assert `.brief-map/lobby.md` exists after `init`.

- [ ] **Step 5: Run tests**

Run:

```bash
cargo test -p repo-brief-application --test lifecycle
cargo test -p repo-brief-cli --test index_cli
cargo test -p repo-brief-cli --test lifecycle_cli
```

Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add crates/repo-brief-application/src/lifecycle.rs crates/repo-brief-adapter-fs/src/lifecycle.rs crates/repo-brief-cli/src/commands/index.rs crates/repo-brief-application/tests/lifecycle.rs crates/repo-brief-cli/tests/index_cli.rs crates/repo-brief-cli/tests/lifecycle_cli.rs
git commit -m "$(cat <<'EOF'
feat: write .brief-map/lobby.md after index, init, and update

EOF
)"
```

---

### Task 3: Lobby-first agent protocol + templates

**Files:**
- Modify: `crates/repo-brief-adapter-fs/src/instructions.rs` (`PROTOCOL` constant)
- Modify: `crates/repo-brief-adapter-fs/src/templates.rs` (`REQUIRED_FILES` index.md, `CODEX_SKILL_CONTENT`)
- Test: `crates/repo-brief-adapter-fs/tests/generated_files.rs`

**Interfaces:**
- Consumes: none new
- Produces: updated instruction strings agents install on `init`

- [ ] **Step 1: Update protocol text**

Replace `PROTOCOL` with lobby-first wording (keep short):

```text
## OKF Repository Protocol

Before planning or editing, run `repo-brief index .` when the index is absent, then read `.brief-map/lobby.md` if present. Use live search (grep/glob) for exact symbols. Read curated `.brief-map/` pages only for boundaries, invariants, or recorded decisions. After you change curated OKF content or boundaries, run `repo-brief update . --changed-files <paths>`. Before completion, run `repo-brief validate .` when `.brief-map/` was modified. Preserve curated content outside OKF-generated blocks.
```

Update `CODEX_SKILL_CONTENT` to the same flow (lobby first; do not mandate update/validate on every navigation-only turn).

Change `index.md` template to:

```markdown
# Repository Knowledge

Read [lobby.md](lobby.md) first for orientation.

<!-- brief:generated:start -->
<!-- brief:generated:end -->
```

Keep overview/architecture curated placeholders for humans, but do not present them as the primary agent entry.

- [ ] **Step 2: Adjust `generated_files` tests**

Assert installed `AGENTS.md` / cursor rule contain `lobby.md` and do not require the old “retrieve repository context” / always-update-every-edit phrasing if tests pinned old `PROTOCOL`.

- [ ] **Step 3: Run tests**

Run: `cargo test -p repo-brief-adapter-fs --test generated_files`

Expected: PASS

- [ ] **Step 4: Commit**

```bash
git add crates/repo-brief-adapter-fs/src/instructions.rs crates/repo-brief-adapter-fs/src/templates.rs crates/repo-brief-adapter-fs/tests/generated_files.rs
git commit -m "$(cat <<'EOF'
feat: point agent protocol at lobby-first orientation

EOF
)"
```

---

### Task 4: Validate warning for empty curated stubs + docs note

**Files:**
- Modify: `crates/repo-brief-adapter-fs/src/lifecycle.rs` (`validate_files`)
- Modify: tests covering validate warnings
- Modify: `crates/repo-brief-adapter-fs/src/docs.rs` — in wiki `index.md` page list, link `lobby` if present under `.brief-map/` **or** add one line in `repository.md` / site index: prefer reading `.brief-map/lobby.md` over `code-map.md` for agents (keep `code-map.md` generation for humans/deep dump; do not delete in this task)
- Modify: `README.md` — 5–10 lines under intro or Commands pointing at lobby + link `docs/superpowers/plans/2026-12-05-before-after-stories.md`

- [ ] **Step 1: Failing validate test**

When architecture curated body still contains exact placeholder `Record architectural constraints here.`, `validate` returns `ok: true` with a **warning** string containing `curated constraints are unset` (or similar fixed phrase).

- [ ] **Step 2: Implement warning scan** in `validate_files` (non-fatal).

- [ ] **Step 3: README + docs site nudge** away from treating code-map as primary.

- [ ] **Step 4: Run**

```bash
cargo test -p repo-brief-adapter-fs
cargo test -p repo-brief-cli --test lifecycle_cli
```

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/repo-brief-adapter-fs/src/lifecycle.rs crates/repo-brief-adapter-fs/src/docs.rs README.md crates/repo-brief-adapter-fs/tests
git commit -m "$(cat <<'EOF'
feat: warn on empty curated stubs; document lobby-first default

EOF
)"
```

---

### Task 5: End-to-end smoke on eval repos + OKF repo hygiene

**Files:** none required beyond verification notes in the eval plan run log

- [ ] **Step 1: Rebuild local binary and smoke**

```bash
cargo build -p repo-brief-cli --locked
# from flask eval clone:
repo-brief index .
# assert lobby topic sessions present
```

Expected: `.brief-map/lobby.md` contains `sessions/cookies` and `src/flask/app.py`; line count ≤45.

Repeat quick check on `gitingest` (`__main__.py`) and this repo (gate/web/instructions topics).

- [ ] **Step 2: Update eval run log**

Append to `docs/superpowers/plans/2026-12-05-example-first-eval.md` a “post-implementation smoke” section with pass/fail.

- [ ] **Step 3: OKF protocol on this repo**

```bash
repo-brief update . --changed-files crates/repo-brief-application/src/lobby.rs,crates/repo-brief-adapter-fs/src/instructions.rs,README.md
repo-brief validate .
```

- [ ] **Step 4: Commit docs smoke note**

```bash
git add docs/superpowers/plans/2026-12-05-example-first-eval.md
git commit -m "$(cat <<'EOF'
docs: record lobby-first smoke results on eval repos

EOF
)"
```

---

## Spec coverage checklist

| Spec requirement | Task |
|---|---|
| Generate ≤45-line lobby on init/index/update | 1–2 |
| Noise filters + topic hints + hubs/entries | 1 |
| Machine-owned `.brief-map/lobby.md` | 2 |
| Agent protocol lobby-first; softer update/validate | 3 |
| Fresh init useful without curated fill | 2–3 |
| Warn empty curated placeholders | 4 |
| code-map not primary for agents | 3–4 |
| Rust implementation (not ps1) | 1 |
| Bundle unchanged | (explicit non-touch) |
| Tests + success criteria / smoke | 1,2,5 |

## Placeholder / consistency review

- No TBD left in tasks.
- `write_lobby` / `render` / `write_lobby_from_index` names consistent across tasks.
- `LifecycleFs` mock updates called out in Task 2.

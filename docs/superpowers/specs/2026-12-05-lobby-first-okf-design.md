# Lobby-first OKF — Design

Date: 2026-12-05  
Status: draft for review  
Evidence: `docs/superpowers/plans/2026-12-05-example-first-eval.md`  
Stories: `docs/superpowers/plans/2026-12-05-before-after-stories.md`

## Problem

Coding agents already search live code well (grep/glob). Current OKF cold-start adds:

1. Empty curated stubs  
2. Low-value generated facts (`Languages: …`)  
3. A flat `code-map.md` dump (tens–hundreds of KB)

That package does not help people out of the box. The eval showed help only from (a) a **short orientation lobby** and (b) **sparse durable curated rules**.

## Goal

Make the default OKF surface a **lobby-first** pack that helps an agent (and a human) answer “where do I look?” in under a minute on unfamiliar repos, without pretending to replace live search or storing a stale second copy of the codebase.

### Non-goals (this revision)

- Rewriting workflows / SDD-TDD-GTDD  
- Replacing ripgrep with FTS for source navigation  
- Shipping a new product name (rename later if desired)  
- Auto-writing architectural essays  
- Changing bundle-profile Markdown corpus search (stays as-is)

## Approaches considered

| Approach | Idea | Pros | Cons |
|---|---|---|---|
| **A. Protocol-lite** | Keep `.brief-map` + index; only soften AGENTS rules | Small diff | Cold start still empty; code-map dump remains |
| **B. Lobby-first (recommended)** | On `init`/`index`, write short `.brief-map/lobby.md`; stop injecting facts/stubs into agent path; keep curated for humans | Matches eval wins; tiny context; still compatible | Needs ranking heuristics; must not pretend lobby is complete |
| **C. Full repo-map product** | Aider-style PageRank map as primary UI + MCP | Strong for huge repos | Larger build; overlaps agent tools; slower path to user value |

**Recommendation: B.** Ship the proven slice first; leave C as a later enhancement to lobby ranking if measured gaps remain.

## Design

### 1. Default artifacts after `init` / `index`

| Path | Owner | Role |
|---|---|---|
| `.brief-map/lobby.md` | **generated** (OKF-owned, rebuildable) | ≤45 lines orientation |
| `.brief-map/architecture/index.md` | curated (+ optional tiny generated block) | Durable constraints; no empty “Record here” as the only content shown to agents |
| `.brief-map/boundaries.yaml` | curated | Machine-checkable rules when present |
| `.brief-map/decisions/` | curated | Optional lessons; omit from default agent context if empty |
| `.brief-map-index/` | local disposable | SQLite symbols/edges used to build lobby; not the agent’s primary reading |

**Remove from default agent-facing context:**

- Generated “Languages / Manifests” facts as standalone guidance  
- Flat full `code-map.md` as the thing agents are told to read (may remain as optional deep dump behind a flag or docs-only page)

### 2. Lobby contents (normative)

Generated `.brief-map/lobby.md` must include, in order:

1. Title + one-line purpose (“short orientation; prefer live grep for exact symbols”)  
2. **Start here** — ≤8 entrypoints (`__main__`, `main`, `cli`, `create_app` in `src/` / `crates/` only; exclude `tests/`, `examples/`, `.worktrees/`, `benches/`, `docs/`)  
3. **High fan-out hubs** — ≤8 source files by import fan-out from index edges  
4. **Topic hints** — ≤6 filename-based pointers when present (e.g. `sessions.py`, `stdio.py`, `web.rs`, `instructions.rs`, `gate.rs`)  
5. **How to search next** — fixed 3-line footer pointing at grep + hubs + curated lessons

Hard limits:

- Target ≤45 lines  
- UTF-8 Markdown  
- Deterministic ordering  
- Rebuild on every successful `index` / `update` that refreshes the index  
- Entire file is machine-owned and may be fully overwritten on each index; do not expect hand edits to survive. (Curated truth stays in architecture/decisions/boundaries, not in lobby.)

### 3. Agent protocol change

Replace “read the knowledge wiki / full code map” guidance with:

1. If `.brief-map/lobby.md` exists, read it first  
2. Use live search (grep/glob) for exact symbols  
3. Read curated `.brief-map` pages only when the task needs invariants, boundaries, or recorded decisions  
4. `update` / `validate` remain available; **do not require** them every turn for navigation-only work — require update when curated content or boundaries were intentionally changed, and validate before completion when `.brief-map` was modified

Exact instruction text updates: `AGENTS.md` template, `.cursor/rules/repo-brief.mdc`, Claude/Gemini OKF blocks, Codex skill.

### 4. Init UX

On fresh `init`:

- Always generate lobby from the new index  
- Curated templates may still create architecture/overview files, but **agent-facing index** (`.brief-map/index.md`) lists lobby first and does not present empty stubs as useful context  
- If curated body is still the placeholder sentence, `doctor` / `validate` may **warn** (not fail) that curated constraints are unset

### 5. Data flow

```text
sources → index (SQLite symbols/edges)
                ↓
         lobby.md (≤45 lines)
                ↓
    agent reads lobby → grep/glob → optional curated pages
```

### 6. Error handling

- No index / empty repo: write a minimal lobby stating that; exit 0 on index with warning  
- Corrupt index: `index` rebuilds; lobby generation failure fails `index`/`update` with a clear diagnostic  
- Missing sqlite3 CLI is irrelevant in-product — generation must live in Rust (port of `gen-lobby.ps1` heuristics), not depend on the eval script

### 7. Testing

- Unit: lobby builder filters noise paths; respects limits; deterministic  
- Fixture repos: tiny Python + tiny Rust trees assert entry + hub + topic lines  
- Golden: lobby line count ≤45; does not include `.worktrees/` or `tests/` hubs  
- Regression: `init` creates `.brief-map/lobby.md`; instruction templates mention lobby  
- Eval smoke: regenerating lobby on flask fixture still contains `sessions` topic hint when `sessions.py` is indexed

### 8. Rollout

1. Implement lobby builder in Rust; call from `index` / `init` / `update`  
2. Switch templates/protocol to lobby-first  
3. Stop linking agents to flat code-map as primary  
4. Keep bundle profile unchanged  
5. Document before/after stories in README (short link)

## Success criteria

- Cold `init` on a medium Python repo produces a lobby that mentions at least one real hub under `src/`  
- Agent instruction block fits lobby-first flow in ≤15 lines  
- Eval tasks E3/E4 style remain solvable from lobby without knowing config/transport key names  
- No requirement that users fill curated pages before lobby is useful  

## Open follow-ups (out of this spec)

- Stronger ranking (PageRank / personalization) if lobby hubs miss real entrypoints  
- Product rename  
- Shrinking MCP tool surface  
- Seeding example decisions in dogfood repo

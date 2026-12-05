# Example-First Eval: What OKF Must Keep

> Goal: decide keep/kill from real tasks, not theory. Dogfood `repo-brief`, then 3 external repos.

## Repos

| Repo | Path | Size (approx) | Role |
|---|---|---|---|
| repo-brief | this checkout | ~164 indexed src files, 1318 symbols | dogfood |
| gitingest | `../okf-eval-repos/gitingest` | ~125 files; index 67/175 | small |
| flask | `../okf-eval-repos/flask` | ~236 files; index 88/1283 | medium |
| MCP python-sdk | `../okf-eval-repos/python-sdk` | ~1726 files; docs sources ~901 | large |

External clones: `C:\Users\Ivan\Documents\ChatGPT\okf-eval-repos\`.

## Modes

| Mode | What the agent gets |
|---|---|
| **A** | Live grep/glob + README only |
| **B** | Current OKF after `init`: empty curated stubs + generated facts + flat `code-map.md` + protocol |
| **C** | Auto lobby from index (`gen-lobby.ps1` → `.brief-map/lobby.md`, ~35–47 lines) + optional durable lessons |

Lobby generator: `docs/superpowers/plans/scripts/gen-lobby.ps1`

## Metrics

- **Hit**: correct primary file(s) within budget
- **Steps**: searches / opens until hit (cap 8)
- **Noise**: wrong files before hit

## Task bank (10)

### repo-brief

| ID | Prompt | Gold | Type |
|---|---|---|---|
| O1 | Where is `repo_brief.get_change_context` implemented? | `crates/repo-brief-adapter-mcp/src/repository.rs` | keyword |
| O2 | Where is repository FTS5/BM25 schema created? | `crates/repo-brief-adapter-sqlite/src/repository.rs` | keyword |
| O3 | Where are crate boundary rules defined/checked? | `.brief-map/boundaries.yaml` + gate.rs | mixed |
| O4 | Where is the local docs/wiki HTTP server? | `crates/repo-brief-adapter-fs/src/web.rs` | fuzzy |
| O5 | Where are agent instruction files written on init? | `crates/repo-brief-adapter-fs/src/instructions.rs` | fuzzy |
| O6 | New adapter crate: which deps allowed? | curated architecture + boundaries | durable |

### External

| ID | Repo | Prompt | Type |
|---|---|---|---|
| E1 | gitingest | CLI entrypoint? | orientation |
| E2 | flask | Where are URL routes registered? | keyword |
| E3 | flask | Where change session cookie defaults? | fuzzy |
| E4 | python-sdk | Server session / transport wiring? | large-tree orientation |

## Results (2026-12-05)

### Scorecard A / B / C

| ID | A | B (cold init / current) | C (lobby) | Winner |
|---|---|---|---|---|
| O1 | hit / 1 | weak (map lists mcp files, no tool name) | weak for exact tool name; hubs point at mcp adapter | **A** |
| O2 | hit / 1 | weak | weak | **A** |
| O3 | hit / 1–2 | **strong** if curated filled (dogfood) | topic hint → gate.rs; still need boundaries text for *policy* | **B curated / C+lesson** |
| O4 | hit / 1 | weak | **strong** topic hint → `web.rs` (0 grep) | **C** |
| O5 | hit / 1 | weak | **strong** topic hint → `instructions.rs` | **C** |
| O6 | fail alone | **strong** curated | needs lesson/boundaries, not lobby alone | **B curated** |
| E1 | hit / 1 | empty stubs | **strong** `main` in `__main__.py` + hubs | **A ≈ C** (C clearer) |
| E2 | hit / 1–2 | empty stubs; code-map ~193 KB | hubs → `app.py` first | **A ≈ C** |
| E3 | hit / 1 (`SESSION_COOKIE`) | empty stubs; no session pointer | **strong** topic → `sessions.py` + `config.py` without knowing key name | **C** |
| E4 | partial / noisy | empty stubs; huge site | **strong** hubs + stdio/sse/HTTP topic hints | **C** |

### Mode B cold-start (external init)

- Curated stubs: “Describe the product purpose here” / “Record architectural constraints here”
- Generated facts: `Languages: Python`, manifests only
- Flat code-map: gitingest ~80 KB, flask ~193 KB
- **Does not help out of the box**

### Mode C lobby artifacts

| Repo | Path | Lines | Notable |
|---|---|---|---|
| gitingest | `../okf-eval-repos/gitingest/.brief-map/lobby.md` | 35 | CLI + server hubs |
| flask | `../okf-eval-repos/flask/.brief-map/lobby.md` | 43 | topic: sessions/config; hub `app.py` |
| python-sdk | `../okf-eval-repos/python-sdk/.brief-map/lobby.md` | 47 | transports + session hubs |
| repo-brief | `docs/superpowers/plans/2026-12-05-lobby-repo-brief.md` | 35 | web/instructions/gate hints |

## Keep / kill (evidence-backed)

| Artifact | Decision | Why |
|---|---|---|
| Auto **lobby** (short, ranked, topic hints) | **KEEP — make default product** | Wins O4/O5/E3/E4; tiny vs code-map |
| Filled **curated constraints** / boundaries | **KEEP** | Only clear win for durable policy (O3/O6) |
| Generated facts in agent context | **KILL** | Never helped |
| Empty curated stubs on init | **KILL / replace with lobby** | Harm product trust |
| Flat `code-map.md` dump | **REPLACE with lobby** | 80–193 KB noise |
| Source FTS as primary nav | **DEFER / bundle-only** | Grep won all keyword tasks |
| Forced update/validate every turn | **SHRINK** | No nav win in this bank |
| Decisions/lessons slot | **KEEP empty-capable** | Needed for O6-class; seed later |
| Workflows / wiki UI | **DEFER** | No task required them |

## Prototype note

`gen-lobby.ps1` is eval-only. Product next step: generate `.brief-map/lobby.md` (or replace `code-map.md`) during `index`/`init`, exclude tests/examples/worktrees, keep ≤45 lines, add filename topic hints.

## Next (after this eval)

1. ~~Write 3 before/after stories~~ → `2026-12-05-before-after-stories.md`
2. ~~Spec: Lobby-first OKF~~ → `../specs/2026-12-05-lobby-first-okf-design.md`
3. After spec approval: implementation plan, then code.
4. Rename / shrink workflows only after lobby-first ships.

## Remeasure (after lobby/hooks/lessons improvements)

See `2026-12-05-usefulness-remeasure.md` (proxy A vs C via `scripts/eval-usefulness.ps1`).
Headline: Mode C **10/10 hits**, **10/10 strong** (incl. O1/O2 topic hints + O6 boundaries).

## Post-implementation smoke (2026-12-05)

- **PASS — Rust product path:** `cargo test -p repo-brief-application --test lobby_render` verifies `lobby::render` (≤45 lines, ranking, noise filters). Persistence is covered by `repo-brief-application` lifecycle tests (`write_lobby_from_index`).
- **Prototype-script smoke (`gen-lobby.ps1` only — not product CLI):** Flask (~44 lines; sessions/`app.py`), gitingest (~36; `__main__.py`), MCP python-sdk (hard-capped ≤45 after script trim; previously mislabeled PASS at 48), dogfood worktree (topic hints for `instructions.rs` / `web.rs` / `gate.rs`).
- **DEFERRED — product CLI smoke:** rebuilding/running `repo-brief-cli` index→lobby awaits a working C toolchain (`gcc`/`dlltool` or MSVC `link.exe`). Do not treat prototype-script output as product verification.

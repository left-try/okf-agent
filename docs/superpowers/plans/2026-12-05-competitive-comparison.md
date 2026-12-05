# Competitive comparison: repo-brief vs peers

Goal: same job-to-be-done — *coding agents find the right place fast and don’t repeat mistakes* — then beat peers on measurable axes.

## Contenders

| Product | Core bet |
|---|---|
| **repo-brief** | Short auto **lobby** + curated decisions/boundaries + validate/gate + cross-agent protocol |
| **Aider repo map** | AST + **PageRank** map sized to token budget (session-local) |
| **Cline Memory Bank** | Persistent markdown hierarchy, read/update every task |
| **context-bank** | Capped memory-bank + `doctor` + searchable decisions (AGENTS.md) |

## Scorecard (design + current product)

| Axis | Aider | Cline MB | context-bank | **repo-brief** | Why |
|---|---|---|---|---|---|
| Auto code orientation | **strong** | weak | weak | **strong** (lobby ≤45 + PageRank hubs) | Aider pioneered; we match ranking + keep short |
| Durable “why” / lessons | none | medium | **strong** | **strong** (decisions + auto-failures) | Searchable, not preloaded |
| Context budget discipline | map tokens | weak (bloats) | **strong** (`doctor`) | **strong** (`doctor.context_health` + `compact`) | Caps on always-on lobby |
| Cross-agent (Cursor/Claude/Codex) | Aider-only | Cline-first | via AGENTS.md | **strong** (adapters + protocol) | Portable `.brief-map/` |
| Policy enforcement | none | none | none | **strong** (boundaries + gate) | Unique |
| Keyword nav | map helps | no | no | lobby topics + grep protocol | Grep still wins exact symbols |
| Eval evidence | anecdotal | anecdotal | doctor metrics | **task-bank remasure** | `eval-usefulness.ps1` |

## Gaps we closed in this pass

1. **Aider**: lobby hubs now ranked with **PageRank** on the import graph (`rank` in lobby).
2. **context-bank**: `repo-brief doctor` reports `context_health` (lobby lines/tokens, auto-lesson count, caps, suggestions).
3. **Cline bloat**: `repo-brief compact` prunes `auto-*.md` to cap and refreshes lobby.

## Closed next (this pass)

| Gap | Peer advantage | Status |
|---|---|---|
| Chat-personalized map | Aider personalizes PageRank to open files | **Done** — `repo-brief lobby --focus <paths>` |
| Token packing of symbols | Aider packs defs into `--map-tokens` | **Done** — `## Key symbols (budget)` + `--map-tokens` |
| Active-task scratchpad | Cline `activeContext.md` | **Done** — capped `repo-brief task --set` in `changes/current.md` |

## Verdict

repo-brief should win when the user wants **portable, git-reviewed orientation + policy** across agents — not a single IDE’s session map, and not an uncapped memory bank.

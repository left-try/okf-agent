# Before / After — three stories that sell Lobby-first OKF

Evidence base: `2026-12-05-example-first-eval.md`. These are the wins worth showing people.

---

## 1. Flask — session cookie defaults (task E3)

**Person:** Engineer new to Flask, asked to tighten session cookies.

### Before (today’s cold OKF / raw agent)

- `repo-brief init` leaves “Describe the product purpose here”.
- Generated facts: `Languages: Python`.
- `code-map.md` ~193 KB of every file and symbol.
- Agent greps or wanders until it learns the magic string `SESSION_COOKIE_*`.
- Eventually finds defaults in `src/flask/app.py` and readers in `src/flask/sessions.py`.

**Feeling:** “This index didn’t help me start.”

### After (Lobby-first)

Agent opens a ~40-line lobby and sees:

- hub: `src/flask/app.py`
- topic: `sessions/cookies → src/flask/sessions.py`
- topic: `config → src/flask/config.py`

It opens the right files **without knowing the config key names**.

**One-liner:** *Orientation without vocabulary.*

---

## 2. MCP python-sdk — transports on a large tree (task E4)

**Person:** Agent dropped into ~1700 files to wire server transport/session.

### Before

- Directory listing helps a little (`src/mcp/server/…`).
- Grep for `stdio_server` / `StreamableHTTP` works if you guess names.
- Cold OKF adds empty stubs and a huge generated wiki — more tokens, same confusion.
- Easy to open the wrong layer (`mcp-types` version dumps, examples, client vs server).

### After

Lobby surfaces:

- hubs: `streamable_http_manager.py`, `session.py`, lowlevel/mcpserver servers
- topics: stdio / SSE / HTTP on **both** client and server paths

Agent picks the server transport path in one glance, then greps inside that neighborhood.

**One-liner:** *A map for the monorepo-sized tree, not a dump of it.*

---

## 3. repo-brief — “where may a new adapter depend?” (task O6)

**Person:** Contributor adding `okf-adapter-foo`.

### Before (grep-only)

- Grep finds `BoundaryRule` and `check_boundaries`, but not the **intent**.
- Easy to wire the adapter the wrong way until CI/gate fails — or to never notice.

### After (lobby + thin curated truth)

- Lobby points at `gate.rs` and “quality/boundary gates”.
- Curated `.brief-map/architecture/index.md` + `.brief-map/boundaries.yaml` state: domain stays pure; adapters don’t depend on CLI; application doesn’t import adapters.

Agent writes the crate in the right layer **first**.

**One-liner:** *Lobby finds the door; curated rules say what you must not break.*

---

## What these stories intentionally do **not** claim

- Lobby does not beat grep when the user already knows the exact symbol (`get_change_context`, `FTS5`).
- Empty auto-generated “Languages: Python” facts are not a feature.
- Workflows, wiki UI, and a heavy every-turn protocol are not required for these wins.

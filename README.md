# repo-brief

Local-first orientation for coding agents.

`repo-brief` gives agents a short **lobby** (where to look), curated **`.brief-map/`** (boundaries and decisions), and a rebuildable index in **`.brief-map-index/`**. Prefer live search for exact symbols — not a giant RAG dump.

Works with Codex, Claude Code, Cursor, Gemini CLI, and anything that reads `AGENTS.md`.

## Install

### One-liner (prebuilt release)

**macOS / Linux**

```bash
curl -fsSL https://raw.githubusercontent.com/left-try/repo-brief/main/scripts/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/left-try/repo-brief/main/scripts/install.ps1 | iex
```

### From source

```bash
cargo install --git https://github.com/left-try/repo-brief.git --locked --bin repo-brief
```

Prebuilt archives are also on [GitHub Releases](https://github.com/left-try/repo-brief/releases).
Winget/Scoop packages are not published yet; use the one-liner or Cargo install above.

## Quick start

```bash
cd your-repo
repo-brief init .
repo-brief doctor .
```

Then open `.brief-map/lobby.md` (or let your agent follow the installed protocol).

### Optional

```bash
# Git hooks (off by default)
repo-brief init . --with-hooks

# Bias lobby toward open files + pack key symbols
repo-brief lobby . --focus src/app.py --map-tokens 400 --write

# Capped active-task scratch (survives sessions, does not bloat context)
repo-brief task . --set "fix session cookies" --file src/sessions.py

# Context budget check / prune auto-lessons
repo-brief doctor .
repo-brief compact .
```

## What you get

| Path | Role |
|---|---|
| `.brief-map/lobby.md` | ≤45-line orientation (hubs, topics, decisions) |
| `.brief-map/decisions/` | Durable lessons (curated + auto on validate/gate fail) |
| `.brief-map/boundaries.yaml` | Import/policy rules enforced by `gate` |
| `.brief-map-index/` | Local SQLite index (gitignored, rebuild anytime) |

`init` writes short protocol blocks into `AGENTS.md`, `CLAUDE.md`, Cursor rules, and `GEMINI.md` without wiping curated text. **Git hooks are opt-in** (`--with-hooks` or `REPO_BRIEF_INSTALL_HOOKS=1`).

## Everyday commands

```bash
repo-brief index .                 # rebuild index + lobby
repo-brief update .                # refresh facts/index/lobby
repo-brief validate .              # knowledge integrity
repo-brief gate . --base <sha>     # PR-sized cognitive debt gate
repo-brief mcp                     # MCP server (repo_brief.* tools)
repo-brief docs serve .            # local wiki UI
```

## Migrate from okf-agent / `.okf/`

```bash
repo-brief init .
```

Migrates `.okf/` → `.brief-map/` and `.okf-index/` → `.brief-map-index/` when only legacy roots exist. MCP tools are `repo_brief.*`; crates are `repo-brief-*`.

## License

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

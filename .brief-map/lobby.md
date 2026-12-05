# Lobby

Short orientation map for agents. Prefer this over dumping the whole index.

## Start here
- `main` in `crates/repo-brief-cli/src/main.rs`
- `run` in `crates/repo-brief-cli/src/commands.rs`

## Active task
- beat Aider focus + symbols
- focus `crates/repo-brief-application/src/lobby.rs`

## High fan-out files (likely hubs)
- crates/repo-brief-application/src/lobby.rs (imports 3, hub 360.00)
- crates/repo-brief-adapter-fs/src/lib.rs (imports 17, hub 170.00)
- crates/repo-brief-application/src/lib.rs (imports 13, hub 130.00)
- crates/repo-brief-cli/src/commands.rs (imports 12, hub 120.00)
- crates/repo-brief-application/src/distill.rs (imports 7, hub 70.00)
- crates/repo-brief-adapter-fs/src/bundle.rs (imports 6, hub 60.00)

## Key symbols (budget)
- `DEFAULT_MAP_TOKENS` · `crates/repo-brief-application/src/lobby.rs`
- `LessonBuckets` · `crates/repo-brief-application/src/lobby.rs`
- `LobbyOptions` · `crates/repo-brief-application/src/lobby.rs`
- `MAX_DECISIONS` · `crates/repo-brief-application/src/lobby.rs`
- `MAX_ENTRIES` · `crates/repo-brief-application/src/lobby.rs`

## Topic hints
- MCP get_change_context / tools → `crates/repo-brief-adapter-mcp/src/repository.rs`
- FTS5/BM25 repository index → `crates/repo-brief-adapter-sqlite/src/repository.rs`
- crate boundary rules → `.brief-map/boundaries.yaml`
- agent instruction writers → `crates/repo-brief-adapter-fs/src/instructions.rs`
- local docs/wiki server → `crates/repo-brief-adapter-fs/src/web.rs`
- quality/boundary gates → `crates/repo-brief-application/src/gate.rs`

## Decisions (read if relevant)
- Lesson: PowerShell `$Args` is reserved → `.brief-map/decisions/2026-12-05-powershell-args-is-reserved.md`
- Lesson: lobby finds neighborhood, not policy → `.brief-map/decisions/2026-12-05-lobby-finds-neighborhood-not-policy.md`
- Lesson: `.okf` is migrate input only → `.brief-map/decisions/2026-12-05-legacy-okf-is-migrate-input-only.md`
- Lesson: repo-brief hooks poison third-party clones → `.brief-map/decisions/2026-12-05-hooks-poison-third-party-clones.md`

## How to search next
1. Grep for the exact symbol or config key.
2. Open one hub file from above before broad exploration.
3. Skim Decisions / Recent failures before repeating a known mistake.

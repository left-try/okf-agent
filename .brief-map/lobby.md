# Lobby

Short orientation map for agents. Prefer this over dumping the whole index.

## Start here
- `main` in `crates/repo-brief-cli/src/main.rs`
- `run` in `crates/repo-brief-cli/src/commands.rs`
- `run` in `crates/repo-brief-cli/src/commands/bundle.rs`
- `run` in `crates/repo-brief-cli/src/commands/docs.rs`
- `run` in `crates/repo-brief-cli/src/commands/index.rs`
- `run` in `crates/repo-brief-cli/src/commands/mcp.rs`
- `run` in `crates/repo-brief-cli/src/commands/run.rs`
- `run` in `crates/repo-brief-cli/src/commands/skills.rs`

## High fan-out files (likely hubs)
- crates/repo-brief-adapter-fs/src/lib.rs (imports 17)
- crates/repo-brief-cli/src/commands.rs (imports 12)
- crates/repo-brief-application/src/lib.rs (imports 11)
- crates/repo-brief-application/src/distill.rs (imports 7)
- crates/repo-brief-adapter-fs/src/bundle.rs (imports 6)
- crates/repo-brief-adapter-fs/src/docs.rs (imports 6)
- crates/repo-brief-domain/src/lib.rs (imports 6)
- crates/repo-brief-adapter-fs/src/lifecycle.rs (imports 5)

## Topic hints
- agent instruction writers → `crates/repo-brief-adapter-fs/src/instructions.rs`
- local docs/wiki server → `crates/repo-brief-adapter-fs/src/web.rs`
- quality/boundary gates → `crates/repo-brief-application/src/gate.rs`
- quality/boundary gates → `crates/repo-brief-domain/src/gate.rs`

## Lessons (read if relevant)
- Lesson: PowerShell `$Args` is reserved → `.brief-map/decisions/2026-12-05-powershell-args-is-reserved.md`
- Lesson: lobby finds neighborhood, not policy → `.brief-map/decisions/2026-12-05-lobby-finds-neighborhood-not-policy.md`
- Lesson: `.okf` is migrate input only → `.brief-map/decisions/2026-12-05-legacy-okf-is-migrate-input-only.md`
- Lesson: repo-brief hooks poison third-party clones → `.brief-map/decisions/2026-12-05-hooks-poison-third-party-clones.md`
- Auto-record lessons after validate/gate failures → `.brief-map/decisions/2026-12-05-auto-lessons-on-validate-gate-fail.md`

## How to search next
1. Grep for the exact symbol or config key.
2. Open one hub file from above before broad exploration.
3. Skim `.brief-map/decisions/` lessons before repeating a known mistake.

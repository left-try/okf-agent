# Lobby — lobby-first

Short orientation map for agents. Prefer this over dumping the whole index.

## Start here
- `main` in `crates/repo-brief-cli/src/main.rs`
- `Cli` in `crates/repo-brief-cli/src/commands.rs`
- `run` in `crates/repo-brief-cli/src/commands.rs`
- `run` in `crates/repo-brief-cli/src/commands/bundle.rs`
- `run` in `crates/repo-brief-cli/src/commands/docs.rs`
- `run` in `crates/repo-brief-cli/src/commands/index.rs`
- `run` in `crates/repo-brief-cli/src/commands/mcp.rs`
- `run` in `crates/repo-brief-cli/src/commands/run.rs`

## High fan-out files (likely hubs)
- crates/repo-brief-adapter-fs/src/lib.rs (imports 17)
- crates/repo-brief-cli/src/commands.rs (imports 12)
- crates/repo-brief-application/src/lib.rs (imports 8)
- crates/repo-brief-adapter-fs/src/bundle.rs (imports 6)
- crates/repo-brief-adapter-fs/src/docs.rs (imports 6)
- crates/repo-brief-adapter-fs/src/lifecycle.rs (imports 5)
- crates/repo-brief-adapter-fs/src/web.rs (imports 5)
- crates/repo-brief-adapter-mcp/src/repository.rs (imports 5)

## Topic hints
- agent instruction writers → `crates/repo-brief-adapter-fs/src/instructions.rs`
- local docs/wiki server → `crates/repo-brief-adapter-fs/src/web.rs`
- quality/boundary gates → `crates/repo-brief-application/src/gate.rs`
- quality/boundary gates → `crates/repo-brief-domain/src/gate.rs`

## How to search next
1. Grep for the exact symbol or config key.
2. Open one hub file from above before broad exploration.
3. Do not trust empty curated stubs; add lessons only when durable.


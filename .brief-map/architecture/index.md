# Architecture

<!-- brief:generated:start -->
## Generated facts
- Manifests: Cargo.toml
<!-- brief:generated:end -->

## Curated constraints
- `repo-brief-domain`: Pure domain models, graph algorithms (`petgraph`), gate policies. Must not depend on any adapter or application layer.
- `repo-brief-application`: Use cases, ports, and lifecycle orchestration.
- `repo-brief-adapter-sqlite`: Embedded SQLite storage for FTS5 BM25 search and source code symbol/import persistence.
- `repo-brief-adapter-fs`: File system discovery, template rendering, and boundary configuration loading.
- `repo-brief-adapter-git`: Git command wrapper for diff and status detection.
- `repo-brief-adapter-mcp`: Model Context Protocol server exposing OKF tools to coding agents.
- `repo-brief-cli`: CLI binary with clap commands.

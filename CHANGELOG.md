# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-05

Stable lobby-first production release. This is the first release covered by the 1.x compatibility policy.

### Added
- Production CLI and MCP pipeline guidance and the 1.x compatibility and support policy
- Tag-time release verification for formatting, workspace tests, Clippy, and Cargo version/tag consistency
- SHA-256 release checksums and signed GitHub build provenance attestations for platform archives
- Version-pinned installers that verify release checksums before installation

### Changed
- The workspace packages and binary are versioned at 1.0.0
- Legacy `okf-agent` executable fallback and `OKF_DISABLE_UPDATE_CHECK` alias removed; one-way `.okf/` data migration remains supported

## [0.6.0] - 2026-12-05

Lobby-first product release. Renamed from `okf-agent` / `.okf/` to `repo-brief` / `.brief-map/`.

### Added
- Auto-generated `.brief-map/lobby.md` (≤45 lines) on `index` / `init` / `update`
- `repo-brief lobby` with `--focus`, `--map-tokens`, and `--write`
- `repo-brief task` capped active-task scratch in `.brief-map/changes/current.md`
- `repo-brief compact` to prune auto-failure lessons and refresh lobby
- `doctor.context_health` budget metrics (lobby tokens, auto-lesson caps)
- PageRank / fan-out hub ranking and key-symbol strip under a token budget
- Auto-lessons on failed `validate` / `gate` (opt out: `REPO_BRIEF_DISABLE_AUTO_LESSONS`)
- Decisions vs Recent failures sections in lobby
- Usefulness eval harness: `scripts/eval-usefulness.ps1`

### Changed
- Knowledge root: `.okf/` → `.brief-map/` (legacy paths migrate on `init`)
- Index root: `.okf-index/` → `.brief-map-index/`
- Crates / MCP: `okf-*` / `okf.*` → `repo-brief-*` / `repo_brief.*`
- Primary binary: `repo-brief` only (no `okf-agent` alias)
- Git hooks are **opt-in**: `repo-brief init --with-hooks` or `REPO_BRIEF_INSTALL_HOOKS=1`
- Agent protocol points at lobby-first orientation

### Migration
```text
repo-brief init .
```
Migrates `.okf/` → `.brief-map/` when only legacy roots exist. Re-run `repo-brief index .` after upgrade.

## [0.5.1] - 2026-12-03

Dependency bumps and local agent memory ranking fixes (pre-rename `okf-agent` line).

## [0.5.0] - 2026-12-03

See GitHub release notes.

[0.6.0]: https://github.com/left-try/repo-brief/releases/tag/v0.6.0
[1.0.0]: https://github.com/left-try/repo-brief/releases/tag/v1.0.0
[0.5.1]: https://github.com/left-try/repo-brief/releases/tag/v0.5.1
[0.5.0]: https://github.com/left-try/repo-brief/releases/tag/v0.5.0

# OKF Insight Setup Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let `okf-agent` install and manage the local Stovo Insight memory sidecar and register it in Codex or Claude Code MCP without damaging other client settings.

**Architecture:** Add `okf-agent insight setup|status|remove`. Setup checks for uv and selected client CLIs, installs the pinned `stovo-insight-memory` distribution before changing client state, and uses each official CLI to configure/remove a global user-scoped stdio server. For the local pilot before package-index publication, `setup --source <embedded-dir>` installs and registers the sidecar from a validated local checkout. The SQLite database is outside the repository and remains after unregistering the server.

**Tech Stack:** Rust, Clap, std::process, uv tool runner, Codex CLI, Claude Code CLI, Cargo integration tests.

**Spec:** [Insight Lite sidecar design](../../../../stovo-intelligence/docs/implementation/phase-10-embedded-memory-design.md)

## Global Constraints

- Only support Codex and Claude Code in this milestone; `--client all` targets installed clients and does not fail because another supported client is absent.
- Require `uv` only when installing the companion; use a pinned `stovo-insight-memory` version and fail without editing client config when installation fails.
- Use official MCP CLI commands: `codex mcp add <name> -- uv tool run --from stovo-insight-memory==<version> stovo-insight-memory`; `claude mcp add --scope user --transport stdio <name> -- uv tool run --from stovo-insight-memory==<version> stovo-insight-memory`.
- Use `codex mcp list/remove` and `claude mcp list/remove` for status/unregister; do not hand-edit user TOML/JSON config.
- Preserve local memory data on `remove`; no shell installer, remote listener, web process, or external publication.

## Review Focus

- Missing `uv` or client executables must produce actionable diagnostics without partial MCP configuration.
- Failed package installation must leave Codex and Claude configuration untouched.
- Existing unrelated MCP entries must survive setup, status, and remove because the official client CLI owns the config format.
- Repeated setup must not create duplicate servers; a same-name conflicting server must be reported rather than silently overwritten.
- Uninstalling/unregistering must never delete the SQLite database.

## Files and Responsibilities

- `crates/okf-cli/src/commands.rs`: register the `insight` command group.
- `crates/okf-cli/src/commands/insight.rs`: parse setup/status/remove args and report results.
- `crates/okf-application/src/insight_setup.rs`: install/discover the pinned sidecar and execute client commands behind an injectable process-runner interface.
- `$XDG_CONFIG_HOME/okf-agent/insight.json` (or the platform equivalent): local ownership record for the server name, installed version, and configured clients; never stores memory text.
- `crates/okf-cli/tests/insight_setup.rs`: CLI/process contract tests with fake executables and temporary config roots.
- `crates/okf-adapter-fs/src/instructions.rs`: tell installed agents to use Insight memory when available, save only when explicitly requested, and use current-repository project scope.
- `README.md`: installation, setup/status/remove, version update, and offline behavior.

## Tasks

## Task 1: CLI contract and safe setup orchestration

- [x] Add tests for uv preflight, installation order/failure, selected installed clients, idempotency, unowned conflicts, status, data-preserving remove, and official Codex/Claude argument forms.
- [x] Run `cargo test --locked -p okf-application --test insight_setup`; initial failure confirmed the absent application API. Add CLI integration tests for command surface and capability reporting.
- [x] Implement `InsightArgs` with `Setup { client: all|codex|claude }`, `Status`, and `Remove { client: all|codex|claude }`; use an injectable process runner. Persist only OKF ownership metadata in the user config directory and refuse same-name entries without that marker.
- [x] Pin the companion version in one constant; install with `uv tool install --upgrade --from stovo-insight-memory==<version> stovo-insight-memory`, verify the executable, then register through official client CLI argument vectors.
- [x] Status lists package version and supported clients; remove unregisters only managed servers and leaves the DB intact.
- [x] Focused CLI tests (3), orchestration tests (9), generated-file tests (7), and `cargo fmt --all --check` passed.

## Task 2: Installed guidance and user documentation

- [x] Add instruction test `installed_protocol_mentions_optional_insight_memory_and_explicit_writes`; assert scope guidance without requiring the feature for normal OKF operation.
- [x] Update `PROTOCOL` and README with setup/status/remove commands, pinned version behavior, uv prerequisite, supported clients, and offline behavior.
- [x] Run generated-file (7 tests), CLI (3 tests), focused application tests, formatting, `okf-agent update`, `okf-agent validate`, and `okf-agent docs build/check`; all passed.

## Task 3: Cross-project local smoke test

- [x] Reuse the embedded package's temporary-directory MCP stdio subprocess tests, which run initialize/list/save/search/delete without Postgres or Redis; final stdio smoke: 3 passed.
- [x] Verify both Codex and Claude argument arrays point at the same pinned package (application test), and embedded cross-root checks confirm distinct project scope plus shared global scope.
- [x] Run the embedded SQLite suite (8 tests), stdio smoke (3 tests), CLI tests (3), application setup tests (9), and generated-file tests (7); document package-index/uv availability as the installer limit.

## Interface

```text
okf-agent insight setup [--client all|codex|claude]
okf-agent insight setup [--client all|codex|claude] --source <embedded-dir>
okf-agent insight status
okf-agent insight remove [--client all|codex|claude]
```

## Verification

Run `cargo test --locked -p okf-cli --test insight_setup`, `cargo test --locked -p okf-adapter-fs --test generated_files`, `cargo fmt --all --check`, the embedded Insight tests, and the stdio smoke test. A successful setup installs before registering MCP and modifies client config only via the client's CLI.

## Execution Notes

- Implement natively in this Orchestrator-managed session; do not delegate tasks.
- The companion distribution is versioned and local; do not publish it or push changes without explicit authorization.
- The package is not currently present in PyPI; the source checkout option is the working pilot path and avoids hosted Insight entirely.
- Package publication remains a separate, explicitly authorized release step. The pinned registry installer remains available once the package is released.

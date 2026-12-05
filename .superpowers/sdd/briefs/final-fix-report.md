# Final Fix Report — Lobby-first Important findings

Date: 2026-12-05

## Fixes

1. **Protocol upgrade for existing installs**
   - `append_protocol` now replaces a stale `## OKF Repository Protocol` section via `repo_brief_application::protocol_upgrade`.
   - Existing `.cursor/rules/repo-brief.mdc` is rewritten to `CURSOR_RULE+PROTOCOL` when the protocol differs.
   - Pure helper tests: `cargo test -p repo-brief-application --lib protocol_upgrade` (4/4).
   - Adapter integration test added for stale upgrade (blocked here by missing `dlltool` when linking `repo-brief-adapter-fs`).
   - Dogfood: refreshed `AGENTS.md` / `CLAUDE.md` / `GEMINI.md` / `.cursor/rules/repo-brief.mdc` / `.claude/rules/repo-brief.md`; `.brief-map/index.md` points at lobby; `.brief-map/lobby.md` written via fixed `gen-lobby.ps1` (product CLI rebuild blocked).

2. **Basename entry flooding**
   - Interesting basename files admit interesting symbols only, or at most one synthetic basename entry when none exist.
   - Regression tests in `lobby_render` (8/8 including two new cases).

3. **Smoke honesty**
   - Eval post-implementation section labels `gen-lobby.ps1` as prototype-script smoke; Rust product path = `lobby_render` + lifecycle write tests; product CLI deferred.
   - `gen-lobby.ps1` hard-caps ≤45 (drops Frequently imported first) and mirrors synthetic basename entry rule.

4. **Generated facts**
   - Left `refresh_generated` as-is for this fix wave.
   - Note: agent protocol no longer points agents at those generated facts (intentional partial mitigation).

## Verification

- `cargo test -p repo-brief-application --lib protocol_upgrade`: PASS (4)
- `cargo test -p repo-brief-application --test lobby_render`: PASS (8)
- `repo-brief validate .`: PASS
- `repo-brief-adapter-fs` lib/integration tests: not runnable here (`dlltool.exe` / C toolchain missing)

## Concerns

- Product `repo-brief-cli` lobby write path still unverified on this host (toolchain).
- Dogfood `.brief-map/lobby.md` came from prototype script, not Rust `write_lobby_from_index`.
- Aikido MCP unavailable for post-change SAST scan.

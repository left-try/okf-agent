## Summary
- Lobby-first orientation: generate short machine-owned `.brief-map/lobby.md` on `index` / `init` / `update` (hubs + topic hints instead of empty stubs / flat code-map dumps).
- Agent protocol: lobby → live grep → sparse curated rules; upgrades stale PROTOCOL text on existing installs (keeps `run-context.md` guidance from current main).
- Non-fatal validate warning when curated architecture still has the placeholder; README + operator docs.
- `scripts/migrate-lobby-first.ps1` + release/migrate notes for old client repos after CLI upgrade.

## Release after merge
1. Merge this PR.
2. Bump version / tag `vX.Y.Z` and publish GitHub Release (or document `cargo install --git`).
3. Smoke on a host with a C toolchain: `repo-brief index .` creates `.brief-map/lobby.md`; instruction files mention lobby.

Details: `docs/superpowers/plans/2026-12-05-lobby-first-release-and-migrate.md`

## Old clients
Upgrade CLI first, then per repo:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/migrate-lobby-first.ps1 -RepoRoot .
# optional: -PurgeIndex  -DryRun
```

Equivalent: `repo-brief init .` then `repo-brief validate .`. Curated `.brief-map` content is preserved; optional `-PurgeIndex` only wipes rebuildable `.brief-map-index/`.

## Rename
- Binary primary name: `repo-brief` (deprecated alias `okf-agent` still ships).
- GitHub repo: `left-try/repo-brief`.
- Knowledge path: `.brief-map/` (from `.okf/`); index: `.brief-map-index/` (from `.okf-index/`).
- Crates `okf-*` / MCP `okf.*` deferred.

## Test plan
- [x] `cargo test -p okf-application --test lobby_render` (8 tests)
- [x] Application lifecycle overwrite/failure coverage
- [ ] `cargo test -p okf-cli` on MSVC/MinGW host
- [ ] Run migrate script on an old checkout after installing new CLI
- [ ] Confirm curated `.brief-map` pages survive migrate

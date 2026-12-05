# Lobby-first: release, client migrate, rename

## After this PR merges

### 1. Cut a release (binary clients)

1. Merge `feat/lobby-first` → `main`.
2. Bump version in workspace `Cargo.toml` / changelog if you maintain one (current workspace version is still `0.3.x` until you bump).
3. Tag: `git tag vX.Y.Z && git push origin vX.Y.Z` (or GitHub Release UI).
4. Ensure CI publishes GitHub Release assets / `cargo install` path stays documented in README.
5. Smoke on a toolchain-capable host:
   ```powershell
   cargo install --git https://github.com/left-try/repo-brief.git --locked --bin repo-brief
   repo-brief index .
   Test-Path .okf/lobby.md
   Select-String -Path AGENTS.md -Pattern "lobby.md"
   ```

### 2. What old clients must do

Installed CLI alone is not enough: each **repository** must refresh local knowledge + agent instruction files.

**Minimum (recommended) — one script:**

```powershell
# from a checkout of the new release / this repo scripts/
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/migrate-lobby-first.ps1 -RepoRoot .
```

**Manual equivalent:**

```powershell
repo-brief index .          # rebuilds index + writes .okf/lobby.md (new CLI)
repo-brief init .           # idempotent; upgrades PROTOCOL in AGENTS/CLAUDE/Cursor/Gemini
repo-brief validate .
```

What changes in the repo:

| Artifact | Action |
|---|---|
| `.okf/lobby.md` | Created/overwritten (machine-owned) |
| `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursor/rules/okf.mdc`, `.claude/rules/okf.md` | Protocol section replaced with lobby-first text |
| `.okf/index.md` | Points at `lobby.md` on fresh templates; existing index may need the script’s index rewrite |
| Curated `.okf/architecture/*`, decisions, `boundaries.yaml` | **Kept** |
| Flat wiki `code-map.md` under `.okf-index/site/` | Still generated if you `docs build`; agents should prefer lobby |

What we do **not** delete by default:

- Curated Markdown and decisions (human-owned)
- `.okf-index/` (rebuildable; optional wipe in script with `-PurgeIndex`)

### 3. Optional purge flags

`scripts/migrate-lobby-first.ps1` supports:

- `-PurgeIndex` — delete `.okf-index/` then re-index (cleanest local cache)
- `-PurgeGeneratedSite` — remove `.okf-index/site/` only
- `-DryRun` — print actions only

Do **not** auto-delete curated `.okf/**` unless the user later asks for a rename migration that relocates the whole knowledge root.

### 4. Product rename status (`repo-brief`)

Done in this milestone:

- Primary binary: `repo-brief`
- Deprecated alias binary: `okf-agent` (ships in the same release archive)
- GitHub repository: `left-try/repo-brief` (old `okf-agent` URL redirects)

Still deferred (separate path migration):

- Knowledge root stays `.okf/`
- Crates stay `okf-*`
- Bundle profile contract id stays `okf-agent.bundle`
- MCP tool names stay `okf.*` until clients are migrated

Later: optional migrate that relocates `.okf` → a new root and rewrites instruction/hook paths in one breaking release.

## Quick checklist for maintainers

- [ ] PR merged
- [ ] Version bump + tag
- [ ] Release notes mention: lobby.md, protocol upgrade, migrate script, `repo-brief` rename + `okf-agent` alias
- [ ] Run migrate script on dogfood repos
- [ ] Track `.okf/` path migration as a separate issue/milestone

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
   Test-Path .brief-map/lobby.md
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
repo-brief index .          # rebuilds index + writes .brief-map/lobby.md (new CLI)
repo-brief init .           # idempotent; upgrades PROTOCOL in AGENTS/CLAUDE/Cursor/Gemini
repo-brief validate .
```

What changes in the repo:

| Artifact | Action |
|---|---|
| `.brief-map/lobby.md` | Created/overwritten (machine-owned) |
| `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursor/rules/repo-brief.mdc`, `.claude/rules/repo-brief.md` | Protocol section replaced with lobby-first text |
| `.brief-map/index.md` | Points at `lobby.md` on fresh templates; existing index may need the script’s index rewrite |
| Curated `.brief-map/architecture/*`, decisions, `boundaries.yaml` | **Kept** |
| Flat wiki `code-map.md` under `.brief-map-index/site/` | Still generated if you `docs build`; agents should prefer lobby |

What we do **not** delete by default:

- Curated Markdown and decisions (human-owned)
- `.brief-map-index/` (rebuildable; optional wipe in script with `-PurgeIndex`)

### 3. Optional purge flags

`scripts/migrate-lobby-first.ps1` supports:

- `-PurgeIndex` — delete `.brief-map-index/` then re-index (cleanest local cache)
- `-PurgeGeneratedSite` — remove `.brief-map-index/site/` only
- `-DryRun` — print actions only

Do **not** auto-delete curated `.brief-map/**` unless the user later asks for a rename migration that relocates the whole knowledge root.

### 4. Product rename status (`repo-brief`)

Done in this milestone:

- Primary binary: `repo-brief` (no `okf-agent` alias)
- GitHub repository: `left-try/repo-brief` (old `okf-agent` URL redirects)
- Crates: `repo-brief-*`
- MCP tools: `repo_brief.*`
- Bundle contract id: `repo-brief.bundle`
- Knowledge path: `.okf/` → `.brief-map/`, `.okf-index/` → `.brief-map-index/`
- Auto-migrate on `init` when only legacy dirs exist; migrate script also renames them
- Instruction rules: `.cursor/rules/repo-brief.mdc`, `.claude/rules/repo-brief.md`

## Quick checklist for maintainers

- [ ] PR merged
- [ ] Version bump + tag
- [ ] Release notes mention: lobby.md, protocol upgrade, migrate script, full `repo-brief` / `.brief-map` rename
- [ ] Run migrate script on dogfood repos
- [ ] Tell MCP clients to switch from `okf.*` to `repo_brief.*`

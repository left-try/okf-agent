# Lobby-first: release, client migrate, rename

## After this PR merges

### 1. Cut a release (binary clients)

1. Merge `feat/lobby-first` → `main`.
2. Bump version in workspace `Cargo.toml` / changelog if you maintain one (current workspace version is still `0.3.x` until you bump).
3. Tag: `git tag vX.Y.Z && git push origin vX.Y.Z` (or GitHub Release UI).
4. Ensure CI publishes GitHub Release assets / `cargo install` path stays documented in README.
5. Smoke on a toolchain-capable host:
   ```powershell
   cargo install --git https://github.com/left-try/okf-agent.git --locked --bin okf-agent
   okf-agent index .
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
okf-agent index .          # rebuilds index + writes .okf/lobby.md (new CLI)
okf-agent init .           # idempotent; upgrades PROTOCOL in AGENTS/CLAUDE/Cursor/Gemini
okf-agent validate .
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

### 4. Repo rename (separate from lobby-first)

Lobby-first does **not** remove the OKF brand from the product:

- Binary still `okf-agent`
- Knowledge root still `.okf/`
- Crates still `okf-*`
- GitHub repo still `okf-agent`

Treat **rename** as a later milestone (new name, path prefix, crate rename, redirects). Suggested sequence after lobby-first is stable:

1. Pick the public name (e.g. lobby-agent / repo-lobby / orient).
2. Add a compatibility shim: old CLI name → new, or `migrate` that rewrites `.okf` → new dir and instruction filenames.
3. Rename GitHub repo + update `cargo install --git` URLs.
4. Publish one “breaking rename” release with a dedicated migrate script that moves/rewrites paths.

Do not fold full rename into the lobby-first release — it multiplies breakage for little gain while the orientation model is still landing.

## Quick checklist for maintainers

- [ ] PR merged
- [ ] Version bump + tag
- [ ] Release notes mention: lobby.md, protocol upgrade, migrate script
- [ ] Run migrate script on dogfood repos
- [ ] Track rename as a separate issue/milestone

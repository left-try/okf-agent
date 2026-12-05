# repo-brief

`repo-brief` orients coding agents in a repository: compact lobby first, curated `.brief-map/` for boundaries and decisions, live search for exact symbols, and a rebuildable local index in `.brief-map-index/`. Same lifecycle for Codex, Claude Code, Cursor, Gemini CLI, and any agent that follows repository instructions.

Renamed from `okf-agent` / `.okf/`. `init` migrates `.okf/` → `.brief-map/` (and `.okf-index/` → `.brief-map-index/`) when only the legacy paths exist. MCP tools are `repo_brief.*`; crates are `repo-brief-*`.

## Start with the Lobby

Agents should read `.brief-map/lobby.md` first for a compact orientation to the repository.
Use curated `.brief-map/` pages for intent and constraints, then search code within the relevant neighborhood.
The generated `code-map.md` remains available as a deeper inventory for humans and exhaustive lookup.
See the [before/after stories](docs/superpowers/plans/2026-12-05-before-after-stories.md) for concrete lobby-first examples.

## Install

The supported `repo-brief` CLI is the Rust binary. Install it from the repository with a Rust toolchain:

```powershell
cargo install --git https://github.com/left-try/repo-brief.git --locked --bin repo-brief
```

Check the GitHub Releases page for prebuilt binaries. When a matching binary is not available, install directly from the repository with Cargo as shown above.

## Commands

For pull requests, use `repo-brief gate . --base <base-sha> --head <head-sha>` with both commits and their common ancestor available locally. Gate compares the head with that common ancestor, matching the pull request diff. Without `--base`, gate checks local uncommitted changes as before. The workflow templates require v0.4.1 or later.

From a checkout, build and run the Rust CLI with:

```powershell
cargo run --locked -- index .
cargo run --locked -- workflow show .
cargo run --locked -- workflow resolve . --type feature --risk strict
cargo run --locked -- docs build .
cargo run --locked -- docs check .
cargo run --locked -- run codex . --no-launch
cargo run --locked -- skills doctor
cargo run --locked -- bundle index --root .\training --index-root .\training-index
cargo run --locked -- bundle search "lesson objectives" --root .\training --index-root .\training-index
```

`index` only builds the disposable index and does not initialize `.brief-map/` or change `.gitignore`; use `init` for repository setup. The Rust index uses `.brief-map-index/knowledge.sqlite3` as its disposable local index. `init` creates it, builds the local wiki, and adds `.brief-map-index/` to `.gitignore` while preserving existing content.

Build with `--features watcher` to have `run <agent>` refresh the index while the client runs. The MCP server is included in standard builds; install with `cargo install --git https://github.com/left-try/repo-brief.git --locked --bin repo-brief`. Repository mode defaults to `--repo .`; bundle mode requires both `--root` and `--index-root`.

The repository MCP server checks GitHub's latest release in the background on startup and every 24 hours while it runs. When a newer stable version is found, subsequent `repo_brief.get_change_context` responses include an `update_notice` for the coding agent. Repository CLI commands `index`, `update`, `validate`, and `doctor` also check at most daily and print notices to stderr only when it is an interactive terminal, without changing JSON output. A check uses `curl` if available and has a three-second timeout. It sends no repository contents and does not install updates; offline or failed checks are silent. Set `REPO_BRIEF_DISABLE_UPDATE_CHECK` to disable it. Bundle-profile commands do not perform this check.

## One-Time User Setup

After installing the CLI, users run this once inside each repository:

```powershell
repo-brief init .
```

It creates `.brief-map/`, builds the local index and local wiki, installs Git hooks where they are safe to install, and writes native repository instructions for each supported client:

- `AGENTS.md` for Codex and generic agents
- `CLAUDE.md` and `.claude/rules/repo-brief.md` for Claude Code
- `.cursor/rules/repo-brief.mdc` for Cursor
- `GEMINI.md` for Gemini CLI

Existing instruction files are preserved and receive one OKF protocol block. Existing non-OKF Git hooks are left untouched.

Initialization adds `.brief-map-index/` to the repository's `.gitignore` so the rebuildable local index stays out of version control. Existing `.gitignore` content is preserved.

The Rust `repo-brief` CLI includes the `docs` and `bundle` command groups and the `init --profiles` option documented below. Reinstall with `cargo install --git https://github.com/left-try/repo-brief.git --locked --bin repo-brief` to receive the current commands.

The wiki is generated into `.brief-map-index/site/`, which is local and rebuildable. It has a page list, project facts, copies of `.brief-map/` Markdown pages, and simple text search. Start the read-only local web UI with:

```powershell
repo-brief docs serve .
```

It binds to `127.0.0.1` by default. To rebuild or check the generated pages explicitly:

```powershell
repo-brief docs build .
repo-brief docs check .
```

`repo-brief update .` refreshes repository facts and the SQLite index. Its JSON response reports changed files from the working tree, staging area, and untracked files, or the paths supplied with `--changed-files`. Task-specific lists are not written to `.brief-map/changes/current.md`, so parallel branches do not conflict on generated change lists. Committed branch changes are not included unless passed explicitly. If the local wiki has already been created, `update` rebuilds it too. `repo-brief validate .` checks for stale wiki output, and the generated pre-push hook runs validation. A stale or corrupted generated site makes validation fail; rebuild it with `repo-brief docs build .`.

The generated site is not published or pushed to GitHub. `.brief-map/` remains the source of truth. The site includes deterministic project facts and mirrors curated Markdown pages; it does not invent architectural explanations.

## Standalone OKF Markdown Bundles

The `bundle` profile indexes an arbitrary Markdown corpus without requiring Git. It keeps source files read-only and stores its SQLite/FTS index only in the explicitly supplied index directory. It does not create `.brief-map/`, repository instructions, workflow policy, or hooks.

Run `bundle index` before searching: the repository index built by `repo-brief index` contains source code and is separate from the Markdown bundle index. New bundle indexes use `bundle.sqlite3` in the chosen index directory, so the two profiles can share a directory. Existing bundle indexes remain usable.

~~~powershell
repo-brief bundle index --root .\training --index-root .\training-index
repo-brief bundle search "lesson objectives" --root .\training --index-root .\training-index
repo-brief bundle backlinks courses\intro.md --root .\training --index-root .\training-index
repo-brief bundle neighborhood courses\intro.md --depth 2 --root .\training --index-root .\training-index
repo-brief bundle validate --root .\training --index-root .\training-index
repo-brief bundle export --root .\training --index-root .\training-index
~~~

Search results are ordered by SQLite FTS5 relevance, with title matches weighted more heavily and paths used to break ties. This profile reads OKF v0.2 YAML frontmatter, indexes titles, types, aliases, full metadata, Markdown body, source provenance, and directed Markdown links. Unknown types and fields are retained. Existing non-Markdown files and directories are recorded with asset status and do not create graph edges. Broken or ambiguous links are reported as diagnostics and do not fail standard OKF conformance. Relative links, bundle-root links beginning with `/`, escaped or percent-encoded spaces, anchors, image links, fenced code, and optional `[[wikilinks]]` are supported. The `update` command is an alias for reindexing and never writes to corpus Markdown, so hand edits remain the source of truth. `bundle index`, `bundle update`, and `bundle validate` return exit code 1 when the source has conformance errors; warnings do not change a successful exit status. `bundle export` returns nodes, directed links, provenance, and the latest validation result as JSON.

Expose the same API over MCP with `repo-brief mcp --profile bundle --root <bundle> --index-root <index>`. The repository MCP and commands remain on their existing profile. Consumers such as ConceptLoom can use the bundle CLI/MCP contract without installing repository adapters.

The source index currently scans `.py`, `.js`, `.ts`, `.tsx`, `.jsx`, `.go`, `.rs`, `.java`, `.cs`, `.rb`, and `.php` files. It also indexes `pyproject.toml`, `requirements.txt`, `package.json`, `go.mod`, `Cargo.toml`, `pom.xml`, `Dockerfile`, `docker-compose.yml`, and `.env.example`. Language facts are inferred from Python, Node.js, Go, Rust, and Maven manifests; the current framework hint is Node.js for `package.json`.

For Codex users, the optional global installer activates OKF automatically for future repository tasks:

```powershell
repo-brief install
```

Restart Codex afterwards. For Claude Code, Cursor, and Gemini CLI, the project-native files created by `init` are loaded whenever the user opens that repository.

`repo-brief run <agent>` prepares the repository and can launch the named client. It writes the project-native instructions, but the computed context in its JSON payload is not injected into the launched client. Configure the MCP server in a client to expose context retrieval and update tools directly.

## Adaptive Development Workflows

Workflow profiles are optional. Install the starter SDD, TDD, and GTDD policy when initializing a repository:

~~~powershell
repo-brief init . --profiles sdd,tdd,gtdd
~~~

Initialization preserves existing curated workflow files. Without the profiles option, existing initialization behavior is unchanged and no workflow configuration is installed. The optional configuration lives in .brief-map/workflows/config.json; .brief-map/workflows/active.md explains how agents select only relevant profile and role guidance.

Classify changes by intent as feature, bugfix, hotfix, docs, tests, refactor, or maintenance. Assess rigor independently as light, standard, or strict, based on ambiguity, affected components, statefulness, security/data impact, reversibility, production exposure, and test confidence. Use --high-impact to force strict rigor for security, data, money, or production risk. Typical starting points are SDD + TDD for features, regression-first TDD for bug fixes, and light factual/link checks for prose-only docs. Strict work adds an explicit behavior contract and broader verification. Urgency never waives critical checks.

Inspect policy or resolve an explicit assessment without changing repository state:

~~~powershell
repo-brief workflow show .
repo-brief workflow explain . --type bugfix --risk standard
repo-brief workflow resolve . --type feature --risk strict --stateful --execution single-agent
~~~

CLI and MCP use the same resolver. The task assessment is explicit; OKF does not infer arbitrary task semantics from prose. Independent GTDD requires separate coder, tester, and auditor contexts plus controlled handoffs. Until an executor provides those capabilities, resolution reports a single-agent adversarial review fallback. Installing GTDD profile documents does not create independent execution. OKF knowledge validation checks repository knowledge integrity and does not prove application tests passed.

## Optional External Skills

OKF can provision selected third-party Codex plugins without vendoring their files. The built-in `default` profile installs [Matt Pocock's engineering skills](https://github.com/mattpocock/skills) and [Ponytail](https://github.com/DietrichGebert/ponytail) through their official Codex plugin marketplaces:

~~~powershell
repo-brief skills apply default
repo-brief skills doctor
~~~

This command requires the Codex CLI on `PATH` and uses `codex plugin marketplace add` and `codex plugin add`. It changes the user's Codex plugin setup, not the project. Start a new Codex task after installation. Ponytail includes lifecycle hooks; inspect and trust those hooks in Codex before enabling them. The external plugins update through Codex's marketplace/plugin lifecycle and are not pinned by OKF. To refresh marketplace sources manually, use `codex plugin marketplace upgrade`.

## Pasteable Agent Setup Prompt

Users can paste this into any terminal-capable coding agent after replacing the GitHub URL:

```text
Install OKF Repository Brain with Cargo, then run `repo-brief init .` in this repository. Do not overwrite existing agent instruction files or existing non-OKF Git hooks. After setup, run `repo-brief validate .` and report the generated adapter files.
```

Once initialized, the repository carries its own setup; collaborators only need the `repo-brief` CLI installed. `.brief-map/` is committed, while `.brief-map-index/` is local and can be deleted and rebuilt.

## Generate Human-Facing Documentation

The default local wiki is created by `init` and refreshed by `update` after it has been built once. To create a Markdown reference at another location on request, pass an output directory:

```powershell
repo-brief docs build . --output docs/reference
repo-brief docs check . --output docs/reference
```

`docs build` refreshes the SQLite index and writes a wiki with a page list, repository facts, curated `.brief-map/` pages, and `code-map.md`. The code map lists indexed source files, symbols, and import edges. `docs check` verifies source and generated-page hashes and exits nonzero when output is stale or changed.

The generated pages show which files and symbols exist; they do not infer product behavior or architectural meaning. Add those explanations to `.brief-map/` or other curated Markdown pages. The default output remains local under `.brief-map-index/`; choose a different output path only when you want to keep the generated reference alongside the repository documentation.

## Rust Indexing Performance

Run the repeatable synthetic benchmark with `cargo bench -p repo-brief-cli --bench indexing`. It reports the OS and architecture, and takes five isolated-process samples for cold indexing, a second unchanged full index, 30 FTS searches, and peak working set at 250-file and 2,000-file sizes. The peak-memory measurement is available on Windows and Linux. Recorded baseline and after samples are in [windows-x86_64.json](crates/repo-brief-cli/benches/results/windows-x86_64.json).

On Windows x86_64, the median cold-index time changed from 34 ms to 34 ms (250 files) and 189 ms to 175 ms (2,000 files) after removing an intermediate source-text allocation. The unchanged full-index medians were 27 ms to 30 ms and 190 ms to 182 ms; median peak working set was 9.37 MB to 9.41 MB and 12.27 MB to 12.46 MB. FTS medians were 1.23 ms to 1.47 ms and 3.43 ms to 4.18 ms per query. The larger cold-index case improved by about 7%, while the smaller case did not; memory and search show no improvement, and timings are noisy. The implementation keeps the disposable full-rebuild path and existing schema, avoiding incremental-index recovery state without evidence to justify it.

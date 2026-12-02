# OKF Repository Brain

`okf-agent` gives coding agents a repository-owned knowledge bundle in `.okf/` and a rebuildable local index in `.okf-index/`. It makes the same lifecycle available to Codex, Claude Code, Cursor, Gemini CLI, and any agent that follows repository instructions: retrieve context before a change, update knowledge after it, and validate before completion.

## Install

The supported `okf-agent` CLI is the Rust binary. Install it from the repository with a Rust toolchain:

```powershell
cargo install --git https://github.com/left-try/okf-agent.git --locked --bin okf-agent
```

Check the GitHub Releases page for prebuilt binaries. When a matching binary is not available, install directly from the repository with Cargo as shown above.

## Commands

For pull requests, use `okf-agent gate . --base <base-sha> --head <head-sha>` with both commits and their common ancestor available locally. Gate compares the head with that common ancestor, matching the pull request diff. Without `--base`, gate checks local uncommitted changes as before. The workflow templates require v0.4.1 or later.

From a checkout, build and run the Rust CLI with:

```powershell
cargo run --locked -- index .
cargo run --locked -- workflow show .
cargo run --locked -- workflow resolve . --type feature --risk strict
cargo run --locked -- docs build .
cargo run --locked -- docs check .
cargo run --locked -- run codex . --no-launch
cargo run --locked -- run codex . --task "Fix OAuth token refresh behavior"
cargo run --locked -- skills doctor
cargo run --locked -- insight setup
cargo run --locked -- insight status
cargo run --locked -- insight remove
cargo run --locked -- bundle index --root .\training --index-root .\training-index
cargo run --locked -- bundle search "lesson objectives" --root .\training --index-root .\training-index
```

`index` only builds the disposable index and does not initialize `.okf/` or change `.gitignore`; use `init` for repository setup. The Rust index uses `.okf-index/knowledge.sqlite3` as its disposable local index. `init` creates it, builds the local wiki, and adds `.okf-index/` to `.gitignore` while preserving existing content.

Build with `--features watcher` to have `run <agent>` refresh the index while the client runs. The MCP server is included in standard builds; install with `cargo install --git https://github.com/left-try/okf-agent.git --locked --bin okf-agent`. Repository mode defaults to `--repo .`; bundle mode requires both `--root` and `--index-root`.

For local cross-repository agent memory, run `okf-agent insight setup` once. It detects installed Codex and Claude Code CLIs and registers the pinned Stovo Insight Memory stdio MCP server through each client's own CLI. Use `--client codex` or `--client claude` to select one client. Setup requires `uv`; installing or updating the pinned `stovo-insight-memory==0.1.0` package also requires that version to be available to uv (normally from the Python package index) or already cached. A failed install does not change client configuration. `okf-agent insight status` shows the local installation and registrations; `okf-agent insight remove` unregisters only OKF-managed entries and keeps the SQLite memory database. Status and already-configured clients continue to work offline.

For a local pilot before the companion package is published, check out the private `stovo-insight` repository and point setup at its `embedded/` directory. Re-running setup for an OKF-managed client refreshes its MCP registration if you change between the registry package and a local source, or point at a different checkout:

```powershell
okf-agent insight setup --client codex --source C:\path\to\stovo-insight\embedded
```

Use `--client claude` or omit `--client` to configure all detected clients. This mode installs the local source with `uv` and registers that local checkout as a stdio MCP process. Keep the checkout at the same path while the registration is in use; `okf-agent insight remove` removes the registration and retains the local SQLite database. It does not use the hosted Insight service, a network URL, or hosted credentials. A clean setup without a source checkout becomes available after `stovo-insight-memory==0.1.0` is published to a package index accessible to `uv`.

The optional local server exposes `search_agent_memory`, `save_agent_memory`, and `delete_agent_memory`. OKF instructions ask agents to search current-task context when the server is configured, treat notes as context with provenance, and save only when the user explicitly asks. User preferences belong in global scope; repository facts belong in current-project scope. This local profile uses SQLite and does not need the hosted Insight services. For the hosted profile, continue to configure authenticated Insight MCP and enable `agent_memory` for the tenant. Repository knowledge remains local in `.okf/` and `.okf-index/`.

Insight setup is a user-level operation and does not need to be repeated in every repository. Setup installs or updates the pinned 0.1.0 companion before registering it. To update later, run setup again after a newer companion version is supported by OKF. Removing the MCP registration leaves the local database in place; reinstalling the companion can reconnect to the same memories.

The repository MCP server checks GitHub's latest release in the background on startup and every 24 hours while it runs. When a newer stable version is found, subsequent `okf.get_change_context` responses include an `update_notice` for the coding agent. Repository CLI commands `index`, `update`, `validate`, and `doctor` also check at most daily and print notices to stderr only when it is an interactive terminal, without changing JSON output. A check uses `curl` if available and has a three-second timeout. It sends no repository contents and does not install updates; offline or failed checks are silent. Set `OKF_DISABLE_UPDATE_CHECK` to disable it. Bundle-profile commands do not perform this check.

## One-Time User Setup

After installing the CLI, users run this once inside each repository:

```powershell
okf-agent init .
```

It creates `.okf/`, builds the local index and local wiki, installs Git hooks where they are safe to install, and writes native repository instructions for each supported client:

- `AGENTS.md` for Codex and generic agents
- `CLAUDE.md` and `.claude/rules/okf.md` for Claude Code
- `.cursor/rules/okf.mdc` for Cursor
- `GEMINI.md` for Gemini CLI

Existing instruction files are preserved and receive one OKF protocol block. Existing non-OKF Git hooks are left untouched.

Initialization adds `.okf-index/` to the repository's `.gitignore` so the rebuildable local index stays out of version control. Existing `.gitignore` content is preserved.

The Rust `okf-agent` CLI includes the `docs` and `bundle` command groups and the `init --profiles` option documented below. Reinstall with `cargo install --git https://github.com/left-try/okf-agent.git --locked --bin okf-agent` to receive the current commands.

The wiki is generated into `.okf-index/site/`, which is local and rebuildable. It has a page list, project facts, copies of `.okf/` Markdown pages, and simple text search. Start the read-only local web UI with:

```powershell
okf-agent docs serve .
```

It binds to `127.0.0.1` by default. To rebuild or check the generated pages explicitly:

```powershell
okf-agent docs build .
okf-agent docs check .
```

`okf-agent update .` refreshes repository facts and the SQLite index. Its JSON response reports changed files from the working tree, staging area, and untracked files, or the paths supplied with `--changed-files`. Task-specific lists are not written to `.okf/changes/current.md`, so parallel branches do not conflict on generated change lists. Committed branch changes are not included unless passed explicitly. If the local wiki has already been created, `update` rebuilds it too. `okf-agent validate .` checks for stale wiki output, and the generated pre-push hook runs validation. A stale or corrupted generated site makes validation fail; rebuild it with `okf-agent docs build .`.

The generated site is not published or pushed to GitHub. `.okf/` remains the source of truth. The site includes deterministic project facts and mirrors curated Markdown pages; it does not invent architectural explanations.

## Standalone OKF Markdown Bundles

The `bundle` profile indexes an arbitrary Markdown corpus without requiring Git. It keeps source files read-only and stores its SQLite/FTS index only in the explicitly supplied index directory. It does not create `.okf/`, repository instructions, workflow policy, or hooks.

Run `bundle index` before searching: the repository index built by `okf-agent index` contains source code and is separate from the Markdown bundle index. New bundle indexes use `bundle.sqlite3` in the chosen index directory, so the two profiles can share a directory. Existing bundle indexes remain usable.

~~~powershell
okf-agent bundle index --root .\training --index-root .\training-index
okf-agent bundle search "lesson objectives" --root .\training --index-root .\training-index
okf-agent bundle backlinks courses\intro.md --root .\training --index-root .\training-index
okf-agent bundle neighborhood courses\intro.md --depth 2 --root .\training --index-root .\training-index
okf-agent bundle validate --root .\training --index-root .\training-index
okf-agent bundle export --root .\training --index-root .\training-index
~~~

Search results are ordered by SQLite FTS5 relevance, with title matches weighted more heavily and paths used to break ties. This profile reads OKF v0.2 YAML frontmatter, indexes titles, types, aliases, full metadata, Markdown body, source provenance, and directed Markdown links. Unknown types and fields are retained. Existing non-Markdown files and directories are recorded with asset status and do not create graph edges. Broken or ambiguous links are reported as diagnostics and do not fail standard OKF conformance. Relative links, bundle-root links beginning with `/`, escaped or percent-encoded spaces, anchors, image links, fenced code, and optional `[[wikilinks]]` are supported. The `update` command is an alias for reindexing and never writes to corpus Markdown, so hand edits remain the source of truth. `bundle index`, `bundle update`, and `bundle validate` return exit code 1 when the source has conformance errors; warnings do not change a successful exit status. `bundle export` returns nodes, directed links, provenance, and the latest validation result as JSON.

Expose the same API over MCP with `okf-agent mcp --profile bundle --root <bundle> --index-root <index>`. The repository MCP and commands remain on their existing profile. Consumers such as ConceptLoom can use the bundle CLI/MCP contract without installing repository adapters.

The source index currently scans `.py`, `.js`, `.ts`, `.tsx`, `.jsx`, `.go`, `.rs`, `.java`, `.cs`, `.rb`, and `.php` files. It also indexes `pyproject.toml`, `requirements.txt`, `package.json`, `go.mod`, `Cargo.toml`, `pom.xml`, `Dockerfile`, `docker-compose.yml`, and `.env.example`. Language facts are inferred from Python, Node.js, Go, Rust, and Maven manifests; the current framework hint is Node.js for `package.json`.

For Codex users, the optional global installer activates OKF automatically for future repository tasks:

```powershell
okf-agent install
```

Restart Codex afterwards. For Claude Code, Cursor, and Gemini CLI, the project-native files created by `init` are loaded whenever the user opens that repository.

`okf-agent run <agent> [path] --task <request>` searches for context using the task request and sends both the task and matching context to command-line clients. Without `--task`, it uses a general repository overview request. A current index and wiki are reused; they are rebuilt only when missing or stale. Search results rank exact symbol names first, then symbol-name prefixes, FTS5 BM25 text matches, and partial symbol-name matches. Use `cursor-editor` to open the Cursor IDE. Windsurf is opened with the repository path; `run` writes the prepared context to the ignored `.okf-index/run-context.md`, which Cascade is instructed to read through the generated `AGENTS.md` protocol.

## Adaptive Development Workflows

Workflow profiles are optional. Install the starter SDD, TDD, and GTDD policy when initializing a repository:

~~~powershell
okf-agent init . --profiles sdd,tdd,gtdd
~~~

Initialization preserves existing curated workflow files. Without the profiles option, existing initialization behavior is unchanged and no workflow configuration is installed. The optional configuration lives in .okf/workflows/config.json; .okf/workflows/active.md explains how agents select only relevant profile and role guidance.

Classify changes by intent as feature, bugfix, hotfix, docs, tests, refactor, or maintenance. Assess rigor independently as light, standard, or strict, based on ambiguity, affected components, statefulness, security/data impact, reversibility, production exposure, and test confidence. Use --high-impact to force strict rigor for security, data, money, or production risk. Typical starting points are SDD + TDD for features, regression-first TDD for bug fixes, and light factual/link checks for prose-only docs. Strict work adds an explicit behavior contract and broader verification. Urgency never waives critical checks.

Inspect policy or resolve an explicit assessment without changing repository state:

~~~powershell
okf-agent workflow show .
okf-agent workflow explain . --type bugfix --risk standard
okf-agent workflow resolve . --type feature --risk strict --stateful --execution single-agent
~~~

CLI and MCP use the same resolver. The task assessment is explicit; OKF does not infer arbitrary task semantics from prose. Independent GTDD requires separate coder, tester, and auditor contexts plus controlled handoffs. Until an executor provides those capabilities, resolution reports a single-agent adversarial review fallback. Installing GTDD profile documents does not create independent execution. OKF knowledge validation checks repository knowledge integrity and does not prove application tests passed.

## Optional External Skills

OKF can provision selected third-party Codex plugins without vendoring their files. The built-in `default` profile installs [Matt Pocock's engineering skills](https://github.com/mattpocock/skills) and [Ponytail](https://github.com/DietrichGebert/ponytail) through their official Codex plugin marketplaces:

~~~powershell
okf-agent skills apply default
okf-agent skills doctor
~~~

This command requires the Codex CLI on `PATH` and uses `codex plugin marketplace add` and `codex plugin add`. It changes the user's Codex plugin setup, not the project. Start a new Codex task after installation. Ponytail includes lifecycle hooks; inspect and trust those hooks in Codex before enabling them. The external plugins update through Codex's marketplace/plugin lifecycle and are not pinned by OKF. To refresh marketplace sources manually, use `codex plugin marketplace upgrade`.

## Pasteable Agent Setup Prompt

Users can paste this into any terminal-capable coding agent after replacing the GitHub URL:

```text
Install OKF Repository Brain with Cargo, then run `okf-agent init .` in this repository. Do not overwrite existing agent instruction files or existing non-OKF Git hooks. After setup, run `okf-agent validate .` and report the generated adapter files.
```

Once initialized, the repository carries its own setup; collaborators only need the `okf-agent` CLI installed. `.okf/` is committed, while `.okf-index/` is local and can be deleted and rebuilt.

## Generate Human-Facing Documentation

The default local wiki is created by `init` and refreshed by `update` after it has been built once. To create a Markdown reference at another location on request, pass an output directory:

```powershell
okf-agent docs build . --output docs/reference
okf-agent docs check . --output docs/reference
```

`docs build` refreshes the SQLite index and writes a wiki with a page list, repository facts, curated `.okf/` pages, and `code-map.md`. The code map lists indexed source files, symbols, and import edges. `docs check` verifies source and generated-page hashes and exits nonzero when output is stale or changed.

The generated pages show which files and symbols exist; they do not infer product behavior or architectural meaning. Add those explanations to `.okf/` or other curated Markdown pages. The default output remains local under `.okf-index/`; choose a different output path only when you want to keep the generated reference alongside the repository documentation.

## Rust Indexing Performance

Run the repeatable synthetic benchmark with `cargo bench -p okf-cli --bench indexing`. It reports the OS and architecture, and takes five isolated-process samples for cold indexing, a second unchanged full index, 30 FTS searches, and peak working set at 250-file and 2,000-file sizes. The peak-memory measurement is available on Windows and Linux. Recorded baseline and after samples are in [windows-x86_64.json](crates/okf-cli/benches/results/windows-x86_64.json).

On Windows x86_64, the median cold-index time changed from 34 ms to 34 ms (250 files) and 189 ms to 175 ms (2,000 files) after removing an intermediate source-text allocation. The unchanged full-index medians were 27 ms to 30 ms and 190 ms to 182 ms; median peak working set was 9.37 MB to 9.41 MB and 12.27 MB to 12.46 MB. FTS medians were 1.23 ms to 1.47 ms and 3.43 ms to 4.18 ms per query. The larger cold-index case improved by about 7%, while the smaller case did not; memory and search show no improvement, and timings are noisy. The implementation keeps the disposable full-rebuild path and existing schema, avoiding incremental-index recovery state without evidence to justify it.

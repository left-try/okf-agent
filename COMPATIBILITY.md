# Compatibility and support policy

This policy takes effect with `repo-brief` 1.0.0. Releases before 1.0.0 were pre-stable and do not carry these compatibility guarantees.

## Supported interfaces in 1.x

- **CLI:** Published command names, documented flags, exit-status meanings, and documented machine-readable output fields are stable within the 1.x line. Minor releases may add commands, flags, and output fields. Consumers of JSON output must ignore fields they do not recognize.
- **MCP:** The `repo_brief.*` tool names and their documented input schemas are stable within 1.x. Minor releases may add tools and optional inputs. MCP clients should tolerate additional response fields.
- **Knowledge files:** `.brief-map/` curated Markdown and `boundaries.yaml` are user-owned inputs and are preserved by upgrades. The generated `.brief-map/lobby.md` is rebuildable presentation output; its layout and ranking may change in any release. `.brief-map-index/` is a local disposable cache, not a supported storage API.
- **Bundles:** The `repo-brief.bundle` contract at version `1` is the stable interchange format for 1.x. Incompatible bundle changes require a new contract version and a migration path.
- **Legacy migration:** `init` in 1.x continues to recognize `.okf/` and `.okf-index/` as one-way migration inputs when the corresponding `.brief-map/` roots do not exist. New writes use only `.brief-map/` and `.brief-map-index/`. Legacy binary names and runtime settings are not supported interfaces.

## Versioning and deprecation

- **Patch (`1.x.Y`):** Bug and security fixes; no documented interface or data-format breaks.
- **Minor (`1.Y.0`):** Backward-compatible features and deprecations. A deprecated interface remains available through the 1.x line and may be removed only in a new major version.
- **Major (`2.0.0`):** May remove deprecated interfaces or introduce incompatible CLI, MCP, or bundle changes. Release notes and migration instructions must describe each breaking change.

Pre-release versions are for evaluation and are not covered by the production compatibility promise. Only the latest stable minor in the current major receives routine fixes; users should upgrade to the latest patch in that minor.

## Supported release targets

The project publishes prebuilt releases for x86_64 Linux (GNU libc), x86_64 Windows (MSVC), and Apple Silicon macOS (aarch64). Other architectures and libc variants may work from source but are not release-tested or covered by this support promise.

## Production release requirements

Every stable release tag must match the workspace Cargo version and pass formatting, workspace tests, and Clippy. Each platform archive is published with a SHA-256 checksum manifest and a signed GitHub artifact attestation. Production consumers should pin an exact release tag, verify the checksum, and verify the attestation against `left-try/repo-brief` before promotion.

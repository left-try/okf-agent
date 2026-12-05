# OKF Agent Protocol

Before planning or editing, call `okf.get_change_context` (or `okf-agent index` then inspect `.okf/`). After code changes, call `okf.update_after_change` or `okf-agent update`. Before completion, call `okf.validate` or `okf-agent validate`. Preserve curated sections in `.okf/`; only generated blocks are machine-owned.

## OKF Repository Protocol

Before planning or editing, run `okf-agent index .` when the index is absent, then read `.okf/lobby.md` if present. Use live search (grep/glob) for exact symbols. Read curated `.okf/` pages only for boundaries, invariants, or recorded decisions. After you change curated OKF content or boundaries, run `okf-agent update . --changed-files <paths>`. Before completion, run `okf-agent validate .` when `.okf/` was modified. Preserve curated content outside OKF-generated blocks.

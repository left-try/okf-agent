# repo-brief Agent Protocol

Before planning or editing, call `repo_brief.get_change_context` (or `repo-brief index` then inspect `.brief-map/`). After code changes, call `repo_brief.update_after_change` or `repo-brief update`. Before completion, call `repo_brief.validate` or `repo-brief validate`. Preserve curated sections in `.brief-map/`; only generated blocks are machine-owned.

## repo-brief Protocol

Before planning or editing, run `repo-brief index .` when the index is absent, then read `.brief-map/lobby.md` if present (including any Lessons section). Use live search (grep/glob) for exact symbols. Read curated `.brief-map/decisions/` lessons and boundaries before repeating known mistakes. If `.brief-map-index/run-context.md` exists, read it as the context prepared by `repo-brief run`, and refresh it when stale. After you change curated brief-map content or boundaries, run `repo-brief update . --changed-files <paths>`. Before completion, run `repo-brief validate .` when `.brief-map/` was modified. Preserve curated content outside generated blocks.

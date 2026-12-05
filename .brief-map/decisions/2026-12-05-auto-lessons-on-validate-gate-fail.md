# Auto-record lessons after validate/gate failures

## Rationale
Failed `repo-brief validate` / `repo-brief gate` now write a stable lesson under `.brief-map/decisions/auto-{kind}-{hash}.md` so the next agent session sees the failure without flooding the directory. Opt out with `REPO_BRIEF_DISABLE_AUTO_LESSONS`. Reports expose the path as `auto_lesson`.

## Source references
- `crates/repo-brief-application/src/lessons.rs`
- `crates/repo-brief-application/src/lifecycle.rs`
- `crates/repo-brief-application/src/gate.rs`

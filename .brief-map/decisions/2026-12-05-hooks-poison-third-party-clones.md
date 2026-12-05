# Lesson: repo-brief hooks poison third-party clones

## Rationale
`repo-brief init` used to install git hooks that call `repo-brief update/validate`. On a foreign checkout this blocked commits when `.brief-map/` was incomplete, both `.okf/` and `.brief-map/` existed, or `repo-brief` was not on PATH.

**Fix:** hooks are opt-in. Use `repo-brief init --with-hooks` or `REPO_BRIEF_INSTALL_HOOKS=1`. Default `init`/`update` installs instruction adapters only.

For older eval clones that already have Generated-by-repo-brief hooks, strip them before upstream commits.

## Source references
- eval clone `okf-eval-repos/gitingest` while fixing #609/#608
- `crates/repo-brief-adapter-fs/src/instructions.rs`

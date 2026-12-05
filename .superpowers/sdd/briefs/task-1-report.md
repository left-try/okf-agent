# Task 1 Report: Pure lobby renderer

## Status

DONE_WITH_CONCERNS

## Commit

- `5137fdc feat: add pure lobby renderer for orientation maps`

## Work completed

- Added the public `repo_brief_application::lobby` module.
- Implemented pure `render(&IndexedContent) -> String` and public `is_noise_path`.
- Ported deterministic entrypoint, hub, topic, and frequently imported-name heuristics.
- Enforced noise-path filtering, normalized path separators, deterministic tie-breaking, section limits, and the 45-line output cap.
- Added the three exact integration tests from the task brief.
- Kept filesystem writes and CLI integration out of scope.

## TDD evidence

1. RED: `cargo test -p repo-brief-application --test lobby_render` failed with unresolved import `repo_brief_application::lobby`.
2. GREEN: after implementation, the same command passed all 3 tests.
3. REFACTOR/verification: formatting and Clippy issues found during review were corrected, then the focused tests passed again.

## Verification

- `cargo test -p repo-brief-application --test lobby_render`: 3 passed, 0 failed.
- `cargo test -p repo-brief-application`: all application crate tests passed.
- `cargo clippy -p repo-brief-application --all-targets -- -D warnings`: exited successfully.
- `cargo fmt --all -- --check`: passed.
- `repo-brief update . --changed-files ...`: completed.
- `repo-brief validate .`: `ok: true`, no errors or warnings.

## Self-review

- Confirmed entrypoint and hub ties are sorted by normalized path.
- Confirmed topic paths are deduplicated and traversed in path order.
- Confirmed the frequently imported section is dropped first if the line cap is exceeded.
- Confirmed unrelated existing work was not staged in the implementation commit.

## Concerns

- The Aikido MCP server was not available, so the required generated-code security scan could not be run. Run `/aikido:setup` to configure it.
- Cargo reports the pre-existing unused `thiserror` dependency warning in `repo-brief-application/Cargo.toml`; it is outside this task's scope and did not fail Clippy.

## Review fixes

- Frequently imported-name counts now ignore edges whose source is a noise path.
- Entry ranking now boosts all normalized `src/` and `crates/` paths, not only `create_app` under `src/`.
- Added regression tests for noisy-source imports and equal-ranked entry path preference.

## Review fix verification

- RED: focused tests failed on both missing behaviors before the implementation change.
- GREEN: `cargo test -p repo-brief-application --test lobby_render`: 5 passed, 0 failed.

## Important ranking fix

- Preserved semantic entry rank (`__main__.py`, `create_app`, `main`, then other) as the primary sort key.
- Applied normalized `src/` / `crates/` preference as a secondary sort key, followed by path.
- Added a regression case proving `src/b/create_app` sorts before lexically earlier `src/a/run`.
- RED: focused suite failed with `run` before `create_app` (5 passed, 1 failed).
- GREEN: `cargo test -p repo-brief-application --test lobby_render`: 6 passed, 0 failed.
- `cargo fmt --all -- --check`: passed.
- `repo-brief validate .`: `ok: true`, no errors or warnings.
- Aikido scanning was unavailable because no Aikido MCP tools were configured.

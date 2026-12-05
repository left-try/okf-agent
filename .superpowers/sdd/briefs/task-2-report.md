# Task 2 Report: Persist lobby after index / init / update

## Status

Implemented lobby persistence for application lifecycle initialization and updates, filesystem writes, and the standalone CLI index command.

## Commit

`540946d feat: write .brief-map/lobby.md after index, init, and update`

## Changes

- Added `LifecycleFs::write_lobby`.
- Added `lifecycle::write_lobby_from_index`, which loads `IndexedContent`, renders it with `lobby::render`, and delegates persistence through `LifecycleFs`.
- Called lobby persistence immediately after successful index rebuilds in `initialize` and `update`.
- Implemented `FsLifecycle::write_lobby` using the existing safe repository write helper, creating `.brief-map/` when absent and fully overwriting `.brief-map/lobby.md`.
- Updated the CLI `index` command to write the lobby and return its existing JSON error response with exit code 2 if lobby generation or persistence fails.
- Updated all `LifecycleFs` implementations and mocks.
- Extended application lifecycle tests to verify both initialization and update write rendered lobby content.
- Extended index CLI tests to verify `.brief-map/lobby.md`, the `Lobby` heading, and the 45-line limit for direct and nested-directory indexing.
- Extended lifecycle CLI tests to verify lobby creation after both `init` and `update`.

## Verification

- `cargo test -p repo-brief-application --test lifecycle`: PASS, 3 passed.
- `cargo fmt --all -- --check`: PASS.
- `cargo check -p repo-brief-adapter-fs`: PASS.
- `repo-brief update . --changed-files ...`: PASS.
- `repo-brief validate .`: PASS, no errors or warnings.
- `cargo test -p repo-brief-cli --test index_cli`: BLOCKED before test execution because the active `x86_64-pc-windows-gnu` toolchain cannot find `gcc.exe` and `dlltool.exe` while building `libsqlite3-sys`/`windows-sys`.
- `cargo test -p repo-brief-cli --test lifecycle_cli`: BLOCKED by the same missing compiler tools.
- Aikido scan: BLOCKED because the Aikido MCP scanner is unavailable in this session.

## Concerns

The CLI integration assertions still need execution in a Windows Rust environment with the GNU C compiler/binutils installed (or a fully configured MSVC C++ build toolchain). No product-code issue was observed in the executable verification that completed.

## Important review findings follow-up

- Added an `repo-brief-adapter-fs` unit test that writes `.brief-map/lobby.md` twice and asserts the second write fully replaces the first, including removal of stale content.
- Added an `repo-brief-application` lifecycle test that makes `LifecycleFs::write_lobby` return an I/O diagnostic and asserts `write_lobby_from_index` propagates it unchanged.
- `cargo test -p repo-brief-application --test lifecycle`: PASS, 4 passed.
- `cargo test -p repo-brief-adapter-fs --lib lifecycle::tests::write_lobby_fully_overwrites_existing_content`: BLOCKED before test execution because `dlltool.exe` is unavailable while compiling `windows-sys` under the active Windows GNU toolchain.

# Lesson: PowerShell `$Args` is reserved

## Rationale
Smoke helpers that used a parameter named `$Args` silently ignored caller values because `$args` is an automatic variable. Prefer `$CliArgs` / `$Arguments`. Also treat native CLI stderr as non-terminating when capturing output under `$ErrorActionPreference = 'Stop'`.

## Source references
- `scripts/smoke-lobby-migrate.ps1` first failing runs

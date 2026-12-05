# Lesson: `.okf` is migrate input only

## Rationale
Current write path is `.brief-map/` + `## repo-brief Protocol`. Strings like `.okf` and `## OKF Repository Protocol` must remain recognizable as **legacy inputs** for one-way migrate/init upgrades. Do not recreate `.okf/` as the product root. User-facing docs should not keep saying “OKF” as the live brand.

## Source references
- rename milestone on `feat/lobby-first-pr`
- `migrate_legacy_roots` / `protocol_upgrade`

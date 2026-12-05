---
name: repo-brief-doc-updater
description: Reviews recent changes and updates corresponding curated documentation in .brief-map/ before finishing tasks.
---

# OKF Documentation Updater Skill

When completing any coding change or before finishing your task in an OKF-enabled repository:

1. **Check Changed Files**:
   Identify which source files were modified or created.

2. **Inspect Documentation Mappings**:
   - Check `.brief-map/boundaries.yaml` under `doc_mappings` (or directory structure) to see which `.brief-map/` pages cover the changed components.
   - For architecture changes, check `.brief-map/architecture/index.md`.
   - For application/domain changes, check `.brief-map/application/overview.md`.
   - For operations, check `.brief-map/operations/development.md`.

3. **Update Curated Prose**:
   - Update descriptions, explanations of new concepts, rationale, and behavioral contracts.
   - Keep machine-generated blocks (`<!-- brief:generated:start -->` ... `<!-- brief:generated:end -->`) untouched or let `repo-brief update` handle them.

4. **Synchronize & Validate**:
   Run:
   ```bash
   repo-brief update . --changed-files <modified files>
   repo-brief validate .
   repo-brief gate .
   ```

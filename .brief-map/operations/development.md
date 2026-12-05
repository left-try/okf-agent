# Development

Workflow guidance is optional and documented in README.md. Install it explicitly with repo-brief init . --profiles sdd,tdd,gtdd. Classify work by intent and assess rigor separately; use SDD/TDD proportionally. GTDD is independent only when separate role contexts and enforceable handoffs are available; otherwise report a single-agent adversarial review. repo-brief validate checks knowledge integrity, not application test results.

Quality gates and pre-commit automation can be checked locally with:
- `repo-brief update . --changed-files <files>`
- `repo-brief validate .`
- `repo-brief gate .`
- `pre-commit run --all-files`

<!-- brief:generated:start -->
<!-- brief:generated:end -->

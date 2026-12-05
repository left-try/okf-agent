use std::path::Path;

use repo_brief_domain::diagnostics::Diagnostic;
use serde::{Deserialize, Serialize};

use crate::repository_index::{self, DetectedFacts, IndexReport, IndexStore, SourceCatalog};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub ok: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_lesson: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct InitReport {
    pub created: Vec<String>,
    pub artifacts: Vec<String>,
    pub index: IndexReport,
    pub adapter_conflicts: Vec<String>,
    pub docs: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UpdateReport {
    pub changed_files: Vec<String>,
    pub facts: DetectedFacts,
    pub index: IndexReport,
    pub docs: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub conflicts: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DoctorReport {
    pub root: String,
    pub git: bool,
    pub client: serde_json::Value,
    pub validation: ValidationReport,
}

pub trait GitPort {
    fn changed_files(&self, root: &Path) -> Vec<String>;
    fn git_dir(&self, root: &Path) -> Option<std::path::PathBuf>;
    fn diff(&self, _root: &Path) -> String {
        String::new()
    }
    fn diff_between(
        &self,
        _root: &Path,
        _base: &str,
        _head: &str,
    ) -> Result<(String, Vec<String>), Diagnostic> {
        Err(Diagnostic::new(
            repo_brief_domain::diagnostics::ErrorKind::Unsupported,
            "commit diff is not supported",
        ))
    }
    fn has_git(&self, root: &Path) -> bool {
        self.git_dir(root).is_some()
    }
}
pub trait LifecycleFs {
    fn initialize_files(&self, root: &Path, profiles: &[String])
    -> Result<Vec<String>, Diagnostic>;
    fn replace_generated(&self, root: &Path, relative: &str, body: &str) -> Result<(), Diagnostic>;
    fn write_lobby(&self, root: &Path, markdown: &str) -> Result<(), Diagnostic>;
    fn install_adapters(
        &self,
        root: &Path,
        git_dir: Option<&Path>,
        workflow_profiles: bool,
        with_hooks: bool,
    ) -> Result<InstallReport, Diagnostic>;
    fn validate_files(&self, root: &Path) -> Result<ValidationReport, Diagnostic>;
    fn facts_are_current(&self, _root: &Path, _facts: &DetectedFacts) -> Result<bool, Diagnostic> {
        Ok(true)
    }
    fn load_boundaries(
        &self,
        _root: &Path,
    ) -> Result<Vec<repo_brief_domain::gate::BoundaryRule>, Diagnostic> {
        Ok(Vec::new())
    }
    fn load_doc_mappings(
        &self,
        _root: &Path,
    ) -> Result<Vec<repo_brief_domain::gate::DocMapping>, Diagnostic> {
        Ok(Vec::new())
    }
    fn record_decision(
        &self,
        root: &Path,
        title: &str,
        rationale: &str,
        sources: &[String],
    ) -> Result<String, Diagnostic>;
    fn install_codex_skill(&self, skills_dir: Option<&Path>) -> Result<String, Diagnostic>;
}

pub fn initialize(
    root: &Path,
    profiles: &[String],
    fs: &impl LifecycleFs,
    git: &impl GitPort,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
) -> Result<InitReport, Diagnostic> {
    initialize_with_options(root, profiles, false, fs, git, catalog, index)
}

pub fn initialize_with_options(
    root: &Path,
    profiles: &[String],
    with_hooks: bool,
    fs: &impl LifecycleFs,
    git: &impl GitPort,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
) -> Result<InitReport, Diagnostic> {
    let created = fs.initialize_files(root, profiles)?;
    let index_report = repository_index::build(root, catalog, index)?;
    write_lobby_from_index(root, fs, index)?;
    let facts = catalog.detect(root)?;
    refresh_generated(root, &facts, fs)?;
    let git_dir = git.git_dir(root);
    let with_hooks = with_hooks || hooks_env_enabled();
    let installed =
        fs.install_adapters(root, git_dir.as_deref(), !profiles.is_empty(), with_hooks)?;
    Ok(InitReport {
        created,
        artifacts: installed.installed,
        index: index_report,
        adapter_conflicts: installed.conflicts,
        docs: None,
    })
}

fn hooks_env_enabled() -> bool {
    matches!(
        std::env::var("REPO_BRIEF_INSTALL_HOOKS").as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes") | Ok("YES")
    )
}

pub fn ensure_initialized(
    root: &Path,
    fs: &impl LifecycleFs,
    git: &impl GitPort,
    catalog: &impl SourceCatalog,
) -> Result<(), Diagnostic> {
    fs.initialize_files(root, &[])?;
    let facts = catalog.detect(root)?;
    if !fs.facts_are_current(root, &facts)? {
        refresh_generated(root, &facts, fs)?;
    }
    let git_dir = git.git_dir(root);
    fs.install_adapters(root, git_dir.as_deref(), false, false)?;
    Ok(())
}

pub fn update(
    root: &Path,
    changed: Option<&[String]>,
    fs: &impl LifecycleFs,
    git: &impl GitPort,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
) -> Result<UpdateReport, Diagnostic> {
    fs.initialize_files(root, &[])?;
    let mut changed_files = changed
        .map(<[String]>::to_vec)
        .unwrap_or_else(|| git.changed_files(root));
    changed_files.retain(|path| !is_excluded_from_changes(root, path));
    let facts = catalog.detect(root)?;
    refresh_generated(root, &facts, fs)?;
    let index_report = repository_index::build(root, catalog, index)?;
    write_lobby_from_index(root, fs, index)?;
    Ok(UpdateReport {
        changed_files,
        facts,
        index: index_report,
        docs: None,
    })
}

pub fn validate(
    root: &Path,
    fs: &impl LifecycleFs,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
) -> Result<ValidationReport, Diagnostic> {
    let mut report = fs.validate_files(root)?;
    match index.indexed_content(root) {
        Err(error) if error.kind == repo_brief_domain::diagnostics::ErrorKind::NotFound => report
            .warnings
            .push("Index is absent; run `repo-brief index`".to_owned()),
        Err(_) => report
            .warnings
            .push("Index is stale; run `repo-brief index` or `repo-brief update`".to_owned()),
        Ok(indexed) => match catalog.discover(root) {
            Ok(current) => {
                let matches = indexed.documents.len() == current.len()
                    && indexed
                        .documents
                        .iter()
                        .zip(current.iter())
                        .all(|(a, b)| a.path == b.path && a.content == b.content);
                if !matches {
                    report.warnings.push(
                        "Index is stale; run `repo-brief index` or `repo-brief update`".to_owned(),
                    )
                }
            }
            Err(_) => report
                .warnings
                .push("Index freshness could not be checked".to_owned()),
        },
    }
    match catalog
        .detect(root)
        .and_then(|facts| fs.facts_are_current(root, &facts))
    {
        Ok(false) => report
            .warnings
            .push("Generated facts are stale; run `repo-brief update`".to_owned()),
        Err(_) => report
            .warnings
            .push("Generated facts freshness could not be checked".to_owned()),
        Ok(true) => {}
    }
    if let Ok(indexed) = index.indexed_content(root)
        && let Ok(rules) = fs.load_boundaries(root)
        && !rules.is_empty()
    {
        let edges: Vec<(String, String)> = indexed
            .edges
            .into_iter()
            .map(|e| (e.source, e.target))
            .collect();
        let violations = repo_brief_domain::gate::check_boundaries(&rules, &edges);
        for v in violations {
            report.errors.push(v);
        }
    }
    report.ok = report.errors.is_empty();
    if !report.ok {
        report.auto_lesson =
            crate::lessons::maybe_record_failure_lesson(root, "validate", &report.errors);
    }
    Ok(report)
}

pub fn record_decision(
    root: &Path,
    title: &str,
    rationale: &str,
    sources: &[String],
    fs: &impl LifecycleFs,
) -> Result<String, Diagnostic> {
    fs.record_decision(root, title, rationale, sources)
}

pub fn install(
    root: &Path,
    git_dir: Option<&Path>,
    workflow_profiles: bool,
    fs: &impl LifecycleFs,
) -> Result<InstallReport, Diagnostic> {
    install_with_options(root, git_dir, workflow_profiles, false, fs)
}

pub fn install_with_options(
    root: &Path,
    git_dir: Option<&Path>,
    workflow_profiles: bool,
    with_hooks: bool,
    fs: &impl LifecycleFs,
) -> Result<InstallReport, Diagnostic> {
    let with_hooks = with_hooks || hooks_env_enabled();
    fs.install_adapters(root, git_dir, workflow_profiles, with_hooks)
}

pub fn install_codex_skill(
    skills_dir: Option<&Path>,
    fs: &impl LifecycleFs,
) -> Result<String, Diagnostic> {
    fs.install_codex_skill(skills_dir)
}

pub fn compact(
    root: &Path,
    fs: &impl LifecycleFs,
    index: &impl IndexStore,
) -> Result<crate::context_health::CompactReport, Diagnostic> {
    let before = crate::context_health::measure(root);
    let before_auto = before.decisions_auto;
    crate::lessons::prune_auto_lessons(
        root,
        crate::context_health::ContextCaps::default().auto_lessons,
    );
    let after_measure_mid = crate::context_health::measure(root);
    let pruned_auto = before_auto.saturating_sub(after_measure_mid.decisions_auto);
    write_lobby_from_index(root, fs, index)?;
    let after = crate::context_health::measure(root);
    Ok(crate::context_health::CompactReport {
        pruned_auto,
        kept_auto: after.decisions_auto,
        lobby_refreshed: true,
        before,
        after,
    })
}

pub fn write_lobby_from_index(
    root: &Path,
    fs: &impl LifecycleFs,
    index: &impl IndexStore,
) -> Result<(), Diagnostic> {
    write_lobby_with_options(root, fs, index, &crate::lobby::LobbyOptions::default())
}

pub fn write_lobby_with_options(
    root: &Path,
    fs: &impl LifecycleFs,
    index: &impl IndexStore,
    options: &crate::lobby::LobbyOptions,
) -> Result<(), Diagnostic> {
    let mut indexed = repository_index::indexed_content(root, index)?;
    // Curated policy files may not be in the source index; surface them as topics.
    let boundaries = ".brief-map/boundaries.yaml";
    if root.join(boundaries).is_file()
        && !indexed
            .documents
            .iter()
            .any(|doc| doc.path.replace('\\', "/") == boundaries)
    {
        indexed
            .documents
            .push(crate::repository_index::IndexedDocument {
                path: boundaries.to_owned(),
                content: String::new(),
            });
    }
    crate::lessons::prune_auto_lessons(root, 12);
    let lessons = load_lesson_buckets(root);
    let mut options = options.clone();
    if options.active_task.is_empty() {
        let task = crate::active_task::read(root);
        options.active_task = crate::active_task::lobby_bullets(&task);
        if options.focus.is_empty() {
            options.focus = task.files;
        }
    }
    fs.write_lobby(
        root,
        &crate::lobby::render_with_options(&indexed, &lessons, &options),
    )
}

pub fn render_lobby_markdown(
    root: &Path,
    index: &impl IndexStore,
    options: &crate::lobby::LobbyOptions,
) -> Result<String, Diagnostic> {
    let mut indexed = repository_index::indexed_content(root, index)?;
    let boundaries = ".brief-map/boundaries.yaml";
    if root.join(boundaries).is_file()
        && !indexed
            .documents
            .iter()
            .any(|doc| doc.path.replace('\\', "/") == boundaries)
    {
        indexed
            .documents
            .push(crate::repository_index::IndexedDocument {
                path: boundaries.to_owned(),
                content: String::new(),
            });
    }
    let lessons = load_lesson_buckets(root);
    let mut options = options.clone();
    if options.active_task.is_empty() {
        let task = crate::active_task::read(root);
        options.active_task = crate::active_task::lobby_bullets(&task);
        if options.focus.is_empty() {
            options.focus = task.files;
        }
    }
    Ok(crate::lobby::render_with_options(
        &indexed, &lessons, &options,
    ))
}

fn load_lesson_buckets(root: &Path) -> crate::lobby::LessonBuckets {
    let dir = root.join(".brief-map/decisions");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return crate::lobby::LessonBuckets::default();
    };
    let mut decisions = Vec::new();
    let mut failures = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.ends_with(".md") {
            continue;
        }
        let path = entry.path();
        let title = std::fs::read_to_string(&path)
            .ok()
            .and_then(|body| {
                body.lines()
                    .find_map(|line| line.strip_prefix("# ").map(str::to_owned))
            })
            .unwrap_or_else(|| name.trim_end_matches(".md").replace('-', " "));
        let bullet = format!("- {title} → `.brief-map/decisions/{name}`");
        if name.starts_with("auto-") {
            failures.push((name, bullet));
        } else {
            decisions.push((name, bullet));
        }
    }
    decisions.sort_by(|left, right| right.0.cmp(&left.0));
    failures.sort_by(|left, right| right.0.cmp(&left.0));
    crate::lobby::LessonBuckets {
        decisions: decisions.into_iter().map(|(_, bullet)| bullet).collect(),
        failures: failures.into_iter().map(|(_, bullet)| bullet).collect(),
    }
}

fn refresh_generated(
    root: &Path,
    facts: &DetectedFacts,
    fs: &impl LifecycleFs,
) -> Result<(), Diagnostic> {
    let languages = if facts.languages.is_empty() {
        "unknown".to_owned()
    } else {
        facts.languages.join(", ")
    };
    let frameworks = if facts.framework_hints.is_empty() {
        "none".to_owned()
    } else {
        facts.framework_hints.join(", ")
    };
    let manifests = if facts.manifests.is_empty() {
        "none".to_owned()
    } else {
        facts.manifests.join(", ")
    };
    fs.replace_generated(
        root,
        ".brief-map/application/overview.md",
        &format!("## Generated facts\n- Languages: {languages}\n- Framework hints: {frameworks}"),
    )?;
    fs.replace_generated(
        root,
        ".brief-map/architecture/index.md",
        &format!("## Generated facts\n- Manifests: {manifests}"),
    )?;
    fs.replace_generated(
        root,
        ".brief-map/changes/current.md",
        "Current changed files are reported by `repo-brief update`.",
    )?;
    Ok(())
}

fn is_excluded_from_changes(root: &Path, relative: &str) -> bool {
    let normalized = relative.replace('\\', "/");
    if normalized == ".brief-map/changes/current.md" {
        return true;
    }
    let rel_path = Path::new(&normalized);
    let mut current = rel_path.parent();
    while let Some(parent) = current {
        if parent.as_os_str().is_empty() {
            break;
        }
        let manifest_path = root.join(parent).join("manifest.json");
        if manifest_path.is_file()
            && let Ok(content) = std::fs::read_to_string(&manifest_path)
            && content.contains("\"schema_version\"")
            && content.contains("\"outputs\"")
        {
            return true;
        }
        current = parent.parent();
    }
    false
}

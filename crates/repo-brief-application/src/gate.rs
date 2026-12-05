use std::path::Path;

use repo_brief_domain::diagnostics::Diagnostic;
use repo_brief_domain::gate::GateReport;

use crate::lifecycle::{GitPort, LifecycleFs};
use crate::repository_index::IndexStore;

pub struct GateOptions<'a> {
    pub loc_budget: usize,
    pub allow_weakening: bool,
    pub allow_escapes: bool,
    pub revisions: Option<(&'a str, &'a str)>,
}

pub fn run_gate(
    root: &Path,
    options: GateOptions<'_>,
    git: &impl GitPort,
    fs: &impl LifecycleFs,
    index: &impl IndexStore,
) -> Result<GateReport, Diagnostic> {
    let (diff, changed_files) = match options.revisions {
        Some((base, head)) => git.diff_between(root, base, head)?,
        None => (git.diff(root), git.changed_files(root)),
    };
    let (diff_loc, test_weakening, escape_hatches, mut errors, mut warnings) =
        repo_brief_domain::gate::evaluate_diff(
            &diff,
            options.loc_budget,
            options.allow_weakening,
            options.allow_escapes,
        );

    if let Ok(mappings) = fs.load_doc_mappings(root)
        && !mappings.is_empty()
    {
        let drift_warnings = repo_brief_domain::gate::check_doc_drift(&mappings, &changed_files);
        warnings.extend(drift_warnings);
    }

    let mut boundary_violations = Vec::new();
    let mut blast_radius_set = std::collections::HashSet::new();
    if let Ok(indexed) = index.indexed_content(root) {
        let edges: Vec<(String, String)> = indexed
            .edges
            .into_iter()
            .map(|e| (e.source, e.target))
            .collect();

        let dep_graph =
            repo_brief_domain::graph::DependencyGraph::from_edges(edges.iter().cloned());
        for changed in &changed_files {
            for affected in dep_graph.blast_radius(changed, None) {
                if !changed_files.contains(&affected) {
                    blast_radius_set.insert(affected);
                }
            }
        }

        if let Ok(rules) = fs.load_boundaries(root)
            && !rules.is_empty()
        {
            boundary_violations = repo_brief_domain::gate::check_boundaries(&rules, &edges);
            for v in &boundary_violations {
                errors.push(v.clone());
            }
        }
    }

    let mut blast_radius: Vec<String> = blast_radius_set.into_iter().collect();
    blast_radius.sort();

    let risk_level = if diff_loc > 300 || blast_radius.len() > 15 || !test_weakening.is_empty() {
        "strict".to_string()
    } else if diff_loc > 100 || blast_radius.len() > 5 {
        "standard".to_string()
    } else {
        "light".to_string()
    };

    let ok = errors.is_empty();
    let auto_lesson = if ok {
        None
    } else {
        crate::lessons::maybe_record_failure_lesson(root, "gate", &errors)
    };
    Ok(GateReport {
        ok,
        diff_loc,
        loc_budget: options.loc_budget,
        test_weakening,
        escape_hatches,
        boundary_violations,
        blast_radius,
        risk_level,
        errors,
        warnings,
        auto_lesson,
    })
}

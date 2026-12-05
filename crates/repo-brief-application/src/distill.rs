use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use regex::Regex;
use repo_brief_domain::diagnostics::{Diagnostic, ErrorKind};
use repo_brief_domain::distill::{
    ApiEndpoint, ContextCapsule, DataModel, DistillReport, ModelField, TopologyMap, TopologyModule,
};

use crate::lifecycle::LifecycleFs;
use crate::repository_index::{IndexStore, SourceCatalog};

pub fn run_distill(
    root: &Path,
    _fs: &impl LifecycleFs,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
) -> Result<DistillReport, Diagnostic> {
    let source_docs = catalog.discover(root)?;
    let mut endpoints = Vec::new();
    let mut models = Vec::new();

    let re_go_route = Regex::new(r#"(?m)(?:r|router|api|e|v1|app)\.(GET|POST|PUT|DELETE|PATCH)\(\s*["']([^"']+)["'],\s*([A-Za-z0-9_.]+)"#)
        .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    let re_ts_route =
        Regex::new(r#"(?m)(?:app|router)\.(get|post|put|delete|patch)\(\s*["']([^"']+)["']"#)
            .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    let re_py_route =
        Regex::new(r#"(?m)@(?:app|router|api)\.(get|post|put|delete|patch)\(\s*["']([^"']+)["']"#)
            .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    let re_rust_route = Regex::new(
        r#"(?m)\.route\(\s*["']([^"']+)["'],\s*(get|post|put|delete|patch)\(\s*([A-Za-z0-9_:]+)\)"#,
    )
    .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;

    let re_rust_struct =
        Regex::new(r#"(?m)(?:pub\s+)?struct\s+([A-Z][A-Za-z0-9_]*)\s*\{([^}]+)\}"#)
            .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    let re_go_struct = Regex::new(r#"(?m)type\s+([A-Z][A-Za-z0-9_]*)\s+struct\s*\{([^}]+)\}"#)
        .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    let re_ts_interface = Regex::new(
        r#"(?m)(?:export\s+)?(?:interface|type)\s+([A-Z][A-Za-z0-9_]*)\s*=?\s*\{([^}]+)\}"#,
    )
    .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;

    for doc in &source_docs {
        let content = &doc.content;
        let file = &doc.path;

        // Extract routes
        for cap in re_go_route.captures_iter(content) {
            endpoints.push(ApiEndpoint {
                method: cap[1].to_uppercase(),
                path: cap[2].to_string(),
                handler: cap[3].to_string(),
                file: file.clone(),
            });
        }
        for cap in re_ts_route.captures_iter(content) {
            endpoints.push(ApiEndpoint {
                method: cap[1].to_uppercase(),
                path: cap[2].to_string(),
                handler: "handler".to_string(),
                file: file.clone(),
            });
        }
        for cap in re_py_route.captures_iter(content) {
            endpoints.push(ApiEndpoint {
                method: cap[1].to_uppercase(),
                path: cap[2].to_string(),
                handler: "endpoint".to_string(),
                file: file.clone(),
            });
        }
        for cap in re_rust_route.captures_iter(content) {
            endpoints.push(ApiEndpoint {
                method: cap[2].to_uppercase(),
                path: cap[1].to_string(),
                handler: cap[3].to_string(),
                file: file.clone(),
            });
        }

        // Extract models (Rust)
        if file.ends_with(".rs") {
            for cap in re_rust_struct.captures_iter(content) {
                let name = cap[1].to_string();
                let body = &cap[2];
                let mut fields = Vec::new();
                for line in body.lines() {
                    let line = line.trim();
                    if line.starts_with("//") || line.starts_with("/*") || line.is_empty() {
                        continue;
                    }
                    if let Some((f_name, f_type)) = line.split_once(':') {
                        let clean_name = f_name.trim_start_matches("pub").trim().to_string();
                        let clean_type = f_type.trim().trim_end_matches(',').trim().to_string();
                        if !clean_name.is_empty() && !clean_type.is_empty() {
                            fields.push(ModelField {
                                name: clean_name,
                                field_type: clean_type,
                            });
                        }
                    }
                }
                if !fields.is_empty() && fields.len() <= 20 {
                    models.push(DataModel {
                        name,
                        file: file.clone(),
                        fields,
                    });
                }
            }
        }

        // Extract models (Go)
        if file.ends_with(".go") {
            for cap in re_go_struct.captures_iter(content) {
                let name = cap[1].to_string();
                let body = &cap[2];
                let mut fields = Vec::new();
                for line in body.lines() {
                    let line = line.trim();
                    if line.starts_with("//") || line.is_empty() {
                        continue;
                    }
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        fields.push(ModelField {
                            name: parts[0].to_string(),
                            field_type: parts[1].to_string(),
                        });
                    }
                }
                if !fields.is_empty() && fields.len() <= 20 {
                    models.push(DataModel {
                        name,
                        file: file.clone(),
                        fields,
                    });
                }
            }
        }

        // Extract models (TS)
        if file.ends_with(".ts") || file.ends_with(".tsx") {
            for cap in re_ts_interface.captures_iter(content) {
                let name = cap[1].to_string();
                let body = &cap[2];
                let mut fields = Vec::new();
                for line in body.lines() {
                    let line = line.trim();
                    if line.starts_with("//") || line.is_empty() {
                        continue;
                    }
                    if let Some((f_name, f_type)) = line.split_once(':') {
                        let clean_name = f_name.trim_end_matches('?').trim().to_string();
                        let clean_type = f_type.trim().trim_end_matches(';').trim().to_string();
                        if !clean_name.is_empty() && !clean_type.is_empty() {
                            fields.push(ModelField {
                                name: clean_name,
                                field_type: clean_type,
                            });
                        }
                    }
                }
                if !fields.is_empty() && fields.len() <= 20 {
                    models.push(DataModel {
                        name,
                        file: file.clone(),
                        fields,
                    });
                }
            }
        }
    }

    // Build Topology Map
    let mut module_symbols: BTreeMap<String, usize> = BTreeMap::new();
    let mut module_deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut total_files = 0;
    let mut total_symbols = 0;

    if let Ok(indexed) = index.indexed_content(root) {
        total_files = indexed.documents.len();
        total_symbols = indexed.symbols.len();

        for doc in &indexed.documents {
            let module = extract_module_name(&doc.path);
            *module_symbols.entry(module).or_insert(0) += 1;
        }

        for edge in &indexed.edges {
            let src_mod = extract_module_name(&edge.source);
            let tgt_mod = extract_module_name(&edge.target);
            if src_mod != tgt_mod {
                module_deps.entry(src_mod).or_default().insert(tgt_mod);
            }
        }
    }

    let topology_modules: Vec<TopologyModule> = module_symbols
        .into_iter()
        .map(|(name, symbol_count)| {
            let dependencies = module_deps
                .get(&name)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .collect();
            TopologyModule {
                name: name.clone(),
                path: name,
                dependencies,
                symbol_count,
            }
        })
        .collect();

    let topology_map = TopologyMap {
        modules: topology_modules,
        total_files,
        total_symbols,
    };

    // Write generated artifacts
    let mut files_written = Vec::new();

    // 1. .brief-map/domains/api-inventory.md
    let api_markdown = format_api_inventory(&endpoints);
    write_file(root, ".brief-map/domains/api-inventory.md", &api_markdown)?;
    files_written.push(".brief-map/domains/api-inventory.md".to_string());

    // 2. .brief-map/domains/data-models.md
    let models_markdown = format_data_models(&models);
    write_file(root, ".brief-map/domains/data-models.md", &models_markdown)?;
    files_written.push(".brief-map/domains/data-models.md".to_string());

    // 3. .brief-map/generated/topology.json
    let topology_json = serde_json::to_string_pretty(&topology_map)
        .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    write_file(root, ".brief-map/generated/topology.json", &topology_json)?;
    files_written.push(".brief-map/generated/topology.json".to_string());

    Ok(DistillReport {
        ok: true,
        endpoints: endpoints.len(),
        models: models.len(),
        modules: topology_map.modules.len(),
        files_written,
    })
}

pub fn run_context(
    root: &Path,
    fs: &impl LifecycleFs,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
) -> Result<ContextCapsule, Diagnostic> {
    let facts = catalog.detect(root)?;
    let rules = fs.load_boundaries(root).unwrap_or_default();
    let repo_name = root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "repository".to_string());

    let (endpoints_count, models_count) = if let Ok(report) = run_distill(root, fs, catalog, index)
    {
        (report.endpoints, report.models)
    } else {
        (0, 0)
    };

    // Load recent decisions if available
    let mut recent_decisions = Vec::new();
    let decisions_dir = root.join(".brief-map/decisions");
    if decisions_dir.is_dir()
        && let Ok(entries) = std::fs::read_dir(&decisions_dir)
    {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".md") {
                recent_decisions.push(name);
            }
        }
    }
    recent_decisions.sort();

    let mut summary = String::new();
    summary.push_str(&format!("# Repository Context Capsule: {repo_name}\n\n"));
    summary.push_str("## Core Stack & Facts\n");
    summary.push_str(&format!("- Languages: {}\n", facts.languages.join(", ")));
    if !facts.framework_hints.is_empty() {
        summary.push_str(&format!(
            "- Frameworks: {}\n",
            facts.framework_hints.join(", ")
        ));
    }
    if !facts.manifests.is_empty() {
        summary.push_str(&format!("- Manifests: {}\n", facts.manifests.join(", ")));
    }
    summary.push_str(&format!("- Discovered API Endpoints: {endpoints_count}\n"));
    summary.push_str(&format!("- Extracted Data Models: {models_count}\n\n"));

    summary.push_str("## Architectural Boundaries & Quality Invariants\n");
    if rules.is_empty() {
        summary.push_str("- Default boundary policy active (no explicit boundary violations).\n");
    } else {
        for rule in &rules {
            summary.push_str(&format!(
                "- `{}` must not import: {}\n",
                rule.from,
                rule.disallow.join(", ")
            ));
        }
    }
    summary.push('\n');

    if !recent_decisions.is_empty() {
        summary.push_str("## Lessons / decisions\n");
        for dec in &recent_decisions {
            summary.push_str(&format!("- `.brief-map/decisions/{dec}`\n"));
        }
        summary.push('\n');
    }

    summary.push_str("## Guidance for AI Agents\n");
    summary.push_str(
        "1. Read `.brief-map/lobby.md`, then skim `.brief-map/decisions/` before repeating known mistakes.\n",
    );
    summary.push_str(
        "2. Check `.brief-map/boundaries.yaml` before planning features that cross modules.\n",
    );
    summary.push_str("3. Run `repo-brief update .` after modifying source files.\n");
    summary.push_str(
        "4. Run `repo-brief validate .` and `repo-brief gate .` before concluding your work.\n",
    );

    Ok(ContextCapsule {
        repository: repo_name,
        languages: facts.languages,
        framework_hints: facts.framework_hints,
        boundaries_count: rules.len(),
        endpoints_count,
        models_count,
        recent_decisions,
        summary_markdown: summary,
    })
}

fn write_file(root: &Path, relative: &str, content: &str) -> Result<(), Diagnostic> {
    let target = root.join(relative);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| Diagnostic::new(ErrorKind::Io, e.to_string()))?;
    }
    std::fs::write(&target, content).map_err(|e| Diagnostic::new(ErrorKind::Io, e.to_string()))?;
    Ok(())
}

fn extract_module_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() >= 2 {
        if parts[0] == "crates" || parts[0] == "packages" || parts[0] == "src" {
            format!("{}/{}", parts[0], parts[1])
        } else {
            parts[0].to_string()
        }
    } else {
        parts.first().copied().unwrap_or("root").to_string()
    }
}

fn format_api_inventory(endpoints: &[ApiEndpoint]) -> String {
    let mut out = String::new();
    out.push_str("# API Inventory\n\n");
    out.push_str("<!-- brief:generated:start -->\n");
    out.push_str("This inventory is automatically distilled from repository routes and controller definitions.\n\n");
    if endpoints.is_empty() {
        out.push_str("_No HTTP/REST routes detected in scanned sources._\n");
    } else {
        out.push_str("| Method | Path | Handler | Source File |\n");
        out.push_str("| :--- | :--- | :--- | :--- |\n");
        for ep in endpoints {
            out.push_str(&format!(
                "| `{}` | `{}` | `{}` | `{}` |\n",
                ep.method, ep.path, ep.handler, ep.file
            ));
        }
    }
    out.push_str("\n<!-- brief:generated:end -->\n");
    out
}

fn format_data_models(models: &[DataModel]) -> String {
    let mut out = String::new();
    out.push_str("# Data Models & Entities\n\n");
    out.push_str("<!-- brief:generated:start -->\n");
    out.push_str("Distilled domain structures, entities, and database model contracts.\n\n");

    if models.is_empty() {
        out.push_str("_No data models detected in scanned sources._\n");
    } else {
        out.push_str("```mermaid\nerDiagram\n");
        for model in models.iter().take(25) {
            out.push_str(&format!("  {} {{\n", model.name));
            for field in model.fields.iter().take(6) {
                let clean_type = field.field_type.replace(['<', '>', ' '], "_");
                out.push_str(&format!("    {} {}\n", clean_type, field.name));
            }
            out.push_str("  }\n");
        }
        out.push_str("```\n\n");

        out.push_str("## Model Catalog\n\n");
        for model in models {
            out.push_str(&format!("### `{}`\n", model.name));
            out.push_str(&format!("_Source: `{}`_\n\n", model.file));
            out.push_str("| Field | Type |\n");
            out.push_str("| :--- | :--- |\n");
            for field in &model.fields {
                out.push_str(&format!("| `{}` | `{}` |\n", field.name, field.field_type));
            }
            out.push('\n');
        }
    }
    out.push_str("<!-- brief:generated:end -->\n");
    out
}

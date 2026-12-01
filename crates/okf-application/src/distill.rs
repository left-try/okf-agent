use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use okf_domain::diagnostics::{Diagnostic, ErrorKind};
use okf_domain::distill::{
    ApiEndpoint, ContextCapsule, DataModel, DistillReport, ModelField, TopologyMap, TopologyModule,
};
use regex::Regex;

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

    let re_go_route = Regex::new(r#"(?m)\b[A-Za-z_]\w*\.(GET|POST|PUT|DELETE|PATCH|Get|Post|Put|Delete|Patch|Head|Options|Connect|Trace)\(\s*["']([^"']+)["']\s*,\s*([A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*)"#)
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
        let normalized_file = file.to_ascii_lowercase();
        if [
            "/test/",
            "/tests/",
            "/__tests__/",
            "/bench/",
            "/benches/",
            "/loadtest/",
            "/ent/",
            "/generated/",
            ".test.",
            ".spec.",
        ]
        .iter()
        .any(|marker| normalized_file.contains(marker))
            || normalized_file.ends_with("_test.go")
            || normalized_file.ends_with("_test.rs")
        {
            continue;
        }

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

        // Keep data contracts and domain entities; adapter implementation
        // structs (stores, clients, query builders) make inventories noisy.
        let include_model = include_model_source(file);

        // Extract models (Rust)
        if include_model && file.ends_with(".rs") {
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
        if include_model && file.ends_with(".go") {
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
        if include_model && (file.ends_with(".ts") || file.ends_with(".tsx")) {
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

    // A route may match more than one language/framework recognizer (and
    // framework decorators often have both handler and endpoint wrappers).
    // Keep one inventory row per method/path/source, preferring a concrete
    // handler name over generic placeholders.
    endpoints.sort_by(|left, right| {
        (&left.file, &left.method, &left.path, &left.handler).cmp(&(
            &right.file,
            &right.method,
            &right.path,
            &right.handler,
        ))
    });
    endpoints.dedup_by(|right, left| {
        if left.file == right.file && left.method == right.method && left.path == right.path {
            if left.handler == "handler" || left.handler == "endpoint" {
                left.handler = right.handler.clone();
            }
            true
        } else {
            false
        }
    });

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

    // 1. .okf/domains/api-inventory.md
    let api_markdown = format_api_inventory(&endpoints);
    write_file(root, ".okf/domains/api-inventory.md", &api_markdown)?;
    files_written.push(".okf/domains/api-inventory.md".to_string());

    // 2. .okf/domains/data-models.md
    let models_markdown = format_data_models(&models);
    write_file(root, ".okf/domains/data-models.md", &models_markdown)?;
    files_written.push(".okf/domains/data-models.md".to_string());

    // 3. .okf/generated/topology.json
    let topology_json = serde_json::to_string_pretty(&topology_map)
        .map_err(|e| Diagnostic::new(ErrorKind::Internal, e.to_string()))?;
    write_file(root, ".okf/generated/topology.json", &topology_json)?;
    files_written.push(".okf/generated/topology.json".to_string());

    Ok(DistillReport {
        ok: true,
        endpoints: endpoints.len(),
        models: models.len(),
        modules: topology_map.modules.len(),
        files_written,
    })
}

fn include_model_source(file: &str) -> bool {
    let file = file.to_ascii_lowercase();
    [
        "/domain/",
        "/domains/",
        "/model/",
        "/models/",
        "/transport/",
        "/dto/",
    ]
    .iter()
    .any(|area| file.contains(area))
        || file.starts_with("domain/")
        || file.starts_with("models/")
}

#[cfg(test)]
mod tests {
    use super::include_model_source;
    use regex::Regex;

    #[test]
    fn model_inventory_omits_adapter_structs_and_keeps_domain_contracts() {
        assert!(!include_model_source(
            "backend/internal/adapters/chat/store.go"
        ));
        assert!(include_model_source("backend/internal/domain/message.go"));
        assert!(include_model_source(
            "backend/internal/transport/http/request.go"
        ));
    }

    #[test]
    fn go_route_pattern_matches_chi_routes_with_mounted_prefix_local_paths() {
        let routes = Regex::new(r#"(?m)\b[A-Za-z_]\w*\.(GET|POST|PUT|DELETE|PATCH|Get|Post|Put|Delete|Patch|Head|Options|Connect|Trace)\(\s*["']([^"']+)["']\s*,\s*([A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*)"#).unwrap();
        let found: Vec<_> = routes
            .captures_iter(
                "router.Get(\"/events\", handler.events)\nsub.Post(\"/revoke\", handler.revoke)",
            )
            .collect();
        assert_eq!(found.len(), 2);
        assert_eq!(&found[0][1], "Get");
        assert_eq!(&found[0][2], "/events");
        assert_eq!(&found[0][3], "handler.events");
    }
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
    let decisions_dir = root.join(".okf/decisions");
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
        summary.push_str("## Architecture Decision Records (ADRs)\n");
        for dec in &recent_decisions {
            summary.push_str(&format!("- `.okf/decisions/{dec}`\n"));
        }
        summary.push('\n');
    }

    summary.push_str("## Guidance for AI Agents\n");
    summary.push_str(
        "1. Check `.okf/boundaries.yaml` and `.okf/domains/` before planning new features.\n",
    );
    summary.push_str("2. Run `okf-agent update .` after modifying source files.\n");
    summary.push_str(
        "3. Run `okf-agent validate .` and `okf-agent gate .` before concluding your work.\n",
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
    out.push_str("<!-- okf:generated:start -->\n");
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
    out.push_str("\n<!-- okf:generated:end -->\n");
    out
}

fn format_data_models(models: &[DataModel]) -> String {
    let mut out = String::new();
    out.push_str("# Data Models & Entities\n\n");
    out.push_str("<!-- okf:generated:start -->\n");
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
    out.push_str("<!-- okf:generated:end -->\n");
    out
}

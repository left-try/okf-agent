use crate::{
    docs::{self, DocsPort},
    lifecycle::{self, GitPort, LifecycleFs},
    repository_index::{IndexStore, SourceCatalog},
};
use repo_brief_domain::diagnostics::Diagnostic;
use std::path::Path;

pub struct RunRequest<'a> {
    pub root: &'a Path,
    pub agent: &'a str,
    pub task: &'a str,
}

pub fn prepare(
    request: RunRequest<'_>,
    fs: &impl LifecycleFs,
    git: &impl GitPort,
    catalog: &impl SourceCatalog,
    index: &impl IndexStore,
    docs_port: &impl DocsPort,
) -> Result<serde_json::Value, Diagnostic> {
    let RunRequest { root, agent, task } = request;
    lifecycle::ensure_initialized(root, fs, git, catalog)?;
    if !crate::repository_index::is_current(root, catalog, index)? {
        crate::repository_index::build(root, catalog, index)?;
    }
    if !docs::check(root, None, docs_port)?.ok {
        docs::build(root, None, catalog, index, docs_port)?;
    }
    let request = if task.trim().is_empty() {
        "repository onboarding"
    } else {
        task.trim()
    };
    let matches = index.search(root, request, 8)?;
    let context = serde_json::json!({"request":request,"matches":matches,"concepts":[],"protocol":"Retrieve context before edits; update knowledge after edits; validate before completion."});
    let context_delivery = if agent == "windsurf" || agent == "cursor-editor" {
        "The repository is opened in the editor; the OKF protocol points to the prepared context file when present."
    } else {
        "The prepared context is sent as the initial prompt to the launched command-line client."
    };
    let payload = serde_json::json!({"agent":agent,"root":root.to_string_lossy(),"task":task,"context":context,"instructions":"Call repo_brief.get_change_context before editing, then update and validate.","context_delivery":context_delivery});
    Ok(payload)
}

use clap::Args;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Args)]
pub struct InitArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(long)]
    pub profiles: Option<String>,
}
#[derive(Debug, Args)]
pub struct UpdateArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(long="changed-files",num_args=0..)]
    pub changed_files: Option<Vec<String>>,
}
pub fn initialize(args: InitArgs) -> i32 {
    let root = root(&args.path);
    let profiles = args
        .profiles
        .as_deref()
        .map(|v| {
            v.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    match okf_application::docs::initialize_with_docs(
        &root,
        &profiles,
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_git::Git,
        &okf_adapter_fs::discovery::FsSourceCatalog,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
        &okf_adapter_fs::docs::FsDocs,
    ) {
        Ok(report) => {
            let code = if report.adapter_conflicts.is_empty() {
                0
            } else {
                1
            };
            emit(
                &serde_json::json!({"root":root,"created":report.created,"artifacts":report.artifacts,"index":report.index,"docs":report.docs,"adapter_conflicts":report.adapter_conflicts}),
                code,
            )
        }
        Err(error) => diagnostic(error),
    }
}
#[derive(Debug, Args)]
pub struct ValidateArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
}
#[derive(Debug, Args)]
pub struct GateArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Compare committed changes from this base instead of the working tree.
    #[arg(long)]
    pub base: Option<String>,
    /// End of the committed comparison (defaults to HEAD).
    #[arg(long, requires = "base")]
    pub head: Option<String>,
    #[arg(long, default_value_t = 400)]
    pub max_loc: usize,
    #[arg(long)]
    pub allow_weakening: bool,
    #[arg(long)]
    pub allow_escapes: bool,
}
#[derive(Debug, Args)]
pub struct DoctorArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
}
#[derive(Debug, Args)]
pub struct InstallArgs {
    #[arg(long = "skills-dir")]
    pub skills_dir: Option<PathBuf>,
}
#[derive(Debug, Args)]
pub struct RecordDecisionArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(long)]
    pub title: String,
    #[arg(long, visible_alias = "summary")]
    pub rationale: String,
    #[arg(long = "source")]
    pub sources: Vec<String>,
}
#[derive(Debug, Args)]
pub struct DistillArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
}
#[derive(Debug, Args)]
pub struct ContextArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
}

pub fn update(args: UpdateArgs) -> i32 {
    let root = root(&args.path);
    match okf_application::lifecycle::update(
        &root,
        args.changed_files.as_deref(),
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_git::Git,
        &okf_adapter_fs::discovery::FsSourceCatalog,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, 0),
        Err(error) => diagnostic(error),
    }
}
pub fn validate(args: ValidateArgs) -> i32 {
    let root = root(&args.path);
    match okf_application::lifecycle::validate(
        &root,
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_fs::discovery::FsSourceCatalog,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, if result.ok { 0 } else { 1 }),
        Err(error) => diagnostic(error),
    }
}
pub fn gate(args: GateArgs) -> i32 {
    let root = root(&args.path);
    match okf_application::gate::run_gate(
        &root,
        okf_application::gate::GateOptions {
            loc_budget: args.max_loc,
            allow_weakening: args.allow_weakening,
            allow_escapes: args.allow_escapes,
            revisions: args
                .base
                .as_deref()
                .map(|base| (base, args.head.as_deref().unwrap_or("HEAD"))),
        },
        &okf_adapter_git::Git,
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, if result.ok { 0 } else { 1 }),
        Err(error) => diagnostic(error),
    }
}
pub fn doctor(args: DoctorArgs) -> i32 {
    let root = root(&args.path);
    let validation = match okf_application::lifecycle::validate(
        &root,
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_fs::discovery::FsSourceCatalog,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => result,
        Err(error) => return diagnostic(error),
    };
    let clients = serde_json::json!({"codex":executable("codex"),"claude":executable("claude"),"gemini":executable("gemini")});
    let payload = serde_json::json!({"root":root.to_string_lossy(),"git":okf_adapter_git::git_dir(&root).is_ok(),"client":clients,"validation":validation});
    emit(&payload, if validation.ok { 0 } else { 1 })
}
pub fn install(args: InstallArgs) -> i32 {
    match okf_application::lifecycle::install_codex_skill(
        args.skills_dir.as_deref(),
        &okf_adapter_fs::lifecycle::FsLifecycle,
    ) {
        Ok(path) => emit(
            &serde_json::json!({"skill":path,"next":"Restart Codex to discover the skill, then work normally in any repository."}),
            0,
        ),
        Err(error) => diagnostic(error),
    }
}
pub fn record_decision(args: RecordDecisionArgs) -> i32 {
    let root = root(&args.path);
    match okf_application::lifecycle::record_decision(
        &root,
        &args.title,
        &args.rationale,
        &args.sources,
        &okf_adapter_fs::lifecycle::FsLifecycle,
    ) {
        Ok(path) => emit(&serde_json::json!({"path":path}), 0),
        Err(error) => diagnostic(error),
    }
}
pub fn distill(args: DistillArgs) -> i32 {
    let root = root(&args.path);
    match okf_application::distill::run_distill(
        &root,
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_fs::discovery::FsSourceCatalog,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, 0),
        Err(error) => diagnostic(error),
    }
}
pub fn context(args: ContextArgs) -> i32 {
    let root = root(&args.path);
    match okf_application::distill::run_context(
        &root,
        &okf_adapter_fs::lifecycle::FsLifecycle,
        &okf_adapter_fs::discovery::FsSourceCatalog,
        &okf_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, 0),
        Err(error) => diagnostic(error),
    }
}

fn root(path: &Path) -> PathBuf {
    okf_adapter_git::repo_root(path)
        .unwrap_or_else(|_| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
}
fn executable(name: &str) -> bool {
    super::process::contains(name)
}
fn diagnostic(error: okf_domain::diagnostics::Diagnostic) -> i32 {
    let text = error.to_string();
    super::support::capture_error(&text);
    emit(&serde_json::json!({"error":error}), 2)
}
fn emit(value: &impl Serialize, code: i32) -> i32 {
    match serde_json::to_string_pretty(value) {
        Ok(output) => {
            println!("{output}");
            code
        }
        Err(error) => {
            eprintln!("cannot serialize lifecycle result: {error}");
            2
        }
    }
}

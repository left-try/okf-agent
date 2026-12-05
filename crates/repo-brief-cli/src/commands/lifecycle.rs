use clap::Args;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Args)]
pub struct InitArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    #[arg(long)]
    pub profiles: Option<String>,
    /// Install git hooks (off by default; also enabled by REPO_BRIEF_INSTALL_HOOKS=1).
    #[arg(long)]
    pub with_hooks: bool,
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
    match repo_brief_application::docs::initialize_with_docs_options(
        &root,
        &profiles,
        args.with_hooks,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_git::Git,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
        &repo_brief_adapter_fs::docs::FsDocs,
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
pub struct CompactArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
}
#[derive(Debug, Args)]
pub struct ContextArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
}
#[derive(Debug, Args)]
pub struct LobbyArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Bias hubs toward these paths (Aider-style personalization).
    #[arg(long = "focus")]
    pub focus: Vec<String>,
    /// Token budget for the Key symbols strip (default 400; 0 disables).
    #[arg(long = "map-tokens", default_value_t = 400)]
    pub map_tokens: usize,
    /// Write `.brief-map/lobby.md` instead of only printing markdown.
    #[arg(long)]
    pub write: bool,
}
#[derive(Debug, Args)]
pub struct TaskArgs {
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Set the active-task summary (capped scratch for agents).
    #[arg(long = "set")]
    pub set: Option<String>,
    /// Focus files associated with the active task.
    #[arg(long = "file")]
    pub files: Vec<String>,
    /// Clear the active-task scratch.
    #[arg(long)]
    pub clear: bool,
}

pub fn update(args: UpdateArgs) -> i32 {
    let root = root(&args.path);
    match repo_brief_application::lifecycle::update(
        &root,
        args.changed_files.as_deref(),
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_git::Git,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, 0),
        Err(error) => diagnostic(error),
    }
}
pub fn validate(args: ValidateArgs) -> i32 {
    let root = root(&args.path);
    match repo_brief_application::lifecycle::validate(
        &root,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, if result.ok { 0 } else { 1 }),
        Err(error) => diagnostic(error),
    }
}
pub fn gate(args: GateArgs) -> i32 {
    let root = root(&args.path);
    match repo_brief_application::gate::run_gate(
        &root,
        repo_brief_application::gate::GateOptions {
            loc_budget: args.max_loc,
            allow_weakening: args.allow_weakening,
            allow_escapes: args.allow_escapes,
            revisions: args
                .base
                .as_deref()
                .map(|base| (base, args.head.as_deref().unwrap_or("HEAD"))),
        },
        &repo_brief_adapter_git::Git,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, if result.ok { 0 } else { 1 }),
        Err(error) => diagnostic(error),
    }
}
pub fn doctor(args: DoctorArgs) -> i32 {
    let root = root(&args.path);
    let validation = match repo_brief_application::lifecycle::validate(
        &root,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => result,
        Err(error) => return diagnostic(error),
    };
    let context_health = repo_brief_application::context_health::measure(&root);
    let clients = serde_json::json!({"codex":executable("codex"),"claude":executable("claude"),"gemini":executable("gemini")});
    let payload = serde_json::json!({
        "root": root.to_string_lossy(),
        "git": repo_brief_adapter_git::git_dir(&root).is_ok(),
        "client": clients,
        "validation": validation,
        "context_health": context_health,
    });
    let code = if validation.ok && context_health.ok {
        0
    } else {
        1
    };
    emit(&payload, code)
}
pub fn install(args: InstallArgs) -> i32 {
    match repo_brief_application::lifecycle::install_codex_skill(
        args.skills_dir.as_deref(),
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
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
    match repo_brief_application::lifecycle::record_decision(
        &root,
        &args.title,
        &args.rationale,
        &args.sources,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
    ) {
        Ok(path) => emit(&serde_json::json!({"path":path}), 0),
        Err(error) => diagnostic(error),
    }
}
pub fn compact(args: CompactArgs) -> i32 {
    let root = root(&args.path);
    match repo_brief_application::lifecycle::compact(
        &root,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, if result.after.ok { 0 } else { 1 }),
        Err(error) => diagnostic(error),
    }
}
pub fn lobby(args: LobbyArgs) -> i32 {
    let root = root(&args.path);
    let focus = args.focus.clone();
    let map_tokens = args.map_tokens;
    let options = repo_brief_application::lobby::LobbyOptions {
        focus: args.focus,
        map_tokens,
        active_task: Vec::new(),
    };
    if args.write {
        match repo_brief_application::lifecycle::write_lobby_with_options(
            &root,
            &repo_brief_adapter_fs::lifecycle::FsLifecycle,
            &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
            &options,
        ) {
            Ok(()) => {
                let markdown =
                    std::fs::read_to_string(root.join(".brief-map/lobby.md")).unwrap_or_default();
                emit(
                    &serde_json::json!({
                        "path": ".brief-map/lobby.md",
                        "lines": markdown.lines().count(),
                        "tokens_est": repo_brief_application::context_health::estimate_tokens(markdown.chars().count()),
                        "focus": focus,
                        "map_tokens": map_tokens,
                    }),
                    0,
                )
            }
            Err(error) => diagnostic(error),
        }
    } else {
        match repo_brief_application::lifecycle::render_lobby_markdown(
            &root,
            &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
            &options,
        ) {
            Ok(markdown) => {
                println!("{markdown}");
                0
            }
            Err(error) => diagnostic(error),
        }
    }
}
pub fn task(args: TaskArgs) -> i32 {
    let root = root(&args.path);
    if args.clear {
        return match repo_brief_application::active_task::clear(&root) {
            Ok(report) => emit(&report, 0),
            Err(error) => emit(&serde_json::json!({"error": error}), 2),
        };
    }
    if let Some(summary) = args.set {
        let task = repo_brief_application::active_task::ActiveTask {
            summary,
            files: args.files,
        };
        return match repo_brief_application::active_task::write(&root, &task) {
            Ok(report) => {
                let _ = repo_brief_application::lifecycle::write_lobby_from_index(
                    &root,
                    &repo_brief_adapter_fs::lifecycle::FsLifecycle,
                    &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
                );
                emit(&report, 0)
            }
            Err(error) => emit(&serde_json::json!({"error": error}), 2),
        };
    }
    let task = repo_brief_application::active_task::read(&root);
    emit(
        &serde_json::json!({
            "path": ".brief-map/changes/current.md",
            "task": task,
        }),
        0,
    )
}
pub fn distill(args: DistillArgs) -> i32 {
    let root = root(&args.path);
    match repo_brief_application::distill::run_distill(
        &root,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, 0),
        Err(error) => diagnostic(error),
    }
}
pub fn context(args: ContextArgs) -> i32 {
    let root = root(&args.path);
    match repo_brief_application::distill::run_context(
        &root,
        &repo_brief_adapter_fs::lifecycle::FsLifecycle,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    ) {
        Ok(result) => emit(&result, 0),
        Err(error) => diagnostic(error),
    }
}

fn root(path: &Path) -> PathBuf {
    repo_brief_adapter_git::repo_root(path)
        .unwrap_or_else(|_| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
}
fn executable(name: &str) -> bool {
    super::process::contains(name)
}
fn diagnostic(error: repo_brief_domain::diagnostics::Diagnostic) -> i32 {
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

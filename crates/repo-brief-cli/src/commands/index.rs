use std::path::PathBuf;

use clap::Args;
use serde::Serialize;

#[derive(Debug, Args)]
pub struct IndexArgs {
    #[arg(default_value = ".")]
    path: PathBuf,
}

pub fn run(args: IndexArgs) -> i32 {
    let root = super::root(&args.path);
    let result = repo_brief_application::repository_index::build(
        &root,
        &repo_brief_adapter_fs::discovery::FsSourceCatalog,
        &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
    )
    .and_then(|report| {
        repo_brief_application::lifecycle::write_lobby_from_index(
            &root,
            &repo_brief_adapter_fs::lifecycle::FsLifecycle,
            &repo_brief_adapter_sqlite::repository::SqliteIndexStore,
        )?;
        Ok(report)
    });
    match result {
        Ok(report) => print_json(&report, 0),
        Err(error) => print_json(&serde_json::json!({"error": error}), 2),
    }
}

fn print_json(value: &impl Serialize, code: i32) -> i32 {
    match serde_json::to_string_pretty(value) {
        Ok(output) => {
            println!("{output}");
            code
        }
        Err(error) => {
            eprintln!("cannot serialize index result: {error}");
            2
        }
    }
}

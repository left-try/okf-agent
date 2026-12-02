//! CLI adapter for the optional local Stovo Insight memory companion.

use clap::{Args, Subcommand};
use okf_application::insight_setup::{self, Action, Client, CommandOutput, ProcessRunner};
use std::{io, path::PathBuf};

#[derive(Debug, Args)]
pub struct InsightArgs {
    #[command(subcommand)]
    command: InsightCommand,
}

#[derive(Debug, Subcommand)]
enum InsightCommand {
    /// Install the pinned Stovo Insight Memory companion and register MCP.
    Setup {
        #[arg(long, default_value = "all", value_parser = ["all", "codex", "claude"])]
        client: String,
        /// Install the local sidecar from an Insight checkout's embedded/ directory.
        #[arg(long, value_name = "PATH")]
        source: Option<PathBuf>,
    },
    /// Show companion version and supported MCP client state.
    Status,
    /// Remove OKF-managed MCP registrations while retaining memory data.
    Remove {
        #[arg(long, default_value = "all", value_parser = ["all", "codex", "claude"])]
        client: String,
    },
}

pub fn run(args: InsightArgs) -> i32 {
    let action = match args.command {
        InsightCommand::Setup { client, source } => match source {
            Some(path) => Action::SetupFromSource(parse_client(&client), path),
            None => Action::Setup(parse_client(&client)),
        },
        InsightCommand::Status => Action::Status,
        InsightCommand::Remove { client } => Action::Remove(parse_client(&client)),
    };
    let runner = SystemRunner;
    let (report, code) = insight_setup::execute(action, &config_home(), &runner);
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_default()
    );
    code
}

fn parse_client(name: &str) -> Client {
    match name {
        "codex" => Client::Codex,
        "claude" => Client::Claude,
        _ => Client::All,
    }
}

fn config_home() -> PathBuf {
    #[cfg(windows)]
    if let Some(path) = std::env::var_os("APPDATA") {
        return PathBuf::from(path);
    }
    if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(path);
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config")
}

struct SystemRunner;

impl ProcessRunner for SystemRunner {
    fn contains(&self, executable: &str) -> bool {
        super::process::contains(executable)
    }

    fn output(&self, executable: &str, args: &[String]) -> Result<CommandOutput, String> {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = super::process::output(executable, &args)
            .map_err(|error: io::Error| error.to_string())?;
        Ok(CommandOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

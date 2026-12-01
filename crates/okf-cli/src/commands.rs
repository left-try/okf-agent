//! Command-line parsing and dispatch for OKF Agent.

use std::{ffi::OsString, io::IsTerminal};

use clap::{Parser, Subcommand};
use serde_json::json;

mod bundle;
mod docs;
mod index;
mod insight;
mod lifecycle;
mod mcp;
mod process;
mod run;
mod skills;
mod workflow;

#[derive(Debug, Parser)]
#[command(
    name = "okf-agent",
    version,
    about = "Rust implementation of OKF Agent"
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Show the commands implemented by this Rust binary.
    Capabilities,
    /// Initialize repository knowledge, adapters, index, and local docs.
    Init(lifecycle::InitArgs),
    /// Inspect or resolve the repository workflow policy.
    Workflow(workflow::WorkflowArgs),
    /// Build the disposable local repository index.
    Index(index::IndexArgs),
    /// Index and query a standalone Markdown bundle.
    Bundle(bundle::BundleArgs),
    /// Refresh repository-owned OKF knowledge.
    Update(lifecycle::UpdateArgs),
    /// Validate repository-owned OKF knowledge.
    Validate(lifecycle::ValidateArgs),
    /// Check cognitive debt gates (diff size, test weakening, escape hatches, boundaries).
    Gate(lifecycle::GateArgs),
    /// Report repository and client readiness.
    Doctor(lifecycle::DoctorArgs),
    /// Install the Codex OKF skill.
    Install(lifecycle::InstallArgs),
    /// Record a repository decision.
    #[command(name = "record-decision")]
    RecordDecision(lifecycle::RecordDecisionArgs),
    /// Build, check, or serve the local documentation wiki.
    Docs(docs::DocsArgs),
    /// Prepare a repository for an agent and optionally launch its client.
    Run(run::RunArgs),
    /// Run the Model Context Protocol server over stdio.
    Mcp(mcp::McpArgs),
    /// Install or inspect optional external Codex plugin profiles.
    Skills(skills::SkillsArgs),
    /// Install and manage the optional local Stovo Insight memory companion.
    Insight(insight::InsightArgs),
    /// Distill API routes, data models, and topology into knowledge artifacts.
    Distill(lifecycle::DistillArgs),
    /// Emit a dense repository context capsule for AI agents.
    Context(lifecycle::ContextArgs),
    /// Preserve a useful structured response for unknown commands.
    #[command(external_subcommand)]
    Unsupported(Vec<OsString>),
}

impl Cli {
    pub fn run(self) -> i32 {
        if std::io::stderr().is_terminal()
            && matches!(
                &self.command,
                Command::Index(_) | Command::Update(_) | Command::Validate(_) | Command::Doctor(_)
            )
            && let Some(notice) = okf_adapter_mcp::update_check::cli_notice()
        {
            eprintln!(
                "okf-agent update available: {} (installed {}); {}",
                notice["latest"].as_str().unwrap_or("unknown"),
                env!("CARGO_PKG_VERSION"),
                notice["release_url"].as_str().unwrap_or("")
            );
        }
        match self.command {
            Command::Capabilities => {
                let implemented = vec![
                    "capabilities",
                    "init",
                    "index",
                    "workflow show",
                    "workflow explain",
                    "workflow resolve",
                    "bundle index",
                    "bundle update",
                    "bundle validate",
                    "bundle search",
                    "bundle backlinks",
                    "bundle neighborhood",
                    "bundle export",
                    "update",
                    "validate",
                    "gate",
                    "doctor",
                    "install",
                    "record-decision",
                    "docs build",
                    "docs check",
                    "docs serve",
                    "run",
                    "skills apply",
                    "skills doctor",
                    "insight setup",
                    "insight status",
                    "insight remove",
                    "distill",
                    "context",
                ];
                #[cfg(feature = "mcp")]
                let implemented = {
                    let mut commands = implemented;
                    commands.push("mcp");
                    commands
                };
                println!("{}", json!({"implemented": implemented}));
                0
            }
            Command::Init(args) => lifecycle::initialize(args),
            Command::Workflow(args) => workflow::run(args),
            Command::Index(args) => index::run(args),
            Command::Bundle(args) => bundle::run(args),
            Command::Update(args) => lifecycle::update(args),
            Command::Validate(args) => lifecycle::validate(args),
            Command::Gate(args) => lifecycle::gate(args),
            Command::Doctor(args) => lifecycle::doctor(args),
            Command::Install(args) => lifecycle::install(args),
            Command::RecordDecision(args) => lifecycle::record_decision(args),
            Command::Docs(args) => docs::run(args),
            Command::Run(args) => run::run(args),
            Command::Mcp(args) => mcp::run(args),
            Command::Skills(args) => skills::run(args),
            Command::Insight(args) => insight::run(args),
            Command::Distill(args) => lifecycle::distill(args),
            Command::Context(args) => lifecycle::context(args),
            Command::Unsupported(arguments) => {
                let command = arguments
                    .first()
                    .and_then(|value| value.to_str())
                    .unwrap_or("unknown");
                let message =
                    format!("Rust command {command:?} is not implemented yet; use `okf-agent`.");
                println!(
                    "{}",
                    json!({"error": {"code": "not_implemented", "message": message}})
                );
                2
            }
        }
    }
}

fn root(path: &std::path::Path) -> std::path::PathBuf {
    okf_adapter_git::repo_root(path)
        .unwrap_or_else(|_| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
}

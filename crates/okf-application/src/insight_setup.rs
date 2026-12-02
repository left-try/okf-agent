//! Install and manage the optional local Stovo Insight memory MCP companion.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub const MEMORY_VERSION: &str = "0.1.0";
const SERVER_NAME: &str = "stovo-insight-memory";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Client {
    All,
    Codex,
    Claude,
}

impl Client {
    fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }

    fn executable(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Codex => Some("codex"),
            Self::Claude => Some("claude"),
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "codex" => Some(Self::Codex),
            "claude" => Some(Self::Claude),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    Setup(Client),
    SetupFromSource(Client, PathBuf),
    Status,
    Remove(Client),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub trait ProcessRunner {
    fn contains(&self, executable: &str) -> bool;
    fn output(&self, executable: &str, args: &[String]) -> Result<CommandOutput, String>;
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
struct Ownership {
    version: String,
    #[serde(default)]
    clients: Vec<String>,
    #[serde(default)]
    sources: BTreeMap<String, String>,
}

pub fn metadata_path(config_home: &Path) -> PathBuf {
    config_home.join("okf-agent").join("insight.json")
}

pub fn execute<R: ProcessRunner>(action: Action, config_home: &Path, runner: &R) -> (Value, i32) {
    match action {
        Action::Setup(client) => setup(client, config_home, runner),
        Action::SetupFromSource(client, source) => {
            setup_from_source(client, source, config_home, runner)
        }
        Action::Status => status(config_home, runner),
        Action::Remove(client) => remove(client, config_home, runner),
    }
}

fn setup<R: ProcessRunner>(client: Client, config_home: &Path, runner: &R) -> (Value, i32) {
    setup_with_source(client, None, config_home, runner)
}

fn setup_from_source<R: ProcessRunner>(
    client: Client,
    source: PathBuf,
    config_home: &Path,
    runner: &R,
) -> (Value, i32) {
    let source = match validate_source_checkout(source) {
        Ok(path) => path,
        Err(message) => return error(&message),
    };
    setup_with_source(client, Some(source), config_home, runner)
}

fn validate_source_checkout(source: PathBuf) -> Result<PathBuf, String> {
    let path = source
        .canonicalize()
        .map_err(|message| format!("Could not resolve local Insight source: {message}"))?;
    if !path.is_dir() {
        return Err(
            "The local Insight source must be a directory containing pyproject.toml.".into(),
        );
    }
    let manifest = fs::read_to_string(path.join("pyproject.toml")).map_err(|_| {
        "The local Insight source must contain a readable pyproject.toml.".to_owned()
    })?;
    let expected_name = format!("name = \"{SERVER_NAME}\"");
    let expected_version = format!("version = \"{MEMORY_VERSION}\"");
    if !manifest.lines().any(|line| line.trim() == expected_name)
        || !manifest.lines().any(|line| line.trim() == expected_version)
    {
        return Err(format!(
            "The local source must declare {SERVER_NAME} version {MEMORY_VERSION}."
        ));
    }
    Ok(path)
}

fn setup_with_source<R: ProcessRunner>(
    client: Client,
    source: Option<PathBuf>,
    config_home: &Path,
    runner: &R,
) -> (Value, i32) {
    let targets = match selected_clients(client, runner) {
        Ok(targets) if !targets.is_empty() => targets,
        Ok(_) => return error("No supported MCP client was found (Codex or Claude Code)."),
        Err(message) => return error(&message),
    };
    if !runner.contains("uv") {
        return error("uv is required to install Stovo Insight Memory; install uv and retry.");
    }
    let mut ownership = match load_ownership(config_home) {
        Ok(value) => value,
        Err(message) => return error(&message),
    };
    let install_args = match source.as_ref() {
        Some(path) => vec![
            "tool".into(),
            "install".into(),
            "--upgrade".into(),
            "--editable".into(),
            path.to_string_lossy().into_owned(),
        ],
        None => vec![
            "tool".into(),
            "install".into(),
            "--upgrade".into(),
            "--from".into(),
            format!("stovo-insight-memory=={MEMORY_VERSION}"),
            SERVER_NAME.into(),
        ],
    };
    if let Err(message) = successful(
        runner,
        "uv",
        &install_args,
        "installing Stovo Insight Memory",
    ) {
        return error(&message);
    }
    let verify_args = run_args(source.as_deref(), true);
    let verified = match runner.output("uv", &verify_args) {
        Ok(result) if result.success => result,
        Ok(result) => {
            return error(&format!(
                "Failed verifying the installed companion: {}",
                result.stderr.trim()
            ));
        }
        Err(message) => {
            return error(&format!(
                "Failed verifying the installed companion: {message}"
            ));
        }
    };
    if !verified
        .stdout
        .lines()
        .any(|line| line.trim() == format!("{SERVER_NAME} {MEMORY_VERSION}"))
    {
        return error(
            "The installed companion version does not match the version supported by OKF.",
        );
    }

    let mut configured = Vec::new();
    let mut unchanged = Vec::new();
    let desired_source = source
        .as_ref()
        .map(|path| format!("source:{}", path.display()))
        .unwrap_or_else(|| "registry".into());
    for target in targets {
        let name = target.name();
        let executable = target.executable().expect("selected clients are concrete");
        let list_args = vec!["mcp".into(), "list".into()];
        let listed = match runner.output(executable, &list_args) {
            Ok(result) if result.success => contains_server(&result.stdout),
            Ok(result) => {
                return error(&format!(
                    "Could not inspect {name} MCP servers: {}",
                    result.stderr.trim()
                ));
            }
            Err(message) => {
                return error(&format!("Could not inspect {name} MCP servers: {message}"));
            }
        };
        let owned = ownership.clients.iter().any(|entry| entry == name);
        if listed && !owned {
            return error(&format!(
                "MCP server name {SERVER_NAME} already exists in {name} and is not managed by OKF."
            ));
        }
        // Older metadata predates source tracking and only supported registry
        // installs, so an absent entry is equivalent to the registry source.
        let registered_source = ownership
            .sources
            .get(name)
            .map(String::as_str)
            .unwrap_or("registry");
        if listed && owned && registered_source == desired_source {
            unchanged.push(name);
            continue;
        }
        if listed && owned {
            let remove_args = vec!["mcp".into(), "remove".into(), SERVER_NAME.into()];
            if let Err(message) = successful(
                runner,
                executable,
                &remove_args,
                &format!("refreshing the managed MCP server in {name}"),
            ) {
                return error(&message);
            }
            ownership.clients.retain(|entry| entry != name);
            ownership.sources.remove(name);
            if let Err(message) = save_ownership(config_home, &ownership) {
                return error(&message);
            }
        }
        let args = registration_args(target, source.as_deref());
        if let Err(message) = successful(
            runner,
            executable,
            &args,
            &format!("registering the MCP server with {name}"),
        ) {
            return error(&message);
        }
        if !ownership.clients.iter().any(|entry| entry == name) {
            ownership.clients.push(name.into());
            ownership.clients.sort();
        }
        ownership
            .sources
            .insert(name.into(), desired_source.clone());
        ownership.version = MEMORY_VERSION.into();
        if let Err(message) = save_ownership(config_home, &ownership) {
            return error(&message);
        }
        configured.push(name);
    }
    if ownership.clients.is_empty() {
        return error("No MCP client was configured.");
    }
    ownership.version = MEMORY_VERSION.into();
    if let Err(message) = save_ownership(config_home, &ownership) {
        return error(&message);
    }
    (
        json!({"version": MEMORY_VERSION, "install_mode": if source.is_some() { "local-source" } else { "registry" }, "configured": configured, "unchanged": unchanged}),
        0,
    )
}

fn status<R: ProcessRunner>(config_home: &Path, runner: &R) -> (Value, i32) {
    let ownership = match load_ownership(config_home) {
        Ok(value) => value,
        Err(message) => return error(&message),
    };
    let installed_version = installed_version(runner);
    let available = installed_version.is_some();
    let version = installed_version.unwrap_or_else(|| {
        if ownership.version.is_empty() {
            "not-installed".into()
        } else {
            ownership.version.clone()
        }
    });
    let mut clients = serde_json::Map::new();
    for target in [Client::Codex, Client::Claude] {
        let name = target.name();
        let installed = runner.contains(target.executable().expect("concrete client"));
        let configured = if installed {
            let args = vec!["mcp".into(), "list".into()];
            runner
                .output(target.executable().expect("concrete client"), &args)
                .ok()
                .filter(|result| result.success)
                .is_some_and(|result| contains_server(&result.stdout))
                && ownership.clients.iter().any(|entry| entry == name)
        } else {
            false
        };
        clients.insert(
            name.into(),
            json!({"available": installed, "configured": configured}),
        );
    }
    (
        json!({"version": if ownership.version.is_empty() { version } else { ownership.version }, "installed": available, "clients": clients}),
        0,
    )
}

fn installed_version<R: ProcessRunner>(runner: &R) -> Option<String> {
    if !runner.contains("uv") {
        return None;
    }
    let args = vec!["tool".into(), "list".into()];
    let output = runner
        .output("uv", &args)
        .ok()
        .filter(|result| result.success)?;
    output.stdout.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        (fields.next()? == SERVER_NAME).then(|| {
            fields
                .next()
                .unwrap_or("unknown")
                .trim_start_matches('v')
                .to_owned()
        })
    })
}

fn remove<R: ProcessRunner>(client: Client, config_home: &Path, runner: &R) -> (Value, i32) {
    let mut ownership = match load_ownership(config_home) {
        Ok(value) => value,
        Err(message) => return error(&message),
    };
    let targets = if client == Client::All {
        ownership
            .clients
            .iter()
            .filter_map(|name| Client::from_name(name))
            .collect()
    } else {
        vec![client]
    };
    let mut removed = Vec::new();
    for target in targets {
        let name = target.name();
        if !ownership.clients.iter().any(|entry| entry == name) {
            continue;
        }
        let executable = target.executable().expect("selected clients are concrete");
        if !runner.contains(executable) {
            return error(&format!(
                "{name} CLI is unavailable; managed server registration remains recorded."
            ));
        }
        let args = vec!["mcp".into(), "remove".into(), SERVER_NAME.into()];
        if let Err(message) = successful(
            runner,
            executable,
            &args,
            &format!("removing the managed MCP server from {name}"),
        ) {
            return error(&message);
        }
        ownership.clients.retain(|entry| entry != name);
        ownership.sources.remove(name);
        removed.push(name);
        if let Err(message) = save_ownership(config_home, &ownership) {
            return error(&message);
        }
    }
    if ownership.clients.is_empty()
        && let Err(message) = remove_metadata(config_home)
    {
        return error(&message);
    }
    (json!({"removed": removed, "memory_data_retained": true}), 0)
}

fn selected_clients<R: ProcessRunner>(client: Client, runner: &R) -> Result<Vec<Client>, String> {
    let selected = match client {
        Client::All => [Client::Codex, Client::Claude]
            .into_iter()
            .filter(|target| runner.contains(target.executable().expect("concrete client")))
            .collect(),
        target => {
            let executable = target.executable().expect("concrete client");
            if !runner.contains(executable) {
                return Err(format!("{executable} CLI is not available on PATH."));
            }
            vec![target]
        }
    };
    Ok(selected)
}

fn run_args(source: Option<&Path>, include_version_flag: bool) -> Vec<String> {
    let mut args = vec!["tool".into(), "run".into(), "--from".into()];
    args.push(match source {
        Some(path) => path.to_string_lossy().into_owned(),
        None => format!("stovo-insight-memory=={MEMORY_VERSION}"),
    });
    args.push(SERVER_NAME.into());
    if include_version_flag {
        args.push("--version".into());
    }
    args
}

fn registration_args(client: Client, source: Option<&Path>) -> Vec<String> {
    let runner = [vec!["uv".to_owned()], run_args(source, false)].concat();
    match client {
        Client::Codex => [
            vec!["mcp".into(), "add".into(), SERVER_NAME.into(), "--".into()],
            runner,
        ]
        .concat(),
        Client::Claude => [
            vec![
                "mcp".into(),
                "add".into(),
                "--scope".into(),
                "user".into(),
                "--transport".into(),
                "stdio".into(),
                SERVER_NAME.into(),
                "--".into(),
            ],
            runner,
        ]
        .concat(),
        Client::All => Vec::new(),
    }
}

fn contains_server(output: &str) -> bool {
    output.lines().any(|line| {
        line.split_whitespace().any(|token| {
            token.trim_matches(|character: char| {
                !character.is_ascii_alphanumeric() && character != '-' && character != '_'
            }) == SERVER_NAME
        })
    })
}

fn successful<R: ProcessRunner>(
    runner: &R,
    executable: &str,
    args: &[String],
    operation: &str,
) -> Result<(), String> {
    match runner.output(executable, args) {
        Ok(result) if result.success => Ok(()),
        Ok(result) => Err(format!("Failed {operation}: {}", result.stderr.trim())),
        Err(message) => Err(format!("Failed {operation}: {message}")),
    }
}

fn load_ownership(config_home: &Path) -> Result<Ownership, String> {
    let path = metadata_path(config_home);
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| {
            format!(
                "Invalid Insight ownership metadata at {}: {error}",
                path.display()
            )
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Ownership::default()),
        Err(error) => Err(format!(
            "Could not read Insight ownership metadata at {}: {error}",
            path.display()
        )),
    }
}

fn save_ownership(config_home: &Path, ownership: &Ownership) -> Result<(), String> {
    let path = metadata_path(config_home);
    let parent = path.parent().expect("metadata path always has a parent");
    fs::create_dir_all(parent)
        .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let bytes = serde_json::to_vec_pretty(ownership)
        .map_err(|error| format!("Could not encode Insight metadata: {error}"))?;
    fs::write(&temporary, bytes)
        .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, &path)
        .map_err(|error| format!("Could not update {}: {error}", path.display()))
}

fn remove_metadata(config_home: &Path) -> Result<(), String> {
    let path = metadata_path(config_home);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("Could not remove {}: {error}", path.display())),
    }
}

fn error(message: &str) -> (Value, i32) {
    (json!({"error": message}), 2)
}

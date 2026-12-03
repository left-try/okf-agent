use clap::{Args, Subcommand};
use serde_json::Value;
use std::{path::PathBuf, process::Command};

#[derive(Debug, Args)]
pub struct SelfUpdateArgs {
    #[command(subcommand)]
    command: SelfUpdateCommand,
}
#[derive(Debug, Subcommand)]
enum SelfUpdateCommand {
    Check,
    Install,
}

pub fn run(args: SelfUpdateArgs) -> i32 {
    match args.command {
        SelfUpdateCommand::Check => match latest() {
            Ok((version, _)) => {
                println!(
                    "{}",
                    serde_json::json!({"installed":env!("CARGO_PKG_VERSION"),"latest":version,"update_available":newer(&version)})
                );
                0
            }
            Err(error) => {
                eprintln!("update check failed: {error}");
                1
            }
        },
        SelfUpdateCommand::Install => match install() {
            Ok(value) => {
                println!("{value}");
                0
            }
            Err(error) => {
                eprintln!("update failed: {error}");
                1
            }
        },
    }
}

/// Perform one best-effort update check per day for normal CLI invocations.
pub fn maybe_auto_update(command_name: &str) {
    if matches!(command_name, "self-update" | "support")
        || std::env::var_os("OKF_DISABLE_AUTO_UPDATE").is_some()
        || std::env::var_os("OKF_DISABLE_UPDATE_CHECK").is_some()
    {
        return;
    }
    if std::env::current_exe().ok().is_some_and(|path| {
        path.components()
            .any(|component| component.as_os_str() == "target")
    }) {
        return;
    }
    let Some(path) = cache_path() else { return };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let checked = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| value["checked_at"].as_u64())
        .unwrap_or(0);
    if now.saturating_sub(checked) < 86_400 {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let result = latest().and_then(|(version, _)| {
        if newer(&version) {
            install().map(|_| format!("updated to {version}"))
        } else {
            Ok("current".to_owned())
        }
    });
    let _ = std::fs::write(path, serde_json::json!({"checked_at":now,"result":result.as_ref().map_or("failed", |v| v.as_str())}).to_string());
    if let Ok(message) = result
        && message != "current"
    {
        eprintln!("okf-agent: {message}");
    }
}

fn target() -> Result<(&'static str, &'static str), String> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Ok(("x86_64-unknown-linux-gnu", "tar.gz")),
        ("windows", "x86_64") => Ok(("x86_64-pc-windows-msvc", "zip")),
        ("macos", "aarch64") => Ok(("aarch64-apple-darwin", "tar.gz")),
        _ => Err(format!(
            "no release binary for {}-{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        )),
    }
}

fn latest() -> Result<(String, Value), String> {
    if std::env::var_os("OKF_DISABLE_UPDATE_CHECK").is_some() {
        return Err("update checks are disabled".into());
    }
    let output = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "15",
            "--user-agent",
            "okf-agent",
            "https://api.github.com/repos/left-try/okf-agent/releases/latest",
        ])
        .output()
        .map_err(|e| format!("curl is unavailable: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let release: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
    let tag = release["tag_name"]
        .as_str()
        .ok_or("release has no tag_name")?;
    Ok((tag.trim_start_matches('v').to_owned(), release))
}

fn newer(version: &str) -> bool {
    fn tuple(v: &str) -> Option<Vec<u64>> {
        v.split('.')
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .ok()
    }
    matches!((tuple(version), tuple(env!("CARGO_PKG_VERSION"))), (Some(latest), Some(current)) if latest > current)
}

fn install() -> Result<String, String> {
    let (target, extension) = target()?;
    let (version, release) = latest()?;
    if !newer(&version) {
        return Ok(format!("already current at {version}"));
    }
    let asset_name = format!("okf-agent-{target}.{extension}");
    let asset_url = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets
                .iter()
                .find(|asset| asset["name"].as_str() == Some(&asset_name))
        })
        .and_then(|asset| asset["browser_download_url"].as_str())
        .ok_or("matching release asset not found")?;
    let executable = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let temp = std::env::temp_dir().join(format!("okf-agent-update-{}", std::process::id()));
    std::fs::create_dir_all(&temp).map_err(|e| e.to_string())?;
    let archive = temp.join(&asset_name);
    let download = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--max-time",
            "120",
            asset_url,
            "--output",
        ])
        .arg(&archive)
        .status()
        .map_err(|e| format!("curl is unavailable: {e}"))?;
    if !download.success() {
        let _ = std::fs::remove_dir_all(&temp);
        return Err("release download failed".into());
    }
    let extracted = if extension == "zip" {
        #[cfg(windows)]
        {
            let status = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Expand-Archive -LiteralPath $args[0] -DestinationPath $args[1] -Force",
                ])
                .arg(&archive)
                .arg(&temp)
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("archive extraction failed".into());
            }
        }
        temp.join(format!("okf-agent-{target}/okf-agent.exe"))
    } else {
        let status = Command::new("tar")
            .arg("-xzf")
            .arg(&archive)
            .arg("-C")
            .arg(&temp)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("archive extraction failed".into());
        }
        temp.join(format!("okf-agent-{target}/okf-agent"))
    };
    if !extracted.is_file() {
        let _ = std::fs::remove_dir_all(&temp);
        return Err("release archive did not contain the executable".into());
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let staged = executable.with_extension("okf-agent-new");
        std::fs::copy(&extracted, &staged).map_err(|e| e.to_string())?;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
        std::fs::rename(&staged, &executable).map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    {
        let staged = executable.with_extension("okf-agent-new.exe");
        std::fs::copy(&extracted, &staged).map_err(|e| e.to_string())?;
        let script = format!(
            "$p={}; while (Get-Process -Id {} -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 250 }}; Move-Item -Force {} {}",
            ps_quote(&executable),
            std::process::id(),
            ps_quote(&staged),
            ps_quote(&executable)
        );
        Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    let _ = std::fs::remove_dir_all(&temp);
    Ok(format!("installed {version}; restart okf-agent to use it"))
}

#[cfg(windows)]
fn ps_quote(path: &std::path::Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "''"))
}

#[allow(dead_code)]
fn cache_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .map(|base| base.join("okf-agent/update-check.json"))
}

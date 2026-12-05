# Migrate an existing repository checkout to lobby-first OKF.
# Requires a lobby-first repo-brief on PATH (upgrade the CLI before running).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/migrate-lobby-first.ps1 -RepoRoot .
#   ... -PurgeIndex -DryRun

param(
    [string]$RepoRoot = ".",
    [switch]$PurgeIndex,
    [switch]$PurgeGeneratedSite,
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path $RepoRoot).Path
Set-Location $RepoRoot

function Step([string]$message) {
    Write-Host "==> $message"
}

function Run-OrEcho([string]$command) {
    if ($DryRun) {
        Write-Host "[dry-run] $command"
        return
    }
    Invoke-Expression $command
}

$okf = Get-Command repo-brief -ErrorAction SilentlyContinue
if (-not $okf) {
    throw "repo-brief not found on PATH. Install/upgrade the lobby-first CLI first, then re-run."
}

Step "Using repo-brief at $($okf.Source)"

if ($PurgeIndex) {
    $indexDir = Join-Path $RepoRoot ".okf-index"
    if (Test-Path $indexDir) {
        Step "Purging .okf-index/"
        if (-not $DryRun) { Remove-Item -Recurse -Force $indexDir }
        else { Write-Host "[dry-run] Remove-Item -Recurse -Force $indexDir" }
    }
}
elseif ($PurgeGeneratedSite) {
    $site = Join-Path $RepoRoot ".okf-index\site"
    if (Test-Path $site) {
        Step "Purging .okf-index/site/"
        if (-not $DryRun) { Remove-Item -Recurse -Force $site }
        else { Write-Host "[dry-run] Remove-Item -Recurse -Force $site" }
    }
}

# init is idempotent: upgrades PROTOCOL in agent instruction files when stale,
# ensures .okf templates exist, rebuilds index, writes .okf/lobby.md (lobby-first CLI).
Step "repo-brief init . (upgrade protocol + index + lobby)"
Run-OrEcho "repo-brief init ."

Step "repo-brief validate ."
Run-OrEcho "repo-brief validate ."

$lobby = Join-Path $RepoRoot ".okf\lobby.md"
if (-not $DryRun) {
    if (-not (Test-Path $lobby)) {
        throw "Migration finished but .okf/lobby.md is missing. Is repo-brief a pre-lobby-first build?"
    }
    $agents = Join-Path $RepoRoot "AGENTS.md"
    if ((Test-Path $agents) -and -not (Select-String -Path $agents -Pattern "lobby\.md" -Quiet)) {
        Write-Warning "AGENTS.md exists but does not mention lobby.md. Re-run after upgrading CLI, or check for a custom protocol section."
    }
    Step "OK: .okf/lobby.md present"
}

Write-Host "Done. Curated .okf pages were preserved. Agents should read .okf/lobby.md first."

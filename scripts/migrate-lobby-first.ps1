# Migrate an existing repository checkout to lobby-first OKF.
# Requires a lobby-first okf-agent on PATH (upgrade the CLI before running).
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

$okf = Get-Command okf-agent -ErrorAction SilentlyContinue
if (-not $okf) {
    throw "okf-agent not found on PATH. Install/upgrade the lobby-first CLI first, then re-run."
}

Step "Using okf-agent at $($okf.Source)"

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
Step "okf-agent init . (upgrade protocol + index + lobby)"
Run-OrEcho "okf-agent init ."

Step "okf-agent validate ."
Run-OrEcho "okf-agent validate ."

$lobby = Join-Path $RepoRoot ".okf\lobby.md"
if (-not $DryRun) {
    if (-not (Test-Path $lobby)) {
        throw "Migration finished but .okf/lobby.md is missing. Is okf-agent a pre-lobby-first build?"
    }
    $agents = Join-Path $RepoRoot "AGENTS.md"
    if ((Test-Path $agents) -and -not (Select-String -Path $agents -Pattern "lobby\.md" -Quiet)) {
        Write-Warning "AGENTS.md exists but does not mention lobby.md. Re-run after upgrading CLI, or check for a custom protocol section."
    }
    Step "OK: .okf/lobby.md present"
}

Write-Host "Done. Curated .okf pages were preserved. Agents should read .okf/lobby.md first."

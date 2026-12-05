# Migrate an existing repository checkout to lobby-first repo-brief + .brief-map.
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

function Move-LegacyDir([string]$fromName, [string]$toName) {
    $from = Join-Path $RepoRoot $fromName
    $to = Join-Path $RepoRoot $toName
    if (-not (Test-Path $from)) { return }
    if (Test-Path $to) {
        throw "Both $fromName/ and $toName/ exist under $RepoRoot. Merge or remove the legacy directory, then re-run."
    }
    Step "Migrating $fromName/ -> $toName/"
    if ($DryRun) {
        Write-Host "[dry-run] Rename-Item $from $to"
    } else {
        Rename-Item -LiteralPath $from -NewName $toName
    }
}

$cli = Get-Command repo-brief -ErrorAction SilentlyContinue
if (-not $cli) {
    $cli = Get-Command okf-agent -ErrorAction SilentlyContinue
}
if (-not $cli) {
    throw "repo-brief (or legacy okf-agent) not found on PATH. Install/upgrade the CLI first, then re-run."
}

$cliName = $cli.Name -replace '\.exe$',''
Step "Using $cliName at $($cli.Source)"

Move-LegacyDir ".okf" ".brief-map"
Move-LegacyDir ".okf-index" ".brief-map-index"

if ($PurgeIndex) {
    $indexDir = Join-Path $RepoRoot ".brief-map-index"
    if (Test-Path $indexDir) {
        Step "Purging .brief-map-index/"
        if (-not $DryRun) { Remove-Item -Recurse -Force $indexDir }
        else { Write-Host "[dry-run] Remove-Item -Recurse -Force $indexDir" }
    }
}
elseif ($PurgeGeneratedSite) {
    $site = Join-Path $RepoRoot ".brief-map-index\site"
    if (Test-Path $site) {
        Step "Purging .brief-map-index/site/"
        if (-not $DryRun) { Remove-Item -Recurse -Force $site }
        else { Write-Host "[dry-run] Remove-Item -Recurse -Force $site" }
    }
}

Step "$cliName init . (upgrade protocol + index + lobby)"
Run-OrEcho "$cliName init ."

Step "$cliName validate ."
Run-OrEcho "$cliName validate ."

$lobby = Join-Path $RepoRoot ".brief-map\lobby.md"
if (-not $DryRun) {
    if (-not (Test-Path $lobby)) {
        throw "Migration finished but .brief-map/lobby.md is missing. Is the CLI a pre-lobby-first build?"
    }
    $agents = Join-Path $RepoRoot "AGENTS.md"
    if ((Test-Path $agents) -and -not (Select-String -Path $agents -Pattern "lobby\.md" -Quiet)) {
        Write-Warning "AGENTS.md exists but does not mention lobby.md. Re-run after upgrading CLI, or check for a custom protocol section."
    }
    Step "OK: .brief-map/lobby.md present"
}

Write-Host "Done. Curated .brief-map pages were preserved. Agents should read .brief-map/lobby.md first."
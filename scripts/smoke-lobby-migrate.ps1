# Smoke repo-brief lobby + migrate against dogfood and eval repos.
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-lobby-migrate.ps1
#   ... -BinaryPath C:\path\to\repo-brief.exe

param(
    [string]$BinaryPath = "",
    [string]$DogfoodRoot = "",
    [string]$EvalRoot = "C:\Users\Ivan\Documents\ChatGPT\okf-eval-repos",
    [string[]]$EvalRepos = @("gitingest", "flask", "python-sdk")
)

$ErrorActionPreference = "Stop"

function Resolve-Binary {
    param([string]$PathHint)
    if ($PathHint -and (Test-Path $PathHint)) {
        return (Resolve-Path $PathHint).Path
    }
    $cmd = Get-Command repo-brief -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    throw "repo-brief binary not found. Pass -BinaryPath or put repo-brief on PATH."
}

function Step([string]$msg) { Write-Host "==> $msg" -ForegroundColor Cyan }

function Invoke-Cli {
    param([string]$Bin, [string[]]$CliArgs, [string]$WorkDir)
    Push-Location $WorkDir
    try {
        $prev = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        $out = & $Bin @CliArgs 2>&1 | ForEach-Object { "$_" }
        $code = $LASTEXITCODE
        $ErrorActionPreference = $prev
        return [pscustomobject]@{ Code = $code; Output = ($out -join "`n") }
    } finally {
        Pop-Location
    }
}

function Assert-True([bool]$cond, [string]$msg) {
    if (-not $cond) { throw "ASSERT FAIL: $msg" }
    Write-Host "OK: $msg" -ForegroundColor Green
}

function Smoke-Repo {
    param(
        [string]$Bin,
        [string]$Root,
        [string]$Label,
        [switch]$MigrateFirst
    )

    Step "$Label @ $Root"
    Assert-True (Test-Path $Root) "repo exists: $Root"

    if ($MigrateFirst) {
        $script = Join-Path $PSScriptRoot "migrate-lobby-first.ps1"
        # Prefer PATH binary for migrate script; temporarily prepend bin dir.
        $binDir = Split-Path -Parent $Bin
        $env:Path = "$binDir;$env:Path"
        & powershell -NoProfile -ExecutionPolicy Bypass -File $script -RepoRoot $Root
        if ($LASTEXITCODE -ne 0) { throw "migrate failed for $Label (exit $LASTEXITCODE)" }
    } else {
        $init = Invoke-Cli -Bin $Bin -CliArgs @("init", ".") -WorkDir $Root
        Write-Host $init.Output
        Assert-True ($init.Code -eq 0) "$Label init exit 0"
    }

    $validate = Invoke-Cli -Bin $Bin -CliArgs @("validate", ".") -WorkDir $Root
    Write-Host $validate.Output
    Assert-True ($validate.Code -eq 0) "$Label validate exit 0"
    Assert-True ($validate.Output -match '"ok"\s*:\s*true') "$Label validate ok:true"

    $lobby = Join-Path $Root ".brief-map\lobby.md"
    Assert-True (Test-Path $lobby) "$Label .brief-map/lobby.md exists"
    $lobbyText = Get-Content -Raw $lobby
    Assert-True ($lobbyText.Length -gt 80) "$Label lobby non-trivial"
    Assert-True ($lobbyText -match '(?i)start here|hub|topic') "$Label lobby has orientation sections"

    $agents = Join-Path $Root "AGENTS.md"
    if (Test-Path $agents) {
        $agentsText = Get-Content -Raw $agents
        Assert-True ($agentsText -match 'brief-map/lobby\.md') "$Label AGENTS mentions lobby"
        Assert-True ($agentsText -notmatch '## OKF Repository Protocol') "$Label AGENTS not on old OKF heading"
    }

    Assert-True (-not (Test-Path (Join-Path $Root ".okf"))) "$Label no leftover .okf/"
    Assert-True (Test-Path (Join-Path $Root ".brief-map")) "$Label .brief-map present"

    # Index refresh
    $index = Invoke-Cli -Bin $Bin -CliArgs @("index", ".") -WorkDir $Root
    Write-Host $index.Output
    Assert-True ($index.Code -eq 0) "$Label index exit 0"
    Assert-True (Test-Path (Join-Path $Root ".brief-map-index\knowledge.sqlite3")) "$Label sqlite index exists"

    Write-Host "PASS $Label" -ForegroundColor Green
}

if (-not $DogfoodRoot) {
    $DogfoodRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
}

$bin = Resolve-Binary $BinaryPath
Step "Using binary: $bin"
& $bin --version

Smoke-Repo -Bin $bin -Root $DogfoodRoot -Label "dogfood"

foreach ($name in $EvalRepos) {
    $root = Join-Path $EvalRoot $name
    if (-not (Test-Path $root)) {
        Write-Warning "skip missing eval repo: $root"
        continue
    }
    # Seed legacy .okf if only brief-map exists? For migrate proof, create legacy marker when neither exists after backup.
    # If already has .brief-map from prior eval, still run migrate/init path.
    $hasLegacy = Test-Path (Join-Path $root ".okf")
    $hasModern = Test-Path (Join-Path $root ".brief-map")
    if ($hasLegacy -and -not $hasModern) {
        Smoke-Repo -Bin $bin -Root $root -Label "eval:$name" -MigrateFirst
    } else {
        # Force a legacy-rename roundtrip on a temp copy of knowledge if modern exists:
        # For real client migrate proof when only modern exists, still run init/validate.
        if ($hasModern -and -not $hasLegacy) {
            Step "eval:$name already on .brief-map; running init/validate smoke"
            Smoke-Repo -Bin $bin -Root $root -Label "eval:$name"
        } elseif (-not $hasModern -and -not $hasLegacy) {
            Smoke-Repo -Bin $bin -Root $root -Label "eval:$name"
        } else {
            throw "eval:$name has both .okf and .brief-map; resolve manually"
        }
    }
}

Write-Host "`nALL SMOKES PASSED" -ForegroundColor Green

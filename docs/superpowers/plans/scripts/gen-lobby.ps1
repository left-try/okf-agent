# Generate a Mode C lobby (<= ~40 lines) from an OKF SQLite index.
# Usage: powershell -File gen-lobby.ps1 -RepoRoot <path> [-OutFile <path>]

param(
    [Parameter(Mandatory = $true)][string]$RepoRoot,
    [string]$OutFile = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path $RepoRoot).Path
$db = Join-Path $RepoRoot ".okf-index\knowledge.sqlite3"
if (-not (Test-Path $db)) {
    throw "Missing index: $db (run okf-agent index . first)"
}
if (-not $OutFile) {
    $OutFile = Join-Path $RepoRoot ".okf\lobby.md"
}

function Invoke-Sql([string]$sql) {
    sqlite3 -separator "`t" $db $sql
}

function Is-NoisePath([string]$path) {
    $p = $path.Replace('\', '/').ToLowerInvariant()
    return $p -match '(^|/)\.worktrees/|(^|/)tests?/|(^|/)examples?/|(^|/)benches?/|(^|/)docs/'
}

$name = Split-Path $RepoRoot -Leaf

$fanOutRaw = @(Invoke-Sql @"
SELECT source, COUNT(*) AS c
FROM edges
GROUP BY source
ORDER BY c DESC
LIMIT 40;
"@)
$fanOut = foreach ($row in $fanOutRaw) {
    if (-not $row) { continue }
    $parts = $row -split "`t", 2
    if ($parts.Count -lt 2) { continue }
    if (Is-NoisePath $parts[0]) { continue }
    if ($parts[0] -notmatch '^(src|crates)/') { continue }
    [pscustomobject]@{ Path = $parts[0]; Count = [int]$parts[1] }
}
$fanOut = @($fanOut | Select-Object -First 8)

$entryRaw = @(Invoke-Sql @"
SELECT path, name FROM symbols
ORDER BY path, name;
"@)
$entryRank = @{
    '__main__.py' = 0
    'main.rs'     = 1
    'cli.py'      = 2
    'app.py'      = 3
    'main.py'     = 4
}
$entries = foreach ($row in $entryRaw) {
    if (-not $row) { continue }
    $parts = $row -split "`t", 2
    if ($parts.Count -lt 2) { continue }
    $path = $parts[0]; $sym = $parts[1]
    if (Is-NoisePath $path) { continue }
    $base = Split-Path $path -Leaf
    $interesting =
        $sym -in @('main', 'cli', 'app', 'create_app', 'run') -or
        $base -in @('__main__.py', 'main.rs', 'cli.py', 'main.py')
    if (-not $interesting) { continue }
    $rank = 50
    if ($entryRank.ContainsKey($base)) { $rank = $entryRank[$base] }
    if ($sym -eq 'create_app' -and $path -match '^src/') { $rank = 2 }
    [pscustomobject]@{ Path = $path; Sym = $sym; Rank = $rank }
}
$entries = @($entries | Sort-Object Rank, Path | Select-Object -First 8)

$internalRaw = @(Invoke-Sql @"
SELECT target, COUNT(*) AS c
FROM edges
WHERE target LIKE '%.%'
  AND target NOT IN ('__future__','typing','annotations','os','sys','pathlib','re','json','pytest','collections.abc')
  AND target NOT LIKE 'typing%'
  AND target NOT LIKE 'importlib%'
GROUP BY target
ORDER BY c DESC
LIMIT 30;
"@)
$internal = foreach ($row in $internalRaw) {
    if (-not $row) { continue }
    $parts = $row -split "`t", 2
    if ($parts.Count -lt 2) { continue }
    # Prefer project-ish dotted names
    if ($parts[0] -match '^(flask|gitingest|mcp|okf|server|werkzeug)\b' -or $parts[0] -match '^\.') {
        [pscustomobject]@{ Name = $parts[0]; Count = [int]$parts[1] }
    }
}
$internal = @($internal | Select-Object -First 8)

# Topic hints from filenames present in documents/symbols
$topicFiles = @(Invoke-Sql "SELECT DISTINCT path FROM symbols ORDER BY path;")
$topics = New-Object System.Collections.Generic.List[string]
foreach ($path in $topicFiles) {
    if (-not $path) { continue }
    if (Is-NoisePath $path) { continue }
    $base = (Split-Path $path -Leaf).ToLowerInvariant()
    $rel = $path.Replace('\', '/')
    switch -Regex ($base) {
        '^sessions?\.py$' { $topics.Add("sessions/cookies → ``$rel``") }
        '^config\.py$' { $topics.Add("config → ``$rel``") }
        '^stdio\.py$' { $topics.Add("stdio transport → ``$rel``") }
        '^sse\.py$' { $topics.Add("SSE transport → ``$rel``") }
        '^streamable_http.*\.py$' { $topics.Add("HTTP transport → ``$rel``") }
        '^instructions\.rs$' { $topics.Add("agent instruction writers → ``$rel``") }
        '^web\.rs$' { $topics.Add("local docs/wiki server → ``$rel``") }
        '^gate\.rs$' { $topics.Add("quality/boundary gates → ``$rel``") }
        '^boundaries\.yaml$' { $topics.Add("crate boundaries → ``$rel``") }
    }
}
$topics = @($topics | Select-Object -Unique | Select-Object -First 6)

$lines = New-Object System.Collections.Generic.List[string]
$lines.Add("# Lobby — $name")
$lines.Add("")
$lines.Add("Short orientation map for agents. Prefer this over dumping the whole index.")
$lines.Add("")
$lines.Add("## Start here")
if ($entries.Count -eq 0) {
    $lines.Add("- (no obvious entry symbols indexed)")
} else {
    foreach ($e in $entries) {
        $lines.Add("- ``$($e.Sym)`` in ``$($e.Path)``")
    }
}
$lines.Add("")
$lines.Add("## High fan-out files (likely hubs)")
if ($fanOut.Count -eq 0) {
    $lines.Add("- (no src/crates hubs)")
} else {
    foreach ($f in $fanOut) {
        $lines.Add("- $($f.Path) (imports $($f.Count))")
    }
}
if ($topics.Count -gt 0) {
    $lines.Add("")
    $lines.Add("## Topic hints")
    foreach ($t in $topics) { $lines.Add("- $t") }
}
if ($internal.Count -gt 0) {
    $lines.Add("")
    $lines.Add("## Frequently imported names")
    foreach ($i in $internal) {
        $lines.Add("- $($i.Name) ×$($i.Count)")
    }
}
$lines.Add("")
$lines.Add("## How to search next")
$lines.Add("1. Grep for the exact symbol or config key.")
$lines.Add("2. Open one hub file from above before broad exploration.")
$lines.Add("3. Do not trust empty curated stubs; add lessons only when durable.")
$lines.Add("")

$dir = Split-Path $OutFile -Parent
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
($lines -join "`n") + "`n" | Set-Content -Path $OutFile -Encoding utf8
Write-Output "Wrote $OutFile ($($lines.Count) lines)"
Get-Content $OutFile

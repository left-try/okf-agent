# Generate a Mode C lobby (<= 45 lines) from an OKF SQLite index.
# Prototype/eval smoke helper only — product path is Rust lobby::render.
# Usage: powershell -File gen-lobby.ps1 -RepoRoot <path> [-OutFile <path>]

param(
    [Parameter(Mandatory = $true)][string]$RepoRoot,
    [string]$OutFile = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path $RepoRoot).Path
$db = Join-Path $RepoRoot ".brief-map-index\knowledge.sqlite3"
if (-not (Test-Path $db)) {
    throw "Missing index: $db (run repo-brief index . first)"
}
if (-not $OutFile) {
    $OutFile = Join-Path $RepoRoot ".brief-map\lobby.md"
}

function Invoke-Sql([string]$sql) {
    sqlite3 -separator "`t" $db $sql
}

function Is-NoisePath([string]$path) {
    $p = $path.Replace('\', '/').ToLowerInvariant()
    return $p -match '(^|/)\.worktrees/|(^|/)tests?/|(^|/)examples?/|(^|/)benches?/|(^|/)docs/'
}

function Get-Basename([string]$path) {
    return (Split-Path $path -Leaf)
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
$interestingSymbols = New-Object System.Collections.Generic.List[object]
$pathsWithInteresting = @{}
$syntheticByPath = @{}
foreach ($row in $entryRaw) {
    if (-not $row) { continue }
    $parts = $row -split "`t", 2
    if ($parts.Count -lt 2) { continue }
    $path = $parts[0]; $sym = $parts[1]
    if (Is-NoisePath $path) { continue }
    $base = (Get-Basename $path).ToLowerInvariant()
    $interestingSymbol = $sym -in @('main', 'cli', 'app', 'create_app', 'run')
    $interestingFile = $base -in @('__main__.py', 'main.rs', 'cli.py', 'main.py')
    $preferredRoot = if ($path -match '^(src|crates)/') { 0 } else { 1 }
    if ($interestingSymbol) {
        $rank = 3
        if ($base -eq '__main__.py') { $rank = 0 }
        elseif ($sym -eq 'create_app') { $rank = 1 }
        elseif ($sym -eq 'main') { $rank = 2 }
        $interestingSymbols.Add([pscustomobject]@{ Path = $path; Sym = $sym; Rank = $rank; Preferred = $preferredRoot })
        $pathsWithInteresting[$path] = $true
    }
    elseif ($interestingFile -and -not $syntheticByPath.ContainsKey($path)) {
        $rank = if ($base -eq '__main__.py') { 0 } else { 4 }
        $syntheticByPath[$path] = [pscustomobject]@{ Path = $path; Sym = $base; Rank = $rank; Preferred = $preferredRoot }
    }
}
foreach ($path in @($syntheticByPath.Keys)) {
    if (-not $pathsWithInteresting.ContainsKey($path)) {
        $interestingSymbols.Add($syntheticByPath[$path])
    }
}
$entries = @($interestingSymbols | Sort-Object Rank, Preferred, Path, Sym | Select-Object -First 8)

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
    if ($parts[0] -match '^(flask|gitingest|mcp|okf|server|werkzeug)\b' -or $parts[0] -match '^\.') {
        [pscustomobject]@{ Name = $parts[0]; Count = [int]$parts[1] }
    }
}
$internal = @($internal | Select-Object -First 8)

$topicFiles = @(Invoke-Sql "SELECT DISTINCT path FROM symbols ORDER BY path;")
$topics = New-Object System.Collections.Generic.List[string]
foreach ($path in $topicFiles) {
    if (-not $path) { continue }
    if (Is-NoisePath $path) { continue }
    $base = (Get-Basename $path).ToLowerInvariant()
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

function Build-LobbyLines {
    param(
        [AllowEmptyCollection()][object[]]$EntryList,
        [AllowEmptyCollection()][object[]]$HubList,
        [AllowEmptyCollection()][object[]]$TopicList,
        [AllowEmptyCollection()][object[]]$ImportList
    )
    $built = New-Object System.Collections.Generic.List[string]
    [void]$built.Add("# Lobby — $name")
    [void]$built.Add("")
    [void]$built.Add("Short orientation map for agents. Prefer this over dumping the whole index.")
    [void]$built.Add("")
    [void]$built.Add("## Start here")
    if (@($EntryList).Count -eq 0) {
        [void]$built.Add("- (no obvious entry symbols indexed)")
    } else {
        foreach ($e in $EntryList) {
            [void]$built.Add("- ``$($e.Sym)`` in ``$($e.Path)``")
        }
    }
    [void]$built.Add("")
    [void]$built.Add("## High fan-out files (likely hubs)")
    if (@($HubList).Count -eq 0) {
        [void]$built.Add("- (no src/crates hubs)")
    } else {
        foreach ($f in $HubList) {
            [void]$built.Add("- $($f.Path) (imports $($f.Count))")
        }
    }
    if (@($TopicList).Count -gt 0) {
        [void]$built.Add("")
        [void]$built.Add("## Topic hints")
        foreach ($t in $TopicList) { [void]$built.Add("- $t") }
    }
    if (@($ImportList).Count -gt 0) {
        [void]$built.Add("")
        [void]$built.Add("## Frequently imported names")
        foreach ($i in $ImportList) {
            [void]$built.Add("- $($i.Name) ×$($i.Count)")
        }
    }
    [void]$built.Add("")
    [void]$built.Add("## How to search next")
    [void]$built.Add("1. Grep for the exact symbol or config key.")
    [void]$built.Add("2. Open one hub file from above before broad exploration.")
    [void]$built.Add("3. Do not trust empty curated stubs; add lessons only when durable.")
    [void]$built.Add("")
    return $built
}

$entryList = [System.Collections.Generic.List[object]]::new()
foreach ($e in @($entries)) { [void]$entryList.Add($e) }
$hubList = [System.Collections.Generic.List[object]]::new()
foreach ($f in @($fanOut)) { [void]$hubList.Add($f) }
$topicList = @($topics)
$importList = [System.Collections.Generic.List[object]]::new()
foreach ($i in @($internal)) { [void]$importList.Add($i) }

$lines = Build-LobbyLines -EntryList $entryList.ToArray() -HubList $hubList.ToArray() -TopicList $topicList -ImportList $importList.ToArray()

# Hard-cap ≤45 lines: drop Frequently imported first, then trim entries/hubs.
if ($lines.Count -gt 45) {
    $importList.Clear()
    $lines = Build-LobbyLines -EntryList $entryList.ToArray() -HubList $hubList.ToArray() -TopicList $topicList -ImportList @()
}
while ($lines.Count -gt 45 -and $entryList.Count -gt 0) {
    $entryList.RemoveAt($entryList.Count - 1)
    $lines = Build-LobbyLines -EntryList $entryList.ToArray() -HubList $hubList.ToArray() -TopicList $topicList -ImportList $importList.ToArray()
}
while ($lines.Count -gt 45 -and $hubList.Count -gt 0) {
    $hubList.RemoveAt($hubList.Count - 1)
    $lines = Build-LobbyLines -EntryList $entryList.ToArray() -HubList $hubList.ToArray() -TopicList $topicList -ImportList $importList.ToArray()
}

if ($lines.Count -gt 45) {
    throw "Lobby still exceeds 45 lines after trimming ($($lines.Count))"
}

$dir = Split-Path $OutFile -Parent
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
($lines -join "`n") | Set-Content -Path $OutFile -Encoding utf8
Write-Output "Wrote $OutFile ($($lines.Count) lines)"
Get-Content $OutFile

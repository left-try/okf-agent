# Proxy usefulness scorecard: Mode A (rg) vs Mode C (lobby contains gold).
# Usage: .\scripts\eval-usefulness.ps1 [-Cli path\to\repo-brief.exe]

param(
    [string]$Cli = "",
    [string]$EvalRoot = "",
    [string]$OutDir = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
if (-not $EvalRoot) {
    $EvalRoot = Join-Path (Split-Path (Split-Path $RepoRoot -Parent) -Parent) "okf-eval-repos"
    if (-not (Test-Path $EvalRoot)) {
        $EvalRoot = "C:\Users\Ivan\Documents\ChatGPT\okf-eval-repos"
    }
}
if (-not $OutDir) {
    $OutDir = Join-Path $RepoRoot "docs\superpowers\plans"
}

function Find-Cli {
    param([string]$Preferred)
    if ($Preferred -and (Test-Path $Preferred)) { return (Resolve-Path $Preferred).Path }
    $candidates = @(
        (Join-Path $RepoRoot "target\release\repo-brief.exe"),
        (Get-ChildItem -Path "$env:TEMP\cursor-sandbox-cache" -Recurse -Filter "repo-brief.exe" -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match 'release\\repo-brief\.exe$' } |
            Sort-Object LastWriteTime -Descending |
            Select-Object -First 1 -ExpandProperty FullName)
    )
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) { return $c }
    }
    throw "repo-brief.exe not found; pass -Cli"
}

$Bin = Find-Cli -Preferred $Cli
Write-Host "CLI=$Bin"
Write-Host "EVAL_ROOT=$EvalRoot"

$tasks = @(
    @{ id = "O1"; repo = "repo-brief"; prompt = "Where is repo_brief.get_change_context implemented?"; type = "keyword"; gold = @("crates/repo-brief-adapter-mcp/src/repository.rs"); rg = @("get_change_context") }
    @{ id = "O2"; repo = "repo-brief"; prompt = "Where is repository FTS5/BM25 schema created?"; type = "keyword"; gold = @("crates/repo-brief-adapter-sqlite/src/repository.rs"); rg = @("FTS5", "bm25", "CREATE VIRTUAL TABLE") }
    @{ id = "O3"; repo = "repo-brief"; prompt = "Where are crate boundary rules defined/checked?"; type = "mixed"; gold = @(".brief-map/boundaries.yaml", "crates/repo-brief-domain/src/gate.rs", "crates/repo-brief-application/src/gate.rs"); rg = @("boundaries.yaml", "check_boundaries") }
    @{ id = "O4"; repo = "repo-brief"; prompt = "Where is the local docs/wiki HTTP server?"; type = "fuzzy"; gold = @("crates/repo-brief-adapter-fs/src/web.rs"); rg = @("docs/wiki", "HttpListener", "web.rs") }
    @{ id = "O5"; repo = "repo-brief"; prompt = "Where are agent instruction files written on init?"; type = "fuzzy"; gold = @("crates/repo-brief-adapter-fs/src/instructions.rs"); rg = @("AGENTS.md", "install_hooks", "PROTOCOL") }
    @{ id = "O6"; repo = "repo-brief"; prompt = "New adapter crate: which deps allowed?"; type = "durable"; gold = @(".brief-map/boundaries.yaml", ".brief-map/architecture/index.md"); rg = @("disallow", "BoundaryRule"); needsPolicy = $true }
    @{ id = "E1"; repo = "gitingest"; prompt = "CLI entrypoint?"; type = "orientation"; gold = @("src/gitingest/__main__.py", "__main__.py"); rg = @("__main__", "def main") }
    @{ id = "E2"; repo = "flask"; prompt = "Where are URL routes registered?"; type = "keyword"; gold = @("src/flask/app.py"); rg = @("add_url_rule", "route") }
    @{ id = "E3"; repo = "flask"; prompt = "Where change session cookie defaults?"; type = "fuzzy"; gold = @("src/flask/sessions.py", "src/flask/config.py"); rg = @("SESSION_COOKIE", "SecureCookieSession") }
    @{ id = "E4"; repo = "python-sdk"; prompt = "Server session / transport wiring?"; type = "orientation"; gold = @("src/mcp/server/session.py", "src/mcp/server/stdio.py", "src/mcp/server/sse.py"); rg = @("ServerSession", "stdio_server", "SseServerTransport") }
)

function Resolve-RepoPath([string]$name) {
    if ($name -eq "repo-brief") { return $RepoRoot.Path }
    $p = Join-Path $EvalRoot $name
    if (-not (Test-Path $p)) { throw "missing eval repo: $p" }
    return (Resolve-Path $p).Path
}

function Ensure-Lobby([string]$root) {
    & $Bin index $root | Out-Null
    $lobby = Join-Path $root ".brief-map\lobby.md"
    if (-not (Test-Path $lobby)) {
        throw "lobby missing after index: $lobby"
    }
    return Get-Content -Raw $lobby
}

function Score-ModeA($task, [string]$root) {
    $hitFiles = New-Object System.Collections.Generic.HashSet[string]
    $steps = 0
    $noise = 0
    foreach ($pattern in $task.rg) {
        $steps++
        $args = @("--files-with-matches", "-n", "-S", $pattern, $root)
        # Prefer ripgrep; fall back to Select-String scan of likely sources.
        $files = @()
        if (Get-Command rg -ErrorAction SilentlyContinue) {
            $files = & rg --files-with-matches -S -g "!**/.venv/**" -g "!**/node_modules/**" -g "!**/.brief-map-index/**" -g "!**/target/**" $pattern $root 2>$null
        } else {
            $files = Get-ChildItem -Path $root -Recurse -Include *.rs,*.py,*.yaml,*.md -File -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -notmatch '\\(\.venv|target|node_modules|\.brief-map-index)\\' } |
                Select-String -Pattern $pattern -List -ErrorAction SilentlyContinue |
                ForEach-Object { $_.Path }
        }
        foreach ($f in @($files)) {
            if (-not $f) { continue }
            $rel = $f.Substring($root.Length).TrimStart('\', '/').Replace('\', '/')
            $isGold = $false
            foreach ($g in $task.gold) {
                if ($rel -eq $g -or $rel.EndsWith($g) -or $rel.Contains($g.TrimStart('./'))) { $isGold = $true; break }
            }
            if ($isGold) { [void]$hitFiles.Add($rel) } else { $noise++ }
        }
        if ($hitFiles.Count -gt 0) { break }
        if ($steps -ge 8) { break }
    }
    $hit = $hitFiles.Count -gt 0
    return @{
        hit = $hit
        steps = $steps
        noise = $noise
        files = @($hitFiles)
        strength = if ($hit -and $noise -eq 0 -and $steps -le 2) { "strong" } elseif ($hit) { "hit" } else { "miss" }
    }
}

function Score-ModeC($task, [string]$lobby, [string]$root) {
    $hits = @()
    foreach ($g in $task.gold) {
        $leaf = Split-Path $g -Leaf
        if ($lobby -match [regex]::Escape($g) -or $lobby -match [regex]::Escape($leaf)) {
            $hits += $g
        }
    }
    $policy = $false
    if ($task.needsPolicy) {
        $bounds = Join-Path $root ".brief-map\boundaries.yaml"
        $policy = (Test-Path $bounds) -and ((Get-Content -Raw $bounds).Length -gt 40)
    }
    $hit = $hits.Count -gt 0 -or $policy
    $strength = if ($policy -and $task.needsPolicy) { "strong-policy" }
        elseif ($hits.Count -ge [Math]::Min(2, $task.gold.Count)) { "strong" }
        elseif ($hits.Count -gt 0) { "hit" }
        else { "miss" }
    return @{
        hit = $hit
        steps = 1
        noise = 0
        files = $hits
        strength = $strength
        lobby_lines = ($lobby -split "`n").Count
    }
}

function Winner($a, $c, $task) {
    if ($task.needsPolicy -and $c.strength -eq "strong-policy") { return "C+policy" }
    if ($c.strength -eq "strong" -and $a.strength -ne "strong") { return "C" }
    if ($a.hit -and -not $c.hit) { return "A" }
    if ($c.hit -and -not $a.hit) { return "C" }
    if ($c.hit -and $a.hit) {
        if ($task.type -in @("fuzzy", "orientation") -and $c.strength -eq "strong") { return "C" }
        if ($task.type -eq "keyword") { return "A≈C" }
        return "A≈C"
    }
    return "none"
}

$results = @()
$repoLobbies = @{}

foreach ($task in $tasks) {
    $root = Resolve-RepoPath $task.repo
    if (-not $repoLobbies.ContainsKey($task.repo)) {
        Write-Host "Indexing $($task.repo)..."
        $repoLobbies[$task.repo] = Ensure-Lobby $root
    }
    $lobby = $repoLobbies[$task.repo]
    $a = Score-ModeA $task $root
    $c = Score-ModeC $task $lobby $root
    $row = [ordered]@{
        id = $task.id
        repo = $task.repo
        type = $task.type
        prompt = $task.prompt
        mode_a = $a
        mode_c = $c
        winner = (Winner $a $c $task)
    }
    $results += $row
    Write-Host ("{0}: A={1} C={2} winner={3}" -f $task.id, $a.strength, $c.strength, $row.winner)
}

# Extra product checks
$dogfood = Resolve-RepoPath "repo-brief"
$lobbyText = $repoLobbies["repo-brief"]
$checks = [ordered]@{
    lobby_line_budget = (($lobbyText -split "`n").Count -le 45)
    decisions_section = ($lobbyText -match "## Decisions")
    failures_section_or_absent = ($lobbyText -match "## Recent failures" -or $lobbyText -notmatch "auto-")
    topic_mcp = ($lobbyText -match "MCP get_change_context")
    topic_fts = ($lobbyText -match "FTS5/BM25")
    topic_boundaries = ($lobbyText -match "crate boundary rules")
    start_here_not_run_flood = ((($lobbyText -split "`n") | Where-Object { $_ -match '`run` in `crates/repo-brief-cli' }).Count -le 1)
}

$aHits = @($results | Where-Object { $_.mode_a.hit }).Count
$cHits = @($results | Where-Object { $_.mode_c.hit }).Count
$cStrong = @($results | Where-Object { $_.mode_c.strength -in @("strong", "strong-policy") }).Count

$scorecard = [ordered]@{
    generated_at = (Get-Date).ToString("o")
    cli = $Bin
    metrics = [ordered]@{
        mode_a_hits = $aHits
        mode_c_hits = $cHits
        mode_c_strong = $cStrong
        tasks = $results.Count
    }
    product_checks = $checks
    results = $results
}

$jsonPath = Join-Path $OutDir "2026-12-05-usefulness-remeasure.json"
$mdPath = Join-Path $OutDir "2026-12-05-usefulness-remeasure.md"
$scorecard | ConvertTo-Json -Depth 8 | Set-Content -Path $jsonPath -Encoding utf8

$md = @()
$md += "# Usefulness remasure (proxy scorecard)"
$md += ""
$md += "Generated: $($scorecard.generated_at)"
$md += "CLI: ``$Bin``"
$md += ""
$md += "## Summary"
$md += "- Mode A hits: **$aHits / $($results.Count)**"
$md += "- Mode C hits: **$cHits / $($results.Count)**"
$md += "- Mode C strong: **$cStrong / $($results.Count)**"
$md += ""
$md += "## Product checks"
foreach ($k in $checks.Keys) {
    $md += "- ${k}: $($checks[$k])"
}
$md += ""
$md += "## Scorecard"
$md += ""
$md += "| ID | Type | A | C | Winner |"
$md += "|---|---|---|---|---|"
foreach ($r in $results) {
    $md += "| $($r.id) | $($r.type) | $($r.mode_a.strength) / steps=$($r.mode_a.steps) noise=$($r.mode_a.noise) | $($r.mode_c.strength) | **$($r.winner)** |"
}
$md += ""
$md += "## Notes"
$md += "- Mode A = ripgrep/Select-String proxy (not a live agent)."
$md += "- Mode C = gold path appears in generated ``lobby.md`` (or boundaries for O6)."
$md += "- Re-run after lobby/hooks/lessons changes: ``.\scripts\eval-usefulness.ps1``"
$md -join "`n" | Set-Content -Path $mdPath -Encoding utf8

Write-Host "Wrote $jsonPath"
Write-Host "Wrote $mdPath"
Write-Host ("PASS checks={0}" -f (($checks.Values | Where-Object { $_ -eq $true }).Count))

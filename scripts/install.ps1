# Install a pinned or latest repo-brief prebuilt binary from GitHub Releases.
# Pin with $env:REPO_BRIEF_VERSION = "v1.0.0" before running for production.
# Usage: irm https://raw.githubusercontent.com/left-try/repo-brief/main/scripts/install.ps1 | iex
$ErrorActionPreference = "Stop"

$Repo = "left-try/repo-brief"
$Prefix = if ($env:REPO_BRIEF_INSTALL_PREFIX) {
    $env:REPO_BRIEF_INSTALL_PREFIX
} else {
    Join-Path $env:LOCALAPPDATA "repo-brief\bin"
}
$Target = "x86_64-pc-windows-msvc"
$Asset = "repo-brief-$Target.zip"

$tag = $env:REPO_BRIEF_VERSION
if (-not $tag) {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest"
    $tag = $release.tag_name
}
if (-not $tag) { throw "Could not resolve latest release tag" }
if ($tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.-]+)?$') {
    throw "REPO_BRIEF_VERSION must be a version tag such as v1.0.0"
}

$url = "https://github.com/$Repo/releases/download/$tag/$Asset"
$tmpdir = Join-Path ([System.IO.Path]::GetTempPath()) ("repo-brief-install-" + [guid]::NewGuid().ToString("n"))
New-Item -ItemType Directory -Path $tmpdir | Out-Null
try {
    $zip = Join-Path $tmpdir $Asset
    Write-Host "Downloading $url"
    Invoke-WebRequest -Uri $url -OutFile $zip
    $checksums = Join-Path $tmpdir "SHA256SUMS"
    Invoke-WebRequest -Uri "https://github.com/$Repo/releases/download/$tag/SHA256SUMS" -OutFile $checksums
    $checksumLine = Get-Content $checksums | Where-Object {
        $fields = $_ -split '\s+', 2
        $fields.Count -eq 2 -and $fields[1].TrimStart('*') -eq $Asset
    } | Select-Object -First 1
    if (-not $checksumLine -or $checksumLine -notmatch '^([A-Fa-f0-9]{64})\s+') {
        throw "Checksum for $Asset is missing or invalid in SHA256SUMS"
    }
    $expectedHash = $Matches[1]
    $actualHash = (Get-FileHash -Path $zip -Algorithm SHA256).Hash
    if ($actualHash -ne $expectedHash) { throw "SHA-256 checksum verification failed for $Asset" }
    Expand-Archive -Path $zip -DestinationPath $tmpdir -Force

    $bin = Get-ChildItem -Path $tmpdir -Recurse -Filter "repo-brief.exe" | Select-Object -First 1
    if (-not $bin) { throw "Binary not found in archive" }

    New-Item -ItemType Directory -Force -Path $Prefix | Out-Null
    $dest = Join-Path $Prefix "repo-brief.exe"
    Copy-Item -Force $bin.FullName $dest
    Write-Host "Installed $dest ($tag)"

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not $userPath) { $userPath = "" }
    $parts = $userPath -split ";" | Where-Object { $_ -ne "" }
    if ($parts -notcontains $Prefix) {
        [Environment]::SetEnvironmentVariable("Path", ($parts + $Prefix) -join ";", "User")
        $env:Path = "$Prefix;$env:Path"
        Write-Host "Added to user PATH: $Prefix (new shells pick this up)"
    }

    & $dest --version
}
finally {
    Remove-Item -Recurse -Force $tmpdir -ErrorAction SilentlyContinue
}

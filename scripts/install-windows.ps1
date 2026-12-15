#requires -Version 5.1
<#
.SYNOPSIS
  One-command Windows setup for Tsurugi: installs every prerequisite (Git, Rustup,
  Visual Studio Build Tools with the C++ workload), clones or reuses the repo,
  builds the release binary, installs it to $HOME\.local\bin and puts that on
  your user PATH. Afterwards, open a NEW terminal and just type:  tsurugi

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\scripts\install-windows.ps1

.EXAMPLE
  # From a bare machine (no clone yet):
  powershell -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/tsurugi-code/tsurugi/main/scripts/install-windows.ps1 | iex"

.NOTES
  TODO(fork): replace the tsurugi-code placeholder owner with the real one when
  this fork is published (same TODO as API/RELEASES in crates/tsurugi/src/release.rs).
#>
param(
    [string]$RepoUrl = "https://github.com/tsurugi-code/tsurugi.git",
    [string]$Dir = "$HOME\tsurugi"
)

$ErrorActionPreference = 'Stop'

function Refresh-Path {
    $user = [Environment]::GetEnvironmentVariable('Path', 'User')
    $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    $env:Path = "$user;$machine;$HOME\.cargo\bin;$HOME\.local\bin"
}

function Step($msg) { Write-Host "`n==> $msg" -ForegroundColor Cyan }

function Test-VcTools {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path $vswhere) {
        $link = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find 'VC\Tools\MSVC\*\bin\Hostx64\x64\link.exe' | Select-Object -First 1
        if ($link -and (Test-Path $link)) { return $true }
    }
    return [bool](Get-Command link.exe -ErrorAction SilentlyContinue)
}

function Install-WithWinget($id, $name, $override) {
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw "$name not found and winget is unavailable. Install it from https://apps.microsoft.com/detail/9NBLGGH4NNS1 or install $name manually, then re-run this script."
    }
    Write-Host "Installing $name via winget (may prompt for elevation)..."
    $args = @('install', '--id', $id, '-e', '--accept-package-agreements', '--accept-source-agreements')
    if ($override) { $args += @('--override', $override) }
    & winget @args
    if ($LASTEXITCODE -ne 0) { throw "winget failed to install $name (exit $LASTEXITCODE)." }
    Refresh-Path
}

Refresh-Path

# 1. Git (needed to fetch the repo; also used by tsurugi itself)
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Step 'Git not found - installing'
    Install-WithWinget 'Git.Git' 'Git' $null
} else { Write-Host 'git: ok' }

# 2. MSVC build tools (linker for Rust MSVC toolchain)
if (-not (Test-VcTools)) {
    Step 'Visual Studio C++ build tools not found - installing (this is the big one, ~several GB)'
    try {
        Install-WithWinget 'Microsoft.VisualStudio.2022.BuildTools' 'Visual Studio Build Tools' '--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
    } catch {
        Write-Host $_.Exception.Message -ForegroundColor Yellow
        Write-Host 'Install manually: https://visualstudio.microsoft.com/downloads/ - "Build Tools for Visual Studio 2022", tick "Desktop development with C++", then re-run this script.' -ForegroundColor Yellow
        exit 1
    }
} else { Write-Host 'MSVC build tools: ok' }

# 3. Rustup (stable MSVC toolchain)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Step 'Rust not found - installing via rustup'
    $init = Join-Path $env:TEMP 'rustup-init.exe'
    Invoke-WebRequest 'https://win.rustup.rs/x86_64/rustup-init.exe' -OutFile $init
    & $init -y --default-toolchain stable-x86_64-pc-windows-msvc
    Remove-Item $init -Force -ErrorAction SilentlyContinue
    Refresh-Path
} else { Write-Host 'cargo: ok' }

# 4. Locate or clone the repo
$repoRoot = $null
$scriptPath = $MyInvocation.MyCommand.Path
if ($scriptPath) {
    $candidate = Split-Path -Parent (Split-Path -Parent $scriptPath)
    if (Test-Path (Join-Path $candidate 'Cargo.toml')) { $repoRoot = $candidate }
}
if (-not $repoRoot -and (Test-Path (Join-Path $Dir 'Cargo.toml'))) { $repoRoot = $Dir }
if (-not $repoRoot) {
    Step "Cloning $RepoUrl -> $Dir"
    & git clone $RepoUrl $Dir
    if ($LASTEXITCODE -ne 0) { throw "git clone failed (exit $LASTEXITCODE)" }
    $repoRoot = $Dir
}
Write-Host "repo: $repoRoot"

# 5. Build release
Step 'Building tsurugi (release, first time takes a while)'
Push-Location $repoRoot
try {
    & cargo build --release -p tsurugi
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
} finally { Pop-Location }

# 6. Install to ~/.local/bin and make sure it is on the user PATH
Step 'Installing to $HOME\.local\bin'
$binDir = Join-Path $HOME '.local\bin'
New-Item -ItemType Directory -Force $binDir | Out-Null
Copy-Item (Join-Path $repoRoot 'target\release\tsurugi.exe') (Join-Path $binDir 'tsurugi.exe') -Force
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $binDir) {
    [Environment]::SetEnvironmentVariable('Path', ($userPath.TrimEnd(';') + ';' + $binDir), 'User')
    Write-Host "added $binDir to your user PATH"
}

# 7. Smoke test in THIS session's refreshed PATH
Refresh-Path
Step 'Smoke test'
& tsurugi --version

Write-Host "`nPronto.`nAbre um terminal NOVO (PowerShell ou Windows Terminal) e digita:`n" -ForegroundColor Green
Write-Host '    tsurugi' -ForegroundColor Green
Write-Host "`nDentro da TUI, o primeiro login e com /connect (provider + API key/OAuth)."

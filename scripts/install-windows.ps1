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
  # From a bare machine (no clone yet). Download-then-run on purpose: `irm | iex` on
  # PowerShell 5.1 prints a cosmetic BOM error line ("?#requires...") with this file.
  powershell -ExecutionPolicy Bypass -NoExit -Command "$p = Join-Path $env:TEMP 'tsurugi-install.ps1'; irm https://raw.githubusercontent.com/jaoohk/tsurugi/main/scripts/install-windows.ps1 -OutFile $p; & $p"

.NOTES
  Repository: https://github.com/jaoohk/tsurugi (pass -RepoUrl to use a fork).
#>
# NOTE: no param() block on purpose - `irm | iex` cannot parse one on PowerShell 5.1
# ("assignment expression is not valid"). Defaults live in plain variables; override with
# -RepoUrl/-Dir arguments (file mode) or TSURUGI_REPO_URL / TSURUGI_DIR environment variables.
$RepoUrl = "https://github.com/jaoohk/tsurugi.git"
$Dir = "$HOME\tsurugi"
for ($i = 0; $i -lt $args.Count; $i++) {
    if ($args[$i] -eq '-RepoUrl' -and ($i + 1) -lt $args.Count) { $RepoUrl = $args[++$i] }
    elseif ($args[$i] -eq '-Dir' -and ($i + 1) -lt $args.Count) { $Dir = $args[++$i] }
}
if ($env:TSURUGI_REPO_URL) { $RepoUrl = $env:TSURUGI_REPO_URL }
if ($env:TSURUGI_DIR) { $Dir = $env:TSURUGI_DIR }

$ErrorActionPreference = 'Stop'

function Refresh-Path {
    $user = [Environment]::GetEnvironmentVariable('Path', 'User')
    $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    $env:Path = "$user;$machine;$HOME\.cargo\bin;$HOME\.local\bin"
}

# Tsurugi console palette (truecolor ANSI): crimson / steel / muted / success / warning.
$ESC = [char]27
$C_CRIMSON = "$ESC[38;2;224;36;60m"
$C_STEEL = "$ESC[38;2;159;176;198m"
$C_MUTED = "$ESC[38;2;111;129;155m"
$C_SUCCESS = "$ESC[38;2;90;215;160m"
$C_WARN = "$ESC[38;2;232;180;76m"
$C_RESET = "$ESC[0m"

function Write-Banner {
    Write-Host ""
    Write-Host "  $C_CRIMSON████████████████████████████████████████$C_RESET"
    Write-Host "  $C_CRIMSON$ESC[1mTSURUGI$C_RESET $C_STEEL— instalador · Windows$C_RESET"
    Write-Host "  ${C_MUTED}for the sake of power and beauty$C_RESET"
    Write-Host "  $C_CRIMSON████████████████████████████████████████$C_RESET"
    Write-Host ""
}

function Step($msg) { Write-Host "`n$C_CRIMSON==>$C_RESET $msg" }

function Write-Ok($msg) { Write-Host "  $C_SUCCESS✓$C_RESET $C_STEEL$msg$C_RESET" }

function Write-Info($msg) { Write-Host "  $C_MUTED$msg$C_RESET" }

function Complete-Install($exePath) {
    Step 'instalando em ~\.local\bin e ajustando o PATH'
    $binDir = Join-Path $HOME '.local\bin'
    New-Item -ItemType Directory -Force $binDir | Out-Null
    Copy-Item $exePath (Join-Path $binDir 'tsurugi.exe') -Force
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($userPath -split ';') -notcontains $binDir) {
        [Environment]::SetEnvironmentVariable('Path', ($userPath.TrimEnd(';') + ';' + $binDir), 'User')
        Write-Ok "PATH atualizado ($binDir)"
    }
    Refresh-Path
    Step 'teste rápido'
    & tsurugi --version
    Write-Ok 'tsurugi respondeu'
    Write-Host ""
    Write-Host "  $C_CRIMSON████████████████████████████████████████$C_RESET"
    Write-Host "  $C_SUCCESS✓$C_RESET Pronto! Abre um terminal NOVO (PowerShell ou Windows Terminal) e digita:"
    Write-Host "      $ESC[1mtsurugi$C_RESET"
    Write-Host "  ${C_MUTED}Dentro da TUI, o primeiro login é com /connect (provider + API key/OAuth).$C_RESET"
    Write-Host "  $C_CRIMSON████████████████████████████████████████$C_RESET"
}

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
    Write-Info "instalando $name via winget (pode pedir elevação)..."
    $args = @('install', '--id', $id, '-e', '--accept-package-agreements', '--accept-source-agreements')
    if ($override) { $args += @('--override', $override) }
    & winget @args
    if ($LASTEXITCODE -ne 0) { throw "winget failed to install $name (exit $LASTEXITCODE)." }
    Refresh-Path
}

Refresh-Path
Write-Banner

# 0. Prebuilt release (fast path): download the published binary instead of compiling.
# Skipped when running from inside a repo checkout (developer build) or with TSURUGI_FROM_SOURCE=1.
$scriptInRepo = $false
if ($MyInvocation.MyCommand.Path) {
    $candidate0 = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
    if (Test-Path (Join-Path $candidate0 'Cargo.toml')) { $scriptInRepo = $true }
}
if (-not $scriptInRepo -and $env:TSURUGI_FROM_SOURCE -ne '1') {
    try {
        $slug = $RepoUrl -replace '^https://github\.com/', '' -replace '\.git$', ''
        $rel = Invoke-RestMethod -Headers @{ Accept = 'application/vnd.github+json'; 'User-Agent' = 'tsurugi-installer' } "https://api.github.com/repos/$slug/releases/latest" -ErrorAction Stop
        $asset = $rel.assets | Where-Object { $_.name -like '*windows*x64*.zip' } | Select-Object -First 1
        if ($asset) {
            Step "baixando $($rel.tag_name) ($($asset.name)) — binário pronto, sem compilar"
            $tmpDir = Join-Path $env:TEMP 'tsurugi-install'
            New-Item -ItemType Directory -Force $tmpDir | Out-Null
            $zip = Join-Path $tmpDir $asset.name
            Invoke-WebRequest $asset.browser_download_url -OutFile $zip -ErrorAction Stop
            $sums = $rel.assets | Where-Object { $_.name -eq 'SHA256SUMS' } | Select-Object -First 1
            if ($sums) {
                $sumFile = Join-Path $tmpDir 'SHA256SUMS'
                Invoke-WebRequest $sums.browser_download_url -OutFile $sumFile -ErrorAction Stop
                $line = Get-Content $sumFile | Where-Object { $_ -match [regex]::Escape($asset.name) } | Select-Object -First 1
                $want = ($line -split '\s+')[0].ToLower()
                $got = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
                if ($want -and $got -ne $want) { throw "SHA256 mismatch for $($asset.name)" }
                Write-Ok 'checksum SHA256 confere'
            }
            $pkgDir = Join-Path $tmpDir 'pkg'
            if (Test-Path $pkgDir) { Remove-Item $pkgDir -Recurse -Force }
            Expand-Archive $zip -DestinationPath $pkgDir -ErrorAction Stop
            $exe = Get-ChildItem $pkgDir -Recurse -Filter 'tsurugi.exe' | Select-Object -First 1
            if (-not $exe) { throw 'tsurugi.exe não encontrado no pacote da release' }
            Complete-Install $exe.FullName
            return
        }
    } catch {
        Write-Info "binário pronto indisponível ($($_.Exception.Message)) — seguindo pro build do fonte"
    }
}

# 1. Git (needed to fetch the repo; also used by tsurugi itself)
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Step 'git não encontrado — instalando'
    Install-WithWinget 'Git.Git' 'Git' $null
} else { Write-Ok 'git encontrado' }

# 2. MSVC build tools (linker for Rust MSVC toolchain)
if (-not (Test-VcTools)) {
    Step 'Build Tools do Visual Studio (C++) não encontradas — instalando (é o passo grande, alguns GB)'
    try {
        Install-WithWinget 'Microsoft.VisualStudio.2022.BuildTools' 'Visual Studio Build Tools' '--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
    } catch {
        Write-Host $_.Exception.Message -ForegroundColor Yellow
        Write-Host 'Install manually: https://visualstudio.microsoft.com/downloads/ - "Build Tools for Visual Studio 2022", tick "Desktop development with C++", then re-run this script.' -ForegroundColor Yellow
        exit 1
    }
} else { Write-Ok 'Visual Studio C++ build tools: ok' }

# 3. Rustup (stable MSVC toolchain)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Step 'Rust não encontrado — instalando via rustup'
    $init = Join-Path $env:TEMP 'rustup-init.exe'
    Invoke-WebRequest 'https://win.rustup.rs/x86_64/rustup-init.exe' -OutFile $init
    & $init -y --default-toolchain stable-x86_64-pc-windows-msvc
    Remove-Item $init -Force -ErrorAction SilentlyContinue
    Refresh-Path
} else { Write-Ok 'cargo (Rust) encontrado' }

# 4. Locate or clone the repo
$repoRoot = $null
$scriptPath = $MyInvocation.MyCommand.Path
if ($scriptPath) {
    $candidate = Split-Path -Parent (Split-Path -Parent $scriptPath)
    if (Test-Path (Join-Path $candidate 'Cargo.toml')) { $repoRoot = $candidate }
}
if (-not $repoRoot -and (Test-Path (Join-Path $Dir 'Cargo.toml'))) { $repoRoot = $Dir }
if (-not $repoRoot) {
    Step "clonando tsurugi -> $Dir"
    & git clone --quiet $RepoUrl $Dir
    if ($LASTEXITCODE -ne 0) { throw "git clone failed (exit $LASTEXITCODE)" }
    $repoRoot = $Dir
    Write-Ok 'repositório clonado'
}
Write-Info "repo: $repoRoot"

# 5. Build release
Step 'compilando tsurugi (release) — a primeira vez leva alguns minutos, não fecha a janela'
Push-Location $repoRoot
try {
    & cargo build --release -p tsurugi
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
} finally { Pop-Location }

# 6+7. Install to ~/.local/bin, PATH, smoke test (shared with the prebuilt fast path)
Complete-Install (Join-Path $repoRoot 'target\release\tsurugi.exe')

# install.ps1 - dotcub installer for Windows (no admin required)
$ErrorActionPreference = "Stop"

$RepoUrl = "https://github.com/vinh-not-real/dotCub-CubeScript-.git"
$InstallDir = Join-Path $env:LOCALAPPDATA "dotcub"
$BinDir = Join-Path $InstallDir "bin"
$RepoDir = Join-Path $InstallDir "src"
$BinName = "dotcub.exe"

Write-Host "=== Installing dotcub for Windows ===" -ForegroundColor Cyan

# Check git and cargo/rustc
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR]: 'git' not found. Please install Git for Windows (https://git-scm.com/download/win)." -ForegroundColor Red
    exit 1
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -or -not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR]: 'cargo'/'rustc' not found. Please install Rust (https://rustup.rs)." -ForegroundColor Red
    exit 1
}

# Create install directories
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
New-Item -ItemType Directory -Force -Path $BinDir | Out-Null

# Clone or update source code
if (Test-Path (Join-Path $RepoDir ".git")) {
    Write-Host "Updating dotcub source..." -ForegroundColor Yellow
    git -C $RepoDir pull --ff-only
} else {
    Write-Host "Cloning dotcub from GitHub..." -ForegroundColor Yellow
    git clone --depth 1 $RepoUrl $RepoDir
}

# Build release binary
Write-Host "Building dotcub (release)..." -ForegroundColor Yellow
cargo build --release --manifest-path (Join-Path $RepoDir "Cargo.toml")

# Copy executable to bin folder
$SrcBin = Join-Path $RepoDir "target\release\$BinName"
$DestBin = Join-Path $BinDir $BinName
Copy-Item -Path $SrcBin -Destination $DestBin -Force

# Add bin to User PATH (no admin needed)
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($null -eq $UserPath) { $UserPath = "" }

if (-not ($UserPath.Split(";") -contains $BinDir)) {
    $NewPath = if ([string]::IsNullOrWhiteSpace($UserPath)) { $BinDir } else { "$UserPath;$BinDir" }
    [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
    $env:Path = "$env:Path;$BinDir"
    Write-Host "Added '$BinDir' to User PATH." -ForegroundColor Green
}

Write-Host ""
Write-Host "Installation complete!" -ForegroundColor Green
Write-Host "Open a new Terminal/PowerShell and run: dotcub <file_path.cub>" -ForegroundColor Cyan

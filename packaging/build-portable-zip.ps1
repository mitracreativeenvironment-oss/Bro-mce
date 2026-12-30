param(
    [ValidateSet("standard", "offline")]
    [string]$Variant = "standard",
    [string]$Version = "0.1.0",
    [string]$FixedRuntimeDir = ""
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$PkgName = "RustPortableBrowser-$Version-win-x64-$Variant"
$OutRoot = Join-Path $PSScriptRoot "dist"
$StageDir = Join-Path $OutRoot $PkgName
$ZipPath = Join-Path $OutRoot "$PkgName.zip"
$SumPath = Join-Path $OutRoot "SHA256SUMS.txt"

if ($Variant -eq "offline") {
    if ([string]::IsNullOrWhiteSpace($FixedRuntimeDir) -or -not (Test-Path $FixedRuntimeDir)) {
        throw "Offline variant requires -FixedRuntimeDir pointing to an extracted WebView2 Fixed Version Runtime folder."
    }
}

# Ensure Cargo is on PATH for fresh shells
$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $CargoBin) -and ($env:PATH -notlike "*$CargoBin*")) {
    $env:PATH = "$CargoBin;$env:PATH"
}

Write-Host "[1/4] Building frontend (Vite)..." -ForegroundColor Cyan
Push-Location (Join-Path $Root "frontend")
npm run build
if ($LASTEXITCODE -ne 0) { Pop-Location; throw "Frontend build failed" }
Pop-Location

Write-Host "[2/4] Building rpb-app (release)..." -ForegroundColor Cyan
cargo build --manifest-path (Join-Path $Root "Cargo.toml") -p rpb-app --release
if ($LASTEXITCODE -ne 0) { throw "Rust release build failed" }

Write-Host "[3/4] Assembling portable package layout ($Variant)..." -ForegroundColor Cyan
if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }

New-Item -ItemType Directory -Force -Path `
    $StageDir, `
    (Join-Path $StageDir "app\frontend"), `
    (Join-Path $StageDir "app\resources"), `
    (Join-Path $StageDir "data\profiles"), `
    (Join-Path $StageDir "data\database"), `
    (Join-Path $StageDir "data\cache"), `
    (Join-Path $StageDir "data\downloads"), `
    (Join-Path $StageDir "data\documents"), `
    (Join-Path $StageDir "data\security"), `
    (Join-Path $StageDir "data\logs"), `
    (Join-Path $StageDir "config"), `
    (Join-Path $StageDir "backups"), `
    (Join-Path $StageDir "plugins") | Out-Null

Copy-Item (Join-Path $Root "target\release\rpb-app.exe") (Join-Path $StageDir "RustPortableBrowser.exe")
Copy-Item -Recurse -Force (Join-Path $Root "frontend\dist\*") (Join-Path $StageDir "app\frontend\")
Copy-Item (Join-Path $Root "README.md") (Join-Path $StageDir "README.md")
if (Test-Path (Join-Path $Root "CHANGELOG.md")) {
    Copy-Item (Join-Path $Root "CHANGELOG.md") (Join-Path $StageDir "CHANGELOG.md")
}
if (Test-Path (Join-Path $Root "LICENSE")) {
    Copy-Item (Join-Path $Root "LICENSE") (Join-Path $StageDir "LICENSE")
}
"portable" | Set-Content -Path (Join-Path $StageDir "portable.marker") -Encoding UTF8

if ($Variant -eq "offline") {
    Write-Host "  Bundling WebView2 Fixed Version Runtime..." -ForegroundColor Cyan
    $RuntimeDst = Join-Path $StageDir "runtime\webview2"
    New-Item -ItemType Directory -Force -Path $RuntimeDst | Out-Null
    Copy-Item -Recurse -Force (Join-Path $FixedRuntimeDir "*") $RuntimeDst
}

Write-Host "[4/4] Creating ZIP archive and updating SHA256SUMS.txt..." -ForegroundColor Cyan
Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -Force
$Hash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
$Entry = "$Hash  $PkgName.zip"

$Lines = @()
if (Test-Path $SumPath) {
    $Lines = @(Get-Content $SumPath | Where-Object { $_ -and ($_ -notmatch [regex]::Escape("$PkgName.zip")) })
}
$Lines += $Entry
$Lines | Sort-Object | Set-Content -Path $SumPath -Encoding UTF8

Write-Host "Done!" -ForegroundColor Green
Write-Host "  Variant: $Variant"
Write-Host "  ZIP:     $ZipPath"
Write-Host "  SHA256:  $Hash"

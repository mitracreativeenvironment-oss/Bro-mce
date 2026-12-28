$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Version = "0.1.0"
$PkgName = "RustPortableBrowser-$Version-win-x64-standard"
$OutRoot = Join-Path $PSScriptRoot "dist"
$StageDir = Join-Path $OutRoot $PkgName
$ZipPath = Join-Path $OutRoot "$PkgName.zip"
$SumPath = Join-Path $OutRoot "SHA256SUMS.txt"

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

Write-Host "[3/4] Assembling portable package layout..." -ForegroundColor Cyan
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
    (Join-Path $StageDir "data\logs"), `
    (Join-Path $StageDir "config"), `
    (Join-Path $StageDir "backups"), `
    (Join-Path $StageDir "plugins") | Out-Null

Copy-Item (Join-Path $Root "target\release\rpb-app.exe") (Join-Path $StageDir "RustPortableBrowser.exe")
Copy-Item -Recurse -Force (Join-Path $Root "frontend\dist\*") (Join-Path $StageDir "app\frontend\")
Copy-Item (Join-Path $Root "README.md") (Join-Path $StageDir "README.md")
"portable" | Set-Content -Path (Join-Path $StageDir "portable.marker") -Encoding UTF8

Write-Host "[4/4] Creating ZIP archive and SHA256SUMS.txt..." -ForegroundColor Cyan
Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -Force
$Hash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
"$Hash  $PkgName.zip" | Set-Content -Path $SumPath -Encoding UTF8

Write-Host "Done!" -ForegroundColor Green
Write-Host "  ZIP:    $ZipPath"
Write-Host "  SHA256: $Hash"


param(
    [Parameter(Mandatory = $true)]
    [string]$InstallDir,
    [Parameter(Mandatory = $true)]
    [string]$UpdateZip,
    [Parameter(Mandatory = $true)]
    [string]$ExpectedSha256
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $InstallDir)) {
    throw "Install directory not found: $InstallDir"
}
if (-not (Test-Path $UpdateZip)) {
    throw "Update archive not found: $UpdateZip"
}

Write-Host "[1/4] Verifying SHA-256 checksum..." -ForegroundColor Cyan
$ActualHash = (Get-FileHash -Path $UpdateZip -Algorithm SHA256).Hash.ToLowerInvariant()
$Expected = $ExpectedSha256.Trim().ToLowerInvariant()
if ($ActualHash -ne $Expected) {
    throw "SHA-256 mismatch! Expected=$Expected Actual=$ActualHash. Update aborted."
}

$Timestamp = [DateTime]::UtcNow.ToString("yyyyMMdd-HHmmss")
$BackupDir = Join-Path $InstallDir "backups\pre-update-$Timestamp"
$TempExtract = Join-Path $env:TEMP "rpb-update-$Timestamp"

Write-Host "[2/4] Creating pre-update backup of config/ and data/database/..." -ForegroundColor Cyan
New-Item -ItemType Directory -Force -Path $BackupDir | Out-Null
foreach ($rel in @("config", "data\database")) {
    $src = Join-Path $InstallDir $rel
    if (Test-Path $src) {
        $dst = Join-Path $BackupDir $rel
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $dst) | Out-Null
        Copy-Item -Recurse -Force $src $dst
    }
}
$OldExe = Join-Path $InstallDir "RustPortableBrowser.exe"
if (Test-Path $OldExe) {
    Copy-Item -Force $OldExe (Join-Path $BackupDir "RustPortableBrowser.exe")
}

try {
    Write-Host "[3/4] Extracting update archive to staging folder..." -ForegroundColor Cyan
    if (Test-Path $TempExtract) { Remove-Item -Recurse -Force $TempExtract }
    Expand-Archive -Path $UpdateZip -DestinationPath $TempExtract -Force

    Write-Host "[4/4] Replacing binaries and app/ only (preserving data/, config/, backups/, plugins/)..." -ForegroundColor Cyan
    $NewExe = Join-Path $TempExtract "RustPortableBrowser.exe"
    if (-not (Test-Path $NewExe)) {
        throw "Update archive missing RustPortableBrowser.exe"
    }
    Copy-Item -Force $NewExe $OldExe

    $NewApp = Join-Path $TempExtract "app"
    if (Test-Path $NewApp) {
        $TargetApp = Join-Path $InstallDir "app"
        if (Test-Path $TargetApp) { Remove-Item -Recurse -Force $TargetApp }
        Copy-Item -Recurse -Force $NewApp $TargetApp
    }

    $NewRuntime = Join-Path $TempExtract "runtime\webview2"
    if (Test-Path $NewRuntime) {
        $TargetRuntime = Join-Path $InstallDir "runtime\webview2"
        if (Test-Path $TargetRuntime) { Remove-Item -Recurse -Force $TargetRuntime }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $TargetRuntime) | Out-Null
        Copy-Item -Recurse -Force $NewRuntime $TargetRuntime
    }

    foreach ($doc in @("README.md", "CHANGELOG.md", "LICENSE")) {
        $srcDoc = Join-Path $TempExtract $doc
        if (Test-Path $srcDoc) {
            Copy-Item -Force $srcDoc (Join-Path $InstallDir $doc)
        }
    }

    Write-Host "Update completed successfully!" -ForegroundColor Green
    Write-Host "  Pre-update backup: $BackupDir"
} finally {
    if (Test-Path $TempExtract) {
        Remove-Item -Recurse -Force $TempExtract
    }
}

param(
  [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$pkg = Get-Content (Join-Path $root 'package.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$version = $pkg.version
$packagesDir = Join-Path $root 'packages'

Write-Host "==> Packaging AC Guardian v$version" -ForegroundColor Cyan

# Ensure MSVC linker environment is loaded if not already present.
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
  $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
  if (Test-Path $vswhere) {
    $vsPath = (& $vswhere -all -products * -property installationPath | Select-Object -First 1)
    if ($vsPath) {
      $vcvars = Join-Path $vsPath 'VC\Auxiliary\Build\vcvars64.bat'
      if (Test-Path $vcvars) {
        Write-Host "==> Loading MSVC environment from $vcvars" -ForegroundColor DarkCyan
        cmd.exe /c "`"$vcvars`" >nul && set" | ForEach-Object {
          if ($_ -match '^([^=]+)=(.*)$') {
            Set-Item -Path "Env:$($matches[1])" -Value $matches[2]
          }
        }
      }
    }
  }
}

Get-Process -Name 'ac-guardian*' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

if (-not $SkipTests) {
  Write-Host "==> Running frontend build & Rust tests..." -ForegroundColor Cyan
  cmd.exe /c "npm run build"
  if ($LASTEXITCODE -ne 0) { throw "Frontend build failed with exit code $LASTEXITCODE" }

  Push-Location (Join-Path $root 'src-tauri')
  try {
    cmd.exe /c "cargo test --lib"
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit code $LASTEXITCODE" }
  } finally {
    Pop-Location
  }
}

Write-Host "==> Building Tauri release & NSIS installer..." -ForegroundColor Cyan
cmd.exe /c "npx tauri build --bundles nsis"
if ($LASTEXITCODE -ne 0) { throw "tauri build failed with exit code $LASTEXITCODE" }

if (Test-Path $packagesDir) {
  Remove-Item -Path $packagesDir -Recurse -Force
}
New-Item -ItemType Directory -Path $packagesDir -Force | Out-Null

$releaseDir = Join-Path $root 'src-tauri\target\release'
$portableExeSrc = Join-Path $releaseDir 'ac-guardian.exe'
if (-not (Test-Path $portableExeSrc)) {
  throw "Expected binary not found: $portableExeSrc"
}

$portableExeDst = Join-Path $packagesDir "ac-guardian-$version-windows-x64-portable.exe"
$portableZipDst = Join-Path $packagesDir "ac-guardian-$version-windows-x64-portable.zip"
Copy-Item -Path $portableExeSrc -Destination $portableExeDst -Force
Compress-Archive -Path $portableExeDst -DestinationPath $portableZipDst -Force

$nsisDir = Join-Path $releaseDir 'bundle\nsis'
$setupExe = Get-ChildItem -Path $nsisDir -Filter '*-setup.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
if ($setupExe) {
  $setupDst = Join-Path $packagesDir "ac-guardian-$version-windows-x64-setup.exe"
  Copy-Item -Path $setupExe.FullName -Destination $setupDst -Force
}

$sigFile = Get-ChildItem -Path $nsisDir -Filter '*.sig' -ErrorAction SilentlyContinue | Select-Object -First 1
if ($sigFile) {
  $sigDst = Join-Path $packagesDir "ac-guardian-$version-windows-x64-setup.exe.sig"
  Copy-Item -Path $sigFile.FullName -Destination $sigDst -Force
}

# Sign the portable executable with the same Ed25519 key when signing is configured.
$tauriCfg = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json
if ($env:TAURI_SIGNING_PRIVATE_KEY -and -not [string]::IsNullOrWhiteSpace($tauriCfg.plugins.updater.pubkey)) {
  Write-Host "==> Signing portable executable (app-version $version)..." -ForegroundColor Cyan
  cmd.exe /c "npx tauri signer sign --app-version $version `"$portableExeDst`""
  if ($LASTEXITCODE -ne 0) { throw "Failed to sign portable executable with exit code $LASTEXITCODE" }
}

$hashLines = Get-ChildItem -Path $packagesDir -File | Sort-Object Name | ForEach-Object {
  $h = (Get-FileHash -Path $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
  "$h  $($_.Name)"
}
[System.IO.File]::WriteAllLines((Join-Path $packagesDir 'SHA256SUMS.txt'), $hashLines)

Write-Host "==> Packaged artifacts in ${packagesDir}:" -ForegroundColor Green
Get-ChildItem -Path $packagesDir -File | Select-Object Name, @{n='Size_MB';e={[math]::Round($_.Length/1MB, 2)}} | Format-Table -AutoSize

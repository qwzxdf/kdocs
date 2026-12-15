param(
  [string]$Version = "0.1.0",
  [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot\..

if (-not $SkipBuild) {
  $cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
  if (-not $cargo) { $env:Path += ";$env:USERPROFILE\.cargo\bin" }
  cargo build --release -p kstudy-tracker --bin kstudy-tray
  if ($LASTEXITCODE -ne 0) { throw "tray build failed" }
  cargo build --release -p kstudy-ui
  if ($LASTEXITCODE -ne 0) { throw "ui build failed" }
}
foreach ($f in "target\release\kstudy-tray.exe", "target\release\kstudy-ui.exe") {
  if (-not (Test-Path $f)) { throw "$f not found" }
}

$candidates = @(
  "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
  "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
  "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 not found (winget install JRSoftware.InnoSetup)" }
& $iscc "/DAppVersion=$Version" "$PWD\installer\KStudy.iss"
exit $LASTEXITCODE

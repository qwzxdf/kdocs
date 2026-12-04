param(
  [string]$Version = "0.1.0",
  [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot\..

if (-not $SkipBuild) {
  & "$PWD\winui\build.ps1"
  if ($LASTEXITCODE -ne 0) { throw "build failed" }
}
if (-not (Test-Path "winui\build\kgit_winui.exe")) { throw "winui\build\kgit_winui.exe not found" }

$candidates = @(
  "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
  "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
  "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 not found (winget install JRSoftware.InnoSetup)" }
& $iscc "/DAppVersion=$Version" "$PWD\installer\KGit.iss"
exit $LASTEXITCODE

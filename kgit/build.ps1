# KGit のビルド。Visual Studio の環境を読み込んでから CMake を呼ぶ。
$ErrorActionPreference = "Stop"
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -property installationPath
if (-not $vs) { throw "Visual Studio not found" }
$vcvars = Join-Path $vs "VC\Auxiliary\Build\vcvars64.bat"
$tmp = Join-Path $env:TEMP "kgit_vcvars.cmd"
Set-Content -Path $tmp -Encoding ASCII -Value @("@echo off", "call `"$vcvars`" >nul", "set")
$ErrorActionPreference = "Continue"
$lines = & $tmp 2>$null
$ErrorActionPreference = "Stop"
foreach ($line in $lines) {
  if ($line -match "^([^=]+)=(.*)$") { Set-Item -Path "env:$($Matches[1])" -Value $Matches[2] }
}
Remove-Item $tmp -ErrorAction SilentlyContinue
$cmakeBin = Join-Path $vs "Common7\IDE\CommonExtensions\Microsoft\CMake"
$env:PATH = "$cmakeBin\CMake\bin;$cmakeBin\Ninja;$env:PATH"
Set-Location $PSScriptRoot
cmake --preset default
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cmake --build --preset default
exit $LASTEXITCODE

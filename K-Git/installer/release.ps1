# 新しい版を GitHub のリリースに出す。K-Git は、起動すると、ここにある新しい版を見つけて、帯で知らせる。
# 手順: Cargo.toml の version を上げる → このスクリプト（ビルド・インストーラー作成・リリース作成まで）。
# 使うには gh（GitHub CLI）にログインしておく: gh auth login
param([string]$Notes = "")
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot\..
$ver = (Select-String -Path Cargo.toml -Pattern '^version = "([^"]+)"').Matches[0].Groups[1].Value
& "$PSScriptRoot\build_installer.ps1" -Version $ver
if ($LASTEXITCODE -ne 0) { throw "installer build failed" }
$exe = "installer\Output\KGit-Setup-$ver.exe"
gh release create "kgit-v$ver" $exe --repo qwzxdf/kdocs --title "K-Git $ver" --notes $Notes

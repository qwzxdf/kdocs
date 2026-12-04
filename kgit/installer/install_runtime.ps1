# Windows App Runtime 1.8 が入っていなければ 同梱の msix をユーザー単位で入れる
$ErrorActionPreference = "SilentlyContinue"
if (Get-AppxPackage -Name "Microsoft.WindowsAppRuntime.1.8" | Where-Object { $_.Architecture -eq "X64" }) {
  if (Get-AppxPackage -Name "*WindowsAppRuntime.Main.1.8*") { exit 0 }
}
$d = $PSScriptRoot
foreach ($n in "Microsoft.WindowsAppRuntime.1.8", "Microsoft.WindowsAppRuntime.Main.1.8", "Microsoft.WindowsAppRuntime.DDLM.1.8", "Microsoft.WindowsAppRuntime.Singleton.1.8") {
  Add-AppxPackage -Path (Join-Path $d "$n.msix")
}

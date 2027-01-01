# Runs the VS-independent tests (type inference, statement scanning, signature sync, error-log parsing) with the bare compiler.
# Uses csc.exe from the Roslyn that ships with Visual Studio.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$src = Join-Path $root 'src\KCppAssist.Vsix'
$coreDir = Join-Path $root 'src\KCppAssist.Core'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vs = & $vswhere -latest -products * -requires Microsoft.Component.MSBuild -property installationPath
$csc = Join-Path $vs 'MSBuild\Current\Bin\Roslyn\csc.exe'

# 1. K-CppAssist core
$out = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-tests.exe'
$core = Join-Path $root 'src\KCppAssist.Core'
$files = Get-ChildItem $core -Filter *.cs | ForEach-Object FullName
& $csc -nologo "-out:$out" -langversion:latest (Join-Path $PSScriptRoot 'Tests.cs') (Join-Path $PSScriptRoot 'SyncTests.cs') (Join-Path $PSScriptRoot 'DefTests.cs') (Join-Path $PSScriptRoot 'MoveTests.cs') (Join-Path $PSScriptRoot 'TidyTests.cs') (Join-Path $PSScriptRoot 'FwdTests.cs') (Join-Path $PSScriptRoot 'GenTests.cs') (Join-Path $PSScriptRoot 'SymbolTests.cs') (Join-Path $PSScriptRoot 'RefactorTests.cs') (Join-Path $PSScriptRoot 'ReturnTests.cs') (Join-Path $PSScriptRoot 'GitTests.cs') @files
if ($LASTEXITCODE -ne 0) { throw 'compile failed' }
& $out
$code = $LASTEXITCODE

# 3. File rename sync (RenameSync only; no VS dependency)
$outRen = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-rename-tests.exe'
& $csc -nologo "-out:$outRen" -langversion:latest (Join-Path $PSScriptRoot 'RenameTests.cs') (Join-Path $coreDir 'RenameSync.cs') (Join-Path $coreDir 'StdHeaders.cs') (Join-Path $coreDir 'NewFileGen.cs') (Join-Path $coreDir 'CppText.cs') (Join-Path $coreDir 'Safe.cs')
if ($LASTEXITCODE -ne 0) { throw 'rename compile failed' }
& $outRen | Select-Object -Last 3
if ($LASTEXITCODE -ne 0) { $code = 1 }

# 4. Argument-count check for make_unique / make_shared / new (CallCheck; no VS dependency)
$outCall = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-callcheck-tests.exe'
$callFiles = @('CallCheck', 'CppText', 'FunctionScan', 'Lang', 'LangData', 'Safe') | ForEach-Object { Join-Path $coreDir "$_.cs" }
& $csc -nologo "-out:$outCall" -langversion:latest (Join-Path $PSScriptRoot 'CallCheckTests.cs') @callFiles
if ($LASTEXITCODE -ne 0) { throw 'callcheck compile failed' }
& $outCall
if ($LASTEXITCODE -ne 0) { $code = 1 }

# 6. Hover text (HoverText; no VS dependency)
$outHover = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-hover-tests.exe'
& $csc -nologo "-out:$outHover" -langversion:latest (Join-Path $PSScriptRoot 'HoverTests.cs') (Join-Path $coreDir 'HoverText.cs')
if ($LASTEXITCODE -ne 0) { throw 'hover compile failed' }
& $outHover
if ($LASTEXITCODE -ne 0) { $code = 1 }

# 7. Compile-time call stack (CompileTrace; no VS dependency)
$outTrace = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-trace-tests.exe'
$traceFiles = @('CompileTrace', 'CppText', 'FunctionScan', 'Lang', 'LangData', 'Safe') | ForEach-Object { Join-Path $coreDir "$_.cs" }
& $csc -nologo "-out:$outTrace" -langversion:latest (Join-Path $PSScriptRoot 'CompileTraceTests.cs') @traceFiles
if ($LASTEXITCODE -ne 0) { throw 'trace compile failed' }
& $outTrace
if ($LASTEXITCODE -ne 0) { $code = 1 }

# 5. make_unique completion (MakeUniqueGen; no VS dependency)
$outUniq = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-makeunique-tests.exe'
$uniqFiles = Get-ChildItem $core -Filter *.cs | ForEach-Object FullName
& $csc -nologo "-out:$outUniq" -langversion:latest (Join-Path $PSScriptRoot 'MakeUniqueTests.cs') @uniqFiles
if ($LASTEXITCODE -ne 0) { throw 'makeunique compile failed' }
& $outUniq
if ($LASTEXITCODE -ne 0) { $code = 1 }

# 8. Range-based for completion (RangeForGen; no VS dependency)
$outFor = Join-Path ([System.IO.Path]::GetTempPath()) 'kcppassist-rangefor-tests.exe'
& $csc -nologo "-out:$outFor" -langversion:latest (Join-Path $PSScriptRoot 'RangeForTests.cs') @uniqFiles
if ($LASTEXITCODE -ne 0) { throw 'rangefor compile failed' }
& $outFor
if ($LASTEXITCODE -ne 0) { $code = 1 }

exit $code

; K-Git（Rust + GPUI 版）のインストーラー（Inno Setup 6）。build_installer.ps1 から呼ぶ
; AppId は旧版（WinUI）と同じ。入れると旧版を置き換える（設定は %APPDATA%\KGit で共通）
#ifndef AppVersion
  #define AppVersion "0.2.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\target\release\kgit.exe"
#endif
#define AppName "KGit"
#define AppExe "kgit.exe"

[Setup]
AppId={{B7C3E2A1-5D4F-4C8B-A6E9-1F0D2B93C7E4}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=KGit
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
UninstallDisplayIcon={app}\{#AppExe}
SetupIconFile=kgit.ico
OutputDir=Output
OutputBaseFilename=KGit-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "startup"; Description: "PC の起動時に KGit を自動で起動する（起動時の自動 Fetch / Pull ができます。更新があれば通知します）"; GroupDescription: "起動時の自動同期:"
Name: "desktopicon"; Description: "デスクトップにショートカットを作る"; GroupDescription: "ショートカット:"; Flags: unchecked

[Files]
; Rust 版は単体の exe。Windows App Runtime などの追加の部品は要らない
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "KGit"; ValueData: """{app}\{#AppExe}"" --auto"; Flags: uninsdeletevalue; Tasks: startup
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "KGit"; Flags: deletevalue; Tasks: not startup

[Run]
Filename: "{app}\{#AppExe}"; Description: "KGit を起動する"; Flags: nowait postinstall skipifsilent

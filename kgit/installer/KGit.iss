; KGit のインストーラー（Inno Setup 6）。build_installer.ps1 から呼ぶ
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\build\default\kgit.exe"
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
SetupIconFile=..\src\kgit.ico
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
; 既定でオン（unchecked を付けない）。Windows 起動のたびに、裏で Fetch と Pull をして、更新があれば通知する
Name: "startup"; Description: "PC の起動時に、KGit を自動で起動する（起動時の自動 Fetch / Pull ができます。更新があれば通知します）"; GroupDescription: "起動時の自動同期:"
Name: "desktopicon"; Description: "デスクトップにショートカットを作る"; GroupDescription: "ショートカット:"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; アプリの設定画面と同じ場所・同じ名前（Run の KGit）。窓は出さず、--auto で同期だけをする
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "KGit"; ValueData: """{app}\{#AppExe}"" --auto"; Flags: uninsdeletevalue; Tasks: startup
; 入れ直しでチェックを外したときは、前の登録を消す
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "KGit"; Flags: deletevalue; Tasks: not startup

[Run]
Filename: "{app}\{#AppExe}"; Description: "KGit を起動する"; Flags: nowait postinstall skipifsilent

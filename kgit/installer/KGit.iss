; KGit のインストーラー（Inno Setup 6）。build_installer.ps1 から呼ぶ
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\winui\build\kgit_winui.exe"
#endif
#define AppName "KGit"
#define AppExe "kgit.exe"
#define BootDll "..\winui\build\Microsoft.WindowsAppRuntime.Bootstrap.dll"
#define Msix "..\winui\deps\pkgs\microsoft.windowsappsdk.runtime\1.8.260921001\tools\MSIX\win10-x64"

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
; 既定でオン（unchecked を付けない）。Windows 起動のたびに 裏で Fetch と Pull をして 更新があれば通知する
Name: "startup"; Description: "PC の起動時に KGit を自動で起動する（起動時の自動 Fetch / Pull ができます。更新があれば通知します）"; GroupDescription: "起動時の自動同期:"
Name: "desktopicon"; Description: "デスクトップにショートカットを作る"; GroupDescription: "ショートカット:"; Flags: unchecked

[Files]
Source: "install_runtime.ps1"; DestDir: "{tmp}\war"; DestName: "install.ps1"; Flags: deleteafterinstall
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion
Source: "{#BootDll}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\winui\guide\*.png"; DestDir: "{app}\guide"; Flags: ignoreversion
; Windows App Runtime 1.8（WinUI 3 の実行に必要）。入っていなければ ユーザー単位で入れる
Source: "{#Msix}\*.msix"; DestDir: "{tmp}\war"; Flags: deleteafterinstall

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; IconFilename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; アプリの設定画面と同じ場所・同じ名前（Run の KGit）。窓は出さず --auto で同期だけをする
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "KGit"; ValueData: """{app}\{#AppExe}"" --auto"; Flags: uninsdeletevalue; Tasks: startup
; 入れ直しでチェックを外したときは 前の登録を消す
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "KGit"; Flags: deletevalue; Tasks: not startup

[Run]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{tmp}\war\install.ps1"""; StatusMsg: "Windows App Runtime を確認しています..."; Flags: runhidden waituntilterminated
Filename: "{app}\{#AppExe}"; Description: "KGit を起動する"; Flags: nowait postinstall skipifsilent

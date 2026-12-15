; K-Study のインストーラー（Inno Setup 6）。build_installer.ps1 から呼ぶ
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#define AppName "K-Study"
#define TrayExe "kstudy-tray.exe"
#define UiExe "kstudy-ui.exe"

[Setup]
AppId={{5E9A4C27-8B1D-4F36-A7C2-3D6E0F81B954}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=K-Study
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
UninstallDisplayIcon={app}\{#UiExe}
OutputDir=Output
OutputBaseFilename=K-Study-Setup-{#AppVersion}
SetupIconFile=..\assets\kstudy.ico
Compression=lzma2/max
SolidCompression=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
WizardStyle=modern

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
; 既定でオン（unchecked を付けない）。Windows の起動時に、窓を出さず右下のアイコンで裏で動く
Name: "startup"; Description: "PC の起動時に K-Study を自動で始める（窓は出さず、右下のアイコンで裏で計測します）"; GroupDescription: "起動:"
Name: "desktopicon"; Description: "デスクトップにショートカットを作る"; GroupDescription: "ショートカット:"; Flags: unchecked

[Files]
Source: "..\target\release\{#TrayExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\{#UiExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; スタートメニューからは、画面を開く（常駐側が動いていなければ、画面が起動して始める）
Name: "{group}\{#AppName}"; Filename: "{app}\{#UiExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#UiExe}"; Tasks: desktopicon

[Registry]
; アプリの設定と同じ場所・同じ名前（Run の K-Study）。常駐側だけを起動する
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "K-Study"; ValueData: """{app}\{#TrayExe}"""; Flags: uninsdeletevalue; Tasks: startup
; 入れ直しでチェックを外したときは、前の登録を消す
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "K-Study"; Flags: deletevalue; Tasks: not startup

[Run]
; インストール直後は、常駐を始めて、画面も開く
Filename: "{app}\{#TrayExe}"; Parameters: "--open"; Description: "K-Study を起動する"; Flags: nowait postinstall skipifsilent

[Code]
// 更新のとき、動いている常駐側と画面を止めてから、ファイルを置き換える
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Exec('taskkill.exe', '/IM {#UiExe} /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec('taskkill.exe', '/IM {#TrayExe} /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := '';
end;

// アンインストールのときも、動いていたら止める
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ResultCode: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    Exec('taskkill.exe', '/IM {#UiExe} /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Exec('taskkill.exe', '/IM {#TrayExe} /F', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  end;
end;

; rwall installer (Inno Setup 6). Build with installer\build-setup.cmd, or:
;   ISCC.exe installer\rwall.iss
; Installs for the current user only (no admin rights) into %LOCALAPPDATA%\Programs\rwall.
;
; Pass /WHATSNEW=1 to open Settings on the What's new page after a silent install.
;
; /DPATCH builds the small update-only installer (rwall-update-<version>.exe): just the
; programs and the small files. It refuses to run where RWall isn't installed. latest.json
; lists it as `patch`; RWall 0.9.4 and newer download it instead of the full installer.
;
; Neither installer carries the piano recordings or the clock widget: both are added from
; Settings -> Get more (an older install keeps the ones it has).

#ifndef TEST
#define AppName "rwall"
#define AppVersion "0.10.0"
#define Root ".."
#define AppId "{{6C2D1B6E-6A43-4C1E-9E5A-1F0B7E2C4A11}"
; [Code] strings are not unescaped like [Setup] values, so the key name has a single brace.
#define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\{6C2D1B6E-6A43-4C1E-9E5A-1F0B7E2C4A11}_is1"
#define ExeRoot Root + "\target\release"
#define RunName "rwall"
#else
; TEST build: different AppId, name, and folder so it installs beside the real one for testing.
#define AppName "rwall-test"
#define AppVersion "0.7.0-test"
#define Root ".."
#define AppId "{{0E6F4B2A-7C1D-4F3E-9B8A-2D5C6E7F8A90}"
#define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\{0E6F4B2A-7C1D-4F3E-9B8A-2D5C6E7F8A90}_is1"
#define ExeRoot Root + "\installer\test-stubs"
#define RunName "rwall-test"
#endif

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Sothy
AppComments=Living wallpaper with weather and a piano
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
OutputDir={#Root}\installer\output
#ifdef PATCH
OutputBaseFilename={#AppName}-update-{#AppVersion}
; an update goes where RWall already is
DisableDirPage=yes
UsePreviousAppDir=yes
#else
OutputBaseFilename={#AppName}-setup-{#AppVersion}
#endif
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (living wallpaper)
UninstallDisplayIcon={app}\rwall.exe
CloseApplications=no
#ifdef SIGN
; build-setup.cmd passes /DSIGN and /Srwallsign=... (installer\sign-file.cmd) when
; RWALL_SIGN_THUMBPRINT is set: the installer and the uninstaller get signed and timestamped.
SignTool=rwallsign
SignedUninstaller=yes
#endif

[Tasks]
Name: "startup"; Description: "Start the wallpaper with Windows"; GroupDescription: "Options:"; Check: FreshInstall
Name: "desktopicon"; Description: "Add a desktop shortcut to rwall Settings"; GroupDescription: "Options:"; Flags: unchecked; Check: FreshInstall

[Files]
Source: "{#ExeRoot}\rwall.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ExeRoot}\rwall-settings.exe"; DestDir: "{app}"; Flags: ignoreversion
#ifndef TEST
#ifndef PATCH
; the default pictures don't change between versions, so the update-only installer leaves them out
Source: "{#Root}\crates\desktop\default-pictures\*"; DestDir: "{app}\default-pictures"; Flags: ignoreversion
#endif
Source: "{#Root}\crates\desktop\sheets\*"; DestDir: "{app}\sheets"; Flags: ignoreversion recursesubdirs
Source: "{#Root}\crates\desktop\README.md"; DestDir: "{app}"; Flags: ignoreversion
; The piano recordings (36 MB) and the clock widget are added from Settings -> Get more.
#else
; TEST build: minimal folders from test-stubs
Source: "{#ExeRoot}\default-pictures\*"; DestDir: "{app}\default-pictures"; Flags: ignoreversion
Source: "{#ExeRoot}\piano-samples\*"; DestDir: "{app}\piano-samples"; Flags: ignoreversion recursesubdirs
Source: "{#ExeRoot}\sheets\*"; DestDir: "{app}\sheets"; Flags: ignoreversion recursesubdirs
Source: "{#ExeRoot}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ExeRoot}\widgets\*"; DestDir: "{app}\widgets"; Flags: ignoreversion recursesubdirs
#endif
; wallpaper.toml is created by rwall on first run and kept on upgrade/uninstall (your settings)

[Icons]
Name: "{group}\rwall Settings"; Filename: "{app}\rwall.exe"; Parameters: "--settings"; Comment: "Pictures, effects, weather, piano and more"; AppUserModelID: "dev.sothy.rwall"
Name: "{group}\Start rwall"; Filename: "{app}\rwall.exe"; Comment: "Start (or restart) the living wallpaper"
Name: "{group}\Stop rwall"; Filename: "{app}\rwall.exe"; Parameters: "--quit"; Comment: "Stop the wallpaper and restore the normal one"
Name: "{userdesktop}\rwall Settings"; Filename: "{app}\rwall.exe"; Parameters: "--settings"; Tasks: desktopicon

[Registry]
; same value the Settings window's "Start with Windows" switch uses
; Written only on fresh install (via Tasks: startup and Check: FreshInstall).
; An unconditional ValueType:none entry ensures uninstall always removes it.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#RunName}"; ValueData: """{app}\rwall.exe"""; Tasks: startup
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "{#RunName}"; Flags: uninsdeletevalue
; rwall:// links (rwall://add/theme/<id>), per user. The app checks every link and always asks first.
Root: HKCU; Subkey: "Software\Classes\rwall"; ValueType: string; ValueData: "URL:RWall"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\rwall"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\rwall\DefaultIcon"; ValueType: string; ValueData: "{app}\rwall.exe,0"
Root: HKCU; Subkey: "Software\Classes\rwall\shell\open\command"; ValueType: string; ValueData: """{app}\rwall.exe"" ""%1"""

[Run]
Filename: "{app}\rwall.exe"; Description: "Start the wallpaper now"; Flags: nowait postinstall skipifsilent
Filename: "{app}\rwall.exe"; Parameters: "--settings"; Description: "Open rwall Settings (pick your pictures)"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\rwall.exe"; Parameters: "--quit"; Flags: runhidden; RunOnceId: "StopRwall"

[UninstallDelete]
Type: files; Name: "{app}\rwall.log"
Type: files; Name: "{app}\rwall-state.json"

[Code]
var
  WasRunning: Boolean;
  InstallSucceeded: Boolean;

function FreshInstall: Boolean;
begin
  // Fresh install = uninstall key doesn't exist. Upgrades skip the startup/desktop tasks.
  Result := not RegKeyExists(HKCU, '{#UninstallKey}');
end;

#ifdef PATCH
// The update-only installer has no pictures: it only runs over an installed RWall.
function InitializeSetup: Boolean;
begin
  Result := not FreshInstall;
  if not Result then
    SuppressibleMsgBox('This is the update for an installed {#AppName}. To install {#AppName}, download the full installer from https://rwall.lorsothy.app', mbError, MB_OK, IDOK);
end;
#endif

// Forward declarations
function IsRwallRunning(): Boolean; forward;
function GetCommandLineParam(const ParamName: String; var Value: String): Boolean; forward;

// Stop running copies before files are replaced, so the exe isn't locked: the wallpaper
// politely (it puts your normal wallpaper back), then anything left, like an open
// Settings window (its changes are already saved). Remember if it was running.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  WasRunning := False;
  if FileExists(ExpandConstant('{app}\rwall.exe')) then
  begin
    // Check if the wallpaper is running (by process detection)
    WasRunning := IsRwallRunning();
    // Always run --quit if the exe exists (harmless if nothing runs)
    Exec(ExpandConstant('{app}\rwall.exe'), '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(1500);
#ifndef TEST
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM rwall.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM rwall-settings.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
#else
    // TEST build: use stub exes that don't conflict with the real ones, so no taskkill by image name
#endif
    Sleep(300);
  end;
  Result := '';
end;

// Restart the wallpaper after install only if it was running before. In silent mode,
// also open Settings on the What's new page if /WHATSNEW=1 was passed.
// In interactive mode, the [Run] entries handle startup, so don't start twice.
procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
  WhatsnewFlag: String;
begin
  if CurStep = ssPostInstall then
  begin
    InstallSucceeded := True;
    // In silent mode: restart if it was running, plus optionally open What's new
    if WizardSilent then
    begin
      if WasRunning then
      begin
        Exec(ExpandConstant('{app}\rwall.exe'), '', '', SW_HIDE, ewNoWait, Code);
        Sleep(500);
      end;
      // /WHATSNEW=1 opens Settings on the What's new page
      if GetCommandLineParam('WHATSNEW', WhatsnewFlag) and (WhatsnewFlag = '1') then
      begin
        Exec(ExpandConstant('{app}\rwall.exe'), '--settings whatsnew', '', SW_HIDE, ewNoWait, Code);
      end;
    end;
    // In interactive mode, [Run] entries handle startup (they have skipifsilent)
  end;
end;

// Restart the wallpaper on failure too, if it was running before we stopped it
// and the installation did not complete successfully
procedure DeinitializeSetup();
var
  Code: Integer;
begin
  if WasRunning and not InstallSucceeded then
  begin
    Exec(ExpandConstant('{app}\rwall.exe'), '', '', SW_HIDE, ewNoWait, Code);
  end;
end;

// Helper: check if rwall.exe is running by detecting the process
function IsRwallRunning(): Boolean;
var
  Locator: Variant;
  WMIService: Variant;
  Processes: Variant;
  Process: Variant;
  ExePath: String;
  AppPath: String;
  ProcessCount: Integer;
  I: Integer;
begin
  Result := False;
#ifndef TEST
  try
    AppPath := ExpandConstant('{app}\rwall.exe');
    // Use WMI to find rwall.exe processes running from {app}
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    WMIService := Locator.ConnectServer('.', 'root\CIMV2');
    Processes := WMIService.ExecQuery('SELECT ExecutablePath FROM Win32_Process WHERE Name="rwall.exe"');
    ProcessCount := Processes.Count;
    
    if ProcessCount > 0 then
    begin
      // Iterate using Item() method (1-based indexing in WMI collections)
      for I := 0 to ProcessCount - 1 do
      begin
        Process := Processes.ItemIndex(I);
        if not VarIsNull(Process.ExecutablePath) then
        begin
          ExePath := Process.ExecutablePath;
          // Case-insensitive comparison
          if Lowercase(ExePath) = Lowercase(AppPath) then
          begin
            Result := True;
            Exit;
          end;
        end;
      end;
    end;
  except
    // If WMI fails, assume not running (safe default for the installer)
    Result := False;
  end;
#else
  // TEST build: use a different detection method if needed, or always assume not running
  Result := False;
#endif
end;

function GetCommandLineParam(const ParamName: String; var Value: String): Boolean;
var
  I: Integer;
  S: String;
begin
  Result := False;
  for I := 1 to ParamCount do
  begin
    S := ParamStr(I);
    if Pos('/' + ParamName + '=', S) = 1 then
    begin
      Value := Copy(S, Length(ParamName) + 3, Length(S));
      Result := True;
      Exit;
    end;
  end;
end;

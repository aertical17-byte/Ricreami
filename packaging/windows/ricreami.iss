; Inno Setup script for the Ricreami Windows installer.
;
; This file is the source of the installer, not the installer: ISCC.exe compiles
; it into Ricreami-<version>-windows-x86_64-setup.exe, a single self-contained
; setup program. The release workflow (and packaging/build-all.sh) run that
; compiler; the .iss itself is never shipped.
;
; Upgrade behaviour: AppId is a fixed GUID and must never change. Inno Setup uses
; it to recognise an existing installation, so a newer setup upgrades the same
; copy in the same folder, keeping the uninstall entry, the Start Menu shortcut
; and the chosen desktop shortcut, instead of installing a second Ricreami.
;
; Built with RICREAMI_VERSION set, e.g. 0.1.0. It must be a numeric dotted
; version: it is embedded as the Windows file version, which requires four
; numeric parts (0.1.0 becomes 0.1.0.0).

#define MyAppName "Ricreami"
#define MyAppVersion GetEnv("RICREAMI_VERSION")
#define MyAppPublisher "Ricreami contributors"
#define MyAppURL "https://github.com/aertical17-byte/Ricreami"
#define MyAppExeName "ricreami.exe"
#define MyAppId "{{6F1C2B54-2E4A-4A9B-9C2D-3C1F5A7D8E10}"

[Setup]
; Identity. Changing MyAppId would create a separate installation.
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
AppCopyright=MIT licensed. {#MyAppURL}

; Shown in the .exe properties dialog, which is the first thing someone checks
; before running an unknown installer.
VersionInfoVersion={#MyAppVersion}.0
VersionInfoProductVersion={#MyAppVersion}
VersionInfoProductName={#MyAppName}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} {#MyAppVersion} setup
VersionInfoCopyright=MIT licensed

; Same install location for the first install and every upgrade. Per-user by
; default ({autopf} resolves to %LocalAppData%\Programs), so no admin prompt.
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
UsePreviousAppDir=yes
UsePreviousTasks=yes
UsePreviousSetupType=yes
DisableDirPage=auto

; Close a running editor before replacing the executable, so an upgrade cannot
; fail with "file in use". The app is not restarted automatically.
CloseApplications=yes
RestartApplications=no

LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename=Ricreami-{#MyAppVersion}-windows-x86_64-setup
UninstallDisplayName={#MyAppName} {#MyAppVersion}
UninstallDisplayIcon={app}\{#MyAppExeName}

; The icon is generated from assets/logo.svg by the release workflow. Building
; from a clean checkout without it still works, with the stock Inno Setup icon.
#if FileExists(AddBackslash(SourcePath) + "..\..\icons\ricreami.ico")
SetupIconFile=..\..\icons\ricreami.ico
#endif

Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
SetupLogging=yes
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
MinVersion=10.0

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\ricreami.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\release\ricreami-mcp.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent

; Inno Setup script for the Ricreami Windows installer.
;
; Built by .github/workflows/release.yml with RICREAMI_VERSION set.
; Expects target\release\ricreami.exe, target\release\ricreami-mcp.exe
; and icons\ricreami.ico to exist.

#define MyAppName "Ricreami"
#define MyAppVersion GetEnv("RICREAMI_VERSION")
#define MyAppPublisher "Ricreami contributors"
#define MyAppURL "https://github.com/aertical17-byte/Ricreami"
#define MyAppExeName "ricreami.exe"

[Setup]
AppId={{6F1C2B54-2E4A-4A9B-9C2D-3C1F5A7D8E10}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename=Ricreami-{#MyAppVersion}-windows-x86_64-setup

; The icon is generated from assets/logo.svg by the release workflow. Building
; from a clean checkout without it still works, with the stock Inno Setup icon.
#if FileExists(AddBackslash(SourcePath) + "..\..\icons\ricreami.ico")
SetupIconFile=..\..\icons\ricreami.ico
#endif

UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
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

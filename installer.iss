#define AppName "yViewer"
#define AppVersion "0.2.0"
#define AppPublisher "yazi-dev"

[Setup]
AppId={{E542B246-F406-4502-AF1D-A5C038596E21}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={localappdata}\Programs\yViewer
DefaultGroupName=yViewer
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=yViewer-Setup-windows-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=assets\yviewer.ico
UninstallDisplayIcon={app}\yViewer.exe
CloseApplications=yes
RestartApplications=no
LicenseFile=LICENSE
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checkedonce

[Files]
Source: "dist\yViewer.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.tr.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\yViewer"; Filename: "{app}\yViewer.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\yViewer"; Filename: "{app}\yViewer.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "yViewer"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\yViewer.exe"; Description: "{cm:LaunchProgram,yViewer}"; Flags: nowait postinstall skipifsilent

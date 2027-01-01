[Setup]
AppName=Titubo
AppVersion={#Version}
DefaultDirName={autopf}\Titubo
; A per-user install keeps the folder writable, and the app saves next to itself.
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\icon\icon.ico
UninstallDisplayIcon={app}\titubo.exe
LicenseFile=..\LICENSE
OutputDir=..
OutputBaseFilename=titubo-setup

[Files]
Source: "..\target\release\titubo.exe"; DestDir: "{app}"
Source: "..\README.md"; DestDir: "{app}"
Source: "..\LICENSE"; DestDir: "{app}"

[Icons]
Name: "{autoprograms}\Titubo"; Filename: "{app}\titubo.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\titubo.exe"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

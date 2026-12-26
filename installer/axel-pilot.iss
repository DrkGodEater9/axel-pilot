; One-file installer. CI builds it from dist/: iscc /DVersion=1.2.3 installer\axel-pilot.iss
#ifndef Version
  #define Version "0.0.0"
#endif

[Setup]
AppId={{6F1C2B7A-9D4E-4C3B-A1F5-2E8D7B9C0A14}
AppName=AxelPilot
AppVersion={#Version}
; Installs for this person only, so Windows never asks for an administrator.
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\AxelPilot
; Nothing to choose: one button and done.
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
CloseApplications=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\out
OutputBaseFilename=AxelPilot-Instalar
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Files]
Source: "..\dist\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion
Source: "THIRD-PARTY.txt"; DestDir: "{app}"

[Icons]
Name: "{userdesktop}\AxelPilot"; Filename: "{app}\axel-pilot.exe"; WorkingDir: "{app}"
Name: "{userprograms}\AxelPilot"; Filename: "{app}\axel-pilot.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\axel-pilot.exe"; Description: "Abrir AxelPilot"; Flags: nowait postinstall skipifsilent

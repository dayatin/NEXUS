; NEXUS Windows Setup Installer (Inno Setup 6)
; Builds a user-level installer (no admin required) wrapping the self-contained Release bundle.
#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\build\windows\x64\runner\Release"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\..\out\payload"
#endif
#ifndef OutputBaseFilename
  #define OutputBaseFilename "nexus-windows-x64-setup"
#endif

[Setup]
AppId={{8D6E7B9C-4E1B-4C7A-9E6D-0A7F6E5D4C3B}
AppName=NEXUS
AppVersion={#MyAppVersion}
AppPublisher=NEXUS (dev.nexus)
AppPublisherURL=https://github.com/dayatin/NEXUS
DefaultDirName={autopf}\NEXUS
DefaultGroupName=NEXUS
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\..\..\LICENSE
UninstallDisplayIcon={app}\nexus_app.exe
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\NEXUS"; Filename: "{app}\nexus_app.exe"
Name: "{autodesktop}\NEXUS"; Filename: "{app}\nexus_app.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional icons:"; Flags: unchecked

[Run]
Filename: "{app}\nexus_app.exe"; Description: "Launch NEXUS"; Flags: nowait postinstall skipifsilent

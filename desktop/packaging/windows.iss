; The Windows installer, for Inno Setup 6. It installs for one person, without administrator rights.
; Built by windows.ps1. The app needs the WebView2 runtime, which Windows 11 has.
[Setup]
AppId={{8F0C3B52-6D0B-4C57-9E0A-2B8E5D1C7A46}
AppName=DocGit
AppVersion=0.1.0
AppPublisher=DocGit
DefaultDirName={localappdata}\Programs\DocGit
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=docgit.ico
UninstallDisplayIcon={app}\docgit.ico
ChangesAssociations=yes
OutputDir=..\..\target\windows
OutputBaseFilename=DocGit-setup-x64
SourceDir=.

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Files]
Source: "..\..\target\windows\DocGit\*"; DestDir: "{app}"; Flags: recursesubdirs

[Icons]
Name: "{autoprograms}\DocGit"; Filename: "{app}\docgit.exe"; IconFilename: "{app}\docgit.ico"

[Registry]
Root: HKCU; Subkey: "Software\Classes\.docgit"; ValueType: string; ValueData: "DocGit.Project"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\DocGit.Project"; ValueType: string; ValueData: "DocGit"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\DocGit.Project\DefaultIcon"; ValueType: string; ValueData: "{app}\docgit.ico"
Root: HKCU; Subkey: "Software\Classes\DocGit.Project\shell\open\command"; ValueType: string; ValueData: """{app}\docgit.exe"" ""%1"""

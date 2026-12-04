#ifndef AppVersion
#error AppVersion is required
#endif
#ifndef PayloadRoot
#error PayloadRoot is required
#endif
#ifndef PayloadList
#error PayloadList is required
#endif
[Setup]
AppId={{C4E1A038-0C4C-42BE-8963-0AD16E61F13D}
AppName=Gandalfabet
AppVersion={#AppVersion}
AppPublisher=Gandalfabet
DefaultDirName={localappdata}\Programs\Gandalfabet
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.10240
DefaultGroupName=Gandalfabet
OutputDir=..\dist
OutputBaseFilename=Gandalfabet-{#AppVersion}-Setup
SetupIconFile=..\assets\gandalfabet.ico
UninstallDisplayIcon={app}\Gandalfabet.exe
UninstallDisplayName=Gandalfabet
WizardStyle=modern
LicenseFile={#PayloadRoot}\INSTALLATION-LICENCES.txt
DisableProgramGroupPage=yes
Compression=lzma2/normal
SolidCompression=yes
CloseApplications=no
RestartApplications=no
SetupLogging=yes
VersionInfoVersion={#AppVersion}
VersionInfoDescription=Installation Gandalfabet — La magie des mots
CreateUninstallRegKey=not IsSmokeTest
[Languages]
Name: french; MessagesFile: compiler:Languages\French.isl
[Tasks]
Name: desktopicon; Description: Créer un raccourci sur le Bureau; Flags: unchecked; Check: not IsSmokeTest
[Files]
#include PayloadList
[Icons]
Name: {userprograms}\Gandalfabet; Filename: {app}\Gandalfabet.exe; WorkingDir: {app}; Check: not IsSmokeTest
Name: {userdesktop}\Gandalfabet; Filename: {app}\Gandalfabet.exe; WorkingDir: {app}; Tasks: desktopicon; Check: not IsSmokeTest
[Run]
Filename: {app}\Gandalfabet.exe; Description: Ouvrir Gandalfabet; Flags: nowait postinstall skipifsilent
[Code]
function IsSmokeTest: Boolean;
begin
  Result := ExpandConstant('{param:TESTINSTALL|0}') = '1';
end;

; SPDX-License-Identifier: MIT
[Setup]
AppId=click.playhelium.client
AppName=Helium Client
AppVersion={#HeliumVersion}
AppPublisher=Helium Client contributors
AppPublisherURL=https://github.com/GxpixamoDev/HeliumClient
DefaultDirName={localappdata}\Programs\Helium Client
DefaultGroupName=Helium Client
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile={#Payload}\helium\brand\helium.ico
UninstallDisplayIcon={app}\HeliumClient.exe
OutputBaseFilename=HeliumClient-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "{#Payload}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Helium Client"; Filename: "{app}\HeliumClient.exe"; WorkingDir: "{app}"

[Run]
Filename: "{app}\HeliumClient.exe"; Description: "Open Helium Client"; Flags: nowait postinstall skipifsilent

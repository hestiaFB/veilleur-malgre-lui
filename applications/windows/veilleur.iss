; L'installateur Windows (Inno Setup 6). Pour vous seul, sans mot de passe d'administrateur.
; iscc /DVersion=1.5.0 veilleur.iss, avec veilleur.exe et LICENCES-TIERS.md dans le dossier « contenu » à côté.
#ifndef Version
  #define Version "0.0.0"
#endif
[Setup]
AppId={{6E0B6C0C-6A0D-4B1D-9B0E-2F1F5B7C1A35}
AppName=Veilleur malgré lui
AppVersion={#Version}
AppPublisher=hestiaFB
AppPublisherURL=https://github.com/hestiaFB/veilleur-malgre-lui
DefaultDirName={localappdata}\Programs\Veilleur
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=sortie
OutputBaseFilename=Veilleur-windows-installateur
SetupIconFile=..\..\jeu\assets\veilleur.ico
UninstallDisplayIcon={app}\Veilleur.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
[Tasks]
Name: "veille"; Description: "Le choisir comme écran de veille de Windows"
Name: "bureau"; Description: "Ajouter une icône sur le bureau"; Flags: unchecked
[Files]
Source: "contenu\veilleur.exe"; DestDir: "{app}"; DestName: "Veilleur.exe"; Flags: ignoreversion
; Un écran de veille Windows est le même programme, avec un autre nom.
Source: "contenu\veilleur.exe"; DestDir: "{app}"; DestName: "Veilleur.scr"; Flags: ignoreversion
Source: "contenu\LICENCES-TIERS.md"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\Veilleur malgré lui"; Filename: "{app}\Veilleur.exe"
Name: "{userdesktop}\Veilleur malgré lui"; Filename: "{app}\Veilleur.exe"; Tasks: bureau
[Registry]
Root: HKCU; Subkey: "Control Panel\Desktop"; ValueType: string; ValueName: "SCRNSAVE.EXE"; ValueData: "{code:Court}"; Tasks: veille
Root: HKCU; Subkey: "Control Panel\Desktop"; ValueType: string; ValueName: "ScreenSaveActive"; ValueData: "1"; Tasks: veille
[Run]
Filename: "{app}\Veilleur.exe"; Description: "Ouvrir le Veilleur et choisir ma ville"; Flags: nowait postinstall skipifsilent
[Code]
// Windows ne sait pas lancer un écran de veille dont le chemin contient un espace : on lui donne le nom court.
function Court(P: String): String;
begin
  Result := GetShortName(ExpandConstant('{app}\Veilleur.scr'));
end;
// En partant, on ne retire l'écran de veille que si c'est encore le nôtre.
procedure CurUninstallStepChanged(Etape: TUninstallStep);
var Actuel: String;
begin
  if (Etape = usUninstall) and RegQueryStringValue(HKCU, 'Control Panel\Desktop', 'SCRNSAVE.EXE', Actuel) then
    if (CompareText(Actuel, ExpandConstant('{app}\Veilleur.scr')) = 0) or (CompareText(Actuel, GetShortName(ExpandConstant('{app}\Veilleur.scr'))) = 0) then
      RegDeleteValue(HKCU, 'Control Panel\Desktop', 'SCRNSAVE.EXE');
end;

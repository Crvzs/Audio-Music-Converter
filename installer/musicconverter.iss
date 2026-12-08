; Inno Setup script for MusicConverter.
;
; Build it through scripts/build-release.ps1, which stages the executable and
; the bundled FFmpeg first and passes the version and paths in:
;
;   ISCC.exe /DMyAppVersion=0.1.0 /DStageDir=... /DOutputDir=... musicconverter.iss
;
; Per-user install: no administrator rights, nothing written outside
; %LOCALAPPDATA%\Programs and the user's own AppData.

#define MyAppName "MusicConverter"

#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif

#ifndef StageDir
  #define StageDir "..\dist\stage"
#endif

#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

#ifndef MyAppId
  ; Stable across releases so upgrades replace the previous install.
  #define MyAppId "{{8F1C2D34-5A6B-4C7D-9E10-2B3A4C5D6E7F}"
#endif

[Setup]
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany=Crvzs
VersionInfoDescription=MusicConverter setup
VersionInfoProductName=MusicConverter
VersionInfoProductVersion={#MyAppVersion}

AppPublisher=Crvzs
AppPublisherURL=https://github.com/Crvzs/Audio-Music-Converter
AppSupportURL=https://github.com/Crvzs/Audio-Music-Converter/issues
AppUpdatesURL=https://github.com/Crvzs/Audio-Music-Converter/releases

DefaultDirName={localappdata}\Programs\MusicConverter
DefaultGroupName=MusicConverter
DisableProgramGroupPage=yes
DisableWelcomePage=no
LicenseFile=INSTALL-LICENSE.txt
OutputDir={#OutputDir}
OutputBaseFilename=musicconverter-{#MyAppVersion}-setup
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\musicconverter.exe

Compression=lzma2/max
SolidCompression=yes
LZMAUseSeparateProcess=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#StageDir}\musicconverter.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\ffmpeg.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\MusicConverter"; Filename: "{app}\musicconverter.exe"
Name: "{group}\Uninstall MusicConverter"; Filename: "{uninstallexe}"
Name: "{autodesktop}\MusicConverter"; Filename: "{app}\musicconverter.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\musicconverter.exe"; Description: "{cm:LaunchProgram,MusicConverter}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; The installer put these there; the app never writes here.
Type: filesandordirs; Name: "{app}\licenses"

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    // Silent uninstalls keep the user's settings: there is nobody to ask, and
    // deleting them by default would be a destructive surprise.
    if not UninstallSilent then
      if MsgBox('Do you also want to delete your saved settings? (output folder, naming template, encoder defaults)', mbConfirmation, MB_YESNO) = IDYES then
        DelTree(ExpandConstant('{userappdata}\musicconverter'), True, True, True);
  end;
end;
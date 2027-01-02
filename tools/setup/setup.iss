; The installer. tools/release.ps1 makes it with Inno Setup 7 (jrsoftware.org):  ISCC /DVersion=1.2.3 /DFrom=FOLDER /O=OUT setup.iss
; For one user, without an administrator: the program keeps everything next to itself, and updates itself there.
; What the program reckons with: the AppId (app/src/update.rs, `listed`) and that --quit ends it (app/src/main.rs).
#ifndef Version
  #error tools/release.ps1 knows the version
#endif
#define Name "PawsomePointer"
#define Exe "pawsomepointer.exe"

[Setup]
AppId={#Name}
AppName={#Name}
AppVersion={#Version}
AppPublisher={#Name}
AppPublisherURL=https://github.com/PaulVio/PawsomePointer
UninstallDisplayName={#Name}
UninstallDisplayIcon={app}\{#Exe}
VersionInfoVersion={#Version}
OutputBaseFilename={#Name}-Setup-{#Version}
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#Name}
DirExistsWarning=no
DisableDirPage=no
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dynamic
WizardImageFile=side.png
WizardSmallImageFile=small.png
SetupIconFile=..\..\app\icon.ico
ShowLanguageDialog=no
SetupMutex={#Name}Setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "th"; MessagesFile: "compiler:Languages\Thai.isl"

[Messages]
en.SelectDirDesc=Where should [name] go?
en.SelectDirLabel3=The program, your characters and your settings are kept in this folder.
en.SelectDirBrowseLabel=Just press Install, or choose another folder.
en.FinishedHeadingLabel=[name] is installed
en.FinishedLabel=You find [name] in the Start menu. Click its icon next to the clock for the settings.
en.FinishedLabelNoIcons=You find [name] in the Start menu.
en.ConfirmUninstall=Uninstall %1?
th.SelectDirDesc=ติดตั้ง [name] ไว้ที่ไหน
th.SelectDirLabel3=โปรแกรม ตัวละคร และการตั้งค่าจะอยู่ในโฟลเดอร์นี้
th.SelectDirBrowseLabel=กดติดตั้งได้เลย หรือเลือกโฟลเดอร์อื่น
th.FinishedHeadingLabel=ติดตั้งเสร็จแล้ว
th.FinishedLabel=เปิด [name] ได้จากเมนู Start คลิกไอคอนข้างนาฬิกาเพื่อตั้งค่า
th.FinishedLabelNoIcons=เปิด [name] ได้จากเมนู Start
th.ConfirmUninstall=ถอนการติดตั้ง %1 ไหม
th.UninstalledAll=ถอนการติดตั้ง %1 แล้ว

[CustomMessages]
en.Newer=A newer version is installed already. It stays.
th.Newer=มีรุ่นใหม่กว่าติดตั้งอยู่แล้ว จึงใช้รุ่นนั้นต่อ
en.Busy=PawsomePointer is waiting for an answer in a message or a menu. Answer it, then try again.
th.Busy=PawsomePointer ยังรอคำตอบในกล่องข้อความหรือเมนูอยู่ ตอบก่อนแล้วลองใหม่
en.Other=Another copy of PawsomePointer is running. Quit it from its icon next to the clock, then try again.
th.Other=มี PawsomePointer อีกชุดเปิดอยู่ ปิดจากไอคอนข้างนาฬิกาก่อนแล้วลองใหม่
en.Keep=Keep your characters and settings?
th.Keep=เก็บตัวละครและการตั้งค่าไว้ไหม
en.KeepWhy=They will be there again when you install PawsomePointer another time.
th.KeepWhy=ถ้าติดตั้งใหม่ทีหลัง จะได้ตัวเดิมกลับมา
en.KeepYes=&Keep
th.KeepYes=&เก็บไว้
en.KeepNo=&Delete
th.KeepNo=&ลบทิ้ง

[Files]
Source: "{#From}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Name}"; Filename: "{app}\{#Exe}"

[Run]
Filename: "{app}\{#Exe}"; Description: "{cm:LaunchProgram,{#Name}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; What an update leaves if the power fails.
Type: filesandordirs; Name: "{app}\.update"
Type: files; Name: "{app}\{#Exe}.*"
Type: files; Name: "{app}\paw-studio.exe.*"

[Code]
const
  Run = 'Software\Microsoft\Windows\CurrentVersion\Run';
  Approved = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';

{ Ends the copy in the folder, with its window. Returns whether it is gone. }
function Quit: Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{app}\{#Exe}'), '--quit', '', SW_SHOWNORMAL, ewWaitUntilTerminated, Code) and (Code = 0);
end;

{ The first versions tell no number, and do not know --quit. }
function Installed(var Number: Int64): Boolean;
begin
  Result := GetPackedVersion(ExpandConstant('{app}\{#Exe}'), Number);
end;

{ There is no page between this one and the work. }
procedure CurPageChanged(Page: Integer);
begin
  if Page = wpSelectDir then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Old, New: Int64;
begin
  if Installed(Old) then
    if StrToVersion('{#Version}', New) and (ComparePackedVersion(Old, New) > 0) then
      Result := CustomMessage('Newer')
    else if not Quit then
      Result := CustomMessage('Busy');
  if (Result = '') and CheckForMutexes('{#Name}') then
    Result := CustomMessage('Other');
end;

function HasOwn: Boolean;
var
  Found: TFindRec;
begin
  Result := FileExists(ExpandConstant('{app}\config.toml'));
  if FindFirst(ExpandConstant('{app}\characters\*.toml'), Found) then begin
    Result := True;
    FindClose(Found);
  end;
end;

var
  Forget: Boolean;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Command: String;
  Number: Int64;
begin
  case Step of
    usAppMutexCheck:
      if Installed(Number) then
        while not Quit do
          if SuppressibleMsgBox(CustomMessage('Busy'), mbError, MB_RETRYCANCEL, IDCANCEL) <> IDRETRY then
            Abort;
    usUninstall:
      begin
        { Unasked nothing is lost. }
        if HasOwn and not UninstallSilent then
          Forget := TaskDialogMsgBox(CustomMessage('Keep'), CustomMessage('KeepWhy'), mbConfirmation, MB_YESNO, [CustomMessage('KeepYes'), CustomMessage('KeepNo')], 0) = IDNO;
        { Another copy may be the one that starts with Windows. }
        if RegQueryStringValue(HKCU, Run, '{#Name}', Command) and (CompareText(Command, '"' + ExpandConstant('{app}\{#Exe}') + '"') = 0) then begin
          RegDeleteValue(HKCU, Run, '{#Name}');
          RegDeleteValue(HKCU, Approved, '{#Name}');
        end;
      end;
    usPostUninstall:
      if Forget then begin
        DeleteFile(ExpandConstant('{app}\config.toml'));
        DelTree(ExpandConstant('{app}\characters\*.toml'), False, True, False);
        RemoveDir(ExpandConstant('{app}\characters'));
        RemoveDir(ExpandConstant('{app}'));
      end;
  end;
end;

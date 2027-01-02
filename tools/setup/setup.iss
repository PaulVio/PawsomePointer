; The installer. tools/release.ps1 makes it with Inno Setup 7 (jrsoftware.org):  ISCC /DVersion=1.2.3 /DFrom=FOLDER /O=OUT setup.iss
; For one user, without an administrator: the program keeps everything next to itself, and updates itself there.
; What the program reckons with: the AppId and UpdateFiles (app/src/update.rs, `noted`) and that --quit ends it (app/src/main.rs).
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
; An upgrade goes where the last one is: the characters are there.
DisableDirPage=auto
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
; The program that is started at the end would inherit it, and not see characters behind a junction.
RedirectionGuard=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "th"; MessagesFile: "compiler:Languages\Thai.isl"

[Messages]
en.SelectDirDesc=Where should [name] go?
en.SelectDirLabel3=The program, your characters and your settings are kept in this folder.
en.SelectDirBrowseLabel=Just press Install, or choose another folder.
; This page is there only when it goes over an earlier one.
en.ReadyLabel1=[name] goes over the one you have.
en.ReadyLabel2a=Your characters and settings stay.
en.ReadyLabel2b=Your characters and settings stay.
th.ReadyLabel1=ติดตั้ง [name] ทับของเดิม
th.ReadyLabel2a=ตัวละครและการตั้งค่าของคุณยังอยู่ครบ
th.ReadyLabel2b=ตัวละครและการตั้งค่าของคุณยังอยู่ครบ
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
en.Strange=There are other files in this folder. Choose another one.
th.Strange=โฟลเดอร์นี้มีไฟล์อื่นอยู่ เลือกโฟลเดอร์อื่น
en.Elsewhere=PawsomePointer is installed in another folder already:%n%1%n%nInstall it there, or uninstall it first.
th.Elsewhere=มี PawsomePointer ติดตั้งอยู่ในโฟลเดอร์อื่นแล้ว%n%1%n%nติดตั้งทับที่นั่น หรือถอนของเดิมก่อน
en.Keep=Keep your characters and settings?
th.Keep=เก็บตัวละครและการตั้งค่าไว้ไหม
en.KeepWhy=They will be there again when you install PawsomePointer in the same folder:%n%1
th.KeepWhy=ถ้าติดตั้งใหม่ในโฟลเดอร์เดิม จะได้ตัวเดิมกลับมา%n%1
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

[Code]
const
  Run = 'Software\Microsoft\Windows\CurrentVersion\Run';
  Approved = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  Entry = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#Name}_is1';

{ The guard of the arrow ends a moment after the pet, and holds on to the program until then. }
procedure WaitUntilFree(Name: String);
var
  I: Integer;
  Free: Boolean;
begin
  for I := 1 to 50 do begin
    Free := not FileExists(Name);
    if not Free then
      try
        TFileStream.Create(Name, fmOpenReadWrite or fmShareDenyNone).Free;
        Free := True;
      except
      end;
    if Free then
      Exit;
    Sleep(100);
  end;
end;

{ Ends the copy in the folder, with its window. False if it has to answer something first. One that does not even start is not in the way:
  it may be just what somebody wants to repair or to be rid of. }
function Quit: Boolean;
var
  Code: Integer;
begin
  Result := not (Exec(ExpandConstant('{app}\{#Exe}'), '--quit', '', SW_SHOWNORMAL, ewWaitUntilTerminated, Code) and (Code = 1));
  if Result then
    WaitUntilFree(ExpandConstant('{app}\{#Exe}'));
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

{ Files of others would be replaced, and deleted one day. What was kept when it was removed is not strange. }
function IsStrange(Folder: String): Boolean;
var
  Found: TFindRec;
begin
  Result := False;
  if not FileExists(Folder + '\{#Exe}') and FindFirst(Folder + '\*', Found) then
    try
      repeat
        if (Found.Name <> '.') and (Found.Name <> '..') and (CompareText(Found.Name, 'config.toml') <> 0) and (CompareText(Found.Name, 'config.new') <> 0) and (CompareText(Found.Name, 'characters') <> 0) then
          Result := True;
      until Result or not FindNext(Found);
    finally
      FindClose(Found);
    end;
end;

function NextButtonClick(Page: Integer): Boolean;
begin
  Result := (Page <> wpSelectDir) or not IsStrange(WizardDirValue);
  if not Result then
    SuppressibleMsgBox(CustomMessage('Strange'), mbError, MB_OK, IDOK);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Old, New: Int64;
  There: String;
begin
  { Only with /DIR= does it come to these two without the page. }
  if IsStrange(ExpandConstant('{app}')) then
    Result := CustomMessage('Strange')
  else if RegQueryStringValue(HKCU, Entry, 'InstallLocation', There) and FileExists(AddBackslash(There) + '{#Exe}') and (CompareText(RemoveBackslash(There), ExpandConstant('{app}')) <> 0) then
    Result := FmtMessage(CustomMessage('Elsewhere'), [There])
  else if Installed(Old) then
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

{ A name, and no way out of the folder. The program allows no others either. }
function IsPlain(Name: String): Boolean;
var
  I: Integer;
begin
  Result := (Name <> '') and (Name[1] <> '.') and (CompareText(ExtractFileExt(Name), '.toml') <> 0);
  for I := 1 to Length(Name) do
    if Pos(Lowercase(Name[I]), 'abcdefghijklmnopqrstuvwxyz0123456789._-') = 0 then
      Result := False;
end;

var
  Forget: Boolean;
  Brought: String;

{ What came with updates, and not with an installer. }
procedure DeleteBrought;
var
  Name: String;
  At: Integer;
begin
  while Brought <> '' do begin
    At := Pos('|', Brought + '|');
    Name := Copy(Brought, 1, At - 1);
    Delete(Brought, 1, At);
    if IsPlain(Name) then begin
      DeleteFile(ExpandConstant('{app}\') + Name);
      DeleteFile(ExpandConstant('{app}\') + Name + '.old');
      DeleteFile(ExpandConstant('{app}\') + Name + '.new');
    end;
  end;
  RemoveDir(ExpandConstant('{app}'));
end;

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
          Forget := TaskDialogMsgBox(CustomMessage('Keep'), FmtMessage(CustomMessage('KeepWhy'), [ExpandConstant('{app}')]), mbConfirmation, MB_YESNO, [CustomMessage('KeepYes'), CustomMessage('KeepNo')], 0) = IDNO;
        { The entry has gone when the files have. }
        RegQueryStringValue(HKCU, Entry, 'UpdateFiles', Brought);
        { Another copy may be the one that starts with Windows. }
        if RegQueryStringValue(HKCU, Run, '{#Name}', Command) and (CompareText(Command, '"' + ExpandConstant('{app}\{#Exe}') + '"') = 0) then begin
          RegDeleteValue(HKCU, Run, '{#Name}');
          RegDeleteValue(HKCU, Approved, '{#Name}');
        end;
      end;
    usPostUninstall:
      begin
        if Forget then begin
          DeleteFile(ExpandConstant('{app}\config.toml'));
          DeleteFile(ExpandConstant('{app}\config.new'));
          DelTree(ExpandConstant('{app}\characters\*.toml'), False, True, False);
          DelTree(ExpandConstant('{app}\characters\*.new'), False, True, False);
          RemoveDir(ExpandConstant('{app}\characters'));
        end;
        DeleteBrought;
      end;
  end;
end;

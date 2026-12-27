; LEGACY alternative installer, NOT compatible with the BilTube Aurora auto-update channel. Use BUILD_BILTUBE.cmd / NSIS for official releases.
; Stream Tube installer (Inno Setup 6)
; Build:  ISCC.exe /DAppVersion=1.2.9 installer\streamtube.iss
; Needs a release build in target\release and libmpv-2.dll in third_party\mpv.

#ifndef AppVersion
  #define AppVersion "1.2.9"
#endif
#define AppName "BilTube Aurora Preview"
#define AppExe "streamtube.exe"
#define Root ".."

[Setup]
AppId={{AB103B28-D843-4436-A124-03EE587F520A}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=BilTube (based on Stream Tube by Avaneesh Inamdar)
AppPublisherURL=https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop
AppSupportURL=https://github.com/Avaneesh-Inamdar/Stream-Tube-Desktop/issues
; per-user install: no admin prompt, and the in-app updater can replace files
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
OutputDir={#Root}\dist
OutputBaseFilename=BilTube_Aurora-{#AppVersion}-setup
SetupIconFile={#Root}\assets\streamtube.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Uninstallable=not IsPortableUpdate
CreateUninstallRegKey=not IsPortableUpdate
LicenseFile={#Root}\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Root}\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\third_party\mpv\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
; Khronos Vulkan loader, used only when Windows has no vulkan-1.dll (see src/player/mpv.rs)
Source: "{#Root}\third_party\vulkan\vulkan-1.dll"; DestDir: "{app}\vulkan"; Flags: ignoreversion
Source: "{#Root}\third_party\vulkan\LICENSE.txt"; DestDir: "{app}\vulkan"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Root}\README.md"; DestDir: "{app}"; Flags: ignoreversion; Check: IsPortableUpdate

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; Check: not IsPortableUpdate
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"; Check: not IsPortableUpdate
Name: "{userdesktop}\BilTube"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon; Check: not IsPortableUpdate

[InstallDelete]
Type: files; Name: "{userdesktop}\BilTube Aurora Preview.lnk"; Tasks: desktopicon; Check: not IsPortableUpdate

[Registry]
; biltube:// links open the app

[Run]
; also runs after a silent in-app update, so the app comes back by itself
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall runascurrentuser

; Uninstall removes files owned by the installer; leave user data intact.

[Code]
var
  UsagePage: TInputOptionWizardPage;

function IsPortableUpdate: Boolean;
begin
  Result := ExpandConstant('{param:PORTABLEUPDATE|0}') = '1';
end;

function UsageConsentFile: String;
begin
  Result := ExpandConstant('{userappdata}\BilTube Ember Preview\usage-consent.txt');
end;

procedure InitializeWizard;
var
  PreviousChoice: AnsiString;
begin
  UsagePage := CreateInputOptionPage(wpSelectDir,
    'Thống kê sử dụng', 'Tùy chọn, không ảnh hưởng việc dùng BilTube',
    'Chỉ gửi mã cài đặt ngẫu nhiên, phiên bản, lượt mở và tín hiệu hoạt động. Không gửi tài khoản, tên máy hay lịch sử xem. Không lưu IP trong cơ sở dữ liệu thống kê. Có thể tắt ở Cài đặt > Quyền riêng tư; số liệu đã gửi vẫn được lưu.',
    False, False);
  UsagePage.Add('Đồng ý gửi thống kê sử dụng ẩn danh');
  UsagePage.Values[0] := False;
  if LoadStringFromFile(UsageConsentFile, PreviousChoice) then
    UsagePage.Values[0] := PreviousChoice = 'yes';
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = UsagePage.ID) and (IsPortableUpdate or WizardSilent);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Choice: AnsiString;
begin
  if (CurStep = ssPostInstall) and not IsPortableUpdate and not WizardSilent then
  begin
    Choice := 'no';
    if UsagePage.Values[0] then Choice := 'yes';
    if not ForceDirectories(ExtractFileDir(UsageConsentFile)) then
      MsgBox('Không tạo được thư mục lưu lựa chọn thống kê.', mbError, MB_OK)
    else if not SaveStringToFile(UsageConsentFile, Choice, False) then
      MsgBox('Không lưu được lựa chọn thống kê. Kiểm tra trong Cài đặt > Quyền riêng tư.', mbError, MB_OK);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  AppDir: String;
begin
  Result := '';
  if not IsPortableUpdate then
    Exit;

  AppDir := AddBackslash(ExpandConstant('{app}'));
  if (ExpandConstant('{param:DIR|}') = '') or
     not FileExists(AppDir + '{#AppExe}') or
     not FileExists(AppDir + 'libmpv-2.dll') or
     (not FileExists(AppDir + 'streamtube.portable') and not FileExists(AppDir + 'README.md')) then
    Result := 'Select the folder containing BilTube Aurora Preview.';
end;
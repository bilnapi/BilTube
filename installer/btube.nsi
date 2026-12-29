Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
Var UpdateMode
Var UpdatePid
Var UsageChoice
Var UsageCheckbox
Var ProfileDir
Name "BTube"
OutFile "${OUTPUT_EXE}"
InstallDir "$LOCALAPPDATA\Programs\BTube"
InstallDirRegKey HKCU "Software\BilTubeAuroraPreview" "InstallDir"
RequestExecutionLevel user
SetCompressor zlib
VIProductVersion "1.2.20.0"
VIAddVersionKey "ProductName" "BTube"
VIAddVersionKey "FileDescription" "BTube Setup"
VIAddVersionKey "FileVersion" "1.2.20"
VIAddVersionKey "LegalCopyright" "BTube | Stream Tube (MIT): Avaneesh Inamdar"
VIAddVersionKey "CompanyName" "BTube"
!define MUI_ICON "..\assets\btube.ico"
!define MUI_UNICON "..\assets\btube.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "BTube"
!define MUI_WELCOMEPAGE_TEXT "BTube cho Windows 10/11 x64. Thoát hẳn BTube đang mở trước khi cài. Bản nâng cấp giữ dữ liệu và cài đặt; shortcut ngoài Desktop có tên BTube."
!define MUI_FINISHPAGE_RUN "$INSTDIR\BTube.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
Page custom UsageConsentPage UsageConsentLeave
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Vietnamese"
Function .onInit
  StrCpy $UpdateMode "0"
  StrCpy $UpdatePid "0"
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/BILTUBEUPDATE=" $UpdateMode
  ${If} $UpdateMode == "1"
    ${GetOptions} $R0 "/BILTUBEUPDATEPID=" $UpdatePid
    IfFileExists "$INSTDIR\BTube.exe" UpdateExeFound
    IfFileExists "$INSTDIR\BilTubeAurora.exe" 0 UpdateInvalid
    UpdateExeFound:
    IfFileExists "$INSTDIR\Uninstall.exe" 0 UpdateInvalid
    IfFileExists "$INSTDIR\libmpv-2.dll" 0 UpdateInvalid
    ; The running copy quits itself; do not forcibly terminate it.
    ${If} $UpdatePid != "0"
      System::Call 'kernel32::OpenProcess(i 0x00100000, i 0, i $UpdatePid) p .r0'
      ${If} $0 != 0
        System::Call 'kernel32::WaitForSingleObject(p r0, i 45000) i .r1'
        System::Call 'kernel32::CloseHandle(p r0)'
        ${If} $1 != 0
          SetErrorLevel 2
          Abort
        ${EndIf}
      ${EndIf}
    ${EndIf}
    Goto UpdateInitDone
    UpdateInvalid:
      SetErrorLevel 2
      Abort
    UpdateInitDone:
  ${EndIf}
  SetShellVarContext current
  StrCpy $UsageChoice "no"
  StrCpy $ProfileDir "$APPDATA\BTube"
  IfFileExists "$APPDATA\BTube\." ProfileDirReady
  IfFileExists "$APPDATA\BilTube Ember Preview\." 0 ProfileDirReady
  StrCpy $ProfileDir "$APPDATA\BilTube Ember Preview"
  ProfileDirReady:
  ClearErrors
  FileOpen $0 "$ProfileDir\usage-consent.txt" r
  ${IfNot} ${Errors}
    FileRead $0 $1
    FileClose $0
    ${If} $1 == "yes"
      StrCpy $UsageChoice "yes"
    ${EndIf}
  ${EndIf}
  ClearErrors
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Cần Windows x64."
    Abort
  ${EndIf}
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "Cần Windows 10 hoặc 11."
    Abort
  ${EndIf}
FunctionEnd
Function UsageConsentPage
  !insertmacro MUI_HEADER_TEXT "Thống kê sử dụng" "Tùy chọn, không ảnh hưởng việc sử dụng BTube"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ${NSD_CreateLabel} 0 0 100% 60u "BTube có thể gửi mã cài đặt ngẫu nhiên, phiên bản, lượt mở và tín hiệu hoạt động định kỳ để Tuấn Bil biết mức độ sử dụng. Không gửi tài khoản YouTube, tên máy hay lịch sử xem. BTube không lưu địa chỉ IP trong cơ sở dữ liệu thống kê."
  Pop $0
  ${NSD_CreateCheckbox} 0 66u 100% 14u "Đồng ý gửi thống kê sử dụng ẩn danh"
  Pop $UsageCheckbox
  ${If} $UsageChoice == "yes"
    ${NSD_Check} $UsageCheckbox
  ${EndIf}
  ${NSD_CreateLabel} 0 88u 100% 42u "Bạn có thể bỏ chọn và tiếp tục cài đặt bình thường. Có thể đổi lựa chọn trong Cài đặt > Quyền riêng tư. Việc tắt sẽ dừng gửi mới; số liệu đã gửi vẫn được lưu."
  Pop $0
  nsDialogs::Show
FunctionEnd
Function UsageConsentLeave
  ${NSD_GetState} $UsageCheckbox $0
  StrCpy $UsageChoice "no"
  ${If} $0 == ${BST_CHECKED}
    StrCpy $UsageChoice "yes"
  ${EndIf}
FunctionEnd
Section "BTube"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  ClearErrors
  File "${STAGE_DIR}\BTube.exe"
  File "${STAGE_DIR}\BTube.ico"
  File "${STAGE_DIR}\libmpv-2.dll"
  File "${STAGE_DIR}\DOC_TRUOC.txt"
  File "${STAGE_DIR}\LICENSE.txt"
  File "${STAGE_DIR}\THIRD_PARTY_NOTICE.txt"
  File "${STAGE_DIR}\RUST_DEPENDENCY_NOTICES.txt"
  File "${STAGE_DIR}\GPL-2.0.txt"
  File "${STAGE_DIR}\GPL-3.0.txt"
  SetOutPath "$INSTDIR\vulkan"
  File "${STAGE_DIR}\vulkan\vulkan-1.dll"
  File "${STAGE_DIR}\vulkan\LICENSE.txt"
  SetOutPath "$INSTDIR"
  IfErrors 0 +3
    MessageBox MB_OK|MB_ICONSTOP "Không thể chép đủ tệp. Thoát hẳn BTube rồi thử lại." /SD IDOK
    Abort
  ; Old updater waits for its process. For manual installs, require the old app closed.
  IfFileExists "$INSTDIR\BilTubeAurora.exe" 0 LegacyExeGone
  ClearErrors
  Delete "$INSTDIR\BilTubeAurora.exe"
  IfFileExists "$INSTDIR\BilTubeAurora.exe" 0 LegacyExeGone
  MessageBox MB_OK|MB_ICONSTOP "Hãy thoát hẳn ứng dụng cũ rồi chạy lại bộ cài BTube." /SD IDOK
  SetErrorLevel 2
  Abort
  LegacyExeGone:
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ClearErrors
  CreateShortcut "$DESKTOP\BTube.lnk" "$INSTDIR\BTube.exe" "" "$INSTDIR\BTube.ico"
  IfErrors 0 +3
    MessageBox MB_OK|MB_ICONSTOP "Không thể tạo shortcut BTube trên Desktop." /SD IDOK
    Abort
  Delete "$DESKTOP\BilTube.lnk"
  Delete "$SMPROGRAMS\BilTube.lnk"
  Delete "$DESKTOP\BilTube Aurora Preview.lnk"
  Delete "$SMPROGRAMS\BilTube Aurora Preview.lnk"
  Delete "$INSTDIR\BilTubeAurora.ico"
  CreateShortcut "$SMPROGRAMS\BTube.lnk" "$INSTDIR\BTube.exe" "" "$INSTDIR\BTube.ico"
  WriteRegStr HKCU "Software\BilTubeAuroraPreview" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview" "DisplayName" "BTube"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview" "DisplayVersion" "1.2.20"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview" "DisplayIcon" "$INSTDIR\BTube.exe,0"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview" "NoRepair" 1
  ; Register new scheme and keep existing BilTube browser links working.
  WriteRegStr HKCU "Software\Classes\btube" "" "URL:BTube"
  WriteRegStr HKCU "Software\Classes\btube" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\btube\DefaultIcon" "" "$INSTDIR\BTube.exe,0"
  WriteRegStr HKCU "Software\Classes\btube\shell\open\command" "" '"$INSTDIR\BTube.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\biltube" "" "URL:BTube"
  WriteRegStr HKCU "Software\Classes\biltube" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\biltube\DefaultIcon" "" "$INSTDIR\BTube.exe,0"
  WriteRegStr HKCU "Software\Classes\biltube\shell\open\command" "" '"$INSTDIR\BTube.exe" "%1"'
  ; Silent upgrades must never make a new consent decision.
  IfSilent UsageConsentDone
  ${If} $UpdateMode == "1"
    Goto UsageConsentDone
  ${EndIf}
  ClearErrors
  CreateDirectory "$ProfileDir"
  IfErrors UsageConsentError
  FileOpen $0 "$ProfileDir\usage-consent.txt" w
  IfErrors UsageConsentError
  FileWrite $0 "$UsageChoice"
  FileClose $0
  IfErrors UsageConsentError UsageConsentDone
  UsageConsentError:
    MessageBox MB_OK|MB_ICONEXCLAMATION "Không lưu được lựa chọn thống kê. Có thể kiểm tra lại trong Cài đặt > Quyền riêng tư."
  UsageConsentDone:
SectionEnd
Function .onInstSuccess
  ${If} $UpdateMode == "1"
    Exec '"$INSTDIR\BTube.exe"'
  ${EndIf}
FunctionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\BTube.lnk"
  Delete "$DESKTOP\BilTube Aurora Preview.lnk"
  Delete "$SMPROGRAMS\BilTube Aurora Preview.lnk"
  Delete "$SMPROGRAMS\BTube.lnk"
  Delete "$INSTDIR\BTube.exe"
  Delete "$INSTDIR\BTube.ico"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\DOC_TRUOC.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD_PARTY_NOTICE.txt"
  Delete "$INSTDIR\RUST_DEPENDENCY_NOTICES.txt"
  Delete "$INSTDIR\GPL-2.0.txt"
  Delete "$INSTDIR\GPL-3.0.txt"
  Delete "$INSTDIR\vulkan\vulkan-1.dll"
  Delete "$INSTDIR\vulkan\LICENSE.txt"
  RMDir "$INSTDIR\vulkan"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BilTubeAuroraPreview"
  DeleteRegKey HKCU "Software\BilTubeAuroraPreview"
  DeleteRegKey HKCU "Software\Classes\btube"
  DeleteRegKey HKCU "Software\Classes\biltube"
SectionEnd

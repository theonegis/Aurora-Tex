Unicode true
!include "MUI2.nsh"
!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\AuroraTex"
Name "AuroraTex"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\AuroraTex"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "aurora-tex.ico"
!define MUI_UNICON "aurora-tex.ico"
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "AuroraTex"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /oname=AuroraTex.exe "${BINARY}"
  File "aurora-tex.ico"
  File "..\LICENSE"
  File "..\COMMERCIAL-LICENSE.md"
  File /oname=Tabler-Icons-LICENSE "..\assets\tabler\LICENSE"
  File /oname=Lucide-LICENSE "..\assets\lucide\LICENSE"
  File /oname=Simple-Icons-LICENSE "..\assets\simple\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\AuroraTex.lnk" "$INSTDIR\AuroraTex.exe" "" "$INSTDIR\aurora-tex.ico"
  WriteRegStr HKCU "${REGKEY}" "DisplayName" "AuroraTex"
  WriteRegStr HKCU "${REGKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REGKEY}" "Publisher" "Zhenyu Tan"
  WriteRegStr HKCU "${REGKEY}" "DisplayIcon" "$INSTDIR\aurora-tex.ico"
  WriteRegStr HKCU "${REGKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${REGKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${REGKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\AuroraTex.lnk"
  Delete "$INSTDIR\AuroraTex.exe"
  Delete "$INSTDIR\aurora-tex.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\COMMERCIAL-LICENSE.md"
  Delete "$INSTDIR\Phosphor-LICENSE"
  Delete "$INSTDIR\Tabler-Icons-LICENSE"
  Delete "$INSTDIR\Lucide-LICENSE"
  Delete "$INSTDIR\Simple-Icons-LICENSE"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${REGKEY}"
SectionEnd

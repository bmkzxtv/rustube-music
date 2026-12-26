; Makes Rustube-Music-Setup-<version>.exe. Installs for the current user only, so it
; never asks for administrator rights.
;
;   makensis -DVERSION=0.3.0 -DFILES=<folder with rustube-music.exe> installer/rustube-music.nsi
;
; /S installs without any windows. /RESTART also opens Rustube Music afterwards.

Unicode true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh

!define NAME "Rustube Music"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustube Music"
!define OLD_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustune"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${NAME}"
OutFile "Rustube-Music-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\Rustube Music"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
BrandingText "${NAME} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${NAME}"
VIAddVersionKey "FileDescription" "Rustube Music installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ICON "..\assets\rustube-music.ico"
!define MUI_UNICON "..\assets\rustube-music.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "side.bmp"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC
!define MUI_FINISHPAGE_RUN "$INSTDIR\rustube-music.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open Rustube Music"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Asks a running copy to quit, then waits up to 15 seconds until its program file
; can be replaced.
!macro CloseApp event exe
  System::Call 'kernel32::OpenEventW(i 0x0002, i 0, w "Local\${event}-Quit") p .r0'
  ${If} $0 P<> 0
    System::Call 'kernel32::SetEvent(p r0)'
    System::Call 'kernel32::CloseHandle(p r0)'
  ${EndIf}
  StrCpy $1 0
  ${DoWhile} $1 < 75
    ${IfNot} ${FileExists} "${exe}"
      ${ExitDo}
    ${EndIf}
    ClearErrors
    FileOpen $2 "${exe}" a
    ${IfNot} ${Errors}
      FileClose $2
      ${ExitDo}
    ${EndIf}
    Sleep 200
    IntOp $1 $1 + 1
  ${Loop}
!macroend

; Until version 0.7 the app was called Rustune. Only the program goes. Its folder
; with the settings and the sign-in is taken along by the new app when it starts.
Function RemoveRustune
  ReadRegStr $3 HKCU "${OLD_UNINSTALL_KEY}" "InstallLocation"
  ${If} $3 == ""
    Return
  ${EndIf}
  !insertmacro CloseApp "Rustune" "$3\rustune.exe"
  ReadRegStr $4 HKCU "${RUN_KEY}" "Rustune"
  ${If} $4 != ""
    WriteRegStr HKCU "${RUN_KEY}" "${NAME}" '"$INSTDIR\rustube-music.exe" --hidden'
    DeleteRegValue HKCU "${RUN_KEY}" "Rustune"
  ${EndIf}
  Delete "$3\rustune.exe"
  Delete "$3\WebView2Loader.dll"
  Delete "$3\README.md"
  Delete "$3\LICENSE"
  Delete "$3\THIRD-PARTY.txt"
  Delete "$3\debug.txt"
  Delete "$3\debug.log"
  Delete "$3\uninstall.exe"
  RMDir "$3" ; only if nothing else is in it
  Delete "$SMPROGRAMS\Rustune.lnk"
  Delete "$DESKTOP\Rustune.lnk"
  DeleteRegKey HKCU "${OLD_UNINSTALL_KEY}"
FunctionEnd

Section "Rustube Music" Main
  SectionIn RO
  !insertmacro CloseApp "RustubeMusic" "$INSTDIR\rustube-music.exe"
  SetOutPath "$INSTDIR"
  File "${FILES}\rustube-music.exe"
  File /nonfatal "${FILES}\WebView2Loader.dll"
  File "${FILES}\README.md"
  File "${FILES}\LICENSE"
  File "${FILES}\THIRD-PARTY.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Rustube Music.lnk" "$INSTDIR\rustube-music.exe"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\rustube-music.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
  Call RemoveRustune
SectionEnd

; Windows keeps the pictures of programs it knows. Without this, the taskbar and the
; Start menu would go on showing the old one after an update with a new logo.
!macro NewPicture file
  System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x5, w "${file}", p 0)' ; this file has changed
!macroend
Section "-Refresh icons"
  !insertmacro NewPicture "$INSTDIR\rustube-music.exe"
  !insertmacro NewPicture "$SMPROGRAMS\Rustube Music.lnk"
  !insertmacro NewPicture "$DESKTOP\Rustube Music.lnk"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)' ; look at all of them again
SectionEnd

Section "Desktop shortcut" Desktop
  CreateShortcut "$DESKTOP\Rustube Music.lnk" "$INSTDIR\rustube-music.exe"
SectionEnd

Function .onInit
  ; An update leaves the desktop as the person has it.
  ReadRegStr $0 HKCU "${OLD_UNINSTALL_KEY}" "InstallLocation"
  ${If} ${Silent}
  ${OrIf} ${FileExists} "$INSTDIR\rustube-music.exe"
  ${OrIf} $0 != ""
    ${IfNot} ${FileExists} "$DESKTOP\Rustube Music.lnk"
    ${AndIfNot} ${FileExists} "$DESKTOP\Rustune.lnk"
      SectionSetFlags ${Desktop} 0
    ${EndIf}
  ${EndIf}
FunctionEnd

Function .onInstSuccess
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/RESTART" $1
  ${If} ${Silent}
  ${AndIfNot} ${Errors}
    Exec '"$INSTDIR\rustube-music.exe"'
  ${EndIf}
FunctionEnd

Section "Uninstall"
  !insertmacro CloseApp "RustubeMusic" "$INSTDIR\rustube-music.exe"
  Delete "$INSTDIR\rustube-music.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\debug.txt"
  Delete "$INSTDIR\debug.log"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Rustube Music.lnk"
  Delete "$DESKTOP\Rustube Music.lnk"
  DeleteRegValue HKCU "${RUN_KEY}" "Rustube Music"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  MessageBox MB_YESNO|MB_DEFBUTTON2 "Also remove your sign-in and settings from this PC?" /SD IDNO IDNO keep
    RMDir /r "$LOCALAPPDATA\Rustube Music"
  keep:
SectionEnd

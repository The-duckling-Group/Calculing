; Duckling Calc — Native Windows Setup Installer (NSIS Modern UI 2)
; Installs cleanly into %LOCALAPPDATA%\Programs\DucklingCalc (Per-User, NO UAC Admin prompt!)

Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"

!define APP_NAME "Duckling Calc"
!define APP_EXE "DucklingCalc.exe"
!define APP_PUBLISHER "The Duckling Group"
!define APP_URL "https://github.com/The-duckling-Group/Calculing"
!ifndef APP_VERSION
  !define APP_VERSION "2.0.1"
!endif
!ifndef BIN_PATH
  !define BIN_PATH "..\..\dist\DucklingCalc.exe"
!endif
!ifndef ICO_PATH
  !define ICO_PATH "..\..\assets\duckling-calc.ico"
!endif
!ifndef README_PATH
  !define README_PATH "..\..\README.md"
!endif
!ifndef OUT_SETUP
  !define OUT_SETUP "..\..\dist\DucklingCalc-Setup-${APP_VERSION}-x86_64.exe"
!endif

Name "${APP_NAME} ${APP_VERSION}"
OutFile "${OUT_SETUP}"
InstallDir "$LOCALAPPDATA\Programs\DucklingCalc"
InstallDirRegKey HKCU "Software\TheDucklingGroup\DucklingCalc" "InstallDir"

; Per-user execution level avoids UAC Administrator warning popup completely!
RequestExecutionLevel user
SetCompressor /SOLID lzma

; Full PE VersionInfo Metadata on the Setup Installer itself
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} ${APP_VERSION} Setup-Assistent"
VIAddVersionKey "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey "ProductVersion" "${APP_VERSION}.0"
VIAddVersionKey "LegalCopyright" "Copyright (C) 2026 ${APP_PUBLISHER}"
VIAddVersionKey "OriginalFilename" "DucklingCalc-Setup-${APP_VERSION}-x86_64.exe"

!define MUI_ICON "${ICO_PATH}"
!define MUI_UNICON "${ICO_PATH}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "${APP_NAME} jetzt starten"

; Wizard Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Languages (German primary, English fallback)
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "English"

Section "Duckling Calc Hauptprogramm" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"

  File "/oname=${APP_EXE}" "${BIN_PATH}"
  File "/oname=duckling-calc.ico" "${ICO_PATH}"
  File "/oname=README.md" "${README_PATH}"

  ; Strip any browser Mark-of-the-Web (Zone.Identifier) stream so installed exe starts with zero warnings
  Delete "$INSTDIR\${APP_EXE}:Zone.Identifier"

  ; Persist install directory
  WriteRegStr HKCU "Software\TheDucklingGroup\DucklingCalc" "InstallDir" "$INSTDIR"

  ; Create Uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Start Menu & Desktop Shortcuts
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\duckling-calc.ico" 0
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME} deinstallieren.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\duckling-calc.ico" 0
  CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\duckling-calc.ico" 0

  ; Register in Windows Settings -> Installed Apps (HKCU — zero admin elevation required)
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "QuietUninstallString" "$\"$INSTDIR\Uninstall.exe$\" /S"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "NoRepair" 1

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc" "EstimatedSize" "$0"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\duckling-calc.ico"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME} deinstallieren.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\DucklingCalc"
  DeleteRegKey HKCU "Software\TheDucklingGroup\DucklingCalc"
SectionEnd

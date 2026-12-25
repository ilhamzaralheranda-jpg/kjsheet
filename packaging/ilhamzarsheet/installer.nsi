; kjsheet — installer Windows 11 (NSIS, per-pengguna tanpa admin).
; Dibangun dari Linux: makensis -DPAYLOAD=<folder payload> -DOUTFILE=<setup.exe> installer.nsi
; Payload berisi: kjsheet.exe, kjsheet.ico, kjsheet.png, contoh\, LICENSE-*, NOTICE,
; ATTRIBUTION.md, README-CARA-COBA.md.
; Nama lama (<=0.24.0): IlhamzarSheet. Installer ini memasang ke folder kjsheet dan
; menghapus shortcut lama IlhamzarSheet, tetapi TIDAK menghapus folder program lama
; (%LOCALAPPDATA%\Programs\IlhamzarSheet) maupun entri uninstall lamanya: pengguna
; menghapusnya sendiri lewat Settings > Apps > IlhamzarSheet (lihat README paket).
; Pengaturan lama di %APPDATA%\IlhamzarSheet disalin aplikasi ke %APPDATA%\kjsheet
; saat pertama dibuka; folder lama tidak diubah atau dihapus.

Unicode True
RequestExecutionLevel user
SetCompressor /SOLID lzma

!ifndef PAYLOAD
  !define PAYLOAD "..\..\dist\windows-payload"
!endif
!ifndef OUTFILE
  !define OUTFILE "kjsheet-0.28.0-windows-x64-setup.exe"
!endif

!define APPNAME "kjsheet"
!ifndef APPVERSION
  !define APPVERSION "0.28.0"
!endif
!define PUBLISHER "kjsheet"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\kjsheet"
!define PROGID "kjsheet.Workbook"

Name "${APPNAME} ${APPVERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\kjsheet"
InstallDirRegKey HKCU "Software\kjsheet" "InstallDir"
BrandingText "kjsheet ${APPVERSION} — spreadsheet lokal untuk remedial dan operasional"

VIProductVersion "${APPVERSION}.0"
VIAddVersionKey "ProductName" "${APPNAME}"
VIAddVersionKey "FileDescription" "Installer kjsheet ${APPVERSION} untuk Windows 11"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "FileVersion" "${APPVERSION}"
VIAddVersionKey "ProductVersion" "${APPVERSION}"
VIAddVersionKey "LegalCopyright" "MIT OR Apache-2.0 (lihat NOTICE)"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define MUI_ICON "${PAYLOAD}\kjsheet.ico"
!define MUI_UNICON "${PAYLOAD}\kjsheet.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\kjsheet.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Jalankan kjsheet sekarang"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${PAYLOAD}\LICENSE-MIT"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "Indonesian"
!insertmacro MUI_LANGUAGE "English"

Section "kjsheet (wajib)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\kjsheet.exe"
  File "${PAYLOAD}\kjsheet.ico"
  File "${PAYLOAD}\kjsheet.png"
  File "${PAYLOAD}\LICENSE-MIT"
  File "${PAYLOAD}\LICENSE-APACHE"
  File "${PAYLOAD}\NOTICE"
  File "${PAYLOAD}\ATTRIBUTION.md"
  File "${PAYLOAD}\README-CARA-COBA.md"
  SetOutPath "$INSTDIR\contoh"
  File "${PAYLOAD}\contoh\template-remedial.xlsx"
  File "${PAYLOAD}\contoh\remedial-contoh.xlsx"
  File "${PAYLOAD}\contoh\remedial-contoh.csv"

  ; Shortcut nama lama diganti: hapus shortcut IlhamzarSheet (program lamanya sendiri
  ; dibiarkan; lihat catatan di kepala berkas).
  Delete "$DESKTOP\IlhamzarSheet.lnk"
  RMDir /r "$SMPROGRAMS\IlhamzarSheet"

  ; Shortcut Start Menu (per-pengguna)
  CreateDirectory "$SMPROGRAMS\kjsheet"
  CreateShortcut "$SMPROGRAMS\kjsheet\kjsheet.lnk" "$INSTDIR\kjsheet.exe" "" "$INSTDIR\kjsheet.ico"
  CreateShortcut "$SMPROGRAMS\kjsheet\Contoh Template Remedial.lnk" "$INSTDIR\kjsheet.exe" '"$INSTDIR\contoh\template-remedial.xlsx"' "$INSTDIR\kjsheet.ico"
  CreateShortcut "$SMPROGRAMS\kjsheet\Hapus kjsheet.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\kjsheet.ico"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Entri uninstall di Settings > Apps (per-pengguna, HKCU)
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APPNAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APPVERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\kjsheet.ico"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ; EstimatedSize diisi KB dari ukuran folder terpasang
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" "$0"

  WriteRegStr HKCU "Software\kjsheet" "InstallDir" "$INSTDIR"
SectionEnd

Section "Shortcut di Desktop" SecDesktop
  CreateShortcut "$DESKTOP\kjsheet.lnk" "$INSTDIR\kjsheet.exe" "" "$INSTDIR\kjsheet.ico"
SectionEnd

Section /o "Daftarkan untuk membuka .xlsx dan .csv (tidak merebut default Excel)" SecAssoc
  ; ProgID + OpenWithProgids: kjsheet muncul di "Open with", default tidak diubah.
  WriteRegStr HKCU "Software\Classes\${PROGID}" "" "Workbook kjsheet"
  WriteRegStr HKCU "Software\Classes\${PROGID}\DefaultIcon" "" "$INSTDIR\kjsheet.ico"
  WriteRegStr HKCU "Software\Classes\${PROGID}\shell\open\command" "" '"$INSTDIR\kjsheet.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\.xlsx\OpenWithProgids" "${PROGID}" ""
  WriteRegStr HKCU "Software\Classes\.csv\OpenWithProgids" "${PROGID}" ""
  WriteRegStr HKCU "Software\kjsheet" "FileAssociation" "1"
  ; Pendaftaran "Open with" nama lama diganti pendaftaran kjsheet di atas.
  DeleteRegValue HKCU "Software\Classes\.xlsx\OpenWithProgids" "IlhamzarSheet.Workbook"
  DeleteRegValue HKCU "Software\Classes\.csv\OpenWithProgids" "IlhamzarSheet.Workbook"
  DeleteRegKey HKCU "Software\Classes\IlhamzarSheet.Workbook"
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} "Aplikasi kjsheet, contoh template remedial, shortcut Start Menu, dan entri uninstall."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Tambahkan shortcut kjsheet di Desktop."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecAssoc} "Daftarkan kjsheet di menu Open with untuk .xlsx dan .csv. Aplikasi default (mis. Excel) tidak diubah."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  Delete "$DESKTOP\kjsheet.lnk"
  RMDir /r "$SMPROGRAMS\kjsheet"

  ReadRegStr $0 HKCU "Software\kjsheet" "FileAssociation"
  ${If} $0 == "1"
    DeleteRegValue HKCU "Software\Classes\.xlsx\OpenWithProgids" "${PROGID}"
    DeleteRegValue HKCU "Software\Classes\.csv\OpenWithProgids" "${PROGID}"
    DeleteRegKey HKCU "Software\Classes\${PROGID}"
  ${EndIf}

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\kjsheet"

  RMDir /r "$INSTDIR\contoh"
  Delete "$INSTDIR\kjsheet.exe"
  Delete "$INSTDIR\kjsheet.ico"
  Delete "$INSTDIR\kjsheet.png"
  Delete "$INSTDIR\LICENSE-MIT"
  Delete "$INSTDIR\LICENSE-APACHE"
  Delete "$INSTDIR\NOTICE"
  Delete "$INSTDIR\ATTRIBUTION.md"
  Delete "$INSTDIR\README-CARA-COBA.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd

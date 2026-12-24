!define PAPER 0xFFFFFF
!define INK 0x1C0C04
!define MUTED 0x6B5D55
!define W_WINDOW 760
!define H_WINDOW 470
!define W_PANEL 248
!define X_BODY 288
!define W_BODY 436
!define Y_BODY 118
!define H_BODY 276
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVEDKEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

LangString appRunning ${LANG_ENGLISH} "Ember is still open. Close it, then try again."
LangString noPermissionToCloseApp ${LANG_ENGLISH} "Ember is running as administrator. Close it, then try again."
LangString appRunningOkKill ${LANG_ENGLISH} "Ember is open. Click OK to close it and continue."
LangString failedToKillApp ${LANG_ENGLISH} "Ember couldn't be closed. Close it, then try again."
LangString silentDowngrades ${LANG_ENGLISH} "A newer version of Ember is already installed.$\n"
LangString installingWebview2 ${LANG_ENGLISH} "Installing Microsoft WebView2..."
LangString webview2AbortError ${LANG_ENGLISH} "Ember needs Microsoft WebView2, which couldn't be installed. Check your connection, then run this installer again."
LangString webview2DownloadError ${LANG_ENGLISH} "WebView2 download failed: $Webview2DownloadResult"
LangString webview2DownloadSuccess ${LANG_ENGLISH} "WebView2 downloaded"
LangString webview2Downloading ${LANG_ENGLISH} "Downloading Microsoft WebView2..."
LangString webview2InstallError ${LANG_ENGLISH} "WebView2 setup failed with exit code $Webview2InstallExitCode"
LangString webview2InstallSuccess ${LANG_ENGLISH} "WebView2 installed"

Var DeleteAppDataCheckboxState
Var Dpi
Var Title
Var Subtitle
Var Panel
Var PanelImage
Var FontTitle
Var FontBody
Var FontStrong
Var Dialog
Var PathBox
Var SpaceLabel
Var DesktopBox
Var StartMenuBox
Var StartupBox
Var LaunchBox
Var DataBox
Var WantDesktop
Var WantStartMenu
Var WantStartup
Var HadStartup
Var Found
Var Verb
Var Action
Var RepairRadio
Var CheckRadio
Var UninstallRadio

!macro Px out value
  IntOp ${out} ${value} * $Dpi
  IntOp ${out} ${out} / 96
!macroend
!define Px "!insertmacro Px"

!macro Place handle x y w h
  ${Px} $R1 ${x}
  ${Px} $R2 ${y}
  ${Px} $R3 ${w}
  ${Px} $R4 ${h}
  System::Call 'user32::SetWindowPos(p ${handle}, p 0, i R1, i R2, i R3, i R4, i 0x14)'
!macroend
!define Place "!insertmacro Place"

!macro Control kind out x y w h text
  ${Px} $R1 ${x}
  ${Px} $R2 ${y}
  ${Px} $R3 ${w}
  ${Px} $R4 ${h}
  ${NSD_Create${kind}} $R1 $R2 $R3 $R4 "${text}"
  Pop ${out}
  SendMessage ${out} ${WM_SETFONT} $FontBody 1
!macroend
!define Control "!insertmacro Control"

!macro Heading out y h font color
  ${Px} $R1 ${X_BODY}
  ${Px} $R2 ${y}
  ${Px} $R3 ${W_BODY}
  ${Px} $R4 ${h}
  System::Call 'user32::CreateWindowEx(i 0, t "STATIC", t "", i 0x50000080, i R1, i R2, i R3, i R4, p $HWNDPARENT, p 0, p 0, p 0) p .s'
  Pop ${out}
  SendMessage ${out} ${WM_SETFONT} ${font} 1
  SetCtlColors ${out} ${color} ${PAPER}
!macroend
!define Heading "!insertmacro Heading"

!macro Say title subtitle
  SendMessage $Title ${WM_SETTEXT} 0 "STR:${title}"
  SendMessage $Subtitle ${WM_SETTEXT} 0 "STR:${subtitle}"
!macroend
!define Say "!insertmacro Say"

!macro ButtonText id text
  GetDlgItem $0 $HWNDPARENT ${id}
  SendMessage $0 ${WM_SETTEXT} 0 "STR:${text}"
!macroend
!define ButtonText "!insertmacro ButtonText"

!macro SharedUi un
Function ${un}Window
  System::Call 'user32::GetDpiForWindow(p $HWNDPARENT) i .s'
  Pop $Dpi
  ${If} $Dpi < 96
    StrCpy $Dpi 96
  ${EndIf}

  CreateFont $FontTitle "Segoe UI Semibold" 20 600
  CreateFont $FontBody "Segoe UI" 9 400
  CreateFont $FontStrong "Segoe UI Semibold" 9 600

  ${Px} $R1 ${W_WINDOW}
  ${Px} $R2 ${H_WINDOW}
  System::Call 'user32::GetWindowLong(p $HWNDPARENT, i -16) i .R5'
  System::Call 'user32::GetWindowLong(p $HWNDPARENT, i -20) i .R6'
  System::Call '*(i 0, i 0, i R1, i R2) p .R7'
  System::Call 'user32::AdjustWindowRectExForDpi(p R7, i R5, i 0, i R6, i $Dpi)'
  System::Call '*$R7(i .r1, i .r2, i .r3, i .r4)'
  IntOp $R8 $3 - $1
  IntOp $R9 $4 - $2
  System::Call 'user32::SystemParametersInfo(i 0x30, i 0, p R7, i 0)'
  System::Call '*$R7(i .r1, i .r2, i .r3, i .r4)'
  System::Free $R7
  IntOp $5 $3 - $1
  IntOp $5 $5 - $R8
  IntOp $5 $5 / 2
  IntOp $5 $5 + $1
  IntOp $6 $4 - $2
  IntOp $6 $6 - $R9
  IntOp $6 $6 / 2
  IntOp $6 $6 + $2
  System::Call 'user32::SetWindowPos(p $HWNDPARENT, p 0, i r5, i r6, i R8, i R9, i 0x14)'
  SetCtlColors $HWNDPARENT ${INK} ${PAPER}

  InitPluginsDir
  ${If} $Dpi <= 96
    File "/oname=$PLUGINSDIR\panel.bmp" "${TAURIDIR}\nsis\art\panel-100.bmp"
  ${ElseIf} $Dpi <= 120
    File "/oname=$PLUGINSDIR\panel.bmp" "${TAURIDIR}\nsis\art\panel-125.bmp"
  ${ElseIf} $Dpi <= 144
    File "/oname=$PLUGINSDIR\panel.bmp" "${TAURIDIR}\nsis\art\panel-150.bmp"
  ${Else}
    File "/oname=$PLUGINSDIR\panel.bmp" "${TAURIDIR}\nsis\art\panel-200.bmp"
  ${EndIf}
  ${Px} $R1 ${W_PANEL}
  ${Px} $R2 ${H_WINDOW}
  System::Call 'user32::CreateWindowEx(i 0, t "STATIC", t "", i 0x5000000E, i 0, i 0, i R1, i R2, p $HWNDPARENT, p 0, p 0, p 0) p .s'
  Pop $Panel
  System::Call 'user32::LoadImage(p 0, t "$PLUGINSDIR\panel.bmp", i 0, i R1, i R2, i 0x10) p .s'
  Pop $PanelImage
  SendMessage $Panel ${STM_SETIMAGE} 0 $PanelImage

  ${Heading} $Title 32 44 $FontTitle ${INK}
  ${Heading} $Subtitle 78 24 $FontBody ${MUTED}

  GetDlgItem $0 $HWNDPARENT 1018
  ${Place} $0 ${X_BODY} ${Y_BODY} ${W_BODY} ${H_BODY}
  GetDlgItem $0 $HWNDPARENT 1
  ${Place} $0 612 414 112 32
  SendMessage $0 ${WM_SETFONT} $FontStrong 1
  SetCtlColors $0 "" ${PAPER}
  GetDlgItem $0 $HWNDPARENT 2
  ${Place} $0 506 414 96 32
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "" ${PAPER}
  GetDlgItem $0 $HWNDPARENT 3
  ${Place} $0 -300 414 96 32
  GetDlgItem $0 $HWNDPARENT 1028
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1256
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT -1
  ShowWindow $0 ${SW_HIDE}
FunctionEnd

Function ${un}NewPage
  nsDialogs::Create 1018
  Pop $Dialog
  SetCtlColors $Dialog ${INK} ${PAPER}
FunctionEnd

Function ${un}ProgressLook
  FindWindow $Dialog "#32770" "" $HWNDPARENT
  SetCtlColors $Dialog ${INK} ${PAPER}
  ${Place} $Dialog ${X_BODY} ${Y_BODY} ${W_BODY} ${H_BODY}
  GetDlgItem $0 $Dialog 1031
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $Dialog 1006
  ${Place} $0 0 0 ${W_BODY} 22
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 ${MUTED} ${PAPER}
  GetDlgItem $0 $Dialog 1004
  System::Call 'uxtheme::SetWindowTheme(p r0, w " ", w " ")'
  ${NSD_RemoveExStyle} $0 0x20200
  ${NSD_RemoveStyle} $0 ${WS_BORDER}
  ${NSD_AddStyle} $0 1
  SendMessage $0 0x409 0 0x2B6AFF
  SendMessage $0 0x2001 0 0xE4EAEE
  ${Place} $0 0 30 ${W_BODY} 8
  System::Call 'user32::SetWindowPos(p r0, p 0, i 0, i 0, i 0, i 0, i 0x37)'
  GetDlgItem $0 $Dialog 1027
  ${Place} $0 0 56 112 30
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "" ${PAPER}
  GetDlgItem $0 $Dialog 1016
  ${Place} $0 0 56 ${W_BODY} 210
FunctionEnd
!macroend

!macro DropShortcut path
  !insertmacro IsShortcutTarget "${path}" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    !insertmacro UnpinShortcut "${path}"
    Delete "${path}"
  ${EndIf}
!macroend

!insertmacro SharedUi ""
!insertmacro SharedUi "un."

InstallColors ${INK} ${PAPER}
InstProgressFlags smooth
ShowInstDetails hide
ShowUninstDetails hide
AutoCloseWindow true

Page custom MaintenancePage MaintenanceLeave
Page custom OptionsPage OptionsLeave
Page instfiles "" InstallShow
Page custom FinishPage FinishLeave
UninstPage custom un.ConfirmPage un.ConfirmLeave
UninstPage instfiles "" un.InstallShow
UninstPage custom un.FinishPage

Function .onGUIInit
  Call Window
FunctionEnd

Function un.onGUIInit
  Call un.Window
FunctionEnd

Function UiInit
  ${IfNot} ${AtLeastWin10}
  ${OrIfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Ember needs 64-bit Windows 10 or later." /SD IDOK
    Abort
  ${EndIf}

  ReadRegStr $Found SHCTX "${UNINSTKEY}" "DisplayVersion"
  ${IfNot} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
  ${AndIfNot} ${FileExists} "$INSTDIR\uninstall.exe"
    StrCpy $Found ""
  ${EndIf}
  StrCpy $WantDesktop 1
  StrCpy $WantStartMenu 1
  StrCpy $HadStartup 0
  ReadRegStr $0 HKCU "${RUNKEY}" "${BUNDLEID}"
  ${If} $0 != ""
    StrCpy $HadStartup 1
  ${EndIf}
  StrCpy $WantStartup $HadStartup

  StrCpy $Verb "Install"
  ${If} $Found != ""
    ${IfNot} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
      StrCpy $WantDesktop 0
    ${EndIf}
    ${IfNot} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      StrCpy $WantStartMenu 0
    ${EndIf}
    nsis_tauri_utils::SemverCompare "${VERSION}" $Found
    Pop $0
    ${If} $0 = 1
      StrCpy $Verb "Update"
    ${ElseIf} $0 = 0
      StrCpy $Verb "Repair"
    ${EndIf}
  ${EndIf}
FunctionEnd

Function ShowSpace
  StrCpy $0 $INSTDIR 2
  ClearErrors
  ${DriveSpace} "$0\" "/D=F /S=G" $1
  ${If} ${Errors}
    ${NSD_SetText} $SpaceLabel "Ember needs about 10 MB."
  ${Else}
    ${NSD_SetText} $SpaceLabel "Ember needs about 10 MB. $1 GB free on $0"
  ${EndIf}
FunctionEnd

Function PathChanged
  Pop $0
  ${NSD_GetText} $PathBox $INSTDIR
  Call ShowSpace
FunctionEnd

Function PickFolder
  Pop $0
  StrCpy $R0 ""
  System::Call 'ole32::CoCreateInstance(g "{DC1C5A9C-E88A-4DDE-A5A1-60F82A20AEF7}", p 0, i 1, g "{D57C7288-D4AD-4768-BE02-9D969532D960}", *p .r1) i .r2'
  ${If} $2 = 0
    System::Call '$1->9(i 0x60)'
    System::Call '$1->17(w "Choose where to install Ember")'
    System::Call '$1->3(p $HWNDPARENT) i .r2'
    ${If} $2 = 0
      System::Call '$1->20(*p .r3) i .r2'
      ${If} $2 = 0
        System::Call '$3->5(i 0x80058000, *p .r4) i .r2'
        ${If} $2 = 0
          System::Call '*$4(&w${NSIS_MAX_STRLEN} .R0)'
          System::Call 'ole32::CoTaskMemFree(p r4)'
        ${EndIf}
        System::Call '$3->2()'
      ${EndIf}
    ${EndIf}
    System::Call '$1->2()'
  ${EndIf}
  ${If} $R0 == ""
    Return
  ${EndIf}
  StrCpy $0 $R0 1 -1
  ${If} $0 == "\"
    StrCpy $R0 $R0 -1
  ${EndIf}
  ${GetFileName} $R0 $0
  ${If} $0 != "${PRODUCTNAME}"
    StrCpy $R0 "$R0\${PRODUCTNAME}"
  ${EndIf}
  ${NSD_SetText} $PathBox $R0
FunctionEnd

Function PickedMain
  Pop $0
  StrCpy $Action "install"
  ${If} $Verb == "Repair"
    ${ButtonText} 1 "Next"
  ${Else}
    ${ButtonText} 1 $Verb
  ${EndIf}
FunctionEnd

Function PickedCheck
  Pop $0
  StrCpy $Action "check"
  ${ButtonText} 1 "Open Ember"
FunctionEnd

Function PickedUninstall
  Pop $0
  StrCpy $Action "uninstall"
  ${ButtonText} 1 "Uninstall"
FunctionEnd

!macro Choice kind out y title detail handler
  ${Control} ${kind} ${out} 0 ${y} ${W_BODY} 22 "${title}"
  SendMessage ${out} ${WM_SETFONT} $FontStrong 1
  SetCtlColors ${out} ${INK} ${PAPER}
  ${NSD_OnClick} ${out} ${handler}
  IntOp $R9 ${y} + 23
  ${Control} Label $0 17 $R9 419 20 "${detail}"
  SetCtlColors $0 ${MUTED} ${PAPER}
!macroend

Function MaintenancePage
  ${If} $PassiveMode = 1
  ${OrIf} $Found == ""
    Abort
  ${EndIf}
  Call NewPage
  ${Say} "Ember is already installed" "You have version $Found. What would you like to do?"
  ${ButtonText} 2 "Cancel"
  GetDlgItem $0 $HWNDPARENT 3
  ${Place} $0 -300 414 96 32

  ${If} $Verb == "Update"
    !insertmacro Choice FirstRadioButton $RepairRadio 8 "Update to version ${VERSION}" "Installs the new version. Your library and settings stay." PickedMain
    !insertmacro Choice AdditionalRadioButton $UninstallRadio 72 "Uninstall" "Removes Ember from this PC. Your games stay installed." PickedUninstall
    StrCpy $CheckRadio 0
  ${Else}
    ${If} $Verb == "Repair"
      !insertmacro Choice FirstRadioButton $RepairRadio 8 "Repair" "Puts back Ember's files and shortcuts. Your library and settings stay." PickedMain
    ${Else}
      !insertmacro Choice FirstRadioButton $RepairRadio 8 "Go back to version ${VERSION}" "Replaces your newer version with this older one." PickedMain
    ${EndIf}
    !insertmacro Choice AdditionalRadioButton $CheckRadio 72 "Check for updates" "Opens Ember and looks for a newer version." PickedCheck
    !insertmacro Choice AdditionalRadioButton $UninstallRadio 136 "Uninstall" "Removes Ember from this PC. Your games stay installed." PickedUninstall
  ${EndIf}

  ${If} $Action == "uninstall"
    StrCpy $1 $UninstallRadio
  ${ElseIf} $Action == "check"
    StrCpy $1 $CheckRadio
  ${Else}
    StrCpy $1 $RepairRadio
  ${EndIf}
  ${NSD_Check} $1
  ${If} $Action == "uninstall"
    ${ButtonText} 1 "Uninstall"
  ${ElseIf} $Action == "check"
    ${ButtonText} 1 "Open Ember"
  ${Else}
    Push 0
    Call PickedMain
  ${EndIf}
  ${NSD_SetFocus} $1
  nsDialogs::Show
FunctionEnd

Function MaintenanceLeave
  ${If} $Action == "check"
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "--check-updates"
    Quit
  ${ElseIf} $Action == "uninstall"
    ${IfNot} ${FileExists} "$INSTDIR\uninstall.exe"
      WriteUninstaller "$INSTDIR\uninstall.exe"
    ${EndIf}
    Exec '"$INSTDIR\uninstall.exe"'
    Quit
  ${EndIf}
FunctionEnd

Function OptionsPage
  ${If} $Verb == "Update"
    Abort
  ${EndIf}
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  Call NewPage
  ${ButtonText} 1 $Verb
  ${ButtonText} 2 "Cancel"

  ${Control} Label $0 0 0 ${W_BODY} 20 "Install location"
  SendMessage $0 ${WM_SETFONT} $FontStrong 1
  SetCtlColors $0 ${INK} ${PAPER}

  ${If} $Found == ""
    ${Say} "Install Ember" "Version ${VERSION}. No administrator rights needed."
    ${Control} DirRequest $PathBox 0 27 332 25 $INSTDIR
    ${Control} Button $0 342 25 94 30 "Browse..."
    SetCtlColors $0 "" ${PAPER}
    ${NSD_OnClick} $0 PickFolder
    ${NSD_OnChange} $PathBox PathChanged
    ${Control} Label $SpaceLabel 0 62 ${W_BODY} 20 ""
    SetCtlColors $SpaceLabel ${MUTED} ${PAPER}
    Call ShowSpace
  ${Else}
    GetDlgItem $0 $HWNDPARENT 3
    ${Place} $0 ${X_BODY} 414 80 32
    SendMessage $0 ${WM_SETFONT} $FontBody 1
    SetCtlColors $0 "" ${PAPER}
    ${ButtonText} 3 "Back"
    ${If} $Verb == "Repair"
      ${Say} "Repair Ember" "Choose which shortcuts Ember should have."
    ${Else}
      ${Say} "Install an older Ember" "You have version $Found. This replaces it with ${VERSION}."
    ${EndIf}
    ${Control} Label $PathBox 0 26 ${W_BODY} 40 $INSTDIR
    SetCtlColors $PathBox ${MUTED} ${PAPER}
  ${EndIf}

  ${Control} Label $0 0 104 ${W_BODY} 20 "Options"
  SendMessage $0 ${WM_SETFONT} $FontStrong 1
  SetCtlColors $0 ${INK} ${PAPER}
  ${Control} CheckBox $DesktopBox 0 130 ${W_BODY} 24 "Add a desktop shortcut"
  SetCtlColors $DesktopBox ${INK} ${PAPER}
  ${NSD_SetState} $DesktopBox $WantDesktop
  ${Control} CheckBox $StartMenuBox 0 158 ${W_BODY} 24 "Add to the Start menu"
  SetCtlColors $StartMenuBox ${INK} ${PAPER}
  ${NSD_SetState} $StartMenuBox $WantStartMenu
  ${Control} CheckBox $StartupBox 0 186 ${W_BODY} 24 "Open Ember when I sign in to Windows"
  SetCtlColors $StartupBox ${INK} ${PAPER}
  ${NSD_SetState} $StartupBox $WantStartup

  GetDlgItem $0 $HWNDPARENT 1
  ${NSD_SetFocus} $0
  nsDialogs::Show
FunctionEnd

Function OptionsLeave
  ${NSD_GetState} $DesktopBox $WantDesktop
  ${NSD_GetState} $StartMenuBox $WantStartMenu
  ${NSD_GetState} $StartupBox $WantStartup
  ${If} $Found != ""
    Return
  ${EndIf}

  ${NSD_GetText} $PathBox $R0
  StrCpy $0 $R0 2 1
  StrLen $1 $R0
  ${If} $0 != ":\"
  ${OrIf} $1 < 4
    MessageBox MB_ICONEXCLAMATION "Choose a folder on one of your drives, like C:\Games\Ember."
    Abort
  ${EndIf}
  ${If} ${FileExists} "$R0\uninstall.exe"
  ${AndIfNot} ${FileExists} "$R0\${MAINBINARYNAME}.exe"
    MessageBox MB_ICONEXCLAMATION "Another program is installed in this folder. Choose a different one."
    Abort
  ${EndIf}
  StrCpy $INSTDIR $R0

  StrCpy $R5 1
  ${If} ${FileExists} "$INSTDIR\*.*"
    StrCpy $R5 0
  ${EndIf}
  ClearErrors
  CreateDirectory $INSTDIR
  GetTempFileName $0 $INSTDIR
  ${If} ${Errors}
  ${OrIfNot} ${FileExists} $0
    ${If} $R5 = 1
      RMDir $INSTDIR
    ${EndIf}
    MessageBox MB_ICONEXCLAMATION "Windows won't let Ember save to this folder. Choose a different one."
    Abort
  ${EndIf}
  Delete $0
  ${If} $R5 = 1
    RMDir $INSTDIR
  ${EndIf}
FunctionEnd

Function InstallShow
  Call ProgressLook
  GetDlgItem $0 $HWNDPARENT 3
  ${Place} $0 -300 414 96 32
  ${If} $Verb == "Update"
    ${Say} "Updating Ember" "This takes a few seconds."
  ${ElseIf} $Verb == "Repair"
    ${Say} "Repairing Ember" "This takes a few seconds."
  ${Else}
    ${Say} "Installing Ember" "This takes a few seconds."
  ${EndIf}
FunctionEnd

Function ApplyOptions
  ${If} $UpdateMode = 1
    Call CreateOrUpdateStartMenuShortcut
    Call CreateOrUpdateDesktopShortcut
    Return
  ${EndIf}

  ${If} $WantStartMenu = 1
    Call CreateOrUpdateStartMenuShortcut
  ${Else}
    !insertmacro DropShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  ${EndIf}
  ${If} $WantDesktop = 1
    Call CreateOrUpdateDesktopShortcut
  ${Else}
    !insertmacro DropShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
  ${EndIf}
  ${If} $WantStartup = 1
    WriteRegStr HKCU "${RUNKEY}" "${BUNDLEID}" '"$INSTDIR\${MAINBINARYNAME}.exe" --tray'
    ${If} $HadStartup = 0
      DeleteRegValue HKCU "${APPROVEDKEY}" "${BUNDLEID}"
    ${EndIf}
  ${Else}
    DeleteRegValue HKCU "${RUNKEY}" "${BUNDLEID}"
  ${EndIf}
FunctionEnd

Function FinishPage
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  Call NewPage
  ${Say} "Ember is ready" "Version ${VERSION} is installed."
  ${ButtonText} 1 "Finish"
  GetDlgItem $0 $HWNDPARENT 2
  ShowWindow $0 ${SW_HIDE}

  ${Control} CheckBox $LaunchBox 0 0 ${W_BODY} 24 "Open Ember now"
  SetCtlColors $LaunchBox ${INK} ${PAPER}
  ${NSD_Check} $LaunchBox
  ${Control} Label $0 0 44 ${W_BODY} 20 "Installed in"
  SendMessage $0 ${WM_SETFONT} $FontStrong 1
  SetCtlColors $0 ${INK} ${PAPER}
  ${Control} Label $0 0 66 ${W_BODY} 40 $INSTDIR
  SetCtlColors $0 ${MUTED} ${PAPER}
  ${Control} Label $0 0 116 ${W_BODY} 40 "To remove it later, open Windows Settings, then Apps, then Installed apps."
  SetCtlColors $0 ${MUTED} ${PAPER}

  GetDlgItem $0 $HWNDPARENT 1
  ${NSD_SetFocus} $0
  nsDialogs::Show
FunctionEnd

Function FinishLeave
  ${NSD_GetState} $LaunchBox $0
  ${If} $0 = 1
    Call RunMainBinary
  ${EndIf}
FunctionEnd

Function RunMainBinary
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
FunctionEnd

Function un.ConfirmPage
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}
  Call un.NewPage
  ${Say} "Uninstall Ember" "Your games stay installed."
  ${ButtonText} 1 "Uninstall"
  ${ButtonText} 2 "Cancel"
  ${Control} Label $0 0 0 ${W_BODY} 44 "DLSS files you swapped stay in your games. To put the originals back, cancel and restore them in Ember first."
  SetCtlColors $0 ${INK} ${PAPER}
  ${Control} CheckBox $DataBox 0 64 ${W_BODY} 24 "Also delete my settings, artwork and downloaded DLSS files"
  SetCtlColors $DataBox ${INK} ${PAPER}
  ${If} $DeleteAppDataCheckboxState = 1
    ${NSD_Check} $DataBox
  ${EndIf}
  nsDialogs::Show
FunctionEnd

Function un.ConfirmLeave
  ${NSD_GetState} $DataBox $DeleteAppDataCheckboxState
  SetAutoClose true
FunctionEnd

Function un.InstallShow
  Call un.ProgressLook
  ${Say} "Removing Ember" "This takes a few seconds."
FunctionEnd

Function un.FinishPage
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    Abort
  ${EndIf}
  Call un.NewPage
  ${If} $DeleteAppDataCheckboxState = 1
    ${Say} "Ember is gone" "The app and its data were removed."
  ${Else}
    ${Say} "Ember is gone" "Your settings are kept in case you come back."
  ${EndIf}
  ${ButtonText} 1 "Close"
  GetDlgItem $0 $HWNDPARENT 2
  ShowWindow $0 ${SW_HIDE}
  nsDialogs::Show
FunctionEnd

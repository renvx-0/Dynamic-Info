Var StartupCheckbox

!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW StartupShow
  !define MUI_PAGE_CUSTOMFUNCTION_LEAVE StartupLeave

  Function StartupShow
    ${NSD_CreateCheckbox} 120u 130u 195u 10u "Open on startup"
    Pop $StartupCheckbox
    SetCtlColors $StartupCheckbox "" "${MUI_BGCOLOR}"
  FunctionEnd

  Function StartupLeave
    ${NSD_GetState} $StartupCheckbox $0
    ${If} $0 = ${BST_CHECKED}
      WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${Else}
      DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
    ${EndIf}
  FunctionEnd
!macroend

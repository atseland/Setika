; Tilleggene til NSIS-pakken (tauri.windows.conf.json, `installerHooks`). Lest av
; `windows_bundle_is_per_user_nsis_in_norwegian` i src-tauri/src/lib.rs.

; #121: avinstalleringen (`APP_UNASSOCIATE` i tauri-bundler 2.11) skriver standardverdien i
; .setika tilbake til programmet som hadde endelsen før, og lar `Setika.Dokument_backup` stå, så
; nøkkelen blir liggende tom når ingen hadde den før. Har et annet program endelsen, røres den ikke.
!macro NSIS_HOOK_POSTUNINSTALL
  ReadRegStr $R0 SHCTX "Software\Classes\.setika" ""
  ${If} $R0 == ""
    DeleteRegValue SHCTX "Software\Classes\.setika" "Setika.Dokument_backup"
    DeleteRegValue SHCTX "Software\Classes\.setika" ""
    ; Bare når ingenting annet står der (NSIS 3.06 og nyere ser også etter verdier).
    DeleteRegKey /ifempty SHCTX "Software\Classes\.setika"
  ${EndIf}
!macroend

; Tilleggene til NSIS-pakken (tauri.windows.conf.json, `installerHooks`). Lest av
; `windows_bundle_is_per_user_nsis_in_norwegian` i src-tauri/src/lib.rs.

; #121: avinstalleringen (`APP_UNASSOCIATE` i tauri-bundler 2.11) skriver sikkerhetskopien
; `Setika.Dokument_backup` tilbake som standardverdi i .setika før POSTUNINSTALL, også over et
; annet program som har tatt over endelsen etter at Setika ble installert, og lar kopien stå, så
; nøkkelen blir liggende tom når ingen hadde endelsen før. Derfor leses eieren før Tauri endrer
; registeret (PREUNINSTALL): var det et annet program, får det verdien tilbake og nøkkelen står;
; sikkerhetskopien fjernes alltid, og nøkkelen fjernes når den er tom.
Var SetikaEier

!macro NSIS_HOOK_PREUNINSTALL
  ReadRegStr $SetikaEier SHCTX "Software\Classes\.setika" ""
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $SetikaEier != ""
  ${AndIf} $SetikaEier != "Setika.Dokument"
    WriteRegStr SHCTX "Software\Classes\.setika" "" "$SetikaEier"
  ${EndIf}
  DeleteRegValue SHCTX "Software\Classes\.setika" "Setika.Dokument_backup"
  ReadRegStr $R0 SHCTX "Software\Classes\.setika" ""
  ${If} $R0 == ""
    DeleteRegValue SHCTX "Software\Classes\.setika" ""
    ; Bare når ingenting annet står der (NSIS 3.06 og nyere ser også etter verdier).
    DeleteRegKey /ifempty SHCTX "Software\Classes\.setika"
  ${EndIf}
!macroend

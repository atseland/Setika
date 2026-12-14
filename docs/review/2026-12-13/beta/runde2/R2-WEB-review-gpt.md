VERDICT: BLOCKERS (F1). Lukkingsvernet er rettet, også etter Nei og Esc, men webappen viser fortsatt «Lagret» uten bekreftelse. Ingen nye datatap eller feil i skrivebordsappen funnet ved kodegjennomgang. Ikke kjørt tester.

Review comment:

- [P1] F1: Vis ulagret status fram til nedlastingen er bekreftet — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-1f26045e-9b208206234e2815/ui/src/files.ts:133-137
  Fantes på main. Bevist [kode], vanlig bruk. Etter Ctrl+S setter motoren `dirty: false`, og `refresh()` publiserer dette før spørsmålet vises. `FileMenu.tsx:107–110` viser dermed «Lagret» og `App.tsx:88–89` fjerner ulagret-markøren, også etter Nei eller Esc. Begge må ta hensyn til en reaktiv `downloadUnconfirmed`. E2e-testen sjekker bare kvitteringen, ikke filstatusen.
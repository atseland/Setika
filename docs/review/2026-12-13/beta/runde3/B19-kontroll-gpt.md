VERDICT: BLOCKERS (Ctrl+S overskriver endringer fra en annen fane). E39 er vanlig bruk, men ikke blokkerende: eleven kan fullføre ved å trykke Åpne igjen. Mindre funn: Filmenyen sier fortsatt «Lagre (last ned) selv» i Chromium. Gjennomgangen er statisk, uten kjøring av ekte nettleserdialoger.

Review comment:

- [P0] Kontroller om filen er endret før Ctrl+S overskriver den — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2ff07d1c-791429936b40bc7e/ui/src/web/engine.ts:267-270
  [kode] Bevist, vanlig bruk, regresjon fra grenen. Åpne samme oppgave i to Chromium-faner. Skriv og lagre et svar i første fane, lukk den, skriv et annet svar i den andre og trykk Ctrl+S. Første svar går permanent tapt uten varsel. `saveToFile` skriver direkte til filen, mens `disk_stamp` i `crates/skolecas-doc/src/file.rs:253–257` alltid returnerer `None` i WebAssembly. På main gir lagring separate nedlastinger. Sammenlign filinnholdet med det som ble åpnet eller sist skrevet, og spør før overskriving ved avvik.
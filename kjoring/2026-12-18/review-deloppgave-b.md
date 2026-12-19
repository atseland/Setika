# Review D343 (Astra), Rust
VERDICT: BLOCKERS (F1). Angre kan ikke gjenopprette et slettet program i en dokumenttilstand som T28 uttrykkelig støtter. Funnet er bekreftet ved kodelesing, ikke ved testkjøring.

Review comment:

- [P1] F1: Tillat Angre når dokumentet allerede hadde blandede programmer — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-fc7ab5fc-c48cca2a09740bdb/crates/setika-api/src/panels/python.rs:476-480
  Kanttilfelle, [kode]. Et dokument har `print('løs')` uten bokstav og `print('b')` under b), slik T28-testen selv setter opp. Slett programmet uten bokstav og velg straks «Angre». `python_restore` returnerer `python.restoreBlocked` fordi b) fortsatt finnes, selv om ingen har skrevet noe etter slettingen. Det samme skjer i motsatt retning. Eleven får dermed ikke tilbake koden gjennom Angre. Skill mellom en blandet tilstand som allerede eksisterte ved sletting, og en konflikt som oppstod etterpå, uten å overskrive nyere kode. Se [D343 og T28](docs/beslutninger.md#L186).
# Review D343 (Astra), UI
VERDICT: BLOCKERS (Angre under kjøring, Angre i T28-tilstanden). Begge tilfellene gjør at eleven mister muligheten til å gjenopprette slettet kode. Funnene er verifisert ved kodegjennomgang, ikke ved kjøring i appen.

Full review comments:

- [P1] Behold Angre-muligheten mens et annet program kjører — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-fc7ab5fc-c48cca2a09740bdb/ui/src/components/python/PythonPanel.tsx:677-679
  [kode] Vanlig bruk, påvist i koden. Slett b), start et program med `input()` i d), og trykk «Angre» før kjøringen er ferdig. `Toasts.tsx` lukker meldingen før handlingen kjøres, men `restoreDeleted()` returnerer umiddelbart fordi `canChange()` er usann. Eleven får verken programmet tilbake eller en ny mulighet til å angre. Behold meldingen til gjenopprettingen lykkes, eller utsett handlingen til kjøringen er ferdig. Dette bryter D343s angreflyt, jf. [CLAUDE.md:35](CLAUDE.md#L35).

- [P1] Sørg for at Angre virker også i T28-tilstanden — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-fc7ab5fc-c48cca2a09740bdb/ui/src/components/python/PythonPanel.tsx:670-673
  [kode] Kanttilfelle, påvist i koden. Bruk samme dokument som T28-testen, med både `print('løs')` uten bokstav og `print('b')` i b). Slett programmet uten bokstav og trykk «Angre» umiddelbart. UI-et tilbyr gjenoppretting, men `python_restore()` i `crates/setika-api/src/panels/python.rs` avviser den med `python.restoreBlocked` fordi b) fortsatt finnes. Det samme skjer ved sletting av b) mens det andre programmet står igjen. Meldingen forsvinner, og eleven kan ikke få tilbake den slettede koden gjennom UI-et. Angre må kunne gjenopprette den faktisk tillatte utgangstilstanden, jf. [CLAUDE.md:35](CLAUDE.md#L35).
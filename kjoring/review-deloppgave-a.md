VERDICT: BLOCKERS (F1, F2). CAS-lista sperrer bokstaver fra andre arbeidsflater, og raske valg kan opprette samme merke to ganger. Gjennomgangen er statisk, ikke verifisert i nettleseren.

Full review comments:

- [P1] F1: Tell bare CAS-merker fra 2D og 3D som brukt — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ce8cb922-ff8640e290d56561/ui/src/components/cas/CasComposer.tsx:20-21
  Vanlig bruk, bevist i koden. Opprett et Python-program med bokstav d, uten CAS-merker, og åpne CAS-lista. `Session::subtasks()` i `assignments/subtasks.rs` inkluderer også Python-programmer og regnearkskiller i `groups`. Dermed blir d grå og e foreslått, selv om d skal kunne velges og a skal være standard. Hent brukte bokstaver fra CAS-loggene alene, slik D347 C1 krever ([CLAUDE.md:11](CLAUDE.md#L11)).

- [P2] F2: Kontroller bokstaven på nytt når merket legges inn — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ce8cb922-ff8640e290d56561/crates/setika-api/src/session/rows.rs:200-202
  Kanttilfelle, bevist i koden. Velg a med Alt+D og Enter, og gjenta før første motorsvar har oppdatert lista. Begge kallene kan da ha valgt a. Køen serialiserer kallene, men `cas_add_subtask` sender begge direkte til `cas_eval`, som tillater gjentatte merker. Før endringen valgte motoren neste bokstav ved utførelse. Avvis en bokstav som allerede finnes i en av CAS-loggene når listekommandoen utføres, uten å endre reglene for manuelt skrevne merker.

- [P2] F3: Gi fokus tilbake når åpnerknappen lukker lista — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ce8cb922-ff8640e290d56561/ui/src/components/common/LetterList.tsx:110-112
  Vanlig bruk, påvist i koden. Klikk «Start deloppgave» to ganger og begynn å skrive. `watchDismiss` sluker det andre klikket på åpneren og kaller `onOutside`, som fjerner lista uten å kjøre `restoreFocus`. Knappen hindrer dessuten standardfokus ved pekernedtrykk. Når den fokuserte menyknappen fjernes, kan tastene derfor gå til dokumentet i stedet for CAS-feltet. Bruk den ordinære fokusreturen ved lukking via åpneren, men behold vanlig fokusbytte ved klikk andre steder.
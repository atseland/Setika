VERDICT: BLOCKERS (F1, F2, F3). Ja, grenen er verre enn main i vanlig bruk. Funnene er påvist ved kodegjennomgang, ikke ved kjøring. Åpning av lagrede dokumenter er ikke verifisert i appen.

Full review comments:

- [P1] F1: Bevar parentesene rundt et produkt som opphøyes — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-28534f51-ea501a311d9d4bea/crates/skolecas-geo/src/symbolic/evaluator.rs:195-200
  [kode] Påvist, vanlig bruk, regresjon fra grenen. Skriv `3`, `a := $1`, `(a(2))^2`. Main regner `(3·2)² = 36`, mens grenen regner `3·2² = 12`. Parseren fjerner de ytre parentesene i `after_paren`, så `number_call` kan ikke skille dette fra `a(2)^2`. Den samme feilen gjelder fakultet. Produktet må gjenkjennes før parentesinformasjonen går tapt.

- [P1] F2: Godta deriverte av egendefinerte funksjonsnavn — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-28534f51-ea501a311d9d4bea/crates/skolecas-api/src/cas_rows.rs:744-750
  [kode] Påvist, vanlig bruk, regresjon fra grenen. `Kost(x) := 2x + 3` etterfulgt av `Kost'(2)` gir 2 på main, men `cas.unknownCommand` på grenen. Sjekken slår opp `Kost'` i stedet for grunnnavnet `Kost`, før `derived_function` får tolke den deriverte. Det samme gjelder funksjoner definert med `=` eller i figuren. Sjekk grunnnavnet for deriverte funksjonskall.

- [P2] F3: Bevar grafen når en tallverdi kommer fra en annen rad — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-28534f51-ea501a311d9d4bea/crates/skolecas-api/src/cas_rows.rs:715-715
  [kode] Påvist, vanlig bruk, regresjon fra grenen. `3`, `a := $1`, `a(x+1)` gir linjen `3x+3` på main, men grenen viser bare CAS-svaret. Tilsvarende gjelder `s := Sum(k; k, 1, 10)` og `s(x+1)`. `holding` klassifiserer begge som kall, og grafikkilden mangler evaluatorens tilbakefall til multiplikasjon. Dermed kan eleven ikke fullføre tegneoppgaven med samme inndata.

- [P2] F4: Skill ugyldig formel fra en tom løsningsmengde — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-28534f51-ea501a311d9d4bea/crates/skolecas-cas/src/lib.rs:157-161
  [kode] Påvist, kanttilfelle, regresjon fra grenen. `Løs(x/(x-a) = 0; x)` og `Bytt($1; a=0)` gir korrekt `{}` på main, men `cas.formulaNotValid` på grenen fordi alle usanne `≠`-vilkår behandles som ugyldige formler, også når de utelukker den eneste kandidaten fra definisjonsmengden.
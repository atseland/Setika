# Review klikk (Astra), Rust
VERDICT: BLOCKERS (F1, F2, F3). Tre vanlige svartyper mangler klikkflater som D342 krever. Funnene er kontrollert i koden og mot eksisterende testdata, men jeg fikk ikke kjørt Rust-testene i det skrivebeskyttede miljøet.

Full review comments:

- [P1] F1: Gjør hele det avrundede svaret klikkbart — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/crates/setika-api/src/cas/parts.rs:28-29
  [kode] Vanlig bruk. Skriv `Løs(x^2 = 7)` og bytt til desimalvisning. Svaret blir `x ≈ -2.645751311 ∨ x ≈ 2.645751311`, men `readable` krever at hele teksten kan parses, og `setika-expr` støtter ikke `≈` som inndatategn. Dermed blir `insert` tom, selv om enkeltverdiene virker. Klikk utenfor verdiene og tastaturvalget for hele svaret faller bort. Lag en lesbar innsettingsform som beholder de viste avrundede tallene. Testen `approximate_solutions_insert_what_is_shown` kontrollerer bare enkeltverdiene. Se [CLAUDE.md:35](CLAUDE.md#L35).

- [P1] F2: Behold løsningene som klikkflater i svar med flere vilkår — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/crates/setika-api/src/cas/parts.rs:223-227
  [kode] Vanlig bruk. `Løs(a*x = 1; x)` gir `{x = 1/a når a ≠ 0, {} når a = 0}`. `condition.rs` viser dette som en LaTeX-blokk med flere tilfeller, mens `list` bare godtar vanlige listeklammer. Dermed får ikke `1/a` noen klikkflate. Det er betingelsene som skal være utilgjengelige, ikke løsningen. Testen `cases_keep_conditions_out` passerer også når det ikke finnes noen flater. Del opp tilfellene slik at testen kan kreve `1/a` som innsettingsverdi. Se [CLAUDE.md:35](CLAUDE.md#L35).

- [P2] F3: Gi implisitte linjer en klikkbar høyreside — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/crates/setika-api/src/cas/parts.rs:194-194
  [kode] Vanlig bruk. Skriv `x + y = 3`. Grenens egne testdata i `cas_rows_golden.json:22741–22759` viser svaret `f: x + y = 3` med `insert`, men uten `parts`. `is_head` krever at alt etter kolon er ett navn, så høyresiden `3` kan ikke velges separat. D342 krever høyresiden av linjer, også når venstresiden ikke er isolert til én variabel. Bruk informasjon om objekttypen for å gjenkjenne disse linjene. Se [CLAUDE.md:35](CLAUDE.md#L35).
# Review klikk (Astra), UI
VERDICT: BLOCKERS (F1, F2, F3). Kodegjennomgangen viser at klikk kan utløse både verktøyvalg og innsetting, at betingelser er klikkbare, og at lineær matematikk mangler innsetting. Jeg har ikke verifisert funnene i nettleseren eller kjørt testene.

Full review comments:

- [P1] F1: Unngå innsetting når et verktøy bruker klikket til radvalg — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/ui/src/components/cas/ResultLines.tsx:79-80
  [kode] Vanlig bruk, regresjon fra grenen. Aktiver «Skjæring» og klikk på svaret til den første funksjonen. `pressAnswer` registrerer innsettingsmålet ved `pointerdown`. Deretter bruker `CasRow.markPress` samme trykk til `chooseRow`, men stopper bare `mousedown`, ikke den etterfølgende `click`. Dermed kan `clickAnswer` også sette funksjonsuttrykket inn i skrivefeltet. La verktøyvalget konsumere hele klikket, også for `pickFromRow`. Dette er en regresjon i eksisterende verktøyflyt, jf. [CLAUDE.md:35](CLAUDE.md#L35).

- [P1] F2: Hold «gjelder når» utenfor klikkflaten — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/ui/src/components/cas/ResultLines.tsx:77-80
  [kode] Vanlig bruk, bevist i koden. Kjør `Løs(p*V = n*R*T; T)` og klikk på «gjelder når n ≠ 0 og R ≠ 0». Betingelsen ligger inni `.result-line`, som mottar både `pointerdown` og `click`. Siden betingelsen ikke har `data-part`, velger `clickAnswer` hele svaret og setter det inn uten betingelsen. Avgrens hendelsene til selve svarformelen eller avvis treff i `.result-condition`, slik D342 krever.

- [P1] F3: Gjør svar tilgjengelige i lineær matematikk — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/ui/src/components/cas/CasRow.tsx:345-349
  [kode] Vanlig bruk for leselistbrukere, bevist i koden. Slå på «Lineær matematikk», kjør `Løs(x^2+x=0)` og trykk Alt+↑ i neste felt. Denne visningen bruker bare `linearAnswer` i en tekstspan, mens `stopsIn` utelukkende finner `.result-line[data-pickable]`. Tastaturet finner derfor ingen svar, og klikk setter heller ikke inn noe. Behold den lineære visningen, men registrer svar og verdier også der. D342 gjør ikke unntak for leselistvisningen, jf. [CLAUDE.md:35](CLAUDE.md#L35).

- [P2] F4: Bevar markørposisjonen i en åpen tekstsvarformel — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a/ui/src/components/answers/TextAnswer.tsx:51-55
  [kode] Vanlig bruk, utledet fra fokusflyten. Åpne en eksisterende formel i tekstsvaret, plasser markøren mellom to ledd og klikk på en CAS-verdi. `pointerdown` lagrer bare API-et. Når feltet mister fokus, kjører `onFocusOut` deretter `closeFormula("stay")`, som fjerner MathLive-feltet og nullstiller `editing` før `click`. Innsettingen lager derfor en separat formel ved tekstmarkøren i stedet for å sette verdien inn i den åpne formelen, mens tastaturinnsetting bruker `editing.field.insert`. Bevar innsettingsstedet gjennom fokusbyttet uten å hindre tekstmarkering med dra.
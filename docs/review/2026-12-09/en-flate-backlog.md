# Én flate: backlog etter review 2026-12-09

Fra Codex-reviewen av `integrasjon/en-flate` (motor og UI), agentrapportene og orkestratorens
gjennomgang. Funnene som ble rettet, står i `crates/skolecas-api/tests/en_flate_review.rs` og
`ui/e2e/cas-review.test.mjs`. Det som står her, er bevisst ikke rettet ennå. Samlet liste over alle åpne punkter: [gjenstar.md](../../gjenstar.md).
M14 ble fullført 2026-12-12. Redigering til verktøykall er testet med tre utdata og Angre (E9).

## Ikke rettet (orkestratorens vurdering)
- **F14:** et eldre dokument med over 10 000 objekter uten CAS-rader får én rad per objekt ved
  åpning, og kan da ikke lagres (`file.tooManyRows`). Brukeren har sagt at ingen gamle filer finnes.
- **F16:** eierskapsoppslag (`companions`) går gjennom hele loggen for hver rad og kan vokse kubisk.
  Glider-drag ble målt til under 2 ms per drag med 21 rader før review-rettingene; motoragenten så
  at full `sync` per drag tok 120 s i én test, og lot derfor drag synkronisere bare `$n`-rader.
  Ikke målt med 50 rader etter rettingene.
- **H3:** Brukeren regner V5 som løst gjennom `Bytt`. Automatisk visning etter endring i en annen rad utgår.
- **R2 gjennom flere ledd** er rettet 2026-12-12 (E7). Glidernavnet følger med gjennom f, g og h.
- **Mønstervalget** er rettet 2026-12-12 (E8). Kurver beholder en angitt strek, også når
  motoren selv har tildelt den. Automatisk strek får mønster etter fargen.
- **Objekter uten rad i eldre filer** får rader nederst ved åpning, så CAS-rader over dem ser dem
  som frie symboler (følge av Q10 R-b).
- **Rad 1 som bruker navn fra rader under** er nå løst av Q10 (frie symboler).
- P6 er lukket 2026-12-12. `docs/screenshots/3d.png` viser CAS-loggen og det nye verktøyhodet.

## Avklart av brukeren 2026-12-12
- Behold forklaringer under raden, feil ved ukjent Q, formel i Egenskaper, rullemerke og fokusramme. Merknaden om CAS-definisjoner utgår. Test forslag ved åpning av «Flere» etter en drabevegelse.
- Ctrl/Cmd+Skift+mellomrom merker raden. Senere definisjon gir feil. «Integral …» settes inn ved markøren og Egenskaper er en dialog i begge visningene.
- Fast lengde skrives `LinjestykkeMedLengde(A, 3)`. Punkter får både form og farge.

## Prøvd i appen 2026-12-12

P4. Direkte i WKWebView med mus og tastatur, uten WebDriver-økt. «Lag glidere» satte a og b
over f. Ny a sendte meg tilbake til rad 1 via «Gå til rad 1». Sletting av a tok også f, og Angre
ga begge tilbake. I 3D var flaten og punktet synlige sammen med CAS-panelet. Punktmerket lå under
øyet. A5 i `gjennomgang.test.mjs` målte 24 × 14 CSS-piksler for merket og 44 × 44 for knappen.

## Fra gjennomgangen i den ekte appen (A1–A5)
- F3: lappen «Likning» på påstandsrader er borte med Q13 (påstander finnes ikke lenger med `=`).
- F4 rettet 2026-12-12. A3 sjekker at meldingen står over sendeknappen. «Alle verktøy» står i verktøyhodet.
- F5 lot seg ikke gjenskape 2026-12-12. I 3D vises `z = 5` og `z = x^2 + y^2` direkte uten spørsmålet «Likning i z».
- F6 rettet 2026-12-12. Streken i `PatternBadge` beholder 3 px tykkelse ved skalering.

## Fra Codex-review av Q11/Q13 før push, utsatt eller avvist (orkestratorens vurdering)
- Rettet 2026-12-12 (E12). Punktaliaset `B = A` leses som definisjon, `(a == 3)` som sjekk,
  og «Sjekk i stedet» bevarer nyere utkast. Listealiaset `L := {1,2}` og `a = L` er fortsatt utsatt.
- Avvist: en lagret Likning-rad `a = 3` under `a := b + 1` nektes nå. Det følger brukerens regel om at
  et navn definert over ikke kan stå på venstresiden med `=`.
- Avvist: et brukernavn som begynner med `Zref` kan bli lest som en radreferanse (`$n`); prefikset er
  internt og treffes ikke i vanlig bruk.
- Avvist: `2 = Hvis(1 = 1, 2, ":=")` svarer sann fordi `:=` i en tekst slår av regelen; ikke vanlig bruk.

## Fra Codex-review av e2e-webdriver før push (orkestratorens vurdering)
- Rettet i `8f3c913`: egen testbinær (`skolecas-app-e2e`), opprydding før appstart, strammere vaktunntak.
- Avvist: `compile_error!` stopper ikke et bevisst `--debug`-bygg med featuren som pakkes og deles ut,
  eller `--all-features`. Ingen skript i repoet gjør det.
- Avvist: porten kan i teorien tas av en annen testkjøring mellom valg og binding; da møtes bare to
  testapper med midlertidige data.

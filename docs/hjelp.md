# Brukerhjelpen: kilder, eksport og tester

Hvordan hjelpen er bygget, og hvordan en agent legger til et oppslag eller en side. Hvordan teksten
skrives, står i `docs/hjelp-stil.md`; de to filene er alt som trengs for å skrive hjelp. Valgene om
hjelpen står i D356. Det som står under og ikke er i D356, er agentens forslag (første skive og
formatet for volum, 2026-12-20).

## Hvor teksten bor

| Hva | Hvor | Språk |
|---|---|---|
| Kortbeskrivelse, skrivemåter, eksempler (brukes også av `F1` og søket) | registeret i `crates/setika-api/src/commands_help/registry/` | nb, nn, en |
| Lagret svar for et eksempel | `.gives("→ x = 2 ∨ x = 3")` på eksempelet i registeret | tegnet og teksten fra motoren |
| «Svaret», «Begrensninger», «Se også» i et kommandooppslag | `hjelp/kommandoer/<filnavn>.md`, én fil per oppføring | bare nb |
| Veiledninger, feilsøking og andre sider | `hjelp/<id>.md` | bare nb |
| Det som ennå mangler (kan bare krympe) | `hjelp/sperreliste.txt` | |
| Eksempler som ikke kan ha lagret svar, med grunn | `hjelp/uten-svar.txt` | |
| Tekst i fet skrift som ikke er et navn i appen | `hjelp/fet-unntak.txt` | |
| Tekst i panelet (knapper, overskrifter) | `ui/src/i18n/{nb,nn,en}.json`, nøklene `guide.*` | nb, nn, en |

Søket i kommandohjelpen (`F1`) finner kommandoene i registeret (motoren). Under treffene står «Se
også i brukerhjelpen»: sidene i `hjelp/` der hvert ord i søket står i tittelen, sammendraget eller
teksten (`ui/src/guide/search.ts`, eierens valg 2026-12-23, #56). Det er ikke en søkemotor, bare
ordene som de står; en side finnes på et ord bare når ordet står i den.

Teksten i `hjelp/` er ikke med i appens motor (wasm og Tauri), bare i hjelpechunken i UI-et. Da
faktateksten for Løs flyttet ut av registeret, ble `setika_web.wasm` 2 496 byte mindre
(17 304 305 → 17 301 809, profilen `web`), og setningene står ikke lenger i fila.

## Legge til et kommandooppslag

1. Finn filnavnet. Regelen: navnet slik det står først i registeret, med små bokstaver, `æ ø å` som `ae o a`, og
   andre tegn som `-` (`Løs` → `los.md`, `GrafSkjæring` → `grafskjaering.md`, `nCr` → `ncr.md`).
   Gir to navn samme filnavn, får navnet med liten forbokstav `-funksjon` til slutt (bare `min`:
   `min-funksjon.md`, mens `Min` er `min.md`). Filnavnet er også adressen på nettet
   (`/hjelp/kommando/<filnavn>/`) og står som `slug` i `hjelp.json`. Har fila feil navn, sier
   `every_command_file_belongs_to_an_entry_and_has_the_sections` hva den skal hete.
2. Kopier `hjelp/kommandoer/_mal.md` til fila og fyll den ut etter type A i `docs/hjelp-stil.md`.
3. Gi eksemplene i registeret lagret svar med `.gives(…)` (under).
4. Fjern oppføringen under `[kommandofil]` og eksemplene under `[lagret svar]` i
   `hjelp/sperreliste.txt`.
5. Kjør `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp`, så
   `cargo nextest run -p setika-api --test hjelp`. Begge skal være grønne.
6. Se oppslaget i panelet (`pnpm -C ui build`, eller `pnpm -C ui skjermbilder:app` med
   `UI_REVIEW_SET=hjelp` for Løs).

### Kommandofila

```markdown
---
kommando: Løs
---

## Svaret

Hva svaret er: type og form. Påkrevd.

## Begrensninger

- Én forutsetning eller grense per punkt.

## Se også

- [KLøs](kommando:KLøs): hva som skiller den fra denne.
```

- Forsiden har bare `kommando:`, med navnet nøyaktig som det står først i registeret.
- Overskriftene er `## Svaret`, `## Begrensninger` og `## Se også`, i den rekkefølgen. `Svaret` er
  påkrevd; en tom seksjon utelates. Andre overskrifter, tekst før første overskrift og kodeblokker er
  ikke lov: eksemplene står i registeret, så hvert svar kommer fra `.gives`.
- Appen og nettsidene setter registerdelene inn mellom seksjonene: navnet og kortbeskrivelsen øverst,
  så «Svaret», skrivemåtene og eksemplene, så «Begrensninger» og «Se også».
- Hvert punkt under «Se også» er `- [Navn](kommando:Navn): hva som skiller dem`, til en annen
  oppføring.
- Markdown som i sidene: `kode`, `$…$`, lenker og fet skrift.

### Lagret svar

`.gives("…")` på et eksempel i registeret er svaret i CAS (eksakt modus), én linje per resultatlinje
med tegnet foran (`→`, `=`, `≈`, `≟`), slik motoren skriver det som tekst. Har svaret et vilkår, står det
bak svaret slik appen viser det (`cas.condition` i `nb.json`): `= -1/(r - 1) gjelder når |r| < 1`
(agentens forslag, G3 2026-12-20; før ble vilkåret borte i hjelpen):

```rust
ex(SYM, "Løs(x^2 - 5x + 6 = 0)").gives("→ x = 2 ∨ x = 3"),
```

Testen kjører eksempelet i en ny økt, med setup-radene først, og sammenligner. Skriv ikke svaret selv:
kjør eksempelet (`rad_runner` eller testen, som skriver hva motoren ga) og lim inn det motoren gir,
etter å ha sjekket at det er riktig. Er det feil, er det motoren som skal rettes, ikke fasiten. Et
eksempel som gir en feil i CAS, kan ikke få `.gives`.

Bare eksempler med CAS i feltene, som CAS gir et svar på, trenger lagret svar. Eksempler som bare
gjelder **Regneark**, 3D-objekter og figurer uten svarlinje står i `hjelp/uten-svar.txt` som
`Navn | linje | grunn`. Testen kjører dem og feiler når et eksempel uten svar mangler på lista, når
en linje mangler grunn, og når et eksempel på lista gir et svar i CAS (da skal det ha `.gives`).
Kommandoer som grensesnittet utfører (`ZoomInn`, `ZoomUt`, `Vinduoppsett`), er merket `interface` i
registeret: motoren svarer `= ZoomInn()`, men appen viser aldri en rad, så eksemplene står på lista
med grunn og får ikke `.gives` (agentens forslag, G1 2026-12-20).

## Sidene i `hjelp/`

Hver side har en forside mellom to `---`-linjer, én `nøkkel: verdi` per linje:

```
---
id: andregradslikning
type: veiledning
title: Løs en andregradslikning i CAS
summary: Én setning til innholdslista.
commands: Løs
errors: cas.unknownCommand
---
```

- `id` er lik filnavnet. `type` er `verktøy`, `veiledning`, `kom-i-gang`, `begrep` eller `feilsøking`.
- `commands` er kommandoene siden bruker, kommaseparert; de må finnes i registeret.
- `errors` er feilkodene siden forklarer, kommaseparert; påkrevd for feilsøking.
- `flate: 3d` (valgfri) kjører blokkene med 3D-flaten valgt, som når eleven står i fanen **3D**. Uten
  linja kjøres de i planet. Andre verdier avvises (agentens forslag, G2 2026-12-20).
- Verdien er resten av linja, uten kommentarer.

Resten er markdown. Matematikk skrives `$…$` eller `$$…$$` og blir MathML med appens KaTeX.

**Lenker** går bare til en side (`[tekst](ukjent-kommando.md)`, med sidens id, også fra en
kommandofil) eller et oppslag (`[tekst](kommando:Løs)`). Andre lenker og rå HTML avvises når hjelpen
bygges. En side det lenkes til, må finnes. Et oppslag må finnes i registeret, men trenger ikke
kommandofil ennå: i appen åpner lenken oppslaget med det registeret har, og på nettet står navnet som
`kode` til fila finnes. Da kan flere agenter skrive oppslag som lenker til hverandre samtidig.

**Eksempler** står i en kodeblokk med språket `cas`. Hver linje uten markør er inndata i en ny CAS-rad;
linjene etter den sier hva raden skal vise:

```cas
Løs(x^2 = 7)
→ x = -sqrt(7) ∨ x = sqrt(7)
⇄
→ x ≈ -2.646 ∨ x ≈ 2.646
Løs(x^2 + 4 = 0)
= {}
Merknad: Ingen reelle løsninger. Komplekse løsninger (KLøs): x = -2*i ∨ x = 2*i
Lsø(x^2 = 4)
Feil: Ukjent kommando «Lsø».
```

- `→ `, `= `, `≈ `, `≟ ` er en svarlinje: tegnet og svaret som tekst, slik motoren skriver det, med et vilkår bak («gjelder når …»).
- `Merknad: ` og `Feil: ` er meldingen under raden, ordrett. En feil skal ha koden i `errors:`.
- `⇄` er ett klikk på svarformknappen; svarlinjene etter den gjelder svaret etter klikket.
- Blokken kan ha innrykk, for eksempel i en nummerert liste. Markøren er nøyaktig `cas`. Andre
  kodeblokker (uten markør, `text`, `CAS`, `cas numerisk`) stopper testen og bygget, for svar som
  ingen test kjører, hører ikke hjemme i hjelpen (agentens forslag i rettingsrunden 2026-12-20).
- Alle blokkene på en side kjøres etter hverandre i én økt, i rekkefølgen de står, slik eleven følger
  siden i samme dokument. En blokk kan bruke navn fra blokkene over, og et navn som defineres på nytt,
  gir `cas.nameTaken` eller `cas.alreadyDefined` i testen, som hos eleven. Bruk navnene fra før, eller et
  nytt navn (`g` når `f` er i bruk), og skriv navnene motoren gir (D og E når A, B og C er laget).
- En blokk som begynner i et tomt dokument, merkes ```` ```cas nytt ````. Bruk merket bare der teksten
  sier at eleven starter på nytt. Det er den eneste andre markøren (agentens forslag i rettingsrunden
  2026-12-20; før kjørte hver blokk i en egen økt, og feil som eleven fikk, ble ikke fanget).
- Kommandofilene i `hjelp/kommandoer/` har ingen blokker. Eksemplene i registeret kjøres hvert for seg
  med setup-radene først, slik oppslaget viser dem.
- Svarene gjelder CAS (eksakt modus), ikke Kalkulator.

Det som vises, er ikke teksten i blokken, men det motoren ga da `hjelp.json` sist ble skrevet: tegn,
tekst og LaTeX for hvert svar. Blokken er fasiten testen sjekker motoren mot.

### Legge til en side

1. Skriv `hjelp/<id>.md` med forsiden over, etter `docs/hjelp-stil.md`. Har siden svar å vise, står de i `cas`-blokker;
   en side uten CAS (filer, eksamen, et panel) trenger ingen blokk (agentens forslag, G3 2026-12-20).
2. Kjør `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp`. Feiler en rad, er det motoren eller
   teksten som er feil; rett det som er galt, ikke fasiten for å få testen grønn.
3. Bygg appen (`pnpm -C ui build`) og se siden i panelet. Innholdslista viser sidetypene i
   rekkefølgen `kom-i-gang`, `veiledning`, `verktøy`, `begrep`, `feilsøking` (`KINDS` i
   `HelpPanel.tsx`, agentens forslag G1 2026-12-20). Portalens `data.ts` har sin egen `KINDS`; en ny
   type må legges til begge steder. Kommandooppslagene står gruppert per kategori i registeret
   (agentens forslag, G3 2026-12-20).

## Sperrelista

`hjelp/sperreliste.txt` lister det som mangler nå, og testen sørger for at den bare krymper:

```
[kommandofil]
# algebra
Forenkle
…
[lagret svar]
# algebra
Forenkle | Forenkle(sqrt(50))
…
```

- Under `[kommandofil]` står oppføringene uten fil i `hjelp/kommandoer/`, under `[lagret svar]`
  eksemplene (`Navn | linje`) uten `.gives`. `#`-linjer er kommentarer (kategorien).
- Testen feiler når noe mangler som ikke står på lista («lag den»), og når noe står på lista som ikke
  mangler lenger («fjern linja»). Ny oppføring eller nytt eksempel i registeret må altså ha fil og svar
  med en gang, eller føres på lista med vilje.
- Når lista er tom (bare de to overskriftene), krever testen full dekning.
- Lista ble fylt 2026-12-20: 245 oppføringer uten kommandofil (alle utenom Løs) og 309 eksempler uten
  lagret svar.

## Testene

Alle ligger i `crates/setika-api/tests/hjelp.rs` og kjøres med
`cargo nextest run -p setika-api --test hjelp` (rundt 2 sekunder). Testen ligger i `setika-api`
fordi `Session::cas_eval` der kjører radene slik appen gjør (samme vei som `examples/rad_runner.rs`),
og fordi registeret ligger i samme crate. Feilmeldingene gir fil og linje.

| Test | Vokter |
|---|---|
| `every_stored_answer_in_the_registry_is_what_the_engine_gives` | Hvert `.gives` er det motoren gir, og ingen gir en feil. |
| `every_answer_in_the_pages_is_what_the_engine_gives` | Sidene: forsiden, kommandoene og feilkodene finnes (kodene i `ui/src/i18n/errors/nb.json`), ingen `cas`-blokk er tom, hver rad gir det blokken sier (alle blokkene på siden i én økt), og lenkene virker. |
| `the_blocks_on_a_page_share_one_session` | Negativ prøve: to blokker som definerer samme navn, gir avvik i blokk 2; med `cas nytt` gjør de det ikke. |
| `every_command_file_belongs_to_an_entry_and_has_the_sections` | Hver fil i `hjelp/kommandoer/` (utenom `_mal.md`) hører til en oppføring og har riktig filnavn, overskriftene og «Se også» er på formen over, og lenkene virker. Ingen to oppføringer får samme filnavn. |
| `the_blocklist_lists_exactly_what_is_missing` (T2) | Sperrelista er nøyaktig det som mangler, og `hjelp/uten-svar.txt` er nøyaktig eksemplene som ikke kan ha svar, hvert med grunn. |
| `bold_text_is_a_name_in_the_app` (T3) | Tekst i fet skrift i `hjelp/**/*.md` er en verdi i `ui/src/i18n/nb.json`, et navn i registeret (også de andre navnene) eller et tegn på svarformknappen (`FORM_SIGN` i `ui/src/components/cas/CasRow.tsx`: `=`, `≈`, `✓`). Unntak står i `hjelp/fet-unntak.txt` med grunn, og et unntak som ikke brukes lenger, feiler. |
| `the_help_follows_the_style_guide` (T4) | I løpende tekst i `hjelp/**/*.md` (også `title:` og `summary:`, ikke `kode`, `$…$` og kodeblokker): ordene «enkelt», «kraftig…», «intuitiv…», «sømløs…», «selvsagt» og «det er bare å»; tankestrek (—); utropstegn; emojier; desimalkomma (siffer, komma, siffer). «Enkelte» er lov. |
| `generated_help_is_current` | `ui/src/generated/hjelp.json` er det eksporten ville skrevet. |

I UI: `ui/e2e/hjelp.test.mjs` (panelet fra menyen og fra `F1`, lenkene i «Se også», smalt vindu,
eksamensmodus, og webappen med eksamensprofil uten nett) og scenarioet «Brukerhjelp» i
`ui/e2e/a11y-scenarios.mjs` (axe med panelet åpent: innholdslista, en veiledning og et oppslag).

## Flere agenter samtidig

- Fordel arbeidet per registerfil (`algebra.rs`, `functions.rs`, `geometry.rs`, …): `.gives` står i
  registerfila, og sperrelista er gruppert i samme rekkefølge. Kommandofilene og sidene er egne filer
  og kolliderer ikke.
- `ui/src/generated/hjelp.json` gir alltid flettekonflikt. Flett den aldri for hånd: ta den ene siden,
  og kjør `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp` etter flettingen.
- Konflikt i `hjelp/sperreliste.txt` (to agenter fjernet linjer ved siden av hverandre): behold
  fjerningene fra begge sider. Testen sier fra om noe ble feil.

## Eksport

```
UPDATE_HJELP=1 cargo test -p setika-api --test hjelp
```

skriver `ui/src/generated/hjelp.json`. Uten miljøvariabelen feiler `generated_help_is_current` hvis
fila er utdatert. Fila redigeres aldri for hånd. Formatet:

- `commands`: alle oppføringene i registeret på bokmål (id, navn, aliaser, kategori, beskrivelse,
  skrivemåter, eksempler, `slug` og `file`: `kommandoer/<slug>.md` eller `null`). Et eksempel med
  lagret svar har `shown`: `{ answer: [{ sign, text, latex }], note, error }`.
- `pages`: per side `id, file, type, title, summary, commands, errors` og `blocks`, én liste per
  `cas`-blokk med `{ input, shown, flipped }` per rad (`flipped` er svaret etter `⇄`, ellers `null`).

Både appen og nettsidene leser denne fila og markdown-filene gjennom `ui/scripts/hjelp.mjs`, som gjør
markdown om til HTML (unified og remark/rehype, matematikken med KaTeX som MathML, samme valg som
`Formula.tsx`) og setter svarene inn fra JSON-en. En kommando med fil får `doc: { answer, limits,
seeAlso }` som HTML. Stemmer en blokk ikke med JSON-en, stopper bygget med beskjed om å kjøre
eksporten.

## I appen

`ui/vite.config.ts` har pluginen `setika-hjelp`, som lager modulen `virtual:hjelp` når appen bygges.
Panelet (`HelpPanel.tsx`, se `docs/design/system/components/Hjelpepanel/`) laster modulen som en egen
chunk første gang det åpnes, og appen henter chunken i bakgrunnen 3 sekunder etter oppstart, så
panelet virker også når nettet forsvinner senere (webappen har ingen service worker). Ingen markdown
leses mens appen kjører. Under «Kommandooppslag» i innholdslista står oppføringene med kommandofil.

Hovedsjekken trenger `pnpm install` i `ui/` for avhengighetene (unified, remark-*, rehype-*).

## På nettet (`/hjelp/`)

Sidene bygges av start-sidebygget i `~/ATSeland/lektorseland_no/portal/setika` (D356), som importerer
`ui/scripts/hjelp.mjs` gjennom aliaset `@setika/` i `astro.config.mjs`. `SETIKA_ROOT=<sti>` peker på en
annen sjekk av SkoleCAS (en worktree); ellers brukes `../../../SkoleCAS/`.

```
SETIKA_ROOT=<sti til SkoleCAS> pnpm -C ~/ATSeland/lektorseland_no/portal build:setika
```

Adressene er `/hjelp/`, `/hjelp/<id>/` og `/hjelp/kommando/<slug>/`. Bare oppføringer med kommandofil
får en side. Utrulling krever brukerens ja (D356).

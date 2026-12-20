# Brukerhjelpen: kilder, eksport og tester

Hvordan hjelpen er bygget. Hvordan den skrives, står i `docs/hjelp-stil.md`. Valgene om hjelpen står i
D356. Det som står under og ikke er i D356, er agentens forslag fra første skive (2026-12-20).

## Hvor teksten bor

| Hva | Hvor | Språk |
|---|---|---|
| Kommandooppslaget: beskrivelse, skrivemåter, eksempler | registeret i `crates/setika-api/src/commands_help/registry/` | nb, nn, en |
| Fakta i oppslaget: «Svaret», «Begrensninger», «Se også» | `Facts` i samme register, satt med `.facts(&…)` på oppføringen | bare nb |
| Lagret svar for et eksempel | `.gives("→ x = 2 ∨ x = 3")` på eksempelet i registeret | tegnet og teksten fra motoren |
| Veiledninger, feilsøking og andre sider | `hjelp/<id>.md` i repoets rot | bare nb |
| Tekst i panelet (knapper, overskrifter) | `ui/src/i18n/{nb,nn,en}.json`, nøklene `guide.*` | nb, nn, en |

Første skive har fakta bare for `Løs`, én veiledning (`hjelp/andregradslikning.md`) og én
feilsøkingsside (`hjelp/ukjent-kommando.md`).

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
- Verdien er resten av linja, uten kommentarer.

Resten er markdown. Matematikk skrives `$…$` eller `$$…$$` og blir MathML med appens KaTeX.
Lenker går bare til en annen side (`[tekst](ukjent-kommando.md)`) eller et oppslag
(`[tekst](kommando:Løs)`); andre lenker og rå HTML avvises når hjelpen bygges. Et oppslag må ha fakta i registeret, ellers
feiler testen (bare oppslag med fakta har en side på nettet).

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

- `→ `, `= `, `≈ `, `≟ ` er en svarlinje: tegnet og svaret som tekst, slik motoren skriver det.
- `Merknad: ` og `Feil: ` er meldingen under raden, ordrett. En feil skal ha koden i `errors:`.
- `⇄` er ett klikk på svarformknappen; svarlinjene etter den gjelder svaret etter klikket.
- Hver blokk er én ny økt, så radene i en blokk kan bygge på hverandre.
- Svarene gjelder CAS (eksakt modus), ikke Kalkulator.

Det som vises, er ikke teksten i blokken, men det motoren ga da `hjelp.json` sist ble skrevet: tegn,
tekst og LaTeX for hvert svar. Blokken er fasiten testen sjekker motoren mot.

## Eksport

```
UPDATE_HJELP=1 cargo test -p setika-api --test hjelp
```

skriver `ui/src/generated/hjelp.json`. Uten miljøvariabelen feiler testen `generated_help_is_current`
hvis fila er utdatert. Fila redigeres aldri for hånd. Formatet:

- `commands`: alle oppføringene i registeret på bokmål (id, navn, aliaser, kategori, beskrivelse,
  skrivemåter, eksempler og `facts` eller `null`). Et eksempel med lagret svar har `shown`:
  `{ answer: [{ sign, text, latex }], note, error }`.
- `pages`: per side `id, file, type, title, summary, commands, errors` og `blocks`, én liste per
  `cas`-blokk med `{ input, shown, flipped }` per rad (`flipped` er svaret etter `⇄`, ellers `null`).

Både appen og nettsidene leser denne fila og `hjelp/*.md` gjennom `ui/scripts/hjelp.mjs`, som gjør
markdown om til HTML (unified og remark/rehype, matematikken med KaTeX som MathML, samme valg som
`Formula.tsx`) og setter svarene inn fra JSON-en. Stemmer en blokk ikke med JSON-en, stopper bygget med
beskjed om å kjøre eksporten.

## Testene

`crates/setika-api/tests/hjelp.rs`. Testen ligger i `setika-api` fordi `Session::cas_eval` der kjører
radene slik appen gjør (samme vei som `examples/rad_runner.rs`), og fordi registeret ligger i samme crate.

- `every_stored_answer_in_the_registry_is_what_the_engine_gives`: hvert eksempel med `.gives(…)` kjøres
  i en egen økt, med setup-radene først, og svarlinjene må være like.
- `see_also_names_entries_in_the_registry`: «Se også» peker bare på oppføringer som finnes.
- `every_answer_in_the_pages_is_what_the_engine_gives`: forsiden er gyldig, kommandoene og feilkodene
  finnes (kodene i `ui/src/i18n/errors/nb.json`), hver side har minst én blokk, og hver rad gir de
  svarlinjene, merknaden og feilen som står i blokken.
- `generated_help_is_current`: `hjelp.json` er lik det eksporten ville skrevet.

I UI: `ui/e2e/hjelp.test.mjs` (panelet fra menyen og fra F1, eksamensmodus, og webappen med
eksamensprofil uten nett).

## I appen

`ui/vite.config.ts` har pluginen `setika-hjelp`, som lager modulen `virtual:hjelp` når appen bygges.
Panelet (`HelpPanel.tsx`, se `docs/design/system/components/Hjelpepanel/`) laster modulen som en egen
chunk første gang det åpnes, og appen henter chunken i bakgrunnen 3 sekunder etter oppstart, så
panelet virker også når nettet forsvinner senere (webappen har ingen service worker). Ingen markdown
leses mens appen kjører.

Hovedsjekken trenger `pnpm install` i `ui/` for de nye avhengighetene (unified, remark-*, rehype-*).

## På nettet (`/hjelp/`)

Sidene bygges av start-sidebygget i `~/ATSeland/lektorseland_no/portal/setika` (D356), som importerer
`ui/scripts/hjelp.mjs` gjennom aliaset `@setika/` i `astro.config.mjs`. `SETIKA_ROOT=<sti>` peker på en
annen sjekk av SkoleCAS (en worktree); ellers brukes `../../../SkoleCAS/`.

```
SETIKA_ROOT=<sti til SkoleCAS> pnpm -C ~/ATSeland/lektorseland_no/portal build:setika
```

Adressene er `/hjelp/`, `/hjelp/<id>/` og `/hjelp/kommando/<navn>/` (små bokstaver, æ ø å som ae o a).
Bare kommandoer med fakta får en side på nettet; lenker en side til et oppslag uten fakta, stopper
bygget. Utrulling krever brukerens ja (D356).

## Legge til en side

1. Skriv `hjelp/<id>.md` med forsiden over og minst én `cas`-blokk, etter `docs/hjelp-stil.md`.
2. Kjør `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp`. Feiler en rad, er det motoren eller
   teksten som er feil; rett det som er galt, ikke fasiten for å få testen grønn.
3. Bygg appen (`pnpm -C ui build`) og se siden i panelet.

## Legge til fakta for en kommando

Legg en `const …: Facts` ved oppføringen i registeret og sett `.facts(&…)`. Sett `.gives(…)` på
eksemplene, kjør eksporten og testen. Oppføringen kommer da med under «Kommandooppslag» i panelet og
får en side på nettet.

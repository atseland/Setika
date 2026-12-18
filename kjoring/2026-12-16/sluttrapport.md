# Sluttrapport for langkjøringen 2026-12-16 til 2026-12-17

Skrevet av PL. Mandatet står øverst i `CLAUDE.md`. Valg og begrunnelser står i `logg.md`, og hvert spor har sin fil under `spor/`.

## Ferdig når: status

| Punkt | Status |
|---|---|
| 1. E-punktene fra start (8a0dd1c9) | 43 av 44 er fjernet etter retting med test. E10 står med en rest, som stedfortrederen godtok 2026-12-17 (se under). |
| 2. S11 | Rettet i sporet `ui` (flettet 1a96da56). |
| 3. B33 | Rettet i sporet `cas2` (flettet 3b5820db) og beskrevet i `en-flate.md`. |
| 4. B5 | Kjørt på siste `main` (ed2583c9). App-testene ga 44 av 45 ved 100, 125 og 150 % (den siste gjelder bare Mac), og filvelgeren ble prøvd for hånd. Se `docs/windows-test.md`. Det bare en fysisk maskin kan vise, står i P20. |
| 5. Ingen regresjon | Grønt på ed2583c9: G3 (inkludert e2e:app), full e2e (692 av 700, 0 feil, 8 hoppet over), Linux på hermes (47 av 48, 1 hoppet over) og Windows-VM-en (se B5). Senere commits endrer bare docs og `kjoring/`. |
| 6. Push og sluttrapport | `main` er pushet, og denne fila er siste commit. Kjøringen er stoppet. |

## Bygget og verifisert

Hver fletting gikk gjennom de samme stegene: Astra-review, triage, én rettingsrunde, kontroll fra den andre modellfamilien, og etter flettingen contract, nextest for hele workspacet og push med G3. Detaljene for hver fletting står i `logg.md`.

- **Bølge 1:**
  - `stat` (f5ef404d): fordelinger, regneark og statistikk
  - `geo` (c30ecef3): geometri, skjæring, sampling og histogram
  - `cas` (957eb933): CAS-kommandoer og kanttilfeller
- **Bølge 2:**
  - `fil` (a5d48251): lagring, webapp, PDF, Windows-oppsett og Linux
  - `cas2` (3b5820db): algebra, løsninger, tangenter, asymptoter og B33
  - `ui` (1a96da56): S11, aksene, verktøylinja, skjermleseren, lagring og gjenoppretting
- **Bølge 3:**
  - `cas3` (2d2c486f)
  - `cas4` (cd0c6323)
  - `rest` (595db9a0): blant annet E103, fokus i CAS-feltet
  - `ytelse` (79658f7b): trinnvis utregning av CAS-radene
  - `rest2` (02a67d95)
  - `vektor` (f6b636f4): punkter på implisitte kurver og 3D-vektorer
  - `smaa` (eda97975)
  - `draing` del 1 (c250c8d8) og del 2 (3241cc01)
  - `grader` (7104e897): E114, vinkelenhet i `PunktPå`, og E115, at draing beholder `=`
- **Siste del av kjøringen:**
  - **E116**, et heng på 22–28 s etter åpning av en stor fil, er rettet og målt til 650 ms.
  - **E114**, et galt svar i gradmodus, er rettet. Retningen er stedfortrederens forslag og står slik i `en-flate.md`: et tall uten enhet følger vinkelmodus, og draing og verktøyet skriver `°`.

## E10: resten er godtatt av stedfortrederen

I den store fila (5000 objekter) tar «flytte punkt» i `e2e:ytelse` 105 / 116 ms (median / p95). Før kjøringen var det 203 / 348 ms, og målet var under ca. 50 ms. I vanlige filer tar draing ca. 19 ms.

Dette står igjen per steg:
- motoren, ca. 31 ms, der `ui_snapshot` tar 24
- canvas tegner alle objekter på nytt, ca. 18 ms
- Solid oppdaterer radene, og `marks` i a11y bygges for alle objekter

Stedfortrederen godtok resten 2026-12-17. Begrunnelsen var at det opprinnelige målet i E10 var under 100 ms, at vanlige filer ligger på ca. 19 ms, og at det som står igjen, er arkitekturarbeid. E10 står videre i gjenstar som ytelsesarbeid.

En trinnvis tegneliste ble bygget med differensialtest, men tilbakeført fordi den ikke ga synlig gevinst og gjorde små filer verre. Koden ligger i ced446c7 og cbe669dd. Tallene står i E10 og i `docs/ytelse.md`.

## Ikke verifisert

- **Grader i den ekte appen:** draing og modusbytte er ikke prøvd for hånd. `e2e:app` er grønn, men dekker ikke den flyten.
- **Tegnelista over Tauri:** hva 672 kB per steg koster i den ekte appen er ikke målt.
- **Ytelsestallene:** `e2e:ytelse` er kjørt av sporet `draing` på grenen, ikke på siste `main`.
- **Windows:** sikkerhetskopi og «fil endret utenfra» ble ikke prøvd på nytt på ed2583c9. De ble prøvd på 5c134df8.
- **Statiske kontroller:** flere Astra-reviewer og kontroller bygger på kodelesing, fordi sandkassen hindret testkjøring. PL kjørte testene selv etter hver fletting.

## Nye punkter i gjenstar fra kjøringen

E109, E110, E112, E117 og E118 er mindre funn fra review. Ingen av dem er et galt svar i vanlig bruk, unntatt E117 (raden til et dratt `PunktIAvstand` skrives ikke om), som også fantes på main. E118 har en analyse av hvorfor den lille rettingen ikke holdt.

## Bør sjekkes i appen

- Gradmodus:
  - `PunktPå` på en sirkel
  - dra punktet
  - bytt til radianer og tilbake. Punktet skal stå, og raden skal vise `°`.
- Den store fila: dra et punkt og kjenn etter hvordan 105 ms per steg oppleves (E10).
- Egenskaper for et punkt i radianmodus (E118).

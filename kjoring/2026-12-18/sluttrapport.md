# Sluttrapport for langkjøringen 2026-12-18

PL har skrevet rapporten. Mandatet står øverst i `CLAUDE.md`. Valgene og begrunnelsene står i `logg.md`, og hvert spor har sin fil under `spor/`. Reviewer og kontroller ligger i `review-*.md` og `kontroll-*.md`.

## Ferdig når: status

| Punkt | Status |
|---|---|
| 1. D338–D347 og T34–T38 er bygget og fjernet fra «Neste byggerunde» | Alt er flettet. Tabellen er tom, og T-punktene er fjernet (e82185d8). |
| 2. Stedfortrederen har godkjent skjermbildene | Alle punkter med UI er godkjent, med rettingene som står under. Bildene ligger i `skjermbilder/<punkt>/`. |
| 3. README i designsystemet og i18n | Sporene oppdaterte README-ene for komponentene de endret. Avviket til 36 px knapper står i `Ikonknapp/README.md` og `arbeidsomrader.md`. nb, nn og en har de samme nøklene, også feilkodene (sjekket av PL). |
| 4. Ingen regresjon | Grønt på 7b826d53 (se «Sluttserien»). Den første serien på e82185d8 fant én feil på Windows. Feilen lå i testen, og rettingsrunden tok den. |
| 5. Push og sluttrapport | `main` er pushet. Denne fila er siste commit. Kjøringen er stoppet. |

## Bygget og verifisert

Hver gren gikk gjennom de samme stegene:
1. Astra-review og triage.
2. Én rettingsrunde.
3. En kontroll fra den andre modellfamilien: «er grenen verre enn main?».
4. Ved JA: bare regresjonen rettes, med test.
5. Fletting, regenerert kontrakt, G3 og push ved stedfortrederen.

| Spor | Punkter | Fletting | Kontroll |
|---|---|---|---|
| deloppgave A | Felles bokstavliste, D347 i CAS | add17382 | NEI |
| motor | T34, T35, T36, T38, D345, D344 K1 | 8536b7b4 | JA: to regresjoner fra R4, rettet (K1/K2) |
| besvarelse | D341 (med D347-, D343- og Q28-delene) | eb014cb3 | JA: formel kunne forsvinne ved avbrudd, rettet (ba10ac1a) |
| deloppgave B | D343 i Python, felles `SubtaskBar` | 9a41a2cb | NEI |
| sannsynlighet | D340, D346, bildeposten fra D341 | 3d13a4fe | JA: piltast i feil fane og avrundet p₀, rettet (23a4d67b) |
| flate | D344 (utenom K1), D345 S1/S2 | d6c88721 | NEI |
| data | D338 med T37, D339 | f66f898b | JA: desimalknappene gikk ut fra tom visningstekst, rettet (e6e8c860) |
| klikk | D342 (T7) | f2ed75a7 | JA: fokus ved innsetting (17e2e28c). Feilen ble ikke gjenskapt i appen, men rettingen er beholdt som vakt. |
| windows-esc | Retting fra sluttserien | a0c1cd68 | Ingen kontroll. Endringen gjelder bare testen. |

Viktige rettinger stedfortrederen ba om ved godkjenningen:
- **D338:** R² vises som «–» når den er negativ eller udefinert. D147/Q13 er oppdatert.
- **D339:** verktøylinja ligger på én rad ved 680 px, med 36 px knapper.
- **D342:**
  - K-når: «å» fra KaTeX tegnes riktig i WKWebView.
  - K-øye: Løs-rader uten navn har ikke øye.
  - K-mellomrom: delene av et brutt svar er inline. Det rettet også E127.
- **D344:** V1–V3 og V2b.
- **D340/D346:** S1–S4.

### Sluttserien

Første serie på e82185d8:
- Grønt: G3 (med `e2e:app`, 52), full e2e (740 ok, 0 feil, 8 hoppet over), `smoke:web` (11/11) og Linux (53/54).
- Windows-VM-en ga 49/51 ved 100, 125 og 150 %.
  - «Om Setika» lukket seg ikke på Esc i testen.
  - Årsaken ble påvist i VM-en: WebDriver-pluginen sender syntetisk Esc, og den lukker ikke en `<dialog>` i WebView2 når fokus står på en lenke. Ekte Esc (`keybd_event`) lukker dialogen.
  - Feilen lå altså i testen, ikke i appen.
  - Rettingen gjelder bare testen: den setter fokus på × før Esc.

Ny serie, hele serien på 7b826d53 (den siste koden på `main`):

| Steg | Resultat |
|---|---|
| G3 (fmt, build, clippy, nextest, doc, LP, LU, Chromium/WebKit, `e2e:app`) | Bestått, 157 s |
| Full e2e | 740 ok, 0 feil, 8 hoppet over (748) |
| `smoke:web` | 11/11 |
| Linux (hermes, WebKitGTK) | 53/54, 1 hoppet over (gjelder bare Mac) |
| Windows-VM-en (GitHub-kjøring 50408428849), 1280×800 100 % | 50/51, 1 hoppet over (gjelder bare Mac) |
| Windows-VM-en, 1280×800 125 % | 50/51, 1 hoppet over |
| Windows-VM-en, 1920×1080 150 % | 50/51, 1 hoppet over |

Loggene ligger i `.git/testkjor/`, `.git/linux-e2e/` og i `jobb/` i Windows-mappen på hermes.

## Ikke verifisert

- **Windows:** filvelgeren, sikkerhetskopi og «fil endret utenfra» er ikke prøvd for hånd i denne kjøringen. Det ble sist gjort 2026-12-17.
- **Bredden på verktøylinja i regnearket (D339) ved 680 px** på nn og en er ikke målt. Bare nb er sett på bilde.
- **klikk F1:** feilen kontrollen fant (verdien havner i feil felt når en formel i tekstsvaret hadde fokus sist), ble ikke gjenskapt i Chromium eller WKWebView. Rettingen og testen står som vakt.
- **«Definisjonsmengde …» fra radmenyen på svaret** (rettet i klikk): det er ikke sjekket om feilen fantes på main fra før.
- **besvarelse:** hvordan Safe Exam Browser tegner de nye elementene i `pageImages.ts`, er ikke sett. Bare sidetallet er sjekket i `e2e:web`.
- **Esc med ekte tastatur på Windows:** påvist i VM-en med `keybd_event` (sporet `windows-esc`). Ingen test dekker det. App-testen bruker WebDriver og setter fokus på × før Esc.
- **Esc-handleren for knapper i `Dialog.tsx`** (4b2bc296): det er ikke avklart om ekte brukere trenger den, eller bare WebDriver.
- **Ustabile tester** som ikke er i karantene:
  - a11y-tidstesten `speech_for_many_texts_does_not_grow…` feilet én gang i sporet `data`.
  - En web-lagringstest i sporet `besvarelse`.
  - Begge var grønne i sluttserien.

## Nye punkter i gjenstar fra kjøringen

Alle er mindre funn, og ingen er et galt svar i vanlig bruk.

| Punkt | Hva |
|---|---|
| E119 | Hull i grafen i to kanttilfeller |
| E120 | `Linje`, `Parallell` og `Vinkelrett` som definisjon |
| E121 | Desimaler i `Parallell`/`Vinkelrett` |
| E122 | Ctrl+Z angrer ikke ●/○ |
| E123 | Rå LaTeX ved avbrudd under lasting |
| E124 | Luft rundt figuren i besvarelsen |
| E125 | Angre-blanding i Python, ingen kode går tapt |
| E126 | t/z-kommandoen viser alle sifre |
| E128 | «1 234…» i en smal kolonne |
| E129 | Fokus på GitHub-lenken i «Om Setika» |

## Bør sjekkes i appen

- **Regresjon (D338):** de tre stegene, bla i modellvalget, og «Velg denne modellen» til CAS. Sjekk også Proporsjonal på data der R² ikke sier noe (skal vise «–»).
- **Regnearket (D339):**
  - Desimalknappene på et tomt område. To trykk skal gi to desimaler.
  - Diagramgalleriet og redigering av aksenavn på diagrammet.
- **Klikk på svar (D342):**
  - `Løs(x^2 = 2; x)` i desimalvisning. Klikk på hele svaret og på én løsning.
  - Klikk på et svar mens en formel i tekstsvaret er åpen.
  - Lineær matematikk.
- **Besvarelse (D341):** den lange hvite flaten, automatisk utsnitt i figuren og matte i tekstsvaret (⌘M). PDF-en skal ikke dele en oppgave.
- **Sannsynlighet og Hypotesetest (D340/D346):** bildet i besvarelsen og deloppgavelinja.
- **Windows:** Esc i «Om Setika» og i andre dialoger med ekte tastatur, og om Enter rett etter åpning åpner nettleseren (E129).

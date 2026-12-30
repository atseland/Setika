# Python-kjøringen og grensesnittet

Python-delappen i Setika er et Python-miljø for matematikk i skolen (Trinket-stil): eleven
skriver kode, trykker Kjør og ser utskrift, plott og feil. Alt virker uten nett. Hvordan delappen
henger sammen med dokumentet, lagringen og resten av Setika, står i [python.md](python.md);
lisensene i [lisenser-python.md](lisenser-python.md). Teksten her kommer fra SkolePy (`0449431`),
som ikke vedlikeholdes som eget repo lenger.

## Stack

- **Python:** Pyodide 314 (CPython 3.14) i en Web Worker. Pakkene numpy, matplotlib og scipy
  følger med appen. Pandas lastes lokalt ved import.
- **Grensesnitt:** SolidJS, Vite og TypeScript som resten av Setika.
- **Editor:** CodeMirror 6 med Python-syntaks, navneforslag uten kodemaler og sanntidssjekk med
  Ruff (WASM, lastes først når sjekken trengs).
- **Test:** `ui/e2e/python-*.test.mjs` med Setikas harness (`python-harness.mjs`), i Chromium; `pnpm -C ui e2e:webkit` kjører alle nettlesertestene i WebKit (`E2E_BROWSER=webkit`).

## Python-kjøringen (`ui/src/python/`)

Kjøringen startes først når Python-panelet vises (`Workspace` laster panelet først da); den
startes aldri i bakgrunnen mens en annen delapp står framme.

```
hovedtråd                                   worker
PythonRunner ── postMessage (init, run) ──▶  worker.ts ── Pyodide ── _skolepy.py
                                                            (kilden heter skolepy.py)
             ◀── figure, input, done ─────────┘
             ══ delt minne: utskrift, input-svar og avbrudd (Atomics) ══
```

- **Hver kjøring** får et nytt navnerom (`_skolepy.run`). Moduler blir lastet, så neste kjøring er rask.
- **Utskrift** går gjennom en ringbuffer i delt minne (`outbox.ts`, 128 kB). Workeren sender én
  melding når det er noe å lese, og siden leser høyst hvert 32. ms. Er bufferet fullt, venter
  programmet, så en evig løkke med `print` ikke legger en kø foran siden, og «Stopp» virker med en
  gang. En buffer i workeren selv går ikke: Python kjører synkront, så ingen tidtaker kunne tømt den
  når programmet slutter å skrive (`print` før en lang løkke). Foran hver annen melding fra
  kjøringen (figur, turtle, input, feil og ferdig) står et skille i bufferet, og siden leser aldri
  forbi et skille før meldingen er kommet. Sammen med merker for stdout og stderr holder det
  rekkefølgen programmet hadde. Uten delt minne sendes hver skriving som en melding (`output`,
  `messageWriter.ts`). Workeren kan ikke vente på siden da, så over 20 000 meldinger i sekundet samles
  utskriften, og bare det siste av den sendes. `started` sier hvilken kjøring utskriften er fra.
- **Grenser for utskriften:** resultatfeltet tegner høyst én gang per bilde og holder de siste
  200 000 tegnene (`MAX_CHARS` i `tail.ts`), kuttet ved et linjeskift når det finnes, med
  «Eldre utskrift er fjernet.» øverst. Utskriften som lagres fra kjøringen, har samme grense og samme
  linje. Skjermleseren får et sammendrag når en porsjon er over 20 000 tegn.
- **input()** venter med `Atomics.wait` i workeren; svaret skrives i delt minne fra hovedtråden.
- **Stopp** skriver SIGINT i Pyodides avbruddsbuffer, så Python får `KeyboardInterrupt` uten å
  starte på nytt. Pyodide leser og nuller bufferet uten atomiske operasjoner, så et signal som
  kommer midt imellom, går tapt (4 av 15 forsøk i WebKit); derfor skrives signalet på nytt hvert
  100 ms til kjøringen er ferdig. Venter programmet på input(), avbrytes ventingen. Svarer ikke
  Python innen 2 s (for eksempel inne i en lang numpy-beregning), startes workeren på nytt.
- **Plott:** en egen matplotlib-backend (`skolepy_mpl.py`, lagt som `_skolepy_mpl.py` i workeren) sender PNG (dobbel oppløsning) ved hver
  `show()`, og resten når koden er ferdig. Hver figur får også en språknøytral beskrivelse (type,
  titler, akser), som blir alt-tekst på elevens språk, og dataene til «Send til grafikk» (linjer og
  punktsett med navn, og aksenes utsnitt; se python.md). Plott og tekst vises i den rekkefølgen de kom.
- **Turtle:** Pyodide har ikke tkinter, så `turtle` er vår egen modul (`skolepy_turtle.py`, skrevet
  som `turtle.py` først i `sys.path`) med de funksjonene elevene bruker. Den tegner ikke selv, men
  sender kommandoene i porsjoner (første med en gang, så hvert 50. ms eller 400. kommando, og før
  input()). `turtleScene.ts` animerer dem på et lerret i resultatfeltet i farten fra speed(); speed(0),
  tracer(0), redusert bevegelse og «Vis ferdig» tegner med en gang. Ukjente farger gir
  `TurtleGraphicsError` som i standardmodulen; tastatur og mus (onkey, onclick) er ikke med.
- **Filer:** elevens andre filer (egne moduler og data som .csv og .txt) skrives til arbeidsmappen
  `/home/pyodide/skolepy` før hver kjøring, og programmet kjører der. Egne moduler fjernes fra
  `sys.modules` før hver kjøring, så endringer gjelder. Filer programmet lager eller endrer, sendes
  tilbake: tekstfiler opp til 1 MB blir faner, andre (for eksempel `savefig("graf.png")`) kan lastes
  ned.
- **Feil:** tracebacken viser bare linjer fra elevens kode (hovedprogrammet og egne moduler), og
  linjen markeres i riktig fil i editoren. Feil som først kommer når en figur tegnes, blir vanlige
  feilkort.
- **Pakker** lastes i bakgrunnen: når kjernen er klar (`ready`), laster workeren numpy og matplotlib,
  én om gangen (`preload()` i `worker.ts`, listen `PRELOAD` i `pyodideFiles.ts`). scipy (16 MB) lastes
  først når koden importerer den (KR13). `packages`-meldingen sier hva som er lastet, og
  panelet har det i `data-packages`. Kjør virker straks kjernen er klar. Importerer koden (også i
  egne moduler, via `find_imports`) en pakke som ikke er ferdig lastet, sender workeren `loading` med
  pakkenavnene, venter på den samme lastingen (ingen dobbel lasting) og sender `loading` med tom liste
  når den er over. Statuslinjen og skjermleseren sier «Laster numpy …». Lastingen går utenfor
  kjørekøen, så Stopp virker: runneren sender `cancel`, avslutter kjøringen som stoppet med en gang og
  lar lastingen gå ferdig; koden kjøres ikke. Pakker som ikke er med, gir en vanlig
  `ModuleNotFoundError`; låsefila inneholder bare pakkene som følger med.
- **Oppvarming av matplotlib:** når matplotlib er lastet, kjører workeren
  `warm_matplotlib()` i `skolepy.py` i kjørekøen: `import matplotlib.pyplot`, backenden settes opp,
  og en figur med tekst tegnes til PNG (samme oppløsning som `show()`) og gjennom beskrivelsen, «Send
  til grafikk»-dataene og Lettlest-oppsettet. Figuren lukkes uten å sendes, utskrift og advarsler
  forkastes, og `rcdefaults()` kjøres. En kjøring som kommer imens, står i køen og venter. Har en
  kjøring alt importert pyplot, hoppes oppvarmingen over. Elevens filer er holdt utenfor: under
  oppvarmingen er arbeidsmappen tatt ut av `sys.path` og elevens moduler ut av `sys.modules`, så en
  egen `cycler.py` ikke blir en del av matplotlib (`scripts/python-warm.test.mjs`). Når den er ferdig, sender workeren `warmed`
  (panelet: `data-warmed="true"`). Stopp under oppvarmingen: avbruddet skrives på nytt hvert 100 ms
  og treffer elevkoden når den starter; varer oppvarmingen over 2 s (ikke sett), startes workeren på
  nytt som ved annen kode som ikke svarer. Målt i Chromium (e2e-harnessen, eksempelprogrammet, fra
  Kjør til input() spør, fem kjøringer, median, 2026-12-17):

  | | før | etter |
  | --- | --- | --- |
  | Første kjøring, alle pakker lastet | 822 ms | 110 ms |
  | Kjør straks Python er klar | 811 ms | 810 ms |
- **Brukt tid:** «Ferdig på» og den løpende tellingen regner bare tiden programmet selv bruker;
  tiden det venter på svar fra eleven (input()) trekkes fra, og tellingen står stille imens.
- **Adressen:** settet ligger under `pyodide/<nøkkel>/`, der nøkkelen er de 16 første tegnene i en
  sha256 av låsefila og kjernefilene etter py-compile. Settet kopieres fra arbeidsområdet `site` i
  mellomlageret til `<versjon>/<nøkkel>/`, som skrives ferdig én gang, kontrolleres mot nøkkelen og
  aldri røres igjen (et annet arbeidstre kan bytte ut `site`, men ikke en nøkkelmappe; gamle
  nøkkelmapper ryddes ikke). `ui/public/pyodide/<nøkkel>` er en symlenke dit, `vite build` kopierer den til `dist/pyodide/<nøkkel>/` (og `dist-web`), og appen
  bygges med nøkkelen (`ui/vite.config.ts`, `ui/src/python/pyodideUrl.ts`). `vite build` feiler hvis
  innholdet ikke svarer til nøkkelen. Nytt innhold gir ny
  adresse, så webserveren kan hurtigbufre filene for alltid (se webapp.md).
- **Forhåndskompilert til .pyc:** `ui/scripts/fetch-pyodide.mjs` kjører `precompile.py` med
  pyodide-build 0.39.4 via `uv run` og Python 3.14. Resultatet skrives i en egen mappe slik
  at Windows kan holde inndatafilene åpne under kompileringen.
  Hjulene og `python_stdlib.zip` får `.pyc` i stedet for `.py`, de rene Python-hjulene får nytt navn
  (`cp314-none-any`) og låsefila skrives på nytt med nye sjekksummer. Uten uv brukes settet
  ukompilert, med en advarsel. Målt (Node, samme maskin, tre kjøringer hver, medianer, ms):

  | | før | etter |
  | --- | --- | --- |
  | `loadPyodide` (kjernen) | 780 | 200 |
  | numpy: `loadPackage` / `import` | 130 / 190 | 100 / 45 |
  | matplotlib: `loadPackage` / `import matplotlib.pyplot` | 190 / 940 | 210 / 210 |
  | scipy: `loadPackage` / `import scipy.stats, scipy.optimize` | 545 / 1220 | 565 / 350 |
  | Sum | ca. 3,9 s | ca. 1,7 s |
  | Settet på disk (byte, kjerne og pakker) | 40,7 MB | 48,2 MB (+7,5 MB) |
  | `ui/dist/pyodide` (`du`) | 44 MB | 52 MB |

  I Chromium (e2e-harnessen, fire kjøringer): fra Python-fanen åpnes til Kjør er klar ca. 0,32 s, og
  til alle tre pakkene er lastet ca. 1,15 s. I selvtesten i WKWebView (macOS) tok første import av
  numpy, matplotlib og scipy 47, 487 og 838 ms (var 0,3, 1,2 til 3,4 og 1,7 til 5,5 s).

## Grensesnittet (`ui/src/components/`)

Panelkomponentene ligger i
`ui/src/components/python/Python*.tsx` og `python*.ts`; hjelpefiler uten tilhørighet til én komponent
(`announcer.ts`, `consoleModel.ts`, `figureText.ts`, `sheetImage.ts`, `turtleScene.ts`) ligger i
`ui/src/python/`:

- **`PythonPanel`** setter sammen delene og eier tilstanden: Gjør klar ◌, Klar ○, Kjører ◐,
  Venter på svar ▸, Ferdig ✓, Feil ! og Stoppet ■ (`data-phase` på panelet).
- **`PythonRunStrip`**: faste Kjør- og Stopp-knapper. Den som ikke kan brukes, er `aria-disabled`.
  «Kopier som bilde» tegner arket på nytt på et lerret (`sheetImage.ts`), alltid lyst og uten
  knapper; er koden endret siden kjøringen, heter knappen «Kjør og kopier». Uten utklippstavle
  lagres bildet som fil.
- **`PythonSendDialog`**: «Send til grafikk» ved hver figur med data (se python.md).
- **`PythonFileMenu`**: «Program» med «Åpne .py …» og «Eksporter som .py …».
- **`PythonDocumentBar`**: filnavn, lagringstilstand, skriftstørrelse (gjelder kode og resultat) og
  **`PythonViewMenu`** (Visning): Storskjerm, plassering, linjebryting, sanntidssjekk, navneforslag,
  nøkkelord og hvor mye skjermleseren leser. Valgene ligger i `components/python/pythonSettings.ts` og huskes (se python.md).
  Storskjerm har egen husket skriftstørrelse, tykkere markør og bryter alltid linjene.
- **`PythonSplitter`**: skillelinjen side ved side; dras, eller flyttes med piltaster (Home/End til
  ytterpunktene, Enter til midten). Andelen huskes.
- **`PythonEditor`** (CodeMirror 6): fem syntaksfarger, feillinjen med merke i margen, Esc og
  deretter Tab går ut av editoren. Navneforslag fra `components/python/pythonCompletion.ts`: etter 200 ms pause, fra
  to tegn, aldri i tekst, kommentarer eller etter tall, Tab velger og Enter gir ny linje,
  Escape lukker til neste ord, høyst seks forslag, nøkkelord bak én bryter, aldri kodemaler.
  Etter punktum kommer forslag bare for importerte moduler (`np.lin` gir `linspace`, også
  undermoduler som `np.random.`): importene leses fra syntakstreet, og navnelistene
  (`components/python/pythonMembers.json`, lages med `pnpm members` fra Pyodide) lastes først når de trengs. Navnene
  fra oppslaget (`components/python/pythonHelp.json`) står først.
  Sanntidssjekk fra `components/python/pythonLint.ts`: Ruff med bare regler for reelle feil (syntaks, ukjente navn,
  break/continue/return på feil sted, `is` mot tall eller tekst), etter 1 s pause og aldri på linjen
  markøren står i. Norsk tekst når feilen er kjent, Ruffs melding alltid i parentes. F8 går til neste
  merknad og leser den opp.
- **`PythonConsole`**: resultatet som én liste av elementer (tekst, svar, figur, feilkort,
  sluttlinje) med merker i margen. Svarfeltet for input() står i arket og heter det ledeteksten sier;
  har eleven rullet opp, viser en knapp at programmet venter på svar. Arket merkes når koden er
  endret etter kjøringen. Figurene har Kopier og Lagre, og alt-tekst fra backenden
  (`figureText.ts`: type, antall kurver/punkter/søyler, titler, forklaring og akser).
- **`PythonFileTabs`**: programmet og de andre filene som faner over editoren (piltaster mellom
  fanene). «Ny fil» lager en tom fil eller henter en fra maskinen (.py, .csv, .txt, .tsv, .json,
  .dat, opptil 1 MB); sletting krever bekreftelse. Hver fil har sin egen editortilstand med
  angrehistorikk; datafiler får ingen Python-farger, forslag eller sanntidssjekk. Filene lagres i
  dokumentet (`ui/src/python/store.ts`, se python.md).
- **`PythonTurtle`**: lerretet for turtle, med alt-tekst (antall streker, fylte figurer, prikker og
  tekst) når tegningen er ferdig, og Kopier og Lagre som for plott.
- **`PythonErrorCard`** og **`components/python/pythonErrors.ts`**: norsk tittel og råd for de vanligste feilene,
  Pythons egen melding alltid med, «Gå til linje» når feilen er i elevens program (ikke i en fil programmet har laget). Ukjente feil får bare originalmeldingen.
- **`announcer.ts`**: skjermleserkanalen. Resultatfeltet er en navngitt region, ikke en live
  region; utskriften leses i porsjoner (400 ms stillhet, senest 2 s) og oppsummeres over 5 linjer
  eller 400 tegn. Feil går til `role="alert"`.
- **Tastatur**: Ctrl/⌘+Enter og Shift+Enter kjører, Ctrl/⌘+. stopper, F6/Shift+F6 bytter mellom
  editor, kjørestripe og resultat, Alt+F8 går til feillinjen, F8 til neste merknad.
- **`components/python/pythonHelp.json`** (lest av `pythonModules.ts`): innholdet til Python-kategorien i Setikas
  kommandohjelp (F1): 61 oppføringer med hele eksempelprogrammer på nb, nn og en.
  `ui/e2e/python-help.test.mjs` kjører hvert eksempel. F1 i editoren åpner kommandohjelpen med Python-kategorien (se python.md).

## Delt minne

`SharedArrayBuffer` krever et cross-origin-isolert vindu (COOP `same-origin` og COEP
`require-corp`). WKWebView (Tauri på macOS) mangler den globale `SharedArrayBuffer` selv da, men
`new WebAssembly.Memory({ shared: true }).buffer` gir en ekte delt buffer med `Atomics`
(`ui/src/python/shared.ts`). Uten isolering virker kjøringen fortsatt: input() gir en tydelig
`RuntimeError`, og Stopp starter Python på nytt.

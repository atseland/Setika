# Setika

Setika er en norsk CAS- og matteapp for elever og lærere på 10. trinn og i videregående skole: desktop for Mac,
Windows og Linux, og en webapp på https://cas.lektorseland.no/app/. Den skal gi riktige svar, aldri et galt svar som
ser riktig ut, og være enkel å bruke i undervisning, på prøver og eksamen.

Denne fila gjelder alle kodeagenter (Claude Code, Codex, Gemini i Antigravity og andre) og menneskene som styrer
dem. Bidrar du utenfra, les også [CONTRIBUTING.md](CONTRIBUTING.md). Skriv på norsk (bokmål) i kode-kommentarer,
docs, commit-meldinger og PR-er, som resten av repoet.

**Ord:** *du* er agenten som leser dette. *Eieren* er Aleksander, som eier repoet og tar valgene. *Eleven* og
*læreren* er dem som bruker appen.

## Fasen nå

Appen er ferdig bygget (eierens valg 2026-12-19). Arbeidet er å rette kjente feil, rydde kodebasen uten å endre det
eleven ser, rette det brukerne finner, og oppfylle kravene i [docs/udir-krav.md](docs/udir-krav.md). Foreslå ikke nye
funksjoner, med ett unntak (eierens valg 2026-12-24): det som mangler for å løse eksamensoppgaver eller oppgaver
fra pensum, bygges nå. Trenger en retting ny UX som ikke er liten, spør eieren først.

## Det som aldri forhandles

- **Riktighet.** Gi heller en feilmelding enn et svar du ikke er sikker på. Rett årsaken på laveste lag, også i
  nærliggende tilfeller, ikke bare eksempelet. En smal retting er bedre enn ny logikk; en feilkode er ofte best.
- **Eleven eier matematikken (D368).** Appen tilrettelegger for det som er appens eget: syntaks, navn, kommandoer
  og regler vi har laget. Der hjelper den gjerne, med fullføring, å lukke en parentes eleven har åpnet, rett-knapp
  og beskjed når et navn er opptatt (D367). Den teoretiske kunnskapen eleven skal ha, fyller den aldri inn:
  begreper, egenskaper, begrensninger og tolkning. Asymptoter tegnes ikke (D345), svarsetningen skriver eleven
  (D189), og parentesen rundt et uttrykk eleven henter inn, setter eleven selv (D342). Test: ville
  eleven trengt å vite dette uten appen? Ja: appen svarer på det eleven ba om, eller gir en feil, og lar eleven
  tenke. Nei: appen viser veien.
- **Clean room.** Kopier aldri kode, tekst, ikoner eller ressurser fra GeoGebra.
- **Repoet er offentlig.** Oppgavetekster, tall og fasiter fra NDLA, lærebøker, eksamenssett.no og Udirs eksamener
  skrives aldri inn, heller ikke i tester. Bare antall og kommandonavn. Ingen hemmeligheter eller personopplysninger.
- **Desimaltegnet er punktum** i inndata og visning. Ikke spør om det. Komma skiller argumenter i CAS (D80); `;`
  skiller tilleggsvalg i noen kommandoer (`Asymptote(f; x)`) og argumenter i regnearket, som i Excel.
- **Gangetegn (D357):** ganging uten tegn er lov bare der den er entydig (`2x`, `2(x+1)`, `(x+1)(x-1)`, `2πr`,
  `xe^x`, `ax`). Et navn rett foran `(` som ikke er en funksjon (`a*(x+1)`), krever `*` og gir ellers feil med
  rett-knapp. Ingen bokstavlister eller gjetting. Detaljer i [docs/inntasting.md](docs/inntasting.md).
- **Ingen bakoverkompatibilitet.** Et formatbytte kan gjøre eldre filer uleselige, og det er greit. Ikke skriv kode,
  tester eller docs for å lese eldre format, navn eller oppsett, og fjern slike spor du finner. (Å bevare ukjente
  felt fra nyere filer er framoverkompatibilitet og gjelder ikke.)
- **Eksamensmodus.** Featuren `e2e-webdriver` skal aldri med i et bygg som sendes ut. Start aldri Safe Exam Browser
  på maskinen du arbeider på; kiosk-modus tar over maskinen.
- **Prosesser stoppes på PID** du selv har lagret, aldri med `pkill` eller `killall` på navn. Andre agenter og
  eierens app kan kjøre på samme maskin.

## Kom i gang

Verktøy og versjoner står i [README.md](README.md) og `mise.toml` (`mise install`); Rust er låst i
`rust-toolchain.toml`. `pnpm -C ui install`, så `cargo tauri dev` starter appen. `pnpm -C ui dev` viser bare
grensesnittet i nettleseren, uten motoren, så alle kommandoer feiler der.

## Hvor koden ligger

Les [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) først, og så dokumentet for området du endrer:

| Område | Les |
|---|---|
| Inntasting, navn, gangetegn, punkt og vektor | [inntasting.md](docs/inntasting.md) |
| CAS-loggen og grafikken, 2D og 3D | [en-flate.md](docs/en-flate.md), [to-flater.md](docs/to-flater.md), [kjeglesnitt-og-3d.md](docs/kjeglesnitt-og-3d.md) |
| Oppgaver, besvarelse og PDF | [besvarelse.md](docs/besvarelse.md) |
| Regresjon | [regresjon.md](docs/regresjon.md) |
| Python | [python.md](docs/python.md), [python-kjoring.md](docs/python-kjoring.md), [python-selvtest.md](docs/python-selvtest.md) |
| Eksamensmodus, SEB og TAO | [eksamensmodus.md](docs/eksamensmodus.md), [tao.md](docs/tao.md) |
| Webappen og drift | [webapp.md](docs/webapp.md), [drift.md](docs/drift.md), [utrulling.md](docs/utrulling.md) |
| Universell utforming og skjermleser | [universell-utforming.md](docs/universell-utforming.md) |
| Ytelse | [ytelse.md](docs/ytelse.md) |
| Hjelpen | [hjelp.md](docs/hjelp.md), [hjelp-stil.md](docs/hjelp-stil.md) |
| Riktighet og benkene | [riktighet.md](docs/riktighet.md) |
| Krav fra Udir, personvern | [udir-krav.md](docs/udir-krav.md), [personvern.md](docs/personvern.md) |
| Linux og Windows | [linux-test.md](docs/linux-test.md), [windows-test.md](docs/windows-test.md) |
| Utseende og komponenter | [design/system/](docs/design/system/README.md) |

- **Backend er Rust**: Cargo-workspace i `crates/` og `src-tauri/`. `ui/` (SolidJS) er bare visning og sender
  inndata videre; logikk hører hjemme i Rust.
- **Kommandonavn** står bare i registeret `crates/setika-expr/src/commands.rs` (`COMMANDS`).
- **Feilmeldinger er koder** (`msg!`) med tekster bare i `ui/src/i18n/errors/{nb,nn,en}.json`. `cargo test` feiler
  på manglende og ubrukte koder.
- **Annen tekst i grensesnittet** står i `ui/src/i18n/{nb,nn,en}.json`. Alle tre språk endres sammen.
  `ui/scripts/check-i18n.mjs` (i `pnpm -C ui build`) feiler på manglende tekst og på nynorsk lik bokmål;
  `ui/src/i18n/nn-lik-nb.json` lister nynorsktekstene som er godkjent like bokmål («Avbryt»).
- **Genererte filer** i `ui/src/generated/` redigeres aldri for hånd. Endres kommandoer eller DTO-er:
  `UPDATE_TS=1 cargo test -p setika-api --test contract`.
- **Designsystemet** i `docs/design/system/` beskriver appen; kilden er `ui/src/design/*.css` og
  `ui/src/components/common/Icon.tsx`. Endrer du UI, oppdaterer du komponentens `README.md` i samme commit.
- **Hjelpen** for elever og lærere: registeret i `crates/setika-api/src/commands_help/registry/` og sidene i
  `hjelp/` (se [docs/hjelp.md](docs/hjelp.md)).

## Rette en feil

1. **Gjenskap den først.** CAS-rader kjøres slik appen gjør med
   `cargo run -p setika-api --example rad_runner < saker.jsonl`, én sak per linje:
   `{"id": "a", "rows": [{"input": "Løs(x^2 = 4)"}], "degrees": true}` (flere valg øverst i
   `crates/setika-api/examples/rad_runner.rs`). Ellers e2e eller den ekte appen.
2. **Skriv en test på laveste lag** som feiler uten rettingen, og sjekk at den gjør det.
3. **Sjekk rettingen der feilen ble sett** (den ekte appen, webappen eller nettleseren), ikke bare i en proxy.
   Ytelse måles i det eleven ser (`pnpm -C ui e2e:ytelse` eller den ekte appen), ikke bare i motoren.
4. **Tenk på alle stedene appen kjører**, og si hvilke du har sjekket: desktop i WKWebView (macOS), WebView2
   (Windows) og WebKitGTK (Linux); webappen (wasm); eksamensprofilen og SEB; TAO; nb, nn og en; hjelpen; skjermleser
   og tastatur.
5. **Rapporter kort:** årsak, retting, hva som er sjekket og hva som ikke er det.

## Før commit

- `cargo fmt --all` og `pnpm -C ui format` (Biome; `pnpm -C ui build` feiler på uformatert kode).
- `cargo clippy --workspace --all-targets -- -D warnings` og `cargo check --workspace --all-targets`.
- `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for cratene du har endret (nextest kjører ikke
  doc-tester).
- `pnpm -C ui build`, som også kjører lint (oxlint) og designsjekken. Lint-regler slås bare på som `error`.
- **Hjelpen følger koden.** Endrer du noe eleven ser eller kan gjøre (kommandoer, verktøy, menyer, feilmeldinger,
  svarform), oppdaterer du hjelpen i samme commit etter [docs/hjelp-stil.md](docs/hjelp-stil.md). Skriv bare det som
  endret seg. `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp` kjører eksemplene mot motoren og skriver
  `ui/src/generated/hjelp.json` på nytt.

## Tester

Mer i [docs/TESTING.md](docs/TESTING.md).

- **Kjør bare det endringen berører.** `pnpm -C ui affected` sier hvilke e2e-filer og om `smoke` trengs; kjør dem med
  `pnpm -C ui e2e:files e2e/<område>.test.mjs …`. Ren UI-logikk: `pnpm -C ui unit`. Python uten UI:
  `pnpm -C ui python:core`. Endringer bare i CSS, tekst eller docs trenger ingen e2e.
- **Hele suiten** (`pnpm -C ui e2e`) kjøres ikke av agenter med mindre eieren ber om det.
- **Den ekte appen:** `pnpm -C ui e2e:app` når endringen gjelder `src-tauri/`, 3D/WebGL eller noe som kan oppføre seg
  annerledes i WKWebView.
- **Webappen:** `pnpm -C ui smoke:web` og `pnpm -C ui e2e:web e2e/<fil>.test.mjs …` når endringen gjelder
  `crates/setika-web`, `ui/src/web/` eller transportveien.
- **En ustabil test** gjenskapes med `pnpm -C ui e2e:stress --file <område> --runs 5`, og rettes før noe flettes.
- **Test også det som skjer etterpå:** redigering, sletting, tomme verdier og null, ikke bare at noe blir laget.

## Beslutninger, åpne punkter og dokumentasjon

- **Eierens valg** står i [docs/beslutninger.md](docs/beslutninger.md). Søk der før du spør eieren; et valg som står
  der, er tatt. Bare eieren kan endre et valg. Endres det, skrives raden om i samme commit, og historikken står i git.
- **Åpne punkter** (kjente feil, uprøvde kontroller, ting som venter) er issues på GitHub:
  https://github.com/atseland/Setika/issues. Etikettene `feil`, `galt svar`, `uprøvd`, `senere` og `venter på eier`
  sier hva slags punkt det er. En PR eller commit som retter et punkt, skriver `Closes #n`; GitHub lukker issuen bare med de engelske ordene.
- **`docs/`** er for regler og grunnene til dem, avveininger på tvers av deler, og feller som er vanskelige å se i
  koden. Leser du koden og får svaret, hører det ikke hjemme i docs. Når en regel endres, skrives teksten om; legg
  ikke til en ny beretning ved siden av den gamle.
- **Commit ikke planer, research-notater, kjøringslogger eller kladd.** De hører hjemme utenfor repoet, eller i
  mapper `.gitignore` holder ute.

## Pull requests

Alle endringer fra andre enn eieren går gjennom en pull request mot `main`, etter
[CONTRIBUTING.md](CONTRIBUTING.md). Lag ikke en PR uten at den som styrer deg, har bedt om det.

**Push og utrulling.** Push aldri til `main` og rull aldri ut uten at eieren har sagt ja i samtalen eller i sitt
lokale oppsett. Eieren har egne regler i `CLAUDE.local.md`, som ikke er i git. Arbeider du for eieren i en worktree
der fila mangler, les den i hovedcheckouten (den første i `git worktree list`).

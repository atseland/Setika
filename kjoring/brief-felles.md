# Felles brief for sporene (skrevet av PL)

Les dette, mandatet øverst i `CLAUDE.md` (det går foran «Fra før kjøringen»), `kjoring/plan.md`,
`docs/udir-krav.md` og `docs/ARCHITECTURE.md` for ditt område før du endrer noe. Den egne briefen fra PL sier hvilke
krav og filer du eier.

## Mål

Hvert krav du får, skal oppfylles slik `docs/udir-krav.md` og eierens valg D350–D354 i `docs/beslutninger.md` sier,
i vanlig bruk og i nærliggende tilfeller. Byggingen skal være fullstendig: rett årsaken, ikke bare eksempelet. Et galt
svar som ser riktig ut er verst. Webappen skal være uendret for elever som ikke har valgt en eksamensprofil.

- Det som er merket «brukerens valg» eller har et D-nummer, står. Det som er agentens forslag i `udir-krav.md`, kan du
  presisere når det gjør kravet mer oppfylt; skriv avviket og grunnen i rapporten, så fører PL det i loggen.
- Det kravet lar stå åpent, avgjør du selv og fører i docs der andre finner det, merket som ditt forslag.
- Står det [docs] eller «ikke sjekket» i kravet, sjekker du det i koden eller den levende appen før du bygger på det.
- Ingen nye funksjoner som ikke trengs for et krav. Ny UX som ikke er liten og ikke dekkes av kravene: stopp og
  skriv det i rapporten.
- Ingen bakoverkompatibilitet: skriv ikke kode, tester eller docs for å lese eldre filformat eller gamle navn.
- Mer kode må kunne forsvares med et krav, en test som feiler uten den, eller en måling.

## Arbeidsgang

1. Gjenskap feil før retting: `cargo run -p setika-api --example rad_runner < saker.jsonl` (kjører radene slik appen
   gjør; formatet står i `crates/setika-api/examples/rad_runner.rs`), en test eller i appen.
2. Test på laveste lag som feiler uten endringen (sjekk at den feiler først). Nye brukerflyter får e2e.
3. Før commit, i worktreen: `cargo fmt --all`, `pnpm -C ui format`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for berørte crates, `cargo check --workspace --all-targets`,
   `pnpm -C ui build` når UI er endret, `pnpm -C ui unit` for ren UI-logikk, og
   `UPDATE_TS=1 cargo test -p setika-api --test contract` når kommandoer eller DTO-er er endret.
   E2e: `pnpm -C ui affected` sier hvilke filer; kjør dem i én kommando i forgrunnen (Bash-timeout 600000):
   `pnpm -C ui e2e:files e2e/<fil>.test.mjs …`. Kode 75 betyr at køen er full; prøv igjen senere, aldri utenom køen.
   `pnpm -C ui e2e:app` når endringen gjelder `src-tauri/`, 3D/WebGL eller WKWebView; `pnpm -C ui smoke:web` og
   `e2e:web e2e/<fil>.test.mjs` når den gjelder webappen. Aldri hele suiten. Verktøyene for å se appen selv står i
   mandatet («Roller og fullmakter») og `docs/TESTING.md`; «ikke sett i appen» godtas bare med verktøyet som manglet.
4. **Skjermbilder** når du endrer UI: ta dem av det ferdige i den ekte appen, lyst tema
   (`pnpm -C ui skjermbilder:app [mappe]`, valg i `ui/e2e-app/ui-review.mjs`), eller i webappen med `agent-browser`.
   Legg dem i `kjoring/skjermbilder/<krav>/` (for eksempel `KR1/`). Dette er en del av «ferdig når».
5. **Docs i samme commit:** endrer du en komponent i designsystemet, oppdaterer du dens `README.md` i
   `docs/design/system/`. Nye eller endrede tekster står i alle tre `ui/src/i18n/{nb,nn,en}.json`.
6. Commit ofte, med norsk melding, og bare filer du har endret (aldri `git add -A`). Oppdater
   `kjoring/spor/<spor>.md` ved hver commit: ferdig (stier, kommandoer, testnavn), pågår, avtaler med PL, forkastede
   veier med grunn, neste handling. Ferdig arbeid står aldri som ventende.
7. Når alt er gjort: flett inn `main` (`git merge main`), kjør de berørte testene igjen, commit, meld til PL, og kjør
   `cargo clean` i worktreen til slutt.

## Regler

- Rør bare filer briefen og `kjoring/plan.md` gir deg. Trenger du en fil et annet spor eier, en ny kommando i
  `commands.rs` eller en DTO-endring du ikke eier: skriv det i rapporten og løs det du kan uten.
- Tekster og feilkoder: se «Delte filer» i `kjoring/plan.md`. Rediger aldri `ui/src/generated/` for hånd.
- `docs/gjenstar.md` og statuskolonnen i `docs/udir-krav.md` rører du ikke; PL fører dem. Finner du en ny feil
  utenfor briefen, skriv den i rapporten.
- Repoet er offentlig: oppgavetekster og tall fra NDLA, lærebøker, eksamenssett.no og Udirs eksamener skrives aldri inn
  i repoet, heller ikke i tester, commit-meldinger eller `kjoring/`. Bare antall, fag, årganger og kommandonavn.
  Ingen hemmeligheter. Clean room: ingenting fra GeoGebra.
- **Krever ja** (gjør det ikke, skriv det i rapporten): push av noe som helst, `git push --no-verify`, endringer på
  serveren (Caddy, `publish-setika.sh`, nye adresser på cas.lektorseland.no, nytt domene), utrulling, kontoer,
  sertifikater, innsending til appbutikker, sletting av data som ikke kan gjenskapes, endringer i `CLAUDE.md`.
- Prosesser stoppes på lagret PID, aldri `pkill`/`killall`. Ingen globale installasjoner, og installer ikke pakker i
  en worktree andre spor bruker. Ikke `--release` uten at kravet trenger det. Safe Exam Browser startes aldri på
  macen. Featuren `e2e-webdriver` kommer aldri med i et bygg som sendes ut.
- Windows-VM-en og hermes: bare når den egne briefen gir deg dem.
- Subagenter (Haiku eller Sonnet) kan lese og søke for deg, men kjører ikke e2e og aldri med effort `max`.
  Står du fast, spør `advisor` (Fable).
- Etter en komprimering: les `kjoring/spor/<spor>.md` først. Mangler noe der, spør `traad-leser` om det står i din
  T3-tråd før du gjør arbeid på nytt.

## Rapport til PL (siste melding)

Delt i **gjort** (per krav: hva, testnavn, commit, skjermbilder, foreslått status «oppfylt», «tilrettelagt» eller
«kan ikke oppfylles i repoet» med bevis [kode], [kjørt] eller skjermbilde), **utelatt** (med grunn) og
**ikke verifisert** (med verktøyet som manglet), med funn merket [kode] eller [docs], og det som krever eierens ja.
Siste linje: gren, siste commit-hash, og testkommandoene med resultat og sti til loggen under `<git-common-dir>/testkjor/`.

## Ferdig når

- Hvert krav i briefen er oppfylt med test på laveste lag som feilet før endringen og e2e for nye brukerflyter, eller
  står under «utelatt» eller «kan ikke oppfylles i repoet» med grunn.
- fmt, clippy, nextest og doc-tester for berørte crates, `cargo check --workspace --all-targets`, `pnpm -C ui build`
  (ved UI-endring), contract-testen (ved DTO/kommando) og de berørte e2e-filene er grønne etter at `main` er flettet inn.
- Skjermbilder ligger i `kjoring/skjermbilder/<krav>/` for hvert krav med UI.
- README i designsystemet og tekstene på nb, nn og en er oppdatert; docs som beskriver oppførselen er oppdatert;
  åpne punkter i docs står fortsatt åpne.
- `kjoring/spor/<spor>.md` er oppdatert, og `cargo clean` er kjørt.

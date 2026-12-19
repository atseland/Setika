# Felles brief for sporene (skrevet av PL)

Les dette, mandatet øverst i `CLAUDE.md` (det går foran «Fra før kjøringen»), `kjoring/plan.md` og
`docs/ARCHITECTURE.md` for ditt område før du endrer noe. Den egne briefen fra PL sier hvilke punkter og filer du eier.

## Mål

Hvert punkt du får, skal virke slik beslutningen i `docs/beslutninger.md` sier, i vanlig bruk og i nærliggende
tilfeller. Ingen halve løsninger, ingen nye feil. Et galt svar som ser riktig ut er verst. Utkastene i
`docs/design/utkast/` viser det som ble godkjent; der utkast og beslutning er uenige, gjelder beslutningen.

- Det som er merket «brukerens valg», står. Det som er merket «agentens forslag», kan du avvike fra når det gir
  bedre UI/UX; skriv avviket og grunnen i rapporten, så fører PL det i loggen.
- Det beslutningene lar stå åpent, avgjør du selv og fører i docs der andre finner det, merket som ditt forslag.
- Står det «ikke sjekket» i beslutningen (for eksempel Alt+↑ i MathLive, Skjæring med y-aksen), sjekker du det i
  koden før du bygger på det.
- Ingen bakoverkompatibilitet: skriv ikke kode, tester eller docs for å lese eldre filformat eller gamle navn.
- Mer kode må kunne forsvares med et punkt i briefen, en test som feiler uten den, eller en måling.

## Arbeidsgang

1. Gjenskap feil før retting: `cargo run -p setika-api --example gap_runner < saker.jsonl` (formatet står i
   `crates/setika-api/examples/gap_runner.rs`), en test eller i appen.
2. Test på laveste lag som feiler uten endringen (sjekk at den feiler først). Nye brukerflyter får e2e.
3. Før commit, i worktreen: `cargo fmt --all`, `pnpm -C ui format`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for berørte crates, `cargo check --workspace --all-targets`,
   `pnpm -C ui build` når UI er endret, `pnpm -C ui unit` for ren UI-logikk, og
   `UPDATE_TS=1 cargo test -p setika-api --test contract` når kommandoer eller DTO-er er endret.
   E2e: `pnpm -C ui affected` sier hvilke filer; kjør dem i én kommando i forgrunnen (Bash-timeout 600000):
   `pnpm -C ui e2e:files e2e/<fil>.test.mjs …`. Kode 75 betyr at køen er full; prøv igjen senere, aldri utenom køen.
   `pnpm -C ui e2e:app` når endringen gjelder `src-tauri/`, 3D/WebGL eller WKWebView. Aldri hele suiten.
4. **Skjermbilder** når du endrer UI: ta dem av det ferdige i den ekte appen, lyst tema
   (`pnpm -C ui skjermbilder:app [mappe]`, valg i `ui/e2e-app/ui-review.mjs`), eller i webappen med `agent-browser`.
   Legg dem i `kjoring/skjermbilder/<punkt>/` (for eksempel `D338/`), sammenlign med utkastet, og skriv i rapporten
   hva som avviker og hvorfor. Dette er en del av «ferdig når».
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
- Tekster og feilkoder: se «Delte filer» i `kjoring/plan.md` (prefiks per område; nye feilkoder med eget prefiks,
  i alle tre språk). Rediger aldri `ui/src/generated/` for hånd.
- `docs/gjenstar.md` rører du ikke; PL fjerner punktene. Finner du en ny feil utenfor briefen, skriv den i rapporten.
- Repoet er offentlig: skriv aldri NDLA-oppgavetekster eller tall fra NDLA-sakene inn i repoet. Ingen hemmeligheter.
  Clean room: ingenting fra GeoGebra.
- Prosesser stoppes på lagret PID, aldri `pkill`/`killall`. Ingen globale installasjoner, og installer ikke pakker i
  en worktree andre spor bruker. Ikke `--release`. Safe Exam Browser startes aldri. Featuren `e2e-webdriver` kommer
  aldri med i et bygg som sendes ut.
- Subagenter (Haiku eller Sonnet) kan lese og søke for deg, men kjører ikke e2e og aldri med effort `max`.
  Står du fast, spør `advisor` (Fable).
- Ingen push. Ingen endring i `CLAUDE.md`.
- Venter et annet spor på en commit fra deg (briefen sier hvilken), meld hashen til PL så snart den finnes.
- Etter en komprimering: les `kjoring/spor/<spor>.md` først. Mangler noe der, spør `traad-leser` om det står i din
  T3-tråd før du gjør arbeid på nytt.

## Rapport til PL (siste melding)

Delt i **gjort** (per punkt: hva, testnavn, commit, skjermbilder), **utelatt** (med grunn) og **ikke verifisert**,
med funn merket [kode] eller [docs], og avvik fra agentens forslag i beslutningene. Siste linje: gren, siste
commit-hash, og testkommandoene med resultat og sti til loggen under `<git-common-dir>/testkjor/`.

## Ferdig når

- Hvert punkt virker slik beslutningen sier, med test på laveste lag som feilet før endringen, og e2e for nye
  brukerflyter; ellers står det under «utelatt» med grunn.
- fmt, clippy, nextest og doc-tester for berørte crates, `cargo check --workspace --all-targets`, `pnpm -C ui build`
  (ved UI-endring), contract-testen (ved DTO/kommando) og de berørte e2e-filene er grønne etter at `main` er flettet inn.
- Skjermbilder ligger i `kjoring/skjermbilder/<punkt>/` for hvert punkt med UI, sammenlignet med utkastet.
- README i designsystemet og tekstene på nb, nn og en er oppdatert; docs som beskriver oppførselen er oppdatert;
  åpne punkter i docs står fortsatt åpne.
- `kjoring/spor/<spor>.md` er oppdatert, og `cargo clean` er kjørt.

# Setika

Reglene her er brukerens valg der ikke annet står. Når og hvorfor de kom, står i `docs/beslutninger.md`.

Setika er en norsk CAS- og matteapp for elever og lærere i videregående skole: desktop for Mac, Windows og Linux, og en webapp på https://cas.lektorseland.no/app/. Den skal gi riktige svar, aldri et galt svar som ser riktig ut, og være enkel å bruke i undervisning, på prøver og eksamen på både 10. trinn og norsk videregående skole. (Fra mandatet for langkjøringen 2026-12-18.)

**Fasen nå (2026-12-19, brukerens valg):** appen er ferdig bygget, og ingen større funksjoner er planlagt herfra. Dette er siste innspurt, og arbeidet handler om følgende:
- **Kjente feil:** Siste feilkoder og uferdige punkter fra `docs/gjenstar.md`
- **Kodebasen:** rydde, forenkle og fjerne død kode og dobbel logikk, uten å endre det eleven ser.
- **UI/UX:** rette det brukeren finner når appen testes og brukes. Se «Feil brukeren melder».
- **Krav:** kravene for bruk hos Udir, fylker og kommuner i `docs/udir-krav.md`. Lista er agentens forslag; et krav som trenger et valg (for eksempel å slå på eksamensmodus, D329), avgjøres av brukeren.

Foreslå ikke nye funksjoner. Trenger en retting eller et krav ny UX som ikke er liten, spør brukeren først.

Les `docs/ARCHITECTURE.md` først. Backend er Rust (Cargo-workspace i crates/ + src-tauri/); ui/ er kun visning.
Clean room: ikke kopier kode, tekst, ikoner eller ressurser fra GeoGebra.
Desimaltegnet er alltid punktum i inndata og visning (brukerens valg, se `docs/ARCHITECTURE.md`). Ikke spør om det.
Før du spør brukeren om et valg, søk i `docs/beslutninger.md` og kildene den peker til; et valg som står der, er tatt.
Ingen bakoverkompatibilitet før brukeren eksplisitt ber om det, heller ikke for brukerens egne testfiler: et formatbytte kan gjøre dem uleselige, og det er greit. Ikke skriv kode, tester eller docs for å lese eldre format, navn eller oppsett, og fjern slike spor du finner. Bevaring av ukjente felt fra nyere filer er framoverkompatibilitet og gjelder ikke.
Roller: orkestrator (hovedøkt) fletter worktrees og gjør små endringer (tekst, oppsett, noen få linjer) selv rett på `main`; `implementer` (Opus 5.5, medium) tar større arbeid i worktrees; `reader` (Haiku) gjør store leseoperasjoner; `advisor` (Fable 5.2, medium) gir råd.
Remote: `origin` er det offentlige repoet github.com/atseland/Setika. Derfor skrives NDLA-oppgavetekster og tall fra NDLA-oppgaver aldri inn i repoet, bare antall og kommandonavn, og ingen hemmeligheter.
Push av `main` til `origin` er tillatt uten å spørre når G3 består, og pushen ruller da også ut webappen (brukerens valg 2026-12-17, se under). `git push --no-verify` krever brukerens ja.
Safe Exam Browser startes aldri på macen (kiosk-modus tar over maskinen).

## Feil brukeren melder
1. Gjenskap feilen før du retter den: CAS-rader med `crates/setika-api/examples/rad_runner.rs` (`cargo run -p setika-api --example rad_runner < saker.jsonl`, kjører radene slik appen gjør), ellers e2e eller den ekte appen.
2. Skriv en test på laveste lag som feiler uten rettingen. Rett årsaken, også i nærliggende tilfeller, ikke bare eksempelet.
3. Sjekk rettingen der brukeren så feilen (den ekte appen, webappen eller nettleseren), ikke bare i en proxy. Ytelse måles i det eleven ser (`pnpm -C ui e2e:ytelse` eller den ekte appen), ikke bare i motoren.
4. Svar kort: årsak, retting, hva som er sjekket, og hva som ikke er det. Fjern punktet fra `docs/gjenstar.md` hvis det sto der, eller før restene der.

## Utrulling av webappen
Webappen er ute på https://cas.lektorseland.no: appen på `/app/`, landingssiden på `/`. Push av `main` ruller ut appen automatisk (brukerens valg 2026-12-17): når G3 består, kjører `.githooks/pre-push` steg 1 og 2 under. En feilet utrulling stopper ikke pushen; kroken sier fra, og da rulles appen ut for hånd. Landingssiden (steg 3) og utrulling utenom en push krever fortsatt brukerens ja. Stegene under er agentens oppskrift fra første utrulling 2026-12-17. Alt kjøres fra macen:
1. Bygg fra `main` med `pnpm -C ui build:web`, og kjør `pnpm -C ui smoke:web`.
2. Appen: `sh ~/ATSeland/Math-RAG/deploy/publish-setika.sh`. Skriptet legger bygget ut som en ny release, sjekker headere og motorens sjekksum utenfra og ruller tilbake selv hvis sjekken feiler. `--rollback` går én release tilbake.
3. Landingssiden ligger i `~/ATSeland/lektorseland_no/portal/setika`: `pnpm -C ~/ATSeland/lektorseland_no/portal build:setika`, så `sh ~/ATSeland/Math-RAG/deploy/publish-setika.sh --start`.
4. Åpne adressen i en nettleser og sjekk at appen starter i rammen og regner en rad.

Endres CSP-en i `src-tauri/tauri.conf.json`, må `deploy/Caddyfile` i Math-RAG endres og rulles ut først. Ellers nekter skriptet å publisere. Detaljer står i `~/ATSeland/Math-RAG/deploy/README.md`.

## Før commit
- `cargo fmt --all` og `pnpm -C ui format` (Biome; `pnpm -C ui build` feiler på uformatert kode).
- `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for de berørte cratene (nextest kjører ikke doc-tester).
- `pnpm -C ui build`, som også kjører lint (oxlint, `ui/.oxlintrc.json`) og `ui/scripts/check-design.mjs`. Lint-regler slås bare på som `error`.
- Endres kommandoer eller DTO-er: `UPDATE_TS=1 cargo test -p setika-api --test contract` skriver `ui/src/generated/` på nytt. Rediger aldri de filene for hånd.

## Tester
`docs/TESTING.md` er delvis innført (se «Status» der). Reglene under gjelder. CI er slått av til lansering; `python-selftest.yml` startes bare for hånd.
- **Agenten i worktreen:** tester og clippy for det berørte cratet, `cargo check --workspace --all-targets`, og de berørte e2e-filene i én kommando i forgrunnen med Bash-timeout 600000: `pnpm -C ui e2e:files e2e/<område>.test.mjs …`. `pnpm -C ui affected` skriver ut hvilke e2e-filer og om `pnpm -C ui smoke` trengs. Ren UI-logikk: `pnpm -C ui unit`. Python uten UI: `pnpm -C ui python:core`. Endringer bare i CSS, tekst eller docs trenger ingen e2e. Hele loggen ligger i `<git-common-dir>/testkjor/`.
- **Den ekte appen:** `pnpm -C ui e2e:app` (under ett minutt varm) når endringen gjelder `src-tauri/`, 3D/WebGL eller noe som kan oppføre seg annerledes i WKWebView. Macen må være låst opp. Featuren `e2e-webdriver` må aldri med i et bygg som sendes ut. Skjermbilder for UI-review tas fra den ekte appen, lyst tema først: `pnpm -C ui skjermbilder:app [mappe]` (valg i `ui/e2e-app/ui-review.mjs`).
- **Webappen:** `pnpm -C ui smoke:web` og `pnpm -C ui e2e:web e2e/<fil>.test.mjs …` når endringen gjelder `crates/setika-web`, `ui/src/web/` eller transportveien.
- **Linux:** `sh ui/e2e-app/linux/kjor.sh [e2e-app/<fil>.test.mjs …]` bygger og kjører appen (WebKitGTK) på hermes uten push, se `docs/linux-test.md` (forslag fra W34, ikke brukerens valg).
- **Windows:** VM-en på hermes kjører `ui/e2e-app` med `sh ui/e2e-app/windows/kjor.sh <run-id>`. Appen bygges på GitHub, så grenen må være pushet. Se `docs/windows-test.md`.
- **Før push av `main` (G3):** `.githooks/pre-push` kjører fmt, build, clippy, alle Rust-tester og doc-tester, `python:core`, `unit`, `smoke` og `e2e:app`, og stopper pushen ved feil. `git push --no-verify` bare når brukeren sier det.
- **Etter å ha flettet inn `main`:** kjør de berørte e2e-filene igjen.
- **Orkestratoren:** kan kjøre full e2e uten å spørre ved milepæler: før en stor gren flettes, og etter siste merge i en bølge som rører mye av grensesnittet. Kommandoen merkes `# godkjent-av-bruker`. Ellers kjøres bare de berørte filene, og agenter i worktrees kjører aldri hele suiten.
- **Kø og kapasitet:** maskinen tåler to e2e-kjøringer samtidig i tillegg til tre byggende agenter. `pnpm e2e`-skriptene går gjennom en kø; kode 75 betyr at køen var full, så kjør igjen senere, aldri utenom køen. Samme kode og kommando gir det lagrede resultatet. `--på-nytt` bare når brukeren ber om det.

## Review og rettingsrunder
- **Hva som rettes:** blokkere og viktige funn. Mindre funn føres i `docs/gjenstar.md` uten retting.
  - Blokker: et galt svar som ser riktig ut, datatap eller ødelagt fil, krasj eller heng, sikkerhetshull, eller en lærerflyt som ikke kan fullføres.
  - Viktig: noe en lærer eller elev treffer i vanlig bruk og blir forvirret eller hindret av.
- **Triage før retting:** reviewerne merker hvert funn «vanlig bruk» eller «kanttilfelle». Orkestratoren avgjør hvert funn før rettebriefen skrives, og briefen lister bare det som skal rettes. Et kanttilfelle rettes bare ved datatap, ødelagt fil eller sikkerhetshull, eller når det er en liten retting (under 20 linjer pluss en test); da rettes det uansett kategori.
- **Utelatt mot briefen:** før fletting sammenholder orkestratoren agentens «utelatt»-liste med briefen. Det som stod i oppdraget, går tilbake i rettingsrunden; resten føres i `docs/gjenstar.md`.
- **Smale rettinger:** den minste rettingen som fjerner feilen. En feilkode er ofte bedre enn ny logikk.
- **Én rettingsrunde per gren.** Etter rettingen spør én kontroll fra den andre modellfamilien: er grenen verre enn `main` i vanlig bruk? Nei: flett, og før restene i `docs/gjenstar.md`. Ja: rett bare den regresjonen, sjekk den med testen og flett uten ny kontroll. Merk hvert funn «regresjon fra grenen» eller «fantes på main».

## Arbeidsmåte
`.claude/hooks/agent-guard.sh` håndhever disk, antall worktrees, `pkill`, globale installasjoner og e2e (hele suiten, `--på-nytt` og e2e utenom køen nektes uten `# godkjent-av-bruker`).
- **Felles kontrakter før parallelt arbeid.** Delte filer (register, tabeller, felles typer) har én eier om gangen eller endres i serie, uten «merkede blokker».
- **En ustabil test stopper flettingen** til den er rettet eller lagt i karantene med begrunnelse.
- **Flettekø.** Agenten fletter inn `main` før den melder ferdig. Ikke start agenter som endrer de samme filene samtidig.
- **Status uten å bli spurt** ved hver merge når flere agenter arbeider: aktive agenter, hva som blokkerer, ledig disk. Start alt som ikke venter på brukeren, og si tydelig hva som gjør det.
- **Sluttrapport per runde:** gjort / bevisst utelatt / ikke verifisert / hva som bør sjekkes i appen.
- **Commit før lange ventinger** (e2e o.l.).
- **Prosesser drepes på PID** eller med full sti til worktreen, aldri `pkill`/`killall` på navn.
- **Kontekst:** les store filer med `Read` og offset/limit, send testutdata gjennom `tail`/`grep`, og la `reader` kartlegge først.

## Diskplass
Unngå `--release` med mindre oppgaven krever det, og kjør `cargo clean` i worktreen når arbeidet er committet. Maks 3 byggende agenter samtidig (vakta teller worktrees). Worktrees slettes ikke for hånd: `~/ATSeland/maskin/bin/rydd-worktrees.sh` fjerner dem som er merget, rene og urørte i 24 timer hver natt, og orkestratoren frigjør plassen rett etter fletting og push med `--nå <worktree>`.

## Pekere
- Alt som er åpent står i `docs/gjenstar.md`. Fjern et punkt når det er bygget og sjekket i koden.
- Kommandonavn står bare i registeret `crates/setika-expr/src/commands.rs` (`COMMANDS`).
- Designsystemet i `docs/design/system/` beskriver appen; kilden er `ui/src/design/*.css` og `ui/src/components/common/Icon.tsx`. Endrer du UI, oppdaterer du komponentens `README.md` i samme commit.
- Feilmeldinger er koder (`msg!`) med tekster bare i `ui/src/i18n/errors/{nb,nn,en}.json`; `cargo test` feiler på manglende og ubrukte koder.

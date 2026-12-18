# Mandat for langkjøringen 2026-12-18

Mandatet er skrevet av orkestratoren som eierens stedfortreder, etter eierens bestilling 2026-12-18 («start langkjøring for å levere hele byggekøen, du monitorerer og er min stedfortreder»). Det går foran «Fra før kjøringen» der de er uenige. Forrige kjørings filer ligger i `kjoring/2026-12-16/`.

# Formål

Setika er en norsk CAS- og matteapp for elever og lærere i videregående skole: desktop for Mac, Windows og Linux, og en webapp på https://cas.lektorseland.no/app/. Den skal gi riktige svar, aldri et galt svar som ser riktig ut, og være enkel å bruke i undervisning og på prøver.

# Kjøringen

Kjøringen bygger hele «Neste byggerunde» i `docs/gjenstar.md` slik den sto ved commit `103309e3`: D338–D347 i `docs/beslutninger.md` og T34–T38, med rekkefølgen som står der (C4). Beslutningene er avklart med eieren og er specen; utkastene i `docs/design/utkast/` viser det som ble godkjent, og der utkast og beslutning er uenige, gjelder beslutningen. Byggingen skal være fullstendig: rett årsaken, ikke bare eksempelet, og ingen halve løsninger. Etterpå tester eieren appen videre.

Grenser som ikke kan forhandles:
- Utenfor kjøringen: alt i `docs/gjenstar.md` utenfor «Neste byggerunde», bortsett fra små feil et spor må rette for å bygge et punkt.
- Det som er merket «krever ja», gjøres ikke før eieren har sagt ja: `git push --no-verify`, utrulling av landingssiden og utrulling utenom en push, sletting av data som ikke kan gjenskapes, og endringer i `CLAUDE.md`.
- Push av `main` til `origin` er tillatt når G3 består, og ruller ut webappen («Fra før kjøringen»). Push etter hver bølge.
- Repoet er offentlig: NDLA-oppgavetekster og tall fra NDLA-sakene skrives aldri inn. Ingen hemmeligheter. Clean room: ingenting fra GeoGebra.
- Safe Exam Browser startes ikke på macen. Featuren `e2e-webdriver` kommer aldri med i et bygg som sendes ut.
- Ingen bakoverkompatibilitet: et formatbytte kan gjøre eldre filer uleselige.

# Roller og fullmakter

- **Eieren** er Aleksander. Eier målet, beslutningene, dette mandatet og `CLAUDE.md`.
- **Stedfortrederen** er tråden eieren startet kjøringen fra. Den avgjør det PL eskalerer og godkjenner UI-et per punkt (se «Ferdig når»), og går videre til eieren bare ved retningsendring, ny UX som beslutningene ikke dekker og som ikke er liten, eller «krever ja».
- **Prosjektlederen (PL)** er en egen tråd i T3 (Opus 5.5, effort `high`) som delegerer til sporene og styrer dem. Den avgjør alt innenfor målet, beslutningene og dette mandatet uten å spørre, og eier `kjoring/`, `docs/gjenstar.md`, `main` og flettingene. PL har rollen «orkestrator» i «Fra før kjøringen».
- **Sporene** arbeider i hver sin worktree, med én hovedagent på Opus 5.5 med effort `medium` (`implementer` i «Fra før kjøringen»). Hovedagenten kan bruke egne subagenter (Haiku eller Sonnet til lesing og søk), men aldri med effort `max`, og kan rådføre seg med Fable gjennom `advisor` når den står fast. Høyst 3 spor samtidig.
- Agentene kan styre macen grafisk når det trengs for å verifisere UI: den ekte appen via `pnpm -C ui e2e:app` og `pnpm -C ui skjermbilder:app`, webappen og dev-bygget med `agent-browser`, og Linux og Windows via skriptene i `ui/e2e-app/`.

# Sannheten

- Dette mandatet sier mål og fullmakter. Beslutningene D338–D347 og T-punktene sier hva som skal bygges. `docs/*.md` sier hva som er avtalt om oppførselen ellers. Kode og tester viser hva som faktisk er bygget.
- Det som er merket «brukerens valg» står. Det som er merket «agentens forslag», kan PL endre når det gir bedre UI/UX; endringen føres i `kjoring/logg.md` med begrunnelse.
- Agentene eier implementeringen. De avgjør selv det beslutningene lar stå åpent, og fører valget i docs der andre finner det.
- Mer kode må kunne forsvares med et punkt i byggekøen, en test som feiler uten den, eller en måling.
- Et punkt er bygget når oppførselen i beslutningen virker i vanlig bruk og i nærliggende tilfeller, med tester på laveste lag og e2e for nye brukerflyter.

# Sporene

- Et spor eier bare det PL har gitt det, og to spor eier aldri samme fil samtidig. Delte filer (`commands.rs`, feilkodene, DTO-ene, `ui/src/i18n/`, designsystemet, verktøylinja i `ui/src/toolbox/`, deloppgavekoden i `crates/setika-api/src/assignments/`) har én eier per bølge. Ressursene per spor står i `kjoring/plan.md`.
- D343, D346 og D347 bruker samme bokstavliste: den bygges én gang som en felles komponent, av ett spor, før de andre bruker den.
- Venter et annet spor på en commit, leveres hashen til PL så snart den finnes.
- Sporet som leverer, kjører testene som dekker endringen, med repoets testskript («Tester» i «Fra før kjøringen»). PL ber om siste resultat og loggen, ikke om en ny kjøring. Subagenter i et spor kjører ikke e2e. Hele e2e-suiten kjører PL ved milepæler.
- Endrer et spor UI, tar det skjermbilder av det ferdige i den ekte appen (lyst tema) eller webappen, legger dem i `kjoring/skjermbilder/<punkt>/` og sammenligner dem med utkastet før det melder ferdig.
- En bakgrunnsjobb har alltid en ansvarlig agent som følger den til den er ferdig.
- Et spor stopper bare egne prosesser, med lagret PID, og installerer aldri pakker i en worktree andre spor bruker.
- Hvert spor fører `kjoring/spor/<spor>.md` og oppdaterer den ved hver commit: hva som er ferdig (med stier og kommandoer), hva som pågår, avtaler med PL, veier som er prøvd og forkastet med grunn, og neste handling. Ferdig arbeid står aldri som ventende.
- Etter en komprimering leser sporet sin `kjoring/spor/<spor>.md` før noe annet. Mangler noe der, spør det `traad-leser` om det står i egen T3-tråd før arbeid gjøres på nytt. PL og tilsynet bruker også `traad-leser` når de vil vite hva som skjedde i et spor.

# Review

- Følg «Review og rettingsrunder» i «Fra før kjøringen»: Astra (codex-review-skillen) på differansen før fletting, triage, én rettingsrunde, kontroll, og «utelatt mot briefen».
- Nye mindre funn fra review føres i `docs/gjenstar.md`. De er ikke en del av «Ferdig når».
- PL får konklusjonen og funnene som er avvist eller fortsatt uavklart.

# Ferdig når

1. Hver rad i tabellen «Neste byggerunde» (D338–D347 og T34–T38) er bygget slik beslutningen sier, med tester på laveste lag, og raden er fjernet fra tabellen. T-punktene er fjernet fra T-lista.
2. For hvert punkt med UI ligger skjermbilder i `kjoring/skjermbilder/<punkt>/`, og stedfortrederen har godkjent dem mot beslutningen og utkastet (ført i `kjoring/logg.md`).
3. Designsystemets `README.md` for endrede komponenter og tekstene i `ui/src/i18n/{nb,nn,en}.json` er oppdatert.
4. Ingen regresjon: G3, full e2e, `e2e:app` og `smoke:web` er grønne på siste `main`, og Linux (hermes) og Windows-VM-en er kjørt på samme commit.
5. `main` er pushet (webappen er rullet ut av pushen), og `kjoring/sluttrapport.md` sier hva som er bygget og verifisert, og hva som fortsatt er uverifisert og bør sjekkes i appen.

**Sluttstrek:** når siste punkt er flettet, kjøres én integrert sluttserie (punkt 4). Holder den ikke, får sporene én runde med rettinger og én ny serie. Deretter stopper kjøringen uansett, og det som feiler, står i sluttrapporten med årsak.

# Stopp når

PL stopper og spør stedfortrederen bare når:
- prosjektet må endre retning eller gå på akkord med målet
- et punkt ikke kan bygges uten å bryte et av eierens valg, eller krever ny UX som beslutningene ikke dekker
- noe er merket «krever ja»

Penger er ingen stoppgrense så lenge modellene går via abonnement.

# Fremdrift

- Tilsynet er stedfortrederens tråd. Den ser på kjøringen hvert 30. minutt og melder til eieren.
- Har et spor gått én time siden siste commit uten bedring, gir PL problemet til Fable og Astra med effort `high`, hver for seg, med beskjed om å tenke utenfor boksen og foreslå løsninger. Hovedagenten velger veien videre.
- Tilsynet melder til eieren når ingen commit har ført nærmere ferdig når på fire timer.
- Er et kvotevindu over 99 % brukt (eierens valg 2026-12-18, før 90 %), committer sporene det de har, og PL vekker sin egen tråd med `schedule_task` når vinduet er nullstilt.

# Prosjektet

- `docs/gjenstar.md` («Neste byggerunde»): arbeidslista. `docs/beslutninger.md` D338–D347: specen. `docs/design/utkast/`: utkastene.
- `kjoring/plan.md`, `kjoring/logg.md`, `kjoring/spor/<spor>.md`, `kjoring/skjermbilder/` og `kjoring/sluttrapport.md`: kjøringens egne filer. `kjoring/2026-12-16/brief-felles.md` er et godt utgangspunkt for den nye felles briefen.
- `crates/setika-api/examples/gap_runner.rs`: kjører CAS-rader slik appen gjør.
- Testkøen (`pnpm -C ui e2e:files`, `e2e:app`, `e2e:web`, `smoke`, `smoke:web`), `ui/e2e-app/linux/kjor.sh` (hermes), `ui/e2e-app/windows/kjor.sh` (Windows-VM, krever pushet gren).
- `~/ATSeland/maskin/bin/rydd-worktrees.sh --nå <worktree>` etter fletting.

# Fra før kjøringen

# Setika

Reglene her er brukerens valg der ikke annet står. Når og hvorfor de kom, står i `docs/beslutninger.md`.

**Fasen nå (2026-12-17):** appen er nesten ferdig. Brukeren tester og bruker den og melder feil i chatten. Se «Feil brukeren melder».

Les docs/ARCHITECTURE.md først. Backend er Rust (Cargo-workspace i crates/ + src-tauri/); ui/ er kun visning.
Clean room: ikke kopier kode, tekst, ikoner eller ressurser fra GeoGebra.
Desimaltegnet er alltid punktum i inndata og visning (brukerens valg, se `docs/ARCHITECTURE.md`). Ikke spør om det.
Før du spør brukeren om et valg, søk i `docs/beslutninger.md` og kildene den peker til; et valg som står der, er tatt.
Ingen bakoverkompatibilitet før brukeren eksplisitt ber om det, heller ikke for brukerens egne testfiler: et formatbytte kan gjøre dem uleselige, og det er greit. Ikke skriv kode, tester eller docs for å lese eldre format, navn eller oppsett, og fjern slike spor du finner. Bevaring av ukjente felt fra nyere filer er framoverkompatibilitet og gjelder ikke.
Roller: orkestrator (hovedøkt) fletter worktrees og gjør små endringer (tekst, oppsett, noen få linjer) selv rett på `main`; `implementer` (Opus 5.5, medium) tar større arbeid i worktrees; `reader` (Haiku) gjør store leseoperasjoner; `advisor` (Fable 5.2, medium) gir råd.
Remote: `origin` er det offentlige repoet github.com/atseland/Setika. Derfor skrives NDLA-oppgavetekster og tall fra NDLA-oppgaver aldri inn i repoet, bare antall og kommandonavn, og ingen hemmeligheter.
Push av `main` til `origin` er tillatt uten å spørre når G3 består, og pushen ruller da også ut webappen (brukerens valg 2026-12-17, se under). `git push --no-verify` krever brukerens ja.
Safe Exam Browser startes aldri på macen (kiosk-modus tar over maskinen).

## Feil brukeren melder
1. Gjenskap feilen før du retter den: CAS-rader med `crates/setika-api/examples/gap_runner.rs` (`cargo run -p setika-api --example gap_runner < saker.jsonl`, kjører radene slik appen gjør), ellers e2e eller den ekte appen.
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

# Mandat for langkjøringen 2026-12-16

Mandatet er skrevet av orkestratoren som eierens stedfortreder, etter eierens bestilling 2026-12-16. Det går foran «Fra før kjøringen» der de er uenige.

# Formål

Setika er en norsk CAS- og matteapp for elever og lærere i videregående skole: desktop for Mac, Windows og Linux, og en webapp som også skal virke i Safe Exam Browser. Den skal gi riktige svar, aldri et galt svar som ser riktig ut, og være enkel å bruke i undervisning og på prøver.

# Kjøringen

Kjøringen retter alle kjente feil i `docs/gjenstar.md` (seksjon E), gjør ferdig S11 og B33, og kjører B5 i Windows-VM-en, uten å innføre nye feil. Alle valg skal dra appen mot bedre UI/UX og fullstendige implementeringer: rett årsaken, ikke bare eksempelet, og la ikke halve løsninger stå igjen (eierens føring 2026-12-16). Etterpå går appen videre mot signert Mac-beta.

Grenser som ikke kan forhandles:
- Utenfor kjøringen: P-punktene (bortsett fra det som trengs for å verifisere en retting), S-punktene bortsett fra S11, B31, B32 (utrulling), S19, eksamensmodus (P2/B9 er av til eieren bestemmer), og `CUSTOM_TOOLS_ENABLED` blir `false`.
- Det som er merket «krever ja», gjøres ikke før eieren har sagt ja: utrulling til Hostinger eller VPS-en, `git push --no-verify`, å slå på eksamensmodus, sletting av data som ikke kan gjenskapes, og endringer i `CLAUDE.md`.
- Push av `main` til `origin` etter hver bølge er tillatt («Fra før kjøringen»); G3 må bestå.
- Repoet er offentlig: NDLA-oppgavetekster og tall fra NDLA-sakene skrives aldri inn, bare antall og kommandonavn. Ingen hemmeligheter.
- Clean room: ingenting kopieres fra GeoGebra.
- Safe Exam Browser startes ikke på macen (kiosk-modus tar over maskinen).

# Roller og fullmakter

- **Eieren** er Aleksander. Eier målet, dette mandatet og `CLAUDE.md`.
- **Stedfortrederen** er tråden eieren startet kjøringen fra. Den avgjør det PL eskalerer, og går videre til eieren bare ved retningsendring eller «krever ja».
- **Prosjektlederen (PL)** er en egen tråd i T3 (Opus 5.5, effort `high`) som delegerer til sporene og styrer dem. Den avgjør alt innenfor målet og dette mandatet uten å spørre, og eier `kjoring/`, `docs/gjenstar.md`, `main` og flettingene. PL har rollen «orkestrator» i «Fra før kjøringen».
- **Sporene** arbeider i hver sin worktree, med én hovedagent på Opus 5.5 med effort `medium` (eierens valg 2026-12-16; erstatter `implementer` på Sonnet high i «Fra før kjøringen»). Hovedagenten kan bruke egne subagenter (Haiku eller Sonnet til lesing og søk), men aldri med effort `max`, og kan rådføre seg med Fable gjennom `advisor` når den står fast. Høyst 3 spor samtidig (disk og vakta).
- Agentene kan styre macen grafisk når det trengs for å verifisere UI (den ekte appen via `pnpm -C ui e2e:app` og skjermbilder, `agent-browser` for webappen), og Windows-VM-en og Linux på hermes via skriptene i `ui/e2e-app/`.

# Sannheten

- Dette mandatet sier mål og fullmakter. `docs/gjenstar.md` er arbeidslista. `docs/*.md` (ARCHITECTURE, en-flate, inntasting, webapp, eksamensmodus m.fl.) sier hva som er avtalt om oppførselen. Kode og tester viser hva som faktisk er bygget. Kommentarer og eldre reviewrapporter overstyrer aldri mandatet.
- Eierens valg (merket «brukerens valg» i docs, og `docs/beslutninger.md`) står. Agentenes tidligere valg kan endres når det gir bedre UI/UX; endringen føres i `kjoring/logg.md` med begrunnelse.
- Agentene eier implementeringen. De avgjør selv det docs lar stå åpent, og fører valget i docs der andre finner det.
- Mer kode må kunne forsvares med et punkt i `docs/gjenstar.md`, en test som feiler uten den, eller en måling.
- Et punkt er rettet når feilen er borte i vanlig bruk og i nærliggende tilfeller, med en test på laveste lag som feiler uten rettingen. En feilkode godtas bare der matematikken eller plattformen ikke kan gi et riktig svar, og da skal meldingen si hva eleven kan gjøre.

# Sporene

- Et spor eier bare det PL har gitt det, og to spor eier aldri samme fil samtidig. Delte filer (registeret `commands.rs`, feilkodene, DTO-ene, `docs/gjenstar.md`) har én eier per bølge. Ressursene per spor står i `kjoring/plan.md`.
- Venter et annet spor på en commit, leveres hashen til PL så snart den finnes.
- Sporet som leverer, kjører testene som dekker endringen, med repoets testskript («Tester» i «Fra før kjøringen»). PL ber om siste resultat og loggen, ikke om en ny kjøring. Subagenter i et spor kjører ikke e2e. Hele e2e-suiten kjører PL ved milepæler.
- En bakgrunnsjobb har alltid en ansvarlig agent som følger den til den er ferdig.
- Et spor stopper bare egne prosesser, med lagret PID, og installerer aldri pakker i en worktree andre spor bruker.
- Hvert spor fører `kjoring/spor/<spor>.md` og oppdaterer den ved hver commit: hva som er ferdig (med stier og kommandoer), hva som pågår, avtaler med PL, veier som er prøvd og forkastet med grunn, og neste handling. Ferdig arbeid står aldri som ventende.
- Etter en komprimering leser sporet sin `kjoring/spor/<spor>.md` før noe annet. Mangler noe der, spør det `traad-leser` om det står i egen T3-tråd før arbeid gjøres på nytt. PL og tilsynet bruker også `traad-leser` når de vil vite hva som skjedde i et spor.

# Review

- Følg «Review og rettingsrunder» i «Fra før kjøringen»: Astra (codex-review-skillen) på differansen før fletting, triage, én rettingsrunde, kontroll, og «utelatt mot briefen».
- Nye mindre funn fra review føres i `docs/gjenstar.md`. De er ikke en del av «Ferdig når», men PL tar dem med i senere bølger når de er små eller treffer vanlig bruk.
- PL får konklusjonen og funnene som er avvist eller fortsatt uavklart.

# Ferdig når

1. Hvert E-punkt som sto i `docs/gjenstar.md` ved start (commit `8a0dd1c9`) er fjernet fordi det er rettet og sjekket med en test som feiler uten rettingen. Ligger årsaken utenfor koden vår (for eksempel en feil i WebKitGTK), er det laget en omvei, eller stedfortrederen har godtatt begrunnelsen i `kjoring/logg.md`.
2. S11: utviklingsbygget gir ingen `STRICT_READ_UNTRACKED` eller andre Solid 2-advarsler i de vanlige flytene, og `docs/gjenstar.md` er oppdatert.
3. B33: koden følger valget, og `en-flate.md` beskriver det.
4. B5: app-testene er kjørt i Windows-VM-en på siste `main`, med skalering 100, 125 og 150 % og filvelgeren. Det bare en fysisk maskin kan vise, står i P.
5. Ingen regresjon: G3, full e2e og `e2e:app` er grønne på siste `main`, og Linux (hermes) og Windows-VM-en er kjørt på samme commit.
6. `main` er pushet, og `kjoring/sluttrapport.md` sier hva som er bygget og verifisert, og hva som fortsatt er uverifisert.

**Sluttstrek:** når siste E-punkt er flettet, kjøres én integrert sluttserie (punkt 5). Holder den ikke, får sporene én runde med rettinger og én ny serie. Deretter stopper kjøringen uansett, og det som feiler, står i sluttrapporten med årsak.

# Stopp når

PL stopper og spør stedfortrederen bare når:
- prosjektet må endre retning eller gå på akkord med målet
- et punkt ikke kan rettes uten å bryte et av eierens valg
- noe er merket «krever ja»

Penger er ingen stoppgrense så lenge modellene går via abonnement.

# Fremdrift

- Tilsynet er stedfortrederens tråd. Den ser på kjøringen hvert 30. minutt og melder til eieren.
- Har et spor gått én time siden siste commit uten bedring, gir PL problemet til Fable og Astra med effort `high`, hver for seg, med beskjed om å tenke utenfor boksen og foreslå løsninger. Hovedagenten velger veien videre.
- Tilsynet melder til eieren når ingen commit har ført nærmere ferdig når på fire timer.
- Er et kvotevindu over 90 % brukt, committer sporene det de har, og PL vekker sin egen tråd med `schedule_task` når vinduet er nullstilt.

# Prosjektet

- `docs/gjenstar.md`: arbeidslista. `kjoring/plan.md`, `kjoring/logg.md`, `kjoring/spor/<spor>.md` og `kjoring/sluttrapport.md`: kjøringens egne filer.
- `crates/setika-api/examples/gap_runner.rs`: kjører CAS-rader slik appen gjør (`cargo run -p setika-api --example gap_runner < saker.jsonl`).
- Testkøen (`pnpm -C ui e2e:files`, `e2e:app`, `e2e:web`, `smoke`), `ui/e2e-app/linux/kjor.sh` (hermes), `ui/e2e-app/windows/kjor.sh` (Windows-VM, krever pushet gren).
- `~/ATSeland/maskin/bin/rydd-worktrees.sh --nå <worktree>` etter fletting.

# Fra før kjøringen

# Setika

Reglene her er brukerens valg der ikke annet står. Når og hvorfor de kom, står i `docs/beslutninger.md`.

Les docs/ARCHITECTURE.md først. Backend er Rust (Cargo-workspace i crates/ + src-tauri/); ui/ er kun visning.
Clean room: ikke kopier kode, tekst, ikoner eller ressurser fra GeoGebra.
Ingen bakoverkompatibilitet før appen er signert for Mac (public beta): det finnes ingen gamle filer som skal kunne åpnes. Ikke skriv kode, tester eller docs for å lese eldre format, navn eller oppsett, og fjern slike spor du finner. Bevaring av ukjente felt fra nyere filer er framoverkompatibilitet og gjelder ikke.
Roller: orkestrator (hovedøkt) fletter worktrees og gjør små endringer (tekst, oppsett, noen få linjer) selv rett på `main`; `implementer` (Sonnet, high) tar større arbeid i worktrees; `reader` (Haiku) gjør store leseoperasjoner; `advisor` (Fable 5.2, medium) gir råd.
Remote: `origin` er det offentlige repoet github.com/atseland/Setika.

## Før commit
- `cargo fmt --all` og `pnpm -C ui format` (Biome; `pnpm -C ui build` feiler på uformatert kode).
- `cargo clippy --workspace --all-targets -- -D warnings`.
- `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for de berørte cratene (nextest kjører ikke doc-tester).
- `pnpm -C ui build`, som også kjører lint (oxlint, `ui/.oxlintrc.json`) og `ui/scripts/check-design.mjs`. Lint-regler slås bare på som `error`.
- Endres kommandoer eller DTO-er: `UPDATE_TS=1 cargo test -p setika-api --test contract` skriver `ui/src/generated/` på nytt. Rediger aldri de filene for hånd.

## Tester
`docs/TESTING.md` er delvis innført (se «Status» der). Reglene under gjelder. CI er slått av til lansering; `python-selftest.yml` startes bare for hånd.
- **Agenten i worktreen:** tester og clippy for det berørte cratet, `cargo check --workspace --all-targets`, og de berørte e2e-filene i én kommando i forgrunnen med Bash-timeout 600000: `pnpm -C ui e2e:files e2e/<område>.test.mjs …`. `pnpm -C ui affected` skriver ut hvilke e2e-filer og om `pnpm -C ui smoke` trengs. Ren UI-logikk: `pnpm -C ui unit`. Python uten UI: `pnpm -C ui python:core`. Endringer bare i CSS, tekst eller docs trenger ingen e2e. Hele loggen ligger i `<git-common-dir>/testkjor/`.
- **Den ekte appen:** `pnpm -C ui e2e:app` (44 tester, under ett minutt varm) når endringen gjelder `src-tauri/`, 3D/WebGL eller noe som kan oppføre seg annerledes i WKWebView. Macen må være låst opp. Featuren `e2e-webdriver` må aldri med i et bygg som sendes ut. Skjermbilder for UI-review tas fra den ekte appen, lyst tema først: `pnpm -C ui skjermbilder:app [mappe]` (valg i `ui/e2e-app/ui-review.mjs`).
- **Webappen:** `pnpm -C ui smoke:web` og `pnpm -C ui e2e:web e2e/<fil>.test.mjs …` når endringen gjelder `crates/setika-web`, `ui/src/web/` eller transportveien.
- **Linux:** `sh ui/e2e-app/linux/kjor.sh [e2e-app/<fil>.test.mjs …]` bygger og kjører appen (WebKitGTK) på hermes uten push, se `docs/linux-test.md` (forslag fra W34, ikke brukerens valg).
- **Windows:** VM-en på hermes kjører `ui/e2e-app` med `sh ui/e2e-app/windows/kjor.sh <run-id>`. Appen bygges på GitHub, så grenen må være pushet. Se `docs/windows-test.md`.
- **Før push av `main` (G3):** `.githooks/pre-push` kjører fmt, build, clippy, alle Rust-tester og doc-tester, `python:core`, `unit`, `smoke` og `e2e:app`, og stopper pushen ved feil. `git push --no-verify` bare når brukeren sier det.
- **Etter å ha flettet inn `main`:** kjør de berørte e2e-filene igjen.
- **Orkestratoren:** kan kjøre full e2e uten å spørre ved milepæler: før en stor gren flettes, og etter siste merge i en bølge som rører mye av grensesnittet. Kommandoen merkes `# godkjent-av-bruker`. Ellers kjøres bare de berørte filene, og agenter i worktrees kjører aldri hele suiten. Etter siste merge i en bølge pushes `main`, og neste bølge startes med en gang.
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
- **Felles kontrakter før parallelle bølger.** Delte filer (register, tabeller, felles typer) har én eier per bølge eller endres i serie, uten «merkede blokker». Etter hver bølge: kort review for duplisering før neste starter.
- **En ustabil test stopper flettingen** til den er rettet eller lagt i karantene med begrunnelse.
- **Flettekø.** Agenten fletter inn `main` før den melder ferdig. Ikke start agenter som endrer de samme filene samtidig.
- **Status uten å bli spurt** ved hver merge og minst hver halvtime: aktive agenter, hva som blokkerer, ledig disk. Start alt som ikke venter på brukeren, og si tydelig hva som gjør det.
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

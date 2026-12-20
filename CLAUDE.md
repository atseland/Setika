# Mandat for langkjøringen 2026-12-19: Setika klar for Udir

Mandatet er skrevet av orkestratoren etter eierens bestilling 2026-12-19 («sett igang langkjøring», spor S1–S5 avtalt i samtalen). Det går foran «Fra før kjøringen» der de er uenige. Forrige kjørings filer ligger i `kjoring/2026-12-18/`.

# Formål

Setika er en norsk CAS- og matteapp for elever og lærere på 10. trinn og i videregående skole: desktop for Mac, Windows og Linux, og en webapp på https://cas.lektorseland.no/app/. Den skal gi riktige svar, aldri et galt svar som ser riktig ut, og være enkel å bruke i undervisning, på prøver og eksamen.

# Kjøringen

Kjøringen gjør Setika klar for at Udir, fylker og kommuner kan vurdere og bruke den. Specen er `docs/udir-krav.md` (KR1–KR16 og testene T1–T8) med eierens valg D350–D354 i `docs/beslutninger.md`. Eierens valg (D350): kravene er absolutte, og det som krever hosting eller kontoer eieren har, legges til rette for. Byggingen skal være fullstendig: rett årsaken, ikke bare eksempelet. Etterpå avgjør eieren hva som rulles ut og sendes til Udir.

Grenser som ikke kan forhandles:
- Utenfor kjøringen: nye funksjoner som ikke trengs for et krav, og punkter i `docs/gjenstar.md` som ikke henger sammen med et krav, bortsett fra små feil et spor må rette for å bygge et krav og feil benken i `riktighet` finner.
- Det som er merket «krever ja», gjøres ikke før eieren har sagt ja: `git push --no-verify`; endringer på serveren (Caddy, `publish-setika.sh --start`, nye adresser som `/v/V26/` på cas.lektorseland.no, et nytt domene); utrulling utenom en push; opprettelse av kontoer, sertifikater og innsending til appbutikker; sletting av data som ikke kan gjenskapes; endringer i `CLAUDE.md`.
- Push av `main` til `origin` er tillatt når G3 består, og ruller ut webappen («Fra før kjøringen»). Eksamensmodus må ikke endre webappen for elever som ikke har valgt en eksamensprofil.
- Repoet er offentlig: oppgavetekster og tall fra NDLA, lærebøker, eksamenssett.no og Udirs eksamener skrives aldri inn. Benkene ligger i `~/ATSeland/Pensumbase/arbeid/` (utenfor git). I repoet står bare antall, fag, årganger og kommandonavn. Ingen hemmeligheter. Clean room: ingenting fra GeoGebra.
- Safe Exam Browser startes ikke på macen; SEB for Windows kan kjøres i Windows-VM-en på hermes. Featuren `e2e-webdriver` kommer aldri med i et bygg som sendes ut.
- Ingen bakoverkompatibilitet: et formatbytte kan gjøre eldre filer uleselige.

# Roller og fullmakter

- **Eieren** er Aleksander. Eier målet, beslutningene, dette mandatet og `CLAUDE.md`.
- **Stedfortrederen** er tråden eieren startet kjøringen fra. Den avgjør det PL eskalerer, og går videre til eieren bare ved retningsendring, ny UX som kravene og beslutningene ikke dekker og som ikke er liten, eller «krever ja».
- **Prosjektlederen (PL)** er en egen tråd i T3 (Opus 5.5, effort `high`) som delegerer til sporene og styrer dem. Den avgjør alt innenfor målet, kravene og dette mandatet uten å spørre, og eier `kjoring/`, `docs/gjenstar.md`, statuskolonnen i `docs/udir-krav.md`, `main` og flettingene. PL har rollen «orkestrator» i «Fra før kjøringen».
- **Sporene** arbeider i hver sin worktree, med én hovedagent på Opus 5.5 med effort `medium` (`implementer`). Hovedagenten kan bruke egne subagenter (Haiku eller Sonnet til lesing og søk), men aldri med effort `max`, og kan rådføre seg med Fable gjennom `advisor` når den står fast. Høyst 3 spor samtidig.
- Agentene kan se og styre appen selv, og «ikke sett i appen» er bare godtatt sammen med verktøyet som manglet: den ekte appen via `startApp` i `ui/e2e-app/app.mjs`, `pnpm -C ui e2e:app` og `skjermbilder:app`; webappen med `agent-browser` og `e2e:web`; ekte Safari og Firefox med `e2e:ekte`; WKWebView som i SEB med `ui/e2e-ekte/wkwebview/seb.sh`; VoiceOver med `a11y:voiceover`; Linux og Windows (med skjermbilder og noVNC) via skriptene i `ui/e2e-app/`. Detaljer i `docs/TESTING.md`.

# Sannheten

- Dette mandatet sier mål og fullmakter. `docs/udir-krav.md` og D350–D354 sier hva som skal bygges. `docs/*.md` sier hva som er avtalt om oppførselen ellers. Kode og tester viser hva som faktisk er bygget.
- Det som er merket «brukerens valg» står. Det som er agentens forslag i `udir-krav.md`, kan PL presisere når det gjør kravet mer oppfylt; endringen føres i `kjoring/logg.md` med begrunnelse.
- Agentene eier implementeringen. De avgjør selv det kravene lar stå åpent, og fører valget i docs der andre finner det.
- Mer kode må kunne forsvares med et krav, en test som feiler uten den, eller en måling.

# Sporene

Bølge 1: `riktighet`, `eksamen`, `bygg`. Bølge 2 når plass blir ledig: `uu`, `utrulling`, `tao`. PL fordeler filene i `kjoring/plan.md`.

| Spor | Krav | Prøves først |
|---|---|---|
| `riktighet` | KR12 og T6: NDLA-benken (`Pensumbase/arbeid/skolecas-ndla/`) og gap-benken kjøres med `rad_runner` mot `main`; en eksamensbenk bygges fra `~/ATSeland/prøveretter/kilder/eksamensoppgaver/` (10. trinn, 1P, 1T, 2P, 2P-Y, R1, R2, S1, S2, 2023–2026) med Udirs sensorveiledninger som fasit (`prøveretter/kilder/udir-tekst/`). Når Setika og SymPy er enige mot en menneskeskrevet fasit, merkes fasiten mistenkt. Alle galt svar og hull rettes på laveste lag. En resultatside i repoet viser bare tall per fag og årgang. | Kjøre NDLA-benken på nytt og telle hva som gjenstår |
| `eksamen` | KR1 (eksamensprofil i app og webapp, D351), KR10 (kandidatnummer, D352), KR2, KR14, KR11 | KR11: hva SEB beholder etter krasj (WKWebView-prøven og SEB i Windows-VM-en); kan ende med «går ikke», med grunn |
| `bygg` | KR3, KR6, KR4 (V26, H26, D353; repo- og skriptdelen, utrulling krever ja), KR5 (pakke og driftsside for egen hosting), KR8 (sjekk for uoversatt tekst), KR9 (personvern i appen), KR13 | – |
| `uu` | KR7: WCAG 2.1 AA, VoiceOver-sjekklisten så langt den kan automatiseres, NVDA i Windows-VM-en, tilgjengelighetserklæring | Starter etter at eksamensprofilen er flettet |
| `utrulling` | KR16 (D354): stille installasjon uten administratorrettigheter, pakker for skolenes styringsløsninger, automatisk oppdatering som kan slås av, og bygg som oppfyller kravene i Mac App Store, Microsoft Store og en Linux-butikk. Innsending og kontoer krever ja | Installasjon uten administratorrettigheter i Windows-VM-en |
| `tao` | T7 i TAO Community Edition på hermes; virker isolering i TAOs iframe, bygges KR15 | T7. Virker det ikke, stopper sporet med en rapport |

- Et spor eier bare det PL har gitt det, og to spor eier aldri samme fil samtidig. Delte filer (`commands.rs`, feilkodene, DTO-ene, `ui/src/i18n/`, designsystemet, `crates/setika-api/src/contract.rs`) har én eier per bølge. Ressursene per spor står i `kjoring/plan.md`.
- Venter et annet spor på en commit, leveres hashen til PL så snart den finnes.
- Sporet som leverer, kjører testene som dekker endringen, med repoets testskript («Tester» i «Fra før kjøringen»). PL ber om siste resultat og loggen, ikke om en ny kjøring. Subagenter i et spor kjører ikke e2e. Hele e2e-suiten kjører PL ved milepæler.
- Endrer et spor UI, tar det skjermbilder av det ferdige i den ekte appen (lyst tema) eller webappen og legger dem i `kjoring/skjermbilder/<krav>/` før det melder ferdig.
- En bakgrunnsjobb har alltid en ansvarlig agent som følger den til den er ferdig.
- Et spor stopper bare egne prosesser, med lagret PID, og installerer aldri pakker i en worktree andre spor bruker.
- Hvert spor fører `kjoring/spor/<spor>.md` og oppdaterer den ved hver commit: hva som er ferdig (med stier og kommandoer), hva som pågår, avtaler med PL, veier som er prøvd og forkastet med grunn, og neste handling. Ferdig arbeid står aldri som ventende.
- Etter en komprimering leser sporet sin `kjoring/spor/<spor>.md` før noe annet. Mangler noe der, spør det `traad-leser` om det står i egen T3-tråd før arbeid gjøres på nytt. PL og tilsynet bruker også `traad-leser` når de vil vite hva som skjedde i et spor.

# Review

- Følg «Review og rettingsrunder» i «Fra før kjøringen»: Astra (codex-review-skillen) på differansen før fletting, triage, én rettingsrunde, kontroll, og «utelatt mot briefen».
- Nye mindre funn føres i `docs/gjenstar.md`. De er ikke en del av «Ferdig når».
- PL får konklusjonen og funnene som er avvist eller fortsatt uavklart.

# Ferdig når

1. Hvert krav KR1–KR16 i `docs/udir-krav.md` har status «oppfylt» eller «tilrettelagt» med bevis ([kode], [kjørt] eller skjermbilde), eller «kan ikke oppfylles i repoet» med grunn og hva eieren må gjøre. T7 er besvart.
2. KR12: NDLA-benken og eksamensbenken er kjørt på siste `main`, ingen kjent sak gir galt svar som ser riktig ut, og resultatsiden er i repoet.
3. Eksamensprofilen er prøvd i den ekte appen (`e2e:app`), i webappen (`e2e:web`) og i WKWebView-prøven.
4. Ingen regresjon: G3, full e2e, `e2e:app` og `smoke:web` er grønne på siste `main`, og Linux (hermes) og Windows-VM-en er kjørt på samme commit.
5. `main` er pushet, og `kjoring/sluttrapport.md` sier hva som er bygget og verifisert, hva som fortsatt er uverifisert, og hva eieren må gjøre (utrulling, kontoer, Udir).

**Sluttstrek:** når siste spor er flettet, kjøres én integrert sluttserie (punkt 4). Holder den ikke, får sporene én runde med rettinger og én ny serie. Deretter stopper kjøringen uansett, og det som feiler, står i sluttrapporten med årsak.

# Stopp når

PL stopper og spør stedfortrederen bare når:
- prosjektet må endre retning eller gå på akkord med målet
- et krav ikke kan oppfylles uten å bryte et av eierens valg, eller krever ny UX som kravene og beslutningene ikke dekker og som ikke er liten
- noe er merket «krever ja»

**Kvoten (eierens valg 2026-12-19):** når et Claude-kvotevindu har 1 % igjen (99 % brukt, `~/.claude/skills/langkjoring/scripts/kvote.py --terskel 0.99`), committer sporene det de har, PL fører status i `kjoring/logg.md`, og kjøringen stopper. Den startes igjen bare når eieren sier det.

# Fremdrift

- Tilsynet er stedfortrederens tråd. Den ser på kjøringen hvert 30. minutt, sjekker kvoten og melder til eieren.
- Har et spor gått én time siden siste commit uten bedring, gir PL problemet til Fable og Astra med effort `high`, hver for seg, med beskjed om å tenke utenfor boksen og foreslå løsninger. Hovedagenten velger veien videre.
- Tilsynet melder til eieren når ingen commit har ført nærmere ferdig når på fire timer.

# Prosjektet

- `docs/udir-krav.md`: specen og status per krav. `docs/beslutninger.md` D350–D354: eierens valg. `docs/eksamensmodus.md`, `docs/webapp.md` («Safe Exam Browser»), `docs/universell-utforming.md`, `docs/windows-test.md`, `docs/linux-test.md`.
- Benkene og kildene (utenfor git): `~/ATSeland/Pensumbase/arbeid/skolecas-ndla/` og `skolecas-gap/`, `~/ATSeland/prøveretter/kilder/` (eksamenssett, sensorveiledninger, `kunnskapsbase/data/eksamener.json`), `~/ATSeland/Fysikksimuleringer/matematikk.net/res/eksamen/` (løsningsforslag fra brukere).
- `crates/setika-api/examples/rad_runner.rs`: kjører CAS-rader slik appen gjør.
- `~/ATSeland/Math-RAG/deploy/` (`publish-setika.sh`, `Caddyfile`): utrullingen; endringer der krever ja før de tas i bruk.
- `kjoring/plan.md`, `kjoring/logg.md`, `kjoring/spor/<spor>.md`, `kjoring/skjermbilder/` og `kjoring/sluttrapport.md`: kjøringens egne filer. `kjoring/2026-12-18/brief-felles.md` er et godt utgangspunkt for den felles briefen.
- Testkøen (`pnpm -C ui e2e:files`, `e2e:app`, `e2e:web`, `e2e:ekte`, `smoke`, `smoke:web`, `a11y:voiceover`), `ui/e2e-app/linux/kjor.sh` (hermes), `ui/e2e-app/windows/kjor.sh` (Windows-VM, krever pushet gren).
- `~/ATSeland/maskin/bin/rydd-worktrees.sh --nå <worktree>` etter fletting.

# Fra før kjøringen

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
Gangetegn (brukerens valg 2026-12-20, D357): ganging uten tegn er lov bare der den er entydig (`2x`, `2(x+1)`, `(x+1)(x-1)`, `2πr`, `xe^x`, `ax`). Der motoren ellers må gjette, kreves `*`: et navn rett foran `(` som ikke er en funksjon (`a*(x+1)`, `p*(1-p)`), gir feil med rett-knapp. Ingen bokstavlister eller gjetting. Detaljer i `docs/inntasting.md`.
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
- **Hjelpen følger koden** (brukerens valg 2026-12-20). Koden er sannheten, og hjelpen skal beskrive det den gjør. Endrer du noe eleven ser eller kan gjøre (kommandoer, verktøy, menyer, feilmeldinger, svarform), oppdaterer du hjelpen i samme commit: registeret i `crates/setika-api/src/commands_help/registry/` og sidene i `hjelp/`, etter `docs/hjelp-stil.md`. Skriv bare det som endret seg, uten å utvide siden. `cargo test -p setika-api --test hjelp` kjører eksemplene mot motoren og sjekker navn og stil; `UPDATE_HJELP=1` skriver `ui/src/generated/hjelp.json` på nytt. Se `docs/hjelp.md`.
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

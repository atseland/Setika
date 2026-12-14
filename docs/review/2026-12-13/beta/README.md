# Klar for første offentlige beta (fra 2026-12-13)

Gjennomgang og retting i runder, med Claude og GPT som blir enige. Orkestratoren er hovedøkten (Claude Opus).

## Brukerens valg 2026-12-13

- **Omfang:** kvalitet. Det vil si gjennomgang og retting av UI/UX, matematiske algoritmer, kanttilfeller osv. Signering, oppdatering og kanal for tilbakemeldinger er ikke med.
- **Brukere:** lærere. Windows først, Mac også. Det skal også komme en webapp for å gjøre testingen enklere. Hvordan den skal bygges, er ikke avgjort (se «Webapp» under).
- **Modeller:**
  - GPT-6.3 Astra medium gjør review.
  - GPT-6.3 Astra low løser opp implementeringer som står fast.
  - Claude Opus 5.5 medium/high er partner for GPT i review og når noe står fast.
  - Sonnet medium og Haiku brukes der de gir verdi.
- **Uenighet:** Blir Claude og GPT ikke enige etter én runde med argumenter, avgjør orkestratoren det som kan rettes senere og skriver begrunnelsen i loggen under. Retning for UX og produkt går til brukeren.
- **Eksamensmodus:** betaen lover ikke eksamensmodus. Den venter på SEB.
- **Ferdig når:** erstattet 2026-12-14 av T3 under. Opprinnelig: en hel runde der begge modellene ikke finner noen blokker i noe område, og full e2e pluss `e2e:app` er grønt på Mac og i Windows-VM-en.
- **Stopp når:** to runder på rad gir bare mindre funn, eller disken går under 40 GB uten at noe kan ryddes. Funn som krever et produktvalg, samles til brukeren uten at alt stopper.

## Slik går én runde (orkestratorens forslag, godtatt av brukeren 2026-12-13)

1. **Review** (bare lesing): hvert område gjennomgås av GPT-6.3 medium og Opus hver for seg. Rapportene legges i `runde<N>/`.
2. **Krysskontroll:** hver modell sjekker den andres funn og svarer enig, uenig eller gjenskapt.
3. **Felles liste** i `runde<N>/funn.md`, sortert etter alvorlighetsgrad.
4. **Retting** i worktrees (maks 3 samtidig), av GPT-6.3 low eller Sonnet. Opus løser opp der det står fast.
5. **Diffreview** av den andre modellfamilien.
6. **Fletting**, de berørte e2e-filene, og push av `main`. Så starter neste runde.

## Justeringer 2026-12-14 (orkestratorens forslag F1–F6, godtatt av brukeren: «Fiks og fortsett»)

- **F1, terskel:** kontrollen etter en rettingsrunde spør bare etter blokkere, det vil si noe som er verre enn main, eller noe en lærer eller elev treffer i vanlig bruk. Konstruerte kanttilfeller som ikke er verre enn main, gir ingen ny runde. De føres i `docs/gjenstar.md`.
- **F2, smale rettinger:** briefen ber om den minste rettingen som fjerner det gale svaret. En feilkode er ofte bedre enn ny logikk. Bakgrunnen er at de brede rettingene med symbolske bevis i R2-GEO og R2-CAS ga nye regresjoner i hver runde.
- **F3, én eier av `docs/gjenstar.md`:** agentene skriver restene i sin del av `runde<N>/funn.md`. Orkestratoren gir E-numre og fører dem inn i `gjenstar.md` ved fletting. E34 og E35 ble tatt av to grener samtidig.
- **F4, tidlig test på Windows:** VM-en kjører `ui/e2e-app` på main etter hver bølge, ikke først til slutt.
- **F5, rydding:** `rydd-worktrees.sh` kan fjerne én navngitt worktree med en gang når den er flettet og ren, uten å vente 30 minutter.
- **F6, runde 3:** briefen rettes mot lærerflyter i den ekte appen på Windows (installasjon, åpne `.skcas`, lagre, PDF), ikke mot flere matematiske kanttilfeller.

## Justeringer 2026-12-14, del 2 (brukerens valg: T1, T2, T3 og T5)

Bakgrunn: i runde 1 og 2 tok review og krysskontroll rundt en halvtime per runde, mens retting, kontroll og ny retting tok fire timer. Det meste av rettingen gjaldt mindre funn og konstruerte kanttilfeller. Disse reglene gjelder foran F1 og trinn 4 og 5 i rundebeskrivelsen over, og de gjelder fra nå av, også for grenene som er i arbeid.

- **T1, bare blokkere og viktige funn rettes.** Mindre funn rettes ikke i betaen. Orkestratoren fører dem i `docs/gjenstar.md` uten å starte en agent.
- **T5, triage før retting (som D-84 i agentoppsettet).** Hver reviewer merker hvert funn med «vanlig bruk» eller «kanttilfelle». Orkestratoren avgjør hvert funn før rettebriefen skrives. Merket er bare et hint.
  - Vanlig bruk betyr at en lærer eller elev treffer det i en vanlig oppgave. Slike funn rettes hvis de er blokkere eller viktige.
  - Kanttilfelle betyr at det krever uvanlig inndata, ekstreme tall, timing eller oppsett. Slike funn rettes bare hvis følgen er datatap, en ødelagt fil eller et sikkerhetshull. Ellers går de til `docs/gjenstar.md` med én setning om hvorfor.
  - Rettebriefen lister bare funnene som skal rettes. Den sier aldri «rett det som holder».
  - En ny test eller fil for et kanttilfelle krever en begrunnelse i briefen.
- **T2, én rettingsrunde per gren.** Etter rettingen kommer én GPT-kontroll med ett spørsmål: er grenen verre enn `main` i vanlig bruk?
  - Er svaret nei, flettes grenen, og restene føres i `docs/gjenstar.md`.
  - Er svaret ja, rettes bare den regresjonen, med den minste rettingen. Orkestratoren sjekker rettingen med testen og fletter uten ny GPT-kontroll.
- **T3, ferdig når og stopp når.**
  - **Ferdig når:** lærerflytene i runde 3 (T1 og T2 i `runde3/BRIEF.md`: installere, åpne `.skcas`, lage et dokument, lagre og åpne igjen, PDF) er prøvd i den ekte appen på Windows-VM-en og på Mac uten blokker i vanlig bruk, og full e2e pluss `e2e:app` er grønt på Mac og i Windows-VM-en.
  - **Stopp når:** runde 3 er den siste. Det som står igjen etter rettingen i runde 3, går i `docs/gjenstar.md`, og betaen er klar. Det gjelder ikke en blokker i vanlig bruk; den legges fram for brukeren. Disken under 40 GB gjelder fortsatt.

## Alvorlighetsgrad (orkestratorens forslag)

- **Blokker:** et galt matematisk svar som vises som riktig, datatap eller ødelagt fil, krasj eller heng uten mulighet til å avbryte, sikkerhetshull, eller en lærerflyt som ikke lar seg fullføre. Lærerflytene er å lage et dokument med oppgaver, CAS, graf, konstruksjon, regneark, lagre og åpne, og eksportere PDF. Feil som bare finnes på Windows, teller like mye.
- **Viktig:** noe en lærer treffer i vanlig bruk. Det kan være en feilmelding som villeder, et forvirrende grensesnitt, en tekst som mangler på ett språk, en barriere i tilgjengeligheten i en hovedflyt, eller en tydelig treghet i vanlige dokumenter.
- **Mindre:** pussearbeid.

Et funn blokkerer bare hvis en lærer kan treffe det i vanlig bruk (CLAUDE.md).

## Områder i runde 1

| Kode | Område |
|---|---|
| L1 | UI/UX for lærere i den ekte appen (skjermbilder i `skjermbilder/`), med Windows først |
| L2 | CAS-matematikk: riktige svar, kanttilfeller, eksakt mot desimal, grader |
| L3 | Geometri, grafikk og 3D: konstruksjoner, dynamikk, plotting, numerisk robusthet |
| L4 | Regneark, sannsynlighet og statistikk, kalkulator, Python |
| L5 | Robusthet og data: filformat, angre, avbryt, panikk, PDF, i18n, tilgjengelighet, Windows-stier, sikkerhet |

## Webapp

Brukeren vil slippe en webapp (2026-12-13). Den finnes ikke i dag [kode]: `crates/skolecas-api/examples/e2e_server.rs` er en testserver som bare lytter på 127.0.0.1. Valget av arkitektur legges fram for brukeren.

Hva som er funnet så langt:
- **Kompilering** [kjørt] 2026-12-13: `cargo check -p skolecas-api --target wasm32-unknown-unknown` går gjennom uten feil.
- **Det som må gjøres i nettleseren** [kode], ikke prøvd:
  - `Instant::now` brukes i blant annet `budget.rs`, `cas_points.rs` og `locus.rs`, og gir panikk i nettleseren.
  - `budget.rs` starter en tråd.
  - Filvelger, lagring og PDF går i dag gjennom Tauri.
  - `ui/src/transport.ts` har allerede en HTTP-vei for testserveren.

## Logg over uenighet og avgjørelser

- 2026-12-13, brukeren: W1 (WebAssembly i nettleseren) er godkjent for webappen.
- 2026-12-13, brukeren: «Du styrer avgjørelsene herfra og ut.» Orkestratoren avgjør fra nå av. Grensene i CLAUDE.md og de globale reglene gjelder fortsatt: ting som ikke kan angres, krever brukerens ja.
- 2026-12-13, orkestratoren: W1 kjøres som eget spor parallelt med review-rundene. Webappen skal gjøre testingen enklere, så den bør komme tidlig. Opus high implementerer fase 1, og GPT-6.3 medium tar review av diffen.
- 2026-12-13, orkestratoren: gamle byggemapper i `target/debug/build`, urørt i over 2 døgn, ble slettet (fra 35 til 69 GB ledig). Det er byggemellomlager som cargo lager på nytt.
- 2026-12-13, orkestratoren, runde 1: Claude og GPT var uenige om alvoret i seks funn etter én argumentrunde. Alle seks avgjøres i GPTs favør, etter mandatets definisjon: et galt svar som vises som riktig, og datatap, er blokker.
  - **L2-G-1** (`Løs(x/x=1)` gir alle reelle tall): blokker.
  - **L3-G-1** (avstand 0 for skrå linjestykker): blokker.
  - **L4-G-02** (`AntallHvis` teller dobbelt): blokker.
  - **L4-G-03** (klassegrensene): blokker. Samme rotårsak som L4-G-01.
  - **L5-G-1** (lagring over en nyere versjon): blokker. Lærere jobber i samme synkroniserte fil hjemme og på skolen.
  - **L1-G-2** (PDF-hjelpen lover at utelatte rader blir borte): viktig.
  - Claude begrunnet nedgraderingene med at tilfellene er sjeldne, men eksemplene er vanlige i undervisningen.
- 2026-12-13, orkestratoren, runde 1, flettinger og avgjørelser:
  - **R-AVR, R-GEO og R-STAT er flettet.** R-GEO og R-STAT gikk to rettingsrunder hver med GPT-kontroll. Det som gjensto etter runde to, er kanttilfeller ved ekstreme tall (rundt 2⁵³, 10¹³–10¹⁵) eller fantes på main. Det står i `docs/gjenstar.md` (E22, E24).
  - **Tierpotens (L3-C-3) er tatt ut av R-GEO.** `2e-3` betyr i dag `2·e − 3`, og lagrede filer tolkes på nytt ved åpning, så en ny regel ville endret svar i eksisterende besvarelser. Hvordan tierpotens skal skrives, er lagt fram som valg for brukeren (V4 i `docs/gjenstar.md`).
  - **Språktesten som feilet på main (E23)** var en ekte feil: Lagre i innstillingsdialogen sendte et gammelt 2D-utsnitt og laget et angresteg, så Ctrl+Z etter et språkbytte angret utsnittet i stedet for raden. Rettet i 898095a2 ved at dialogen bare sender feltene som er endret.
  - **Vakta:** `e2e:web` med filer behandles som `e2e:files`, bare når skriptargumentet er nøyaktig `e2e:web` (implementerens forslag, strammet inn etter GPT-kontroll, godtatt av orkestratoren).
  - **W1 (webappen):** GPT fant ni funn i første review og fem i kontrollen. Rettingsrunde 2 pågår.
- 2026-12-13, orkestratoren: **W1 (webappen) er flettet** etter to rettingsrunder. Siste GPT-kontroll fant ingen endring i skrivebordsappen eller testserveren. Ett funn i webappen står igjen som kjent begrensning (P4 i `docs/gjenstar.md`, `docs/webapp.md`): etter et motorkrasj med en kopi som er eldre enn siste fanebytte, kan et svarutkast havne i feil oppgave og erstatte et svar der. Det krever en ekte panic, som ikke er sett.
- 2026-12-13, orkestratoren: **R-FIL er flettet** etter review og én rettingsrunde. Kontrollen fant fire nye kanttilfeller i sikkerhetskopiene (to maskiner mot samme datamappe uten låsing, midlertidig låsefeil, pause over 60 s mellom to systemkall, symbolsk lenke som låsfil). Ingen treffes i vanlig bruk, og grenen er tryggere enn main, så de står som kjente begrensninger i E26. Den nye dialogen «Filen er endret» (Lagre som kopi / Skriv over / Avbryt) er agentens forslag, godtatt av orkestratoren fordi den retter en blokker med et vanlig mønster; brukeren bør se den i appen.
- 2026-12-13, orkestratoren: **R-UI er flettet** etter review og én rettingsrunde. GPT fant to blokkere i startvinduet: det fikk ikke plass ved 1366 × 768 og 150 % skalering, og størrelsen ble målt på skjermen under musepekeren, mens Tauri sentrerer på hovedskjermen. I tillegg ble segmentknappene i kalkulatoren 32 px. Alle tre er rettet: hele vinduet får nå plass, også når det betyr lavere enn 480 px, og størrelsen måles på hovedskjermen. Kontrollen var ren. Lav flate (40 og 36 px mål under 680 og 580 px høyde), «Kamera» i 3D og hintet om at Grader/Radianer gjelder hele dokumentet er agentens forslag, godtatt av orkestratoren. Brukeren bør se dem i appen. Ikke verifisert: ekte Windows med 125–150 % skalering (Windows-VM-en kjøres etter R-CAS).
- 2026-12-13, orkestratoren: **R-CAS er flettet** etter review og to rettingsrunder. Den siste GPT-kontrollen var ren. Runde 1 rettet tre nye gale svar fra grenen: nullpunkter som forsvant ved siden av abs-faktorer, eksakte ulikheter avgjort med relativ toleranse, og grener slettet på et flyttallsvilkår. Runde 2 rettet en variant der et knekkpunkt ble regnet som null. Den stykkevise abs-løsningen avgjør nå nullpunkter og fortegn eksakt, og gir feilkode når det ikke går. Det som gjenstår, står i E33 i `docs/gjenstar.md`. Viktigst er at en sum bak en definisjon (`S(n) := Sum(…)`, så `Løs(S(n)=110)`) fortsatt kan gi en negativ rot; den skal rettes i geometrilaget. Agentens valg, godtatt av orkestratoren: `cas.countNotWhole` når antallet ledd ikke er helt; standardform fra 10¹⁵, eller når avrunding ville endret heltallet; feilmelding fra Polynomdivisjon når divisorens ledende koeffisient er en bokstav; ≈-linje i grader; omskriving av dobbel vinkel bare når løseren ellers gir opp; telling av løsninger bare med to tallgrenser.
- 2026-12-13, orkestratoren: **B18 (tierpotens) er flettet** etter review og to rettingsrunder. E-notasjon (`2e-3`) leses nå som 2·10⁻³. Eldre filer (format før 3.4) skrives om ved åpning, og hver omskriving kontrolleres mot mains lesing. Feiler kontrollen, får brukeren feilkode i stedet for et endret svar. Testen bruker en ekte fil lagret av main. Etter runde 2 fant GPT ett konstruert kanttilfelle (dokumentets egne navn i et listeledd, se B18 i `docs/gjenstar.md`). Repoets regel ber om å legge et slikt funn fram for brukeren etter to runder, men brukeren har gitt orkestratoren avgjørelsene. Valget er å flette med kjent begrensning, fordi det kan gjøres om og ikke treffes i vanlig bruk. Agentens valg V1–V11 er godtatt av orkestratoren. Ett av dem: en ny fil (3.4) åpnet i en eldre app leser `2e-3` som Eulers tall, men ingen eldre app er sluppet.
- 2026-12-14, orkestratoren: **R2-GEO er flettet** etter review og to rettingsrunder. Blokkerne B5 (røringspunkt ved desimalradius) og B6 (50 falske punkter for like grafer) er rettet. Kontrollen etter runde 2 fant fire nye funn ([R2-GEO-kontroll2-gpt.md](runde2/R2-GEO-kontroll2-gpt.md)). To er regresjoner fra grenen, men bare i kanttilfeller: to stykkevise grafer som bare møtes i ett punkt, og `0^x`. De to andre fantes på main. Rotårsak: grenen avgjør like grafer og overlapp med symbolske bevis, og vilkår og definisjonsmengder slipper gjennom ved grensene. Repoets regel ber om å legge funn etter to runder fram for brukeren, men brukeren har gitt orkestratoren avgjørelsene. Valget er å flette med kjente begrensninger (E34 (6) i `docs/gjenstar.md`), fordi grenen retter to blokkere og endringen kan gjøres om. Den nye meldingen `geo.graphsOverlap` (like grafer med ulik definisjonsmengde, som `x²/x` mot `x + 1`) er agentens forslag, godtatt av orkestratoren.
- 2026-12-14, orkestratoren: **R2-CAS er flettet** etter review og to rettingsrunder. Den siste GPT-kontrollen var ren. Blokkerne B2 (summer med sammensatte grenser), B3 (avrundet svar brukt som eksakt) og B4 (likningssystem mister definisjonsmengden) er rettet. Runde 1 rettet fire regresjoner fra grenen: brøkrøtter som forsvant, 12 i stedet for 15 sifre i `Numerisk`, standardform for eksakte heltall og `≈` på `Numerisk(x+1)`. Runde 2 rettet et konstruert tilfelle med feil fortegn i NLøs. Det ble rettet fordi det var en regresjon, men etter F1 ville det ikke fått egen runde. Agentens valg, godtatt av orkestratoren: tre nivåer for tilnærmingsmerket (`Exact`, `Rounded`, `Numeric`), der bare `Numeric` rundes på nytt, og `cas.countNotWhole` beholdt. Det som gjenstår, står i E35.
- 2026-12-14, orkestratoren: **Windows-VM-en (F4)** kjørte på main. Første bygg (GitHub 49183793500) feilet: `src-tauri/src/pdf.rs` manglet `msg!` i modulen som bare kompileres på Windows. Det var en regresjon fra R-UI, som macen ikke kan se. Rettet i 388dedfa. Etter det var `ui/e2e-app` 37/37 grønne i VM-en (GitHub 49184523170). [forslag] Windows-bygget på GitHub bør kjøres etter hver fletting som rører `src-tauri/`, fordi `cargo check --target x86_64-pc-windows-msvc` stopper i tauri-build på macen.
- 2026-12-14, orkestratoren: **R2-WEB er flettet** etter review og én rettingsrunde. Kontrollen var ren. Blokkeren B1 er rettet: webappen spør «Ble filen lagret?» etter hver nedlasting, og viser «Lagret» og fjerner • først etter ja. Den varsler også før fanen lukkes når en celle eller topptekst ikke er sendt. Rester står i E36. Agentens valg, godtatt av orkestratoren: et modalt spørsmål etter hver lagring, også Ctrl+S. Det bør brukeren prøve i webappen.
- 2026-12-14, orkestratoren: **R2-UI er flettet** etter én kontroll etter T2, som var ren. `.skcas` åpnes nå med dobbeltklikk: startargument på Windows, `RunEvent::Opened` på macOS og samme åpneflyt som Fil > Åpne. Zoomstripen ligger vannrett under 680 px høyde. Ekte dobbeltklikk fra en installert pakke er ikke prøvd (P5). Produktvalg til brukeren: grenen gjør at bare én SkoleCAS kan kjøre om gangen på Windows (`tauri-plugin-single-instance`), så et dobbeltklikk åpner fila i vinduet som allerede er åpent. Det fulgte av orkestratorens brief. GPT påpekte at lærere da ikke kan ha to besvarelser i hvert sitt vindu.
- 2026-12-14, orkestratoren: **R2-STAT er flettet**, og dermed er alle fem gruppene i runde 2 flettet. Kontrollen etter T2 fant én regresjon i vanlig bruk: dobbel omregning til grader for `sin(30+asin(x))` med ≈. Den er rettet og sjekket med testen, uten ny GPT-kontroll (T2). Kanttilfellet i histogramtoleransen (tall rundt 10^14 med smale klasser) står i `docs/gjenstar.md`. Agentens valg, godtatt av orkestratoren: CSV med desimalkomma gir bare en melding, `cas.notList` regnes som en figurfeil, og `c:c` og `C2:C` er utelatt, fordi de ville endret lagret formeltekst. **Full e2e på main etter runde 2:** 597 tester, 589 ok, 0 feil.
- 2026-12-14, brukerens valg til runde 3: **Q1**: sikkerhetskopi i webappen (V1) tas når hosting bestemmes. **Q2**: webappen skal bruke File System Access (B19). **Q3**: svar fra sannsynlighetspanelet skal med i besvarelsen og PDF-en (B20). **Q4**: flere SkoleCAS-vinduer skal kunne kjøre samtidig på Windows, som før R2-UI. Q4 bygges i R3-APP. Q2 og Q3 bygges når en plass blir ledig.
- 2026-12-14, orkestratoren: **R3-STATGEO er flettet** etter en ren kontroll etter T2. Rester står i E38 (18, 19).
- 2026-12-14, orkestratoren: **R3-APP er flettet** etter en ren kontroll etter T2, med Q4 (single-instance fjernet, egen sikkerhetskopi med lås per kopi av appen). Windows-koden ble først bygget på GitHub etter fletting. Rester står i E38 (21, 22). R3-CAS fikk tre regresjoner i vanlig bruk i kontrollen og retter dem i én runde. F4 er et kanttilfelle og står i E38 (20).
- 2026-12-14, orkestratoren: **Windows-VM-en** kjørte `ui/e2e-app` 37/37 på 67248399 (GitHub 49198195365), etter R3-APP og Q4. **R3-CAS er flettet** etter én rettingsrunde for F1–F3 fra kontrollen. F1 var bredere enn rapporten sa: `6/a(2)` og `2^a(2)` var også feil. Orkestratoren sjekket rettingen uten ny GPT-kontroll (T2): `beta_r3_cas` 11/11 og e2e `cas` og `cas-rows` 45/45 på main. Rester står i E38 (20, 23).
- 2026-12-14, orkestratoren: **B20 er flettet** (brukerens valg O3, filformat 3.5) etter én rettingsrunde for F1 fra kontrollen: `$n` til en sannsynlighetspost virket ikke. Rettingen er sjekket uten ny GPT-kontroll (T2): `rows_below_read_the_post_with_dollar_n` passerer, og e2e `besvarelse` og `probability` gir 22/22 på main. Kanttilfellene F2 og F3 står i E38 (25), og desimaltegnet i E38 (26).
- 2026-12-14, orkestratoren: **B19 er flettet** (brukerens valg Q2) etter én rettingsrunde. Kontrollen fant at Ctrl+S kunne skrive over en fil som var endret i en annen fane. Nå spør webappen «Filen er endret» før den skriver. Rettingen er sjekket uten ny GPT-kontroll (T2): e2e:web `web` og `files` gir 22 ok og 0 feil på main, og smoke:web består. De ekte dialogene i Chrome er ikke prøvd. E39 er ny UX og venter på brukerens valg.
- 2026-12-14, orkestratoren: **B19 er flettet, og runde 3 er ferdig etter T3.** Sluttsjekken ble kjørt på main 9da75732. Ingen blokker ble funnet i vanlig bruk.
  - Full e2e på Mac: 600 tester, 592 ok, 0 feil.
  - `e2e:app`: 37/37 på Mac og 37/37 i Windows-VM-en (GitHub 49204179377). Det dekker å lage en besvarelse og eksportere PDF i den ekte appen.
  - Installasjonspakken for Windows (GitHub 49204182813) ble installert i VM-en. `.skcas` åpnet seg gjennom skallet, og en fil til ga et nytt vindu (Q4). Avinstallasjonen virket.
  - På Mac åpnet en debug-`.app` en `.skcas` fra LaunchServices.
  - Det som ikke er prøvd, står i P5. Det gjelder blant annet installasjon uten administratorrettigheter (VM-brukeren er administrator) og et ekte dobbeltklikk med musa.

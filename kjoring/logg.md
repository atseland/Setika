# Logg for langkjøringen 2026-12-18

Vesentlige valg med opphav (`eier`, `stedfortreder` eller `PL`) og begrunnelse. Nyeste nederst.

## 2026-12-18

- **PL:** Plan i `kjoring/plan.md`. Sju spor i tre bølger: `motor`, `deloppgave` (del A bokstavlista og D347, del B
  D343) og `besvarelse` i bølge 1; `flate` (D344 uten K1), `sannsynlighet` (D340, D346) og `data` (D338, D339) i
  bølge 2; `klikk` (D342) i bølge 3. Grunn: `motor` blokkerer Tangent i D344 (C4) og bærer T38, som endrer
  forventet brøkvisning i mange tester; bokstavlista blokkerer D346 (og D343, D347); D341 er størst og blokkerer
  D342. D344 K1 er lagt i `motor` fordi den rører navngiving av CAS-rader sammen med D345 H1.
- **PL:** Bildeposten fra Sannsynlighet (D341, Q26/Q27) bygges av `sannsynlighet`, ikke `besvarelse`: bildet er
  grafikkfeltet fra D340, og `besvarelse` viser bildeposter generelt (som Python-bildene i dag).
- **PL (avvik fra mandatets ordlyd «én eier per bølge»):** tekstene i `ui/src/i18n/{nb,nn,en}.json` eies per
  nøkkelprefiks, ikke av ett spor: hvert spor endrer og legger til bare under prefiksene for sitt område, og PL tar
  flettekonflikter. Nye feilkoder: alle kan legge til med eget prefiks, bare eieren (`motor` i bølge 1) endrer og
  fjerner. Designsystemet: `deloppgave` eier i bølge 1, andre legger bare til. Grunn: alle UI-spor trenger nye
  tekster, og å samle dem hos ett spor ville stoppe de andre; to spor endrer aldri samme nøkkel. Samme ordning ble
  godtatt i forrige kjøring, men det var et annet mandat, så den meldes på nytt.
- **PL:** Ingen basis-G3 og push før start. `main` er 20 commits foran `origin`, men alle er docs og `kjoring/`;
  koden er lik `origin/main`, som besto G3 ved forrige push.
- **PL → stedfortreder (ESKALERING, «krever ja» for endring utenfor repoet):** push-vakta nekter `git push` fra PL.
  Sitatet i `~/ATSeland/claude-code-harness/oppsett/hooks/push-lov.json` er «Push av `main` til `origin` er tillatt
  uten å spørre når G3 består.», men `CLAUDE.md` linje 104 har nå komma etter «består» («…når G3 består, og pushen
  ruller da også ut webappen …»), så sitatet står ikke ordrett og den stående loven gjelder ikke for vakta. Forslag:
  endre sitatet til «Push av `main` til `origin` er tillatt uten å spørre når G3 består» (uten punktum). PL endrer
  ikke vakta selv. Kjøringen avhenger ikke av svaret før første push etter bølge 1.
- **16:00 PL:** `cargo clean` på `main` (14,3 GB) før start: 75 GB ledig. Grunn: tre spor samtidig og vaktas grense på
  40 GB. Følge: første G3 på `main` bygger kaldt.
- **16:00 PL:** Bølge 1 startet fra 41c926f0, Opus 5.5 medium:
  - `motor`: worktree `~/.t3/worktrees/SkoleCAS/t3-9187fc0b-2311872c60f5e288`, gren `t3/setika-motor-answer-logic`.
  - `deloppgave` del A: worktree `~/.t3/worktrees/SkoleCAS/t3-ce8cb922-ff8640e290d56561`, gren `t3/cas-subtask-letter-list`.
  - `besvarelse`: worktree `~/.t3/worktrees/SkoleCAS/t3-22fa4f89-ae4fbbee944954b5`, gren `t3/answer-preview-editor`.
  Del A av `deloppgave` er en egen leveranse; del B (D343) startes som nytt spor fra `main` etter flettingen.
- **PL:** `motor` meldte T35 = a4055360 og T38 = 5808add1 (gren `t3/setika-motor-answer-logic`). `flate` venter
  fortsatt på at hele `motor` er flettet (eier `commands.rs`, DTO-ene og feilkodene i bølgen). Funksjonsdefinisjon
  med geometrikommandoer (`l(x):=Linje(A,B)`) gir `cas.notPoint`, fantes før; sporet vurderer det som nærliggende.
- **PL:** `besvarelse` mellomstatus: 41e3112b (utsnitt), f3947b88 (redigering), f6a140b1 (bildeposter, `Task::images`,
  format 3.14). Svar til sporet:
  - Q1: tekstsvar i den delen av en oppgave som ikke har bokstav (oppgave uten deloppgaver, og radene øverst før
    a)). Grunn: utkastet a5-besvarelse-1 viser det og er godkjent; D341 motsier det ikke; uten det kan ikke eleven
    svare med ord på en oppgave uten deloppgaver. Modellen endres uten migrering. PLs valg.
  - Q2: e2e-filene som bruker `.d-page`/`.answer-panel`, oppdateres i `besvarelse`s diff.
  - Q3: formatversjonen tar neste nummer ved fletting hvis `main` har bumpet.
- **PL:** disk 48 GB ledig 16:1x (fra 75). Følges før bølge 2.
- **PL:** `motor` meldte ferdig (7b7f9f6e): T38, T35, T36, T34, D345 og D344 K1. `cargo nextest run --workspace`
  2810/2810, e2e:app 50/50, berørte e2e grønne etter retting av to K1-forventninger (PLs ja). Astra-review i
  `kjoring/review-motor.md` (F1–F5). Triage:
  - Rettes: F4 (avrundet kjeglesnitt med likhetstegn, galt svar som ser riktig ut); fra briefen (utelatt):
    `l(x):=Linje(A,B)`, `Parallell`/`Vinkelrett` og `g(x) := y = 2x+1` som funksjonsdefinisjon (nærliggende til
    T35); den ustabile `g5_decimals::logistic_models_with_decimals_give_decimal_answers` (mandatet: ustabil test
    stopper flettingen).
  - Rettes hvis lite: F1 (H1 gjelder bare når et krav forsvinner; C3 sier «uten forkorting»), F5 (irrasjonale
    kjeglesnitt faller tilbake til generell form).
  - Ikke nå, til gjenstar: F2 (hull ved felles endepunkt i delt funksjon med `x/x`), F3 (hull fra `Positive`-krav,
    `e^(ln(x^2))`). Kanttilfeller, ikke små.
  - Godtatt agentens valg: K1 gjelder bare rader uten navn (`a := x + 1` tegnes som før); innsetting av kjente verdier
    og samling av ledd i definisjoner skjer fortsatt (`a x^2` → `3x^2`).
- **PL → stedfortreder (SPØRSMÅL om eierens valg C3):** C3 sier at `f(x) := (-3)/4·x` vises som −¾·x. `motor` viser
  −3x/4: minuset står foran brøken (T38-regelen), men ifølge sporet skriver appen ikke brøken som koeffisient, heller ikke i andre
  svar (ikke sjekket av PL). PL leser C3 som at T38-regelen gjelder definisjoner, og eksempelet som skrevet løst.
  Skal −¾·x (brøkkoeffisient) inn likevel? Det endrer visningen av alle svar med brøkkoeffisient, ikke bare
  definisjoner. Flettingen venter ikke på svaret; blir svaret ja, legges det i et senere spor.
- **PL:** rettingsrunde for `motor` startet i samme tråd og worktree.
- **PL:** `deloppgave` del A meldte ferdig (7168119d): `LetterList.tsx`/`letters.ts` med README i
  `docs/design/system/components/Bokstavliste/`, D347 i CAS, rettet tapte taster rett etter valget (MathLive-fokus).
  unit 155, e2e 277/280 (0 feil), smoke 11/11, e2e:app 50/50. Utenfor eierskap: `rpc.rs`, `session/rows.rs`,
  `ui/src/backend/api.ts`, `error.cas.subtasksUsedUp` fjernet (nødvendig når `d)` virker etter h). Godtatt.
  Agentens avvik godtatt av PL: 44 px rader, lista høyrejustert mot knappen, «i bruk», bokstavtast velger straks,
  fokus til feltet etter museklikk. Astra-review i `kjoring/review-deloppgave-a.md`. Alle tre funn rettes: F1 (CAS
  teller Python- og regnearkbokstaver som i bruk, bryter C1), F2 (dobbelt merke ved raske valg), F3 (fokus tapt når
  åpneren lukker lista). Rettingsrunde startet.
- **PL:** `deloppgave` del A rettet R1–R3 (dd6d9601): `Subtasks.cas` (bare CAS 2D/3D teller), `cas.subtaskInUse`,
  fokus i `watchDismiss` (`ui/src/shared/popup.ts`). Kontroll fra Astra: CLEAN, ingen regresjon
  (`kjoring/kontroll-deloppgave-a.md`). Flettet i `main` som add17382. D347 venter på UI-godkjenning.
- **TIL STEDFORTREDEREN: D347, skjermbilder i kjoring/skjermbilder/D347/** (lista åpen i CAS, a) og c) i bruk,
  d) markert; den ekte appen, lyst tema). Avvik fra utkast/agentens forslag: radene 44 px, lista høyrejustert mot
  knappen, fokus til feltet etter museklikk.
- **PL → stedfortreder (ESKALERING, blokkerer nå):** `rydd-worktrees.sh --nå` fjerner bare worktrees som er merget
  i `origin/main`, og vakta tillater 3 worktrees. Uten push blir den flettede worktreen til `deloppgave` A stående,
  og bølge 2 (`data`, `sannsynlighet`, `deloppgave` B) kan ikke startes. Push er blokkert av push-vakta (sitatet i
  `push-lov.json`, se over). Trenger: at sitatet rettes, eller et ja til push av `main` fra eieren. PL kjører G3 på
  `main` når `motor` er flettet, så pushen er klar.
- **PL:** `motor` rettingsrunde ferdig (cb1921c3): R1/R5 (≈ ved avrundede eller irrasjonale kjeglesnitt), R3 (testen
  målte veggtid; måler nå CPU-tid på tråden, ny dev-avhengighet `libc`), R2 del 1 (`g(x) := y = 2x+1`), R4 (brøk som
  ble forkortet, vises som skrevet; ca. 30 linjer, godtatt). R2 del 2 (`l(x) := Linje(A,B)`, `Parallell`,
  `Vinkelrett` i definisjon gir `cas.notPoint`) krever ny arkitektur (geo-kommandoer regnes bare i figurveien) og
  føres i gjenstar. Kontroll fra Astra (`kjoring/kontroll-motor.md`): to regresjoner fra R4 (kjent verdi i nevneren
  gir verdi i hullet; gradmodus viser radianformen). Rettes etter mandatet uten ny kontroll.
- **stedfortreder:** D347 godkjent mot beslutningen, med avvikene (44 px, høyrejustering, fokus). C3: −3x/4 er
  riktig; «−¾·x» var et løst eksempel, ingen endring. Tekstene per nøkkelprefiks godkjent. Push/worktree: ligger hos
  eieren; fortsett med det som ikke trenger en fjerde worktree, og kjør G3 når `motor` er flettet. Kvote: Claudes
  ukevindu 80 %, nullstilles 2026-12-20 01:00; hold bølge 2 til det nødvendige og følg mandatet ved 90 %.
- **PL:** `motor` rettet K1/K2 (bcf88567; kjente verdier settes inn før kravene sjekkes; `angles::written_degree_form`
  uten forenkling). Flettet i `main` som 8536b7b4 uten konflikter; contract uendret. G3 lokalt (uten utrulling) bestått
  på 8536b7b4 på 242 s.
- **PL:** gjenstar: T34 og T35 fjernet (bygget med tester, ingen UI-godkjenning trengs). Nye mindre funn: E119 (F2/F3
  hull), E120 (geo-kommando som funksjonsdefinisjon), E121 (desimaler i `Parallell`/`Vinkelrett`). T36, T38 og D345
  fjernes etter UI-godkjenning; D344-raden står til `flate` er ferdig.
- **TIL STEDFORTREDEREN: D345, T38, T36 og D344 K1, skjermbilder i kjoring/skjermbilder/D345/, T38/, T36/ og
  D344-K1/** (webappen, lyst tema). Etter rettingsrunden: kjeglesnitt med desimaler eller uten eksakt form vises med ≈;
  en forkortet brøk i en definisjon vises som skrevet (`(2x+4)/2`), ikke bare når et krav forsvinner.
- **eier:** ja til push (i PL-tråden). **PL:** pushet f2bbcf59 til `origin` (G3 bestått på 180 s, webappen rullet ut).
  Worktreene til `deloppgave` A og `motor` ryddet med `rydd-worktrees.sh --nå`.
- **PL:** Claudes ukevindu 81 % (`kvote.py`), nullstilles 2026-12-20 01:00. Etter stedfortrederens råd startes bare
  `flate` (D344 uten K1; kritisk sti til D342) nå, fra f2bbcf59. `deloppgave` B, `data` og `sannsynlighet` venter.
  Ved 90 % committer sporene og PL vekker seg etter nullstillingen (mandatet).
- **PL → stedfortreder (FORSLAG, krever eierens ja fordi det endrer mandatets roller):** Codex-kvoten er 9 % (5 t) og
  48 % (uke). Spor i bølge 2 kunne gått på Codex (gpt-6.3-astra) i stedet for Opus 5.5, så kjøringen ikke stopper til
  20.12. Ulempe: reviewen må da gjøres av den andre familien (Opus) i stedet for Astra.
- **eier via stedfortreder:** push er stedfortrederens ansvar fra nå. PL pusher ikke selv; når `main` er klar, sender
  PL commit-hashen og G3-resultatet til stedfortrederen med `t3_thread_send`. Pushen 17:41 (f2bbcf59) var ferdig da
  beskjeden kom.
- **stedfortreder:** T36 og T38 godkjent. D345 godkjent med én retting: «x = -1.» skal ha ekte minustegn (−1).
  D344 K1 godkjent med én retting: rader uten navn som ikke kan ha graf, skal ikke vise (overstreket) øye.
  **PL:** begge lagt til `flate` (S1 får endre filen i `setika-api/src/cas/` som formaterer verdien).
- **PL (svar til `flate`):** en CAS-rad uten objekt åpner ingen radmeny (K2/F3 gir den ingen punkter); PLs valg,
  føres i README. Halen i verktøylinja flyttes fra `SharedActions` i `Workspace.tsx` (eies av `besvarelse`) til
  `ui/src/components/toolbar/`; `flate` endrer bare de linjene i `Workspace.tsx`, PL tar konflikten ved fletting.
  `ui/src/state/layout.ts` (`PRESETS`) gis til `flate`.
- **eier via stedfortreder:** nei til Codex for sporene i bølge 2. Sporene går på Opus, reviewen på Astra, som mandatet
  sier. Astra har kreditter som `kvote.py` ikke viser, så Codex-kvoten er ingen grense for review. Mandatet følges ved
  90 % av Claude-kvoten.
- **PL:** `besvarelse` meldte ferdig (0917ee91): D341 med D347-, D343- og Q28-delene; format 3.14; `answer_add_image`
  for bildeposter. nextest 1558, unit 164, e2e 444 ok/1 feil (autocomplete, rettet: forventet auto-navn som K1 fjernet
  på `main`), smoke, smoke:web, e2e:app 51/51; e2e:web 77/78 (ustabil web-lagring-test, fantes før). Agentens valg
  godtatt: hver oppgave på ny side, brede rader brytes ved figuren, delen uten bokstav regnes aldri som manglende svar.
  Astra-review i to deler (`kjoring/review-besvarelse-rust.md`, `-ui.md`). Triage:
  - Rettes: Rust F1 (bilde uten bokstav vises to ganger), F2 (y-skjæringen skal med, brukerens valg i D341), F3/F4
    (bilder ved navnebytte og angre), F5 (lik PNG gir lik ID, sletter feil post), F6 (samlet størrelse, hvis lite);
    UI U1 (markøren etter Esc på tom formel), U2 (klikk i tekst lukker ikke formelen), U3 (tegn under lasting av
    MathLive, hvis lite), U4 (bred formel klippes i PDF), U5 (ustabil web-lagring-test: rett eller karantene).
  - Avvist: deling inne i en deloppgave som er høyere enn en side (må deles; D341 sier «prøver»).
  - Til gjenstar: Ctrl+Z angrer ikke ●/○ i Besvarelse.
- **TIL STEDFORTREDEREN: D341, skjermbilder i kjoring/skjermbilder/D341/** (7 bilder, den ekte appen, lyst tema;
  avvik mot utkastene med grunn i `avvik.md` der). Rettingsrunden endrer ikke utseendet vesentlig.
- **stedfortreder:** D341 godkjent mot beslutningen og utkastene (avvik 1–3 og 6–7, de tre tilstandene, «Tekstsvar:»,
  Python-oppsettet, regnearket), med to rettinger lagt i rettingsrunden: G1 automatisk utsnitt med luft på alle kanter
  rundt alle punktene og aksetall som ikke overlapper (test med fast margin); G2 diagrammet ved regnearket tegnes i
  figurbredden med lesbar tekst. Nye skjermbilder av a), b) og regnearket skal til stedfortrederen etter rettingen.
- **PL:** `besvarelse` rettingsrunde ferdig (013f22f8): R1–R6, U1–U5, G1, G2. Nye feilkoder `answer.imagesMergeConflict`,
  `answer.fileFull`. U5: testens tidsstempel ble tatt i node; nå i siden; 78/78 i samlet e2e:web, ikke lagt i karantene.
  G2 endret `SheetChart.tsx` (ny `textScale`-prop, standard 1), utenfor eierlista, godtatt. Kontroll fra Astra
  (`kjoring/kontroll-besvarelse.md`): én regresjon fra U3 (eksisterende formel kan forsvinne ved avbrudd mens MathLive
  lastes). Rettes etter mandatet uten ny kontroll.
- **TIL STEDFORTREDEREN: D341 (G1, G2), skjermbilder i kjoring/skjermbilder/D341/** `d341-a-etter.png`,
  `d341-b-etter.png`, `d341-regneark-etter.png` (på grenen `t3/answer-preview-editor`, i `main` etter flettingen).
- **PL:** `besvarelse` rettet regresjonen fra U3 (ba10ac1a). Flettet i `main` som eb014cb3 uten konflikter; contract
  uendret; G3 lokalt bestått på 200 s. D347 er ferdig (CAS-delen godkjent, besvarelsesdelen flettet) og fjernet fra
  «Neste byggerunde». Nye mindre funn: E122 (Ctrl+Z for ●/○ i Besvarelse), E123 (rå LaTeX-tegn ved avbrudd under
  lasting). D341/T18 fjernes når stedfortrederen har godkjent skjermbildene etter G1/G2.

## 2026-12-18, deloppgave B startet
- Sporet `deloppgave` B (D343) er startet i worktreen `t3-fc7ab5fc-c48cca2a09740bdb` (grenen `t3/python-subtask-tabs-run-stop`) fra 86b31e51. Kvoten var 82 %. Sporet fører del B i `kjoring/spor/deloppgave.md`.
- PL valgte D343 framfor `sannsynlighet` fordi D343 er mindre og har størst sjanse for å bli ferdig før 90 %. Den rører ikke filene `flate` eier.

## 2026-12-18, D341 godkjent
- Stedfortrederen godkjente G1 og G2 for D341 (`d341-a-etter`, `d341-b-etter`, `d341-regneark-etter`). D341-raden og T18 er fjernet fra `docs/gjenstar.md`.
- Det mindre funnet om luft og plassering av navn i figuren er ført som E124, ikke som en ny retting.

## 2026-12-18, push og sporet sannsynlighet
- Stedfortrederen pushet `main`, og `origin/main` er nå 83dd67dc. Webappen er rullet ut (build:web, smoke:web og publiseringen gikk ok). Worktreen til `besvarelse` var allerede borte da PL skulle rydde den.
- Sporet `sannsynlighet` (D340, D346 og bildeposten fra D341) er startet fra 83dd67dc. Claude-kvoten er 82 %, og stedfortrederen ba om å starte neste spor.
- PL har bestemt at baren med «Gjør til deloppgave», fanene og «+» er den samme i D343 og D346 og bygges én gang. `deloppgave` B lager den som en felles komponent i `ui/src/components/common/` og committer den tidlig. `sannsynlighet` gjør D340, Hypotesetest og bildeposten først, og får hashen til baren av PL.
- `data` og `klikk` er ikke startet. `klikk` venter på at `flate` blir flettet.

## 2026-12-18, hvem som pushet 83dd67dc
- Stedfortrederen spurte om PL hadde pushet. Svaret er nei. PL kjørte bare `sh .githooks/pre-push lokal-g3`, og kroken pusher ikke. Siste push fra PL var f2bbcf59 kl. 17:47, med eierens tillatelse.
- GitHub (`gh api repos/atseland/Setika/activity`) har én push 17:59:10Z, fra f2bbcf59 til 83dd67dc. Lokal reflog har «update by push» til 86b31e51 18:59:11 og en fetch som spolte fram til 83dd67dc 18:59:16. Dette var stedfortrederens push. Den gikk samtidig med at PL committet 83dd67dc og kjørte G3 på den commiten (18:57–19:00).
- Kroken markerte `utrullet-86b31e51` (18:59). Publiseringsloggen sier `serves 20261218-175855-83dd67dc`, altså bygget fra arbeidstreet, som da sto på 83dd67dc. Webappen og GitHub viser samme commit. Forskjellen fra 86b31e51 er bare docs.
- Worktreen til `besvarelse` var allerede borte fra disk og fra `git worktree list`. Grenen `t3/answer-preview-editor` står igjen og er flettet.
- Fra nå committer ikke PL på `main` mens stedfortrederen pusher. PL venter på kvittering for pushen før neste commit.
- Deloppgavebaren `SubtaskBar` er levert av `deloppgave` B i aa29c77f, som én frittstående commit på 86b31e51. `sannsynlighet` henter den inn med cherry-pick. Når D343 flettes, er endringen den samme på begge sider.

## 2026-12-18, deloppgave B levert (D343)
- Grenen `t3/python-subtask-tabs-run-stop` er levert med 16eae5af. Astra går gjennom den i to deler, Rust og UI.
- PL lar ⌘. bli stående som snarvei for Stopp. Den fantes fra før, og forslaget om at Stopp ikke skal ha snarvei, var agentens og ikke eierens. Å fjerne en snarvei som virker, gir ingenting. PL godtar også at tomme programmer ikke lagres (sporets forslag, ført i `docs/python.md`).
- Sporet endret filer utenfor eierskapet: tre RPC-navn i `crates/setika-api/src/commands.rs`, `python_deleted` i `session.rs`, `ui/src/state/content.ts`, `tests/contract/*` og `ui/e2e-app/ui-review.mjs`. PL tar konfliktene med `flate` ved fletting.
- Avvik mot utkastet: «Slett programmet» ligger i ⋯-menyen, slik D343 sier, mens bilde 3 i a8-python-deloppgaver viser det i bokstavlista. Meldingen med «Angre» er lys fordi den bruker den felles toast-komponenten.
- TIL STEDFORTREDEREN: D343, skjermbilder i kjoring/skjermbilder/D343/ (på grenen `t3/python-subtask-tabs-run-stop`, worktree `~/.t3/worktrees/SkoleCAS/t3-fc7ab5fc-c48cca2a09740bdb`).
- Disken har 35 GB ledig, under grensen på 40 GB. Ingen nye worktrees før noe er ryddet.
- Triage av Astra-reviewen av D343 (`kjoring/review-deloppgave-b.md`). Alle funnene rettes:
  - R1 = F1 i Rust og det andre funnet i UI: Angre nektes i den blandede T28-tilstanden. Det er et kanttilfelle, men eleven mister kode.
  - R2: Angre mens et annet program kjører. Meldingen lukkes og ingenting gjenopprettes. Dette er vanlig bruk, og eleven mister kode.
- Stedfortrederen godkjente D343 mot beslutningen og a8-utkastene (bilde 01–06). Godkjenningen gjelder baren, fanene, ▾ og bokstavlista; ▶/■ og hjelpeteksten; begge avvikene (Slett i ⋯ og den lyse meldingen); og PL-valgene om ⌘. og om at tomme programmer ikke lagres. Raden fjernes fra gjenstar når grenen er flettet.
- Rettingsrunden for D343 er ferdig (dcd5a98d, 2936f812). R1 og R2 er rettet, med tester som feilet før rettingen. Kontrollen fra Astra (`kjoring/kontroll-deloppgave-b.md`) sier CLEAN: grenen er ikke verre enn `main` i vanlig bruk. Den fant ett kanttilfelle som er regresjon fra grenen: Angre kan gi en T28-blanding som ikke fantes, men overskriver ikke kode. Det er ført som E125 og ikke rettet, fordi kontrollen sa nei til regresjon i vanlig bruk.
- D343 er flettet i `main`. Kontrakten er uendret. D343-raden og T28 er fjernet fra gjenstar.

## 2026-12-18, push fdd9da6b og sporet data
- Stedfortrederen pushet fdd9da6b (83dd67dc..fdd9da6b) og ga hashen eksplisitt. Webappen er rullet ut. Worktreen til `deloppgave` B er ryddet med `rydd-worktrees.sh --nå`, og det frigjorde 896 MB.
- Disken hadde 39 GB ledig. PL slettet `target/debug/incremental` på `main` (3,1 GB), som bare er cache. Etterpå var det 42 GB ledig.
- Sporet `data` er startet fra fdd9da6b. Det gjør D338 med T37 først og melder D338 for seg, deretter D339.
- Disse sporene kjører nå: `flate`, `sannsynlighet` og `data`. `klikk` venter på at `flate` blir flettet.

## 2026-12-18, sannsynlighet levert (D340, D346, bildeposten)
- Grenen `t3/probability-hypothesis-images` er levert med ece91045. Astra går gjennom den i to deler, Rust og UI.
- Sporet endret filer utenfor eierskapet for å fjerne den gamle posten: `cas/rows/*`, `session/rows.rs`, `storage/document.rs`, `dto.rs`, én linje i `commands.rs`, `CasRow.tsx`, `CasController.ts` og `ui-review.mjs`. PL tar konfliktene med `flate` ved fletting.
- Utelatt med grunn: skjemafeltene i Hypotesetest har ikke symbol foran etiketten, og testgrafen mangler verditekst når det er mange søyler. PL sender dette til stedfortrederen sammen med skjermbildene.
- TIL STEDFORTREDEREN: D340, skjermbilder i kjoring/skjermbilder/D340/. TIL STEDFORTREDEREN: D346, skjermbilder i kjoring/skjermbilder/D346/. Begge ligger på grenen, i worktreen `~/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a`.
- Triage av Astra-reviewen av sannsynlighet (`kjoring/review-sannsynlighet.md`). Alle sju funnene rettes:
  - R1: CAS-kommandoen gir 0 for en svært liten p-verdi. Det er et kanttilfelle, men et galt svar som ser riktig ut.
  - R2: p-området mangler når observasjonen ligger utenfor utsnittet.
  - R3 (F1): et gammelt resultat kan settes inn etter fanebytte.
  - R4 (F2): en inversberegning kan endre en annen fane.
  - R5 (F3): Angre forkaster nytt arbeid.
  - R6 (F4): Tabell gir bilde av grafen. PL bestemmer at bildet skal vise visningen eleven har valgt, fordi D341 sier «bilde av grafikkfeltet».
  - R7 (F5): normaltilnærmingen og advarselen mangler i bildet.
- Stedfortrederen har godkjent D340 og D346 mot beslutningene og utkastene, med fire rettinger:
  - S1: avrundede tall i boksen skal ha ≈ (σ og Var). Avviket «σ uten ≈» er avvist.
  - S2: samme regel for verditekst over søylene i alle fordelinger.
  - S3: etiketter med symbol og kort tekst i Hypotesetest, i rekkefølgen p₀, n, x, α.
  - S4: hele testnavnet skal synes i velgeren.
- Stedfortrederen godkjente også valget om at bildet alltid viser grafen. PL har derfor trukket R6 fra rettingsrunden. S1–S4 er lagt til i samme runde. Nye skjermbilder av 71 og 76 sendes til stedfortrederen etter rettingen.

## 2026-12-18, flate levert (D344 utenom K1, S1, S2)
- Grenen `t3/revise-toolbox-row-menus` er levert med 112016f7. Astra går gjennom den i to deler, Rust og UI.
- Utelatt med grunn:
  - x-aksen i Skjæring. Nullpunkter dekker den.
  - `suggest.rs` og `Construction::duplicate`, som bare brukes av tester.
  - Statusteksten for y-aksen i `Workspace.tsx`.
  - Kommentaren i `App.tsx`.
  - PL sammenholder dette med briefen etter reviewen.
- Agentens forslag:
  - Et punkt på et objekt får egen CAS-rad for alle verktøy (`own_row_part`).
  - Kompakt vinkelmerke.
  - Tettere avstander i verktøylinja.
  - Regresjon står bare i 2D og cas.
- Avvik: graf først og så et punkt utenfor grafen gir tangenten i klikket på grafen. Punkt først og så graf virker som før.
- TIL STEDFORTREDEREN: D344, skjermbilder i kjoring/skjermbilder/D344/ (radmeny/, verktoylinje/), og S1/S2 i kjoring/skjermbilder/D345/ekte-minus-app.png og D344-K1/uttrykk-uten-navn-app.png. Alle ligger på grenen, i worktreen `~/.t3/worktrees/SkoleCAS/t3-da375b17-d292ffa8a0a9aea2`.
- Triage av Astra-reviewen av flate (`kjoring/review-flate.md`). Alle fire funnene rettes:
  - R1: under Linje tok ettklikk fra Graf bort flyten «graf først, så punkt». Det er en regresjon i vanlig bruk. Ettklikk skal bare gjelde når verktøyet startes fra Graf. Dermed trekkes også avviket sporet meldte.
  - R2 (F1): langt trykk kan også utløse klikket på øyet eller Slett.
  - R3 (F2): kompakt form skal brukes under 1024 px også når full form får plass (D344). Rettingen er liten.
  - R4 (F3): Regresjon mangler under «Sist brukt». Rettingen er liten.
- Stedfortrederen har godkjent D344 utenom K1, sammen med S1 og S2. Godkjenningen gjelder verktøylinja ved 1280–800 px, menyene, radmenyen, «Flere» og alle sporets forslag og avvik. Det kommer tre rettinger:
  - V1: overskriften «Linjer» i stedet for «Linjer og vektorer».
  - V2: bryterteksten skal følge kjeglesnittet. Sirkel får «sentrum og radius», ellipse og hyperbel «sentrum og halvakser», og parabel «toppunkt» eller ingen bryter.
  - V3: «Vis grafikken» ser aktiv ut ved 800 px uten grafikkfelt. Årsaken skal finnes.
- PL har lagt V1–V3 til i rettingsrunden sammen med R1–R4. Bildene 40-800, 45, 50, 52 og 53 tas på nytt etter at `main` er flettet inn.
- Rettingsrunden for sannsynlighet er levert (662b3dd7). R1–R5 og R7 er rettet, og S1–S4 likeså.
- Kontrollen fra Astra (`kjoring/kontroll-sannsynlighet.md`) svarer JA, altså at grenen er verre enn `main`. Det er to regresjoner fra grenen:
  - K1: steg med piltasten kan lagres i feil fane. Det er vanlig bruk.
  - K2: p₀ avrundes i CAS-kommandoen i hypotesetesten og kan gi motsatt konklusjon. Det er et kanttilfelle, men et galt svar.
- Etter mandatet rettes bare disse to, med tester. Deretter flettes grenen uten ny kontroll.
- Stedfortrederen har godkjent S1–S4 i bildene 71 og 76. Dermed er D340 og D346 godkjent i sin helhet. Radene fjernes når grenen er flettet.
- K1 og K2 er rettet i 23a4d67b, med tester som feilet før rettingen. Grenen er flettet i `main` uten ny kontroll, slik mandatet sier. Kontrakten er uendret. D340, D346 og T29 er fjernet fra gjenstar. Bivirkningen av K2, at t- og z-kommandoene får testobservatoren med alle sifre, er ført som E126.

## 2026-12-18, push d4cbf412 og flate etter rettingsrunden
- Stedfortrederen pushet d4cbf412 (fdd9da6b..d4cbf412), og webappen er rullet ut.
- Rettingsrunden for flate er levert (ae747e38). R1–R4 og V1–V3 er rettet. V3 skyldes en regel fra 2026-12-08 som stabler panelene under 900 px, så ingen endring var nødvendig. Kontrollen fra Astra er CLEAN (`kjoring/kontroll-flate.md`). En prøvefletting mot d4cbf412 gir konflikt i fem filer, fordi sannsynlighet fjernet posten fra CAS-radene. Sporet tar inn main selv før PL fletter. De nye skjermbildene er sendt til stedfortrederen.
- Stedfortrederen har godkjent D344 etter rettingsrunden: V1 «Linjer», V2 «halvakser» på ellipsen, og 50, 51 og 53 med de nye fanene. Én presisering, V2b: bryteren vises bare når den endrer visningen, og ordet «standardform» skal ikke brukes. Kommandoen `Standardform` betyr tallets standardform. V3 er godkjent på betingelse av én sjekk i appen ved 800 px. Sporet gjør V2b og V3-sjekken sammen med flettingen av main. D344-raden fjernes når grenen er flettet.
- `flate` har tatt inn `main` (1d9c04cf), og posten fra sannsynlighet er fortsatt borte. V2b er bygget i 616e4385. Bryteren vises bare når den endrer likningen, og sporet foreslår navnene «Vis faktorisert», «Vis med punktet» og «Vis som tom mengde».
- V3-sjekk i den ekte appen ved 800×700: grafikken ligger rett under CAS-panelet (fra y=728) og fyller flaten etter rulling. Det stemmer med koden.
- Grenen er flettet i `main` uten konflikter, og kontrakten er uendret. D344- og D345-radene er fjernet fra gjenstar, fordi S1 og S2 for D345 nå er levert.

## 2026-12-18, push e66ab6b5 og sporet klikk
- Stedfortrederen pushet e66ab6b5 (d4cbf412..e66ab6b5), og webappen er rullet ut. Stedfortrederen godkjente også V2b-navnene og V3-sjekken.
- Sporet `klikk` (D342) startet fra e66ab6b5. Det er det siste sporet. Claude-kvoten er 84 %, og disken har 50 GB ledig. Nå kjører `data` og `klikk`.

## 2026-12-18, data levert (D338 med T37, D339)
- Grenen `t3/regression-spreadsheet-ui` er levert med 386b027c. Astra går gjennom den i to deler, Rust og UI.
- PL godtar at `sheet_chart_headers` er byttet med `sheet_chart_gallery` i `crates/setika-api/src/commands.rs`. Ingen andre spor endrer den lista nå, og `flate` er flettet.
- Sporet har lest «én rad» i D339 som én linje i stedet for to (formatlinja og verktøylinja). Linja brytes derfor over to rader i 680 px. Spørsmålet er sendt til stedfortrederen.
- Den ustabile tidstesten `speech_for_many_texts_does_not_grow…` i a11y feilet én gang mens maskinen var travel. PL følger med på den i sluttserien.
- TIL STEDFORTREDEREN: D338, skjermbilder i kjoring/skjermbilder/D338/. TIL STEDFORTREDEREN: D339, skjermbilder i kjoring/skjermbilder/D339/. Begge ligger på grenen, i worktreen `~/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca`.
- Triage av Astra-reviewen av data (`kjoring/review-data.md`). PL har bestemt at alle seks funnene rettes:
  - R1: R² = 1 for konstante y. Det er et galt svar.
  - R2: galleriet oppgir feil grunn for grå typer.
  - R3 (F1): polynomgraden låser modellen.
  - R4 (F2): y-aksen på histogrammet kan overskrives. Dette er en regresjon fra D330.
  - R5 (F3): det finnes ingen vei tilbake til automatiske desimaler.
  - R6 (F4): fokuset havner ikke i galleriet.
- Stedfortrederen godkjente D338, T37 og D339 i hovedsak: de tre stegene, modellvalget, T37, galleriet, redigering på diagrammet (82 uten markør holder), menyen og knappene for desimaler og tusenskille. Det kommer fire rettinger, som PL har lagt til i rettingsrunden sammen med R1–R6:
  - R-V: verktøylinja skal stå på én rad ved 680 px og aldri brytes. Er panelet smalere, legges grupper i en ⋯-meny. «Én rad» er brukerens valg, og PLs spørsmål er dermed besvart.
  - R-R²: negativ eller udefinert R² vises som «–».
  - R-diagramtekst: lesbar tekst i regnearkdiagrammet, med samme `textScale`-tilnærming som G2.
  - R-main: flette inn main, ta 70, 71, 74, 80 og 82 på nytt, og sjekke at Regresjon står ved Vis grafikken.
- Eieren har bestemt, via stedfortrederen, at kvotegrensen for pause er 99 % i stedet for 90 %. Mandatet er endret i 9b4ec238. Kjøringen fortsetter til Claudes vindu er over 99 %. Da committer sporene det de har, og PL vekker seg etter nullstillingen 20.12 kl. 01.

## 2026-12-18, klikk levert (D342)
- Grenen `t3/cas-answer-click-insertion` er levert med 2bcf5ee2. Astra går gjennom den i to deler, Rust og UI. Det meste av differansen (7569 linjer) er den regenererte `cas_rows_golden.json`.
- Agentens forslag:
  - Et klikk på et svar velger ikke lenger raden.
  - «Raden over» i et tekstsvar betyr siste rad med svar i samme deloppgave.
  - `cases` deles ikke i flater.
  - Hele svaret settes bare inn når motoren kan lese det igjen.
- Utelatt: det er ingen e2e for «gjelder når». Det er dekket på laveste lag og i bilde 74.
- Funn som sporet mener fantes fra før: ringen i «når» står løsrevet i WKWebView, og et brutt svar får ekstra luft foran `=`. PL sjekker dette og fører det i gjenstar hvis det holder.
- TIL STEDFORTREDEREN: D342, skjermbilder i kjoring/skjermbilder/D342/ (på grenen, worktree `~/.t3/worktrees/SkoleCAS/t3-46c23ce6-fe277f2971d19a0a`).
- Triage av Astra-reviewen av klikk (`kjoring/review-klikk.md`). PL har bestemt at alle sju funnene rettes:
  - R1: hele svaret med ≈ kan ikke settes inn. Sporets forslag om bare lesbar tekst gjør at hele svaret faller bort i desimalvisning, og det er vanlig bruk.
  - R2: løsningene i `cases` har ingen flater. D342 sier bare at betingelsen ikke skal være klikkbar.
  - R3: høyresiden av implisitte linjer kan ikke velges.
  - R4 (UI F1): et klikk med verktøy setter også inn svaret. Det er en regresjon.
  - R5 (UI F2): «gjelder når» er klikkbar.
  - R6 (UI F3): lineær matematikk mangler flater og tastatur.
  - R7 (UI F4): verdien settes ikke inn i en åpen formel i tekstsvaret.
- Stedfortrederen godkjente D342, bilde 70–76 og sporets forslag, med én retting og én sjekk:
  - K-når: «gjelder nar» kommer av en kombinerende ring. Den skal gjøres om til U+00E5, og det skal finnes en test mot kombinerende tegn.
  - K-øye: øyet på Løs-rader uten navn. Sporet sjekker om det er riktig etter D344 K1.
  Begge er lagt til i rettingsrunden.
- PL beholder R1 (hele svaret med ≈) og R2 (flater for løsningene i `cases`), selv om stedfortrederen godkjente sporets forslag om det motsatte. Begge følger teksten i D342: «det som vises settes inn, også avrundet ved ≈» og «hver løsning er en klikkflate». Stedfortrederen er informert og kan si nei.
- Stedfortrederen er enig i at R1 og R2 følger D342 og skal rettes. Der beslutningen og sporets forslag kolliderer, gjelder beslutningen. Stedfortrederens godkjenning gjaldt forslagene, ikke unntak fra beslutningen.
- Kontroll av data (`kjoring/kontroll-data.md`): JA (verre), F1. Desimalknappene tar utgangspunkt i den tomme visningsteksten, ikke i det lagrede formatet, så tomme områder og områder som starter med tekst får alltid én desimal. Dette er en regresjon fra grenen i vanlig bruk. R1–R6 og R-R² er rettet. R4 gjør ikke nye filer uleselige. Etter mandatet rettes bare F1, med en test, og så flettes grenen uten ny kontroll.
- TIL STEDFORTREDEREN: D338/D339 etter rettingsrunden, skjermbilder i kjoring/skjermbilder/D338/ og D339/ (på grenen, worktree `~/.t3/worktrees/SkoleCAS/t3-18f93df6-49b15ba1c5b302ca`).
- Stedfortrederen godkjente D338/D339 etter rettingsrunden (bilde 70–74 og 80–84 ved c6ecc30e) og alle tre valgene sporet tok:
  - Knappene er 36 px. Avviket fra 44 px skal stå i README-en for Ikonknapp og for regnearket.
  - «Auto» for desimaler.
  - Y-aksen på histogrammet er alltid «Frekvenstetthet» (D330/M1). Det skal stå i `docs/besvarelse.md`.

  Sporet tar med disse to endringene i docs i F1-rettingen. Det nye mindre funnet («1 234…» i en smal kolonne) er ført som E128.
- Data er flettet inn på main (f66f898b), med F1-rettingen e6e8c860. Det var én konflikt, i `docs/regresjon.md` Q13, og PL beholdt sin egen tekst. Kontrakten er uendret. Fjernet fra gjenstar: D338, D339, T20, T24, T25 og T37. Docs for 36 px og for frekvenstetthet ligger i `docs/design/system/arbeidsomrader.md`, fordi det ikke finnes noen egen README for regnearket.
- Stedfortrederen pushet de2619fc (e66ab6b5..de2619fc). Webappen er publisert. Worktreen til data er ryddet.
- Kontrollen av klikk (`kjoring/kontroll-klikk.md`) sa JA (verre) med F1: innsettingen kan gå tapt når et annet mattefelt hadde fokus sist, for eksempel en formel i tekstsvaret. Årsaken er at `insertValue` bruker det globale feltet før `focusin` har oppdatert det (`CasController.ts:669`). Dette er en regresjon fra grenen i vanlig bruk. Etter mandatet rettes bare F1, med test, og så flettes grenen uten ny kontroll. TIL STEDFORTREDEREN: bilde 74, 77 og 78 for D342 er sendt.
- Stedfortrederen godkjente D342 ved 8303a1a9 (bilde 70–78, K-når, K-øye og de tre ekstra rettingene), med én liten retting: K-mellomrom. Det er ekstra luft før `=` i løsning nummer to av `Løs(x^2 = a; x)` i WKWebView, trolig fra flateinnpakningen. Rettingen går til sporet sammen med F1. Er den ikke liten, føres den i gjenstar, og grenen flettes uten den.
- Klikk er flettet (D342 ved 8001cb76). Sporet sier at F1-testen ikke feiler uten rettingen: fokuset kommer fram synkront i Chromium og WKWebView, så feilen kontrollen fant, er ikke bekreftet. Rettingen fjerner likevel avhengigheten, og testen står som vakt. PL har godtatt det. K-mellomrom er rettet i 1c40ef04 med én linje CSS (`.math-part` er nå inline), og testen i e2e-app feilet uten rettingen. Det retter også E127, og ringen i «når» ble rettet av K-når. Fjernet fra gjenstar: D342, T7 og E127. «Neste byggerunde» er tom.
- Stedfortrederen pushet e82185d8 (de2619fc..e82185d8), og webappen er publisert. Worktreen til klikk er ryddet.
- Sluttserien på e82185d8:
  - G3 er grønn, også e2e:app (52).
  - Full e2e: 740 ok, 0 feil, 8 hoppet over (`.git/testkjor/573bf9ba6ba66fc0/eea243dc29e9/logg.txt`).
  - smoke:web: 11/11.
  - Linux (hermes): 53/54, 1 hoppet over (`.git/linux-e2e/20261218-231758.log`).
  - i18n nb/nn/en: samme nøkler.
  - Windows-VM-en (GitHub-kjøring 50401667126) gir 49/51 ved 100, 125 og 150 %. Testen `e2e-app/smoke.test.mjs:237` feiler fordi «Om Setika» ikke lukkes med Esc i WebView2. Den besto på ed2583c9. Det har ikke vært kjørt Windows mellom ed2583c9 og 103309e3 (137 commits), så feilen kan være eldre enn kjøringen.
  - PL kjørte Windows-oppsettet én gang med feil oppløsning («800 100») på grunn av ordsplitting i zsh. Den kjøringen teller ikke.
- Sluttstreken gir én rettingsrunde. Sporet `windows-esc` finner årsaken i VM-en mot bygget fra e82185d8 og retter den. Deretter fletter PL, stedfortrederen pusher, og stegene som berøres, kjøres på nytt på den nye commiten.
- Stedfortrederen godkjente planen for windows-esc. Den nye serien er hele serien på rettingscommiten: G3 med e2e:app, full e2e, smoke:web, Linux og Windows. Feiler noe der, rettes det ikke. Det føres i sluttrapporten, og kjøringen stopper.
- windows-esc er flettet (9b275a5a). Årsaken er i testen og WebDriver, ikke i appen. Syntetisk Esc lukker ikke en `<dialog>` i WebView2 når fokus står på en lenke, mens ekte Esc (`keybd_event`) gjør det. Det er påvist i VM-en. Testen setter nå fokus på × før Esc, og ble 8/8 på Windows mot bygget fra e82185d8. PL har ikke kjørt Astra-review, fordi endringen bare gjelder testen (4 linjer). Det sporet påpekte om fokus på lenken i «Om Setika», er ført som E129. Den nye serien kjøres i sin helhet på commiten etter pushen.
- Den nye serien på 7b826d53 er grønn: G3, full e2e (740/0), smoke:web, Linux (53/54) og Windows (50/51 ved 100, 125 og 150 %, kjøring 50408428849). Sluttrapporten er skrevet.
- Stedfortrederen kvitterte for 7b826d53 og godtok at Astra ble hoppet over for windows-esc. Sluttrapporten sier nå at ekte Esc på Windows er påvist i VM-en, men ikke dekket av en test.

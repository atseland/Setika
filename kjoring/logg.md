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

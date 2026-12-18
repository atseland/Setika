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

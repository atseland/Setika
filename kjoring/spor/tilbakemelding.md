# Spor: tilbakemelding (2026-12-21)

Oppdraget (orkestratoren, etter eierens bestilling): folk skal kunne sende tilbakemelding om Setika fra nettsiden og
appen. Eierens valg underveis: ingen e-post; tjenesten bare lagrer, og macen henter filene hver fjerde time med
launchd. Ingen push og ingen utrulling fra sporet.

## Ferdig

| Repo | Commit | Hva |
|---|---|---|
| Math-RAG (`main`, ikke pushet) | `b33a139`, `99609d1` | `deploy/setika-tilbakemelding/` (Python stdlib, eget image), `compose.yml` (tjenesten `tilbakemelding` på `frontend`, volum `setika-tilbakemelding`), `deploy.sh` (bygges, startes, sjekkes utenfra, og i tilbakerullingen), `Caddyfile` (`/api/tilbakemelding` før `file_server`, 32 KB, `log_skip`), `deploy/README.md`, CI-steg for Python-testene |
| maskin (`main`, ikke pushet) | `022b34d`, `4be7d8a` | `bin/hent-setika-tilbakemeldinger.sh`, launchd-jobben i `installer.sh` (`StartInterval` 14400), README; jobben er installert på macen |
| portal (`main`, ingen origin) | `f642a83`, `b781cb0`, `7f6b5ae` | `setika/src/pages/tilbakemelding.astro`, lenker fra forsiden (meny og innspillpanelet, utkastet følger med) og hjelpen |
| SkoleCAS (denne grenen) | `13b4c78e`, `355cbe3f`, `4a4dff7e` + siste commit | «Send tilbakemelding» i Arkiv, skjult under eksamen, i profilen, i SEB og i TAO (`?tao=1`); `open_notice_link` → `open_link` med skjemaets ene adresse; tilgjengelighetserklæringen, personvern, eksamensmodus, hjelpen, designdokumentet |

Kjørt: Python-testene (8), tjenesten i Docker bak en kopi av Caddyfile (helse, lagring som uid 10001 i volumet,
413, grense per adresse, Caddy overskriver forfalsket `X-Forwarded-For`, ingen tilgangslogg), `caddy validate`,
`docker compose config` og healthcheck, skjemaet i agent-browser mot tjenesten (feilmeldinger, sending, fil lagret,
axe 0 brudd), hentejobben mot en lokal mappe (bare nye filer, ingenting overskrevet), `cargo nextest -p setika-app`
(52), clippy, `pnpm -C ui build`, `unit`, hjelpetesten med `UPDATE_HJELP=1`, `e2e:files shell settings` (28 ok),
`e2e:web web-profil web-domene` (7 ok), `e2e:app` (52 ok), `smoke:web` (11 ok). Alle filene `pnpm -C ui affected`
skriver ut: `e2e:files` med de 10 filene 89 ok og 1 feil (hjelp.test «åpner veiledningen …», fokus på tittelen,
under last; samme fil alene 7/7 og `e2e:stress --file hjelp --runs 5` 5/5, ikke gjenskapt), `e2e:web` med de 7
filene 102 ok og 1 feil («Avbryt-knappen …», kjent som P24 i `docs/gjenstar.md`, feiler også på `main`); etter
TAO-endringen `e2e:web web web-tao web-profil` (samme P24, ellers grønt). `unit/feedback-url.test.mjs` binder
adressen i `feedback.ts` til `FEEDBACK_URL` i `lib.rs`. Skjermbilder: `kjoring/skjermbilder/tilbakemelding/`
(Arkiv i appen; forsiden bredt og smalt; axe 0 brudd på forsiden og skjemasiden, bredt og smalt).

## Rettingsrunden (Codex-review, F1–F7)

- F1 Math-RAG `99609d1`: `deploy.sh` bygger appen for seg; tilbakemeldingstjenesten bygges, startes og sjekkes etter at
  Matteo er registrert (`finished=1`), og en feil gir bare en advarsel og `FEEDBACK-FAILED` i loggen.
  `deploy/setika-tilbakemelding/test_deploy.py` kjører den ekte `deploy.sh` med stand-ins for docker og curl (5 tester;
  4 feiler på den gamle `deploy.sh`).
- F2 og F6 maskin `4be7d8a`: `timeout` rundt ssh-oppslaget og rundt rsync (macOS' openrsync melder sin egen
  tidsgrense, men venter så på ssh; prøvd), `--timeout=120`, ServerAlive 15 × 4, `timeout 60` på VPS-en. Prøvd med en
  ssh som aldri svarer: jobben slutter etter grensen og lar ingen prosess stå igjen. Jobben settes bare opp når
  `system_profiler` sier «Mac mini» (prøvd med «MacBook Air» og «Mac mini»; den installerte jobben er uendret).
- F3–F5 portal `7f6b5ae`: skjemaet tømmes bare ved 201 med `ok` og en gyldig id; feltene er låst mens det sendes;
  `method="post"` og `action`, og en `<noscript>`-linje. Prøvd i agent-browser mot en etterligning av tjenesten
  (200 uten id, 201 med feil id, svar som ikke er JSON, tregt svar, nettleserens egen innsending uten sidens skript).
- F7 SkoleCAS: `privacy.server` (nb, nn, en) sier at det du sender med «Send tilbakemelding», lagres;
  `unit/feedback-url.test.mjs` sjekker at teksten nevner menypunktet på hvert språk.

## Valg sporet tok

- Lenken åpnes med `?fra=app` / `?fra=webapp`; siden lagrer `hvor` (app, webapp, nettside).
- Menypunktet er også borte i Safe Exam Browser uten profil og i en TAO-prøve (KR15).
- Lenken i innspillpanelet på forsiden åpner skjemaet i samme fane, så utkastet følger med (sessionStorage); arbeidet i rammen tilbys igjen av webappens «Gjenopprette arbeid?» (ikke prøvd ende til ende).
- GET på `/api/tilbakemelding` er helsesjekken (deploy.sh krever `{"ok":true}` gjennom Caddy).
- Grenser: 5000 tegn, 10 per adresse per time, 300 per døgn, 5000 filer eller 50 MB.

## Prøvd og forkastet

- `shell.test.mjs` i webmodus: panic-testen der bruker `/rpc` og feiler i webappen (grenen endrer ikke den testen, men den er ikke kjørt på `main` i webmodus); webtesten for
  menypunktet ligger derfor i `web-profil.test.mjs`, som køen kjører for webappen.

## Neste handling

Orkestratoren, i denne rekkefølgen: pushe Math-RAG (ruller ut tjenesten), publisere landingssiden (`--start`,
krever ja), og først da flette og pushe SkoleCAS (pushen ruller ut webappen med menypunktet, som ellers gir 404).
Til slutt kjøre hentejobben mot VPS-en.

# Logg for langkjøringen 2026-12-19: Setika klar for Udir

Eier: PL. Vesentlige valg med opphav (`eier` eller `PL`) og begrunnelse. Nyeste nederst.

## 2026-12-19

- **19:25 PL, kvoten:** `kvote.py --terskel 0.99` gir exit 2 og `"sperret": true`, men det kommer av statusen
  `allowed_warning` (skriptet regner alt annet enn `allowed` som sperret), ikke av terskelen. Claude `seven_day` står
  på 90 % brukt og nullstilles 2026-12-20 01:00. Stoppsignalet for kjøringen er `brukt_prosent >= 99` i et
  Claude-vindu. Til tilsynet: samme skript gir samme falske «sperret».
- **PL, plasser:** worktreen `t3/measure-cas-row-cache` (forsøk fra en annen tråd, merket «ikke flett», ikke merget,
  sist endret 16:31) tar én av vaktas 3 plasser. PL rører den ikke. Bølge 1 starter med `riktighet` og `eksamen`;
  `bygg` tar første ledige plass. Til tilsynet: kan forsøket ryddes eller flyttes, får `bygg` plass straks.
- **PL, tekstene (avvik fra «én eier per bølge»):** tre spor trenger `ui/src/i18n/`. Nye nøkler bare under eget prefiks;
  `bygg` kan rette verdien til uoversatte tekster under alle prefiks (KR8). PL tar linjekonflikter. Samme ordning
  virket i forrige kjøring.
- **PL, Math-RAG:** pre-push kjører `publish-setika.sh` fra Math-RAGs hovedmappe, så endringer der tas i bruk ved neste
  push. `bygg` gjør KR4/KR5-endringene i Math-RAG på en egen gren i en egen worktree, uten push og uten kjøring mot
  serveren. Å ta dem i bruk krever eierens ja.
- **PL, faser:** spor med «prøves først» leverer det som fase 1 og rapporterer før fase 2, så PL får et retnings- og
  kvotepunkt tidlig.
- **19:45 PL:** bølge 1 startet fra 45607101: `riktighet` (fase 1: benkene kjøres og telles, eksamensbenken bygges) og
  `eksamen` (fase 1: KR11 i WKWebView-prøven og SEB for Windows, skisse for fase 2). Begge Opus 5.5 medium.
  `bygg` venter på en ledig plass. Kvoten før start: Claude `seven_day` 90 %.
- **PL, `eksamen` fase 1 (9784598f, gren `t3/verify-seb-storage`):** SEB tømmer ikke IndexedDB eller localStorage ved
  krasj, verken på macOS (WKWebView med SEBs lageroppsett) eller Windows (SEB 3.10.3 i VM-en) [kjørt]. Arbeidet mistes
  fordi Setika skjuler andres kopier under SEB (ny fane-id når sessionStorage tømmes). Vanlig avslutning på Windows
  sletter profilen. Påstanden i KR11 «SEB tømmer lagringen» stemmer altså ikke; PL retter statusen ved fletting.
- **PL, KR11 (presisering av agentens forslag):** kopien knyttes til kandidatnummer og profil og tilbys i den
  gjenopprettingsdialogen som finnes; bare kopier med samme kandidatnummer og profil og yngre enn en fast grense,
  eldre slettes i profilen; `.seb`-filene beholder `removeBrowserProfile`. Grunn: krasj skal ikke koste arbeid, og en
  annen elev på samme maskin skal ikke få kopien uten nummeret, og ikke dager senere. Ikke ny UX utover dialogen som
  finnes og kandidatnummeret (D352). `eksamen` fase 2 startet. Kvote: Claude 91 %.
- **eier via stedfortreder:** worktreen `t3/measure-cas-row-cache` er fjernet (grenen står); `bygg` startes i plassen.
  Worktrees fjernes aktivt under kjøringen: rett etter hver fletting (etter push, når grenen er merget) kjører PL
  `~/ATSeland/maskin/bin/rydd-worktrees.sh --nå <worktree>` og starter neste spor i plassen med en gang.
- **PL, `eksamen` fase 2 (fbcbc5b7):** sporet foreslår KR1 og KR10 oppfylt, KR11 oppfylt i webappen (ikke prøvd i ekte
  SEB), KR2 og KR14 tilrettelagt. Astra-review i to deler (Rust, UI): 2 + 4 funn. Rettingsrunde: R1 tomt kandidatnummer
  avvises i motoren, R2 nummeret registreres som endring, R3 lagringsøktene skilles etter profil (omgikk filsperren),
  R4 12-timersgrensen per kopi og ved tilbud, R5 toppfeltet i takt med toppteksten. Avvist: gjenopptak i samme fane
  etter krasj med bevart sessionStorage (samme elev; SEB tømmer sessionStorage).
- **PL, KR2:** kontrollkoden vises også under SEB uten profil. Endrer ikke noe utenfor SEB, så innenfor mandatet.
- **PL, funn fra `eksamen`:** kontrollkoden SEB gir siden er SHA-256 av adressen pluss Config Key, ikke Config Key selv
  [kode]; `seb/kontrollkode.sh` regner ut koden vakten skal se. Profil, kontrollkode og gjenoppretting i ekte SEB
  krever utrulling (push av `main`).

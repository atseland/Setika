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

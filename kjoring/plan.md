# Plan for langkjøringen 2026-12-19: Setika klar for Udir

Eier av fila: prosjektlederen (PL). Mandatet står øverst i `CLAUDE.md`. Specen er `docs/udir-krav.md`
(KR1–KR16, T1–T8) med eierens valg D350–D354 i `docs/beslutninger.md`. Valg og begrunnelser står i `logg.md`.
Forrige kjøring ligger i `kjoring/2026-12-18/`.

## Avhengigheter

```
riktighet (KR12, T6) ──────────────────────────────────────────────┐
eksamen (KR1 → KR10, KR2, KR14, KR11) ──→ uu (KR7) ────────────────┤
bygg (KR3, KR6, KR4, KR5, KR8, KR9, KR13) ──→ utrulling (KR16) ────┼─→ sluttserie (punkt 4 i «Ferdig når»)
tao (T7 → KR15) står fritt og tar første ledige plass i bølge 2 ───┘
```

- `uu` starter når eksamensprofilen (KR1) er flettet, fordi profilen endrer toppfeltet og dialogene som skal sjekkes.
- `utrulling` starter når `bygg` er flettet, fordi begge rører `src-tauri/tauri.conf.json` og bygget (KR3, KR6).
- `tao` trenger bare `build:web` og kan starte når en plass blir ledig.

## Plasser (PL 2026-12-19)

Vakta (`.claude/hooks/agent-guard.sh`) tillater 3 worktrees ved siden av hovedmappa. Ved start står
`t3/measure-cas-row-cache` (forsøk fra en annen tråd, «ikke flett», ikke merget) og tar én plass. PL rører den ikke.
Derfor starter bølge 1 med `riktighet` og `eksamen`; `bygg` tar første ledige plass.

## Sporene

Hvert spor: én hovedagent (`implementer`, Opus 5.5, effort `medium`) i egen worktree via `delegate_task`
(`isolation: worktree`). Sporet fører `kjoring/spor/<spor>.md`. Et spor startes fra siste `main` når forgjengerne er
flettet. Spor med en «prøves først» leverer det som **fase 1** og avslutter med en kort rapport; PL sender så fase 2
til samme tråd. Det gir PL et kvote- og retningspunkt tidlig.

### Bølge 1

| Spor | Krav, i denne rekkefølgen | Eier (filer og mapper) |
|---|---|---|
| `riktighet` | **Fase 1:** kjør NDLA-benken og gap-benken med `rad_runner` mot `main`, tell hva som gjenstår (galt svar, hull, feilkode), og bygg eksamensbenken (10. trinn, 1P, 1T, 2P, 2P-Y, R1, R2, S1, S2, 2023–2026, fasit fra Udirs sensorveiledninger). **Fase 2:** rett alle galt svar og hull på laveste lag, merk fasit mistenkt når Setika og SymPy er enige mot den, kjør benkene på nytt, skriv resultatsiden | `crates/setika-cas/` med `LIMITATIONS.md`, `crates/setika-expr/` med `commands.rs`, `crates/setika-num/`, `crates/setika-geo/`, `crates/setika-space/`, `crates/setika-api/src/cas/`, `command/`, `result.rs`, `format.rs`, `solve_note.rs`, `errors.rs`, `crates/setika-api/examples/`, feilkodene `ui/src/i18n/errors/` (endre og fjerne), `docs/inntasting.md`, ny `docs/riktighet.md` (resultatsiden). Utenfor git: `~/ATSeland/Pensumbase/arbeid/skolecas-ndla/`, `skolecas-gap/`, ny `skolecas-eksamen/` |
| `eksamen` | **Fase 1:** KR11, hva SEB beholder etter krasj og avslutning: WKWebView-prøven (`ui/e2e-ekte/wkwebview/seb.sh`) og SEB for Windows i VM-en på hermes. Kan ende med «går ikke», med grunn. **Fase 2:** KR1 eksamensprofil i appen og webappen (D351), KR10 kandidatnummer (D352), KR2 kontrollkode, KR14 `.seb`-filer, resten av KR11 | `crates/setika-api/src/contract.rs`, `exam_policy.rs`, `assignments/`, `storage/`, `render/` (PDF-en), `crates/setika-doc/`, `crates/setika-web/`, `dto.rs` og `ui/src/generated/` (lages på nytt, aldri for hånd), `src-tauri/src/` (utenom det `bygg` trenger for CSP), `ui/src/state/exam.ts`, `flags.ts`, `ui/src/shared/seb.ts`, `ui/src/web/`, `ui/src/answers/`, `ui/src/components/answers/`, `ui/src/components/app/` utenom `AboutDialog.tsx`, `ui/src/python/` utenom `pyodideFiles.ts`, designsystemet (`ui/src/design/*.css`, `Icon.tsx`, `docs/design/system/`), `docs/eksamensmodus.md`, avsnittet «Safe Exam Browser» i `docs/webapp.md`, ny mappe `seb/` (`.seb`-filene), `ui/e2e-ekte/wkwebview/`, `ui/e2e/exam-*` og nye e2e-filer for eksamen |
| `bygg` (første ledige plass) | KR3 byggesjekk mot andre domener, KR6 låst verktøykjede og publiserte sjekksummer, KR4 V26/H26 (D353, repo- og skriptdelen), KR5 pakke og driftsside for egen hosting, KR8 sjekk for uoversatt tekst, KR9 personvern i appen, KR13 scipy ved behov | `ui/scripts/`, `ui/package.json`, `ui/vite.config.*`, `src-tauri/tauri.conf.json`, ny `rust-toolchain.toml`, `.github/workflows/` (bygg, startes ikke), `ui/src/i18n/index.ts` og sjekken for uoversatt tekst, `ui/src/components/app/AboutDialog.tsx`, `ui/src/python/pyodideFiles.ts`, nye `docs/drift.md` og `docs/personvern.md`. KR4/KR5 utenfor repoet: se «Math-RAG» under |

### Bølge 2 (startes etter hvert som plass og forgjengere er klare)

| Spor | Krav | Starter når | Eier |
|---|---|---|---|
| `uu` | KR7: WCAG 2.1 AA, VoiceOver-sjekklisten så langt den kan automatiseres, NVDA i Windows-VM-en, tilgjengelighetserklæring | `eksamen` fase 2 (KR1) er flettet | `ui/src/components/` utenom det et aktivt spor eier, designsystemet, `docs/universell-utforming.md`, ny tilgjengelighetserklæring, `ui/e2e-app/skjermleser/`, a11y-testene |
| `utrulling` | KR16 (D354): stille installasjon uten administratorrettigheter, pakker for styringsløsninger, automatisk oppdatering som kan slås av, bygg som oppfyller kravene i Mac App Store, Microsoft Store og en Linux-butikk. Innsending og kontoer krever ja | `bygg` er flettet | `src-tauri/tauri.conf.json` (bundle og updater), `src-tauri/Cargo.toml`, ny mappe `pakking/`, `.github/workflows/`, ny `docs/utrulling.md` |
| `tao` | T7 i TAO Community Edition på hermes; virker isolering i TAOs iframe, bygges KR15 (QTI 3.0 PCI). Virker det ikke, stopper sporet med en rapport | første ledige plass | ny mappe `qti/`, ny `docs/tao.md`; på hermes bare egne containere og mapper |

## Delte filer

- **Kontrakt, DTO-er og genererte filer:** `contract.rs`, `dto.rs` og `ui/src/generated/` eies av `eksamen` i bølge 1.
  `ui/src/generated/` lages alltid på nytt med `UPDATE_TS=1 cargo test -p setika-api --test contract` etter fletting.
  Trenger `riktighet` en DTO-endring, skriver det den i rapporten.
- **Kommandoer og feilkoder:** `commands.rs` og endring eller fjerning av feilkoder eies av `riktighet`. Alle spor kan
  legge til nye feilkoder med eget prefiks i `ui/src/i18n/errors/{nb,nn,en}.json`.
- **Tekstene `ui/src/i18n/{nb,nn,en}.json`:** nye nøkler bare under eget prefiks: `eksamen`: `exam.*`, `profile.*`,
  `seb.*`, `delivery.*`, `answers.*`; `bygg`: `about.*`, `privacy.*`; `riktighet`: `cas.*`; `uu`: `a11y.*`.
  Unntak (KR8): `bygg` kan rette **verdien** (ikke nøkkelen) til en tekst som står uoversatt i nn eller en, under alle
  prefiks. PL tar linjekonflikter ved fletting. Avvik fra «én eier per bølge», se loggen.
- **Designsystemet:** `eksamen` eier i bølge 1, `uu` i bølge 2. Andre spor kan legge til nye klasser og ikoner, ikke
  endre det som finnes.
- **`ui/package.json`:** `bygg` i bølge 1. Andre spor kan legge til en skriptlinje; PL tar konflikten.
- **`ui/src/python/worker.ts`:** `eksamen` (nettverk og `pip` i profilen). Trenger `bygg` den for KR13, ber det PL.
- `docs/gjenstar.md`, statuskolonnen i `docs/udir-krav.md`, `kjoring/plan.md`, `kjoring/logg.md`: bare PL.
  `kjoring/spor/<spor>.md` og `kjoring/skjermbilder/<krav>/`: sporet. Sporet foreslår status og bevis per krav i
  rapporten; PL fører det inn.

## Math-RAG (KR4, KR5)

`.githooks/pre-push` kjører `~/ATSeland/Math-RAG/deploy/publish-setika.sh` fra Math-RAGs hovedmappe ved hver push
av `main`. En endring der tas altså i bruk ved neste push uten ja. Derfor: `bygg` gjør endringene i Math-RAG i en
egen worktree på grenen `setika-kr4-kr5` (aldri på `main` i Math-RAG, ingen push, ingen kjøring mot serveren), og
skriptdelen som hører hjemme i SkoleCAS (byggets basissti, sjekksummer), i sin egen worktree. Å ta grenen i bruk
krever eierens ja.

## Ressurser per spor

- **Worktree og gren** lages av `delegate_task`. Ingen faste porter: e2e og skjermbilder går gjennom køen
  (`pnpm -C ui e2e:files …`, `e2e:app`, `skjermbilder:app`, `e2e:web`, `e2e:ekte`), som tar to kjøringer samtidig.
- **Disk:** 186 GB ledig ved start; vakta nekter nye worktrees under 40 GB. Hvert spor kjører `cargo clean` i
  worktreen når det har committet og meldt ferdig.
- **Den ekte appen** (`e2e:app`, `skjermbilder:app`): via køen. Macen må være låst opp.
- **Windows-VM-en på hermes:** én jobbkø uten frist, så ett spor om gangen. Bølge 1: `eksamen` (SEB for Windows).
  Bølge 2: `utrulling`, deretter `uu` (NVDA). PL avgjør rekkefølgen hvis de overlapper. Et installasjonsbygg for
  Windows lages på GitHub og krever en pushet gren; push av annet enn `main` går til stedfortrederen som «krever ja».
- **hermes ellers:** `tao` (TAO i egne containere). Linux-kjøringen (`ui/e2e-app/linux/kjor.sh`) bare PL, i sluttserien.
- **Benkene** (utenfor git): `riktighet`. `~/ATSeland/prøveretter/kilder/` leses bare.

## Flyt per spor

1. Les kravet, D-nummeret og det som er merket [docs] eller «ikke sjekket»; sjekk det i koden før du bygger på det.
2. Test på laveste lag som feiler uten endringen; e2e for nye brukerflyter.
3. Testene i «Tester» i `CLAUDE.md`, skjermbilder (lyst tema) i `kjoring/skjermbilder/<krav>/`, flett inn `main`,
   meld ferdig med hash og foreslått status og bevis per krav.
4. PL: Astra-review av differansen (codex-review), triage, én rettingsrunde, kontroll, utelatt mot briefen, fletting,
   contract på nytt.
5. **Flettevilkår for `eksamen`:** en `e2e:web`-test viser at webappen uten `?profil=` er uendret, og `e2e:app` er
   grønn. PL kjører `smoke:web` og den `e2e:web`-filen på `main` før push, fordi G3 ikke kjører `e2e:web`.
6. Etter fletting: G3 og push av `main` (minst etter hver bølge). Push ruller ut webappen.

## Kvoten

PL sjekker `python3 ~/.claude/skills/langkjoring/scripts/kvote.py --terskel 0.99` før hvert nytt spor og ved hver
fletting. Stoppsignalet er `brukt_prosent >= 99` i et Claude-vindu, ikke exit-koden alene (se loggen). Ved stopp:
sporene committer, PL fører status i `logg.md`, og kjøringen står til eieren sier start.

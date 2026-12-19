# Spor `eksamen`

Gren `t3/verify-seb-storage`, worktree fra `main` 45607101. Eier: se raden `eksamen` i `kjoring/plan.md`.

## Ferdig: fase 1, KR11 (hva SEB beholder etter krasj og avslutning)

### Resultat per lagringsvei

| Lagringsvei | macOS: SEB-klienten drept (SIGKILL), startet igjen | macOS: innholdsprosessen krasjer | Windows: SEB-klienten drept, SEB startet igjen | Windows: vanlig avslutning |
|---|---|---|---|---|
| sessionStorage | **borte** [kjørt WKWebView] (SEB tømmer den også ved start [kode]) | står [kjørt WKWebView] | ikke målt (SEB tømmer ikke den, men prosessen er ny) | – |
| localStorage | står [kjørt WKWebView] | står | står [kjørt SEB 3.10.3] | **slettet** [kjørt] |
| IndexedDB (Setikas kopi) | står [kjørt WKWebView] | står | står [kjørt SEB 3.10.3] | **slettet** [kjørt] |
| OPFS | står [kjørt WKWebView] | – | ikke målt | slettet (hele profilen) |
| Cache API | står [kjørt WKWebView] | – | ikke målt | slettet (hele profilen) |
| Nedlastet fil | blir liggende (SEB sletter ikke `~/Downloads`) [kode] | – | ikke målt | ikke målt |
| Setikas rader etter omstart | **tomme**: ny fane-id, kopien skjules under SEB | **tilbake** (samme fane-id) | **tomme** (som macOS) | – |

- **macOS** [kode] (seb-mac `71228001`): `SEBBrowserController.m` lager en vanlig `WKWebViewConfiguration`
  (standard, varig datalager) og tømmer bare cookies, SessionStorage og diskcache (`resetAllCookies`, ved
  start og ved slutten av økta). `removeBrowserProfile` står bare i innstillingslista. Krasjer
  innholdsprosessen, laster SEB siden på nytt med `reload()` (`webViewWebContentProcessDidTerminate`,
  `SEBAbstractModernWebView.swift`), og Setika tar da arbeidet tilbake [kjørt WKWebView].
- **Windows** [kode] (seb-win-refactoring `ba39c4a`): CEF-profilen ligger i
  `%LOCALAPPDATA%\SafeExamBrowser\Cache`. Ved vanlig avslutning slettes hele mappa når
  `removeBrowserProfile` og `examSessionClearCookiesOnEnd` er på (begge standard, `CacheResponsibility.cs`);
  ved start slettes bare cookies. [kjørt] SEB 3.10.3 i Windows-VM-en mot `cas.lektorseland.no/app/`:
  appen startet og regnet `1+1` og `kr11 := 12345`; kopien (IndexedDB) og merket (localStorage) sto
  igjen etter at `SafeExamBrowser.Client` ble drept, etter at SEB selv avsluttet med «An unrecoverable
  error», og i neste SEB-økt (nå to fane-id-er); etter «Quit» var alle filene i profilen borte (loggen sier
  «Failed to delete browser cache!», men bare tomme mapper sto igjen). Klientkrasj avslutter hele SEB
  på Windows. Setika viste ingen gjenopprettingsdialog i ny økt, som under SEB på macOS; at
  `inSeb()` slo til på Windows, er sluttet av dette, ikke målt.
- **Flush:** på macOS sto alt også når prosessen ble drept rett etter siste rad (rundt 1 s) [kjørt].

### Konklusjon for KR11

Lagringen tømmes ikke ved krasj på noen av plattformene. Arbeidet ligger i Setikas kopi i IndexedDB, men
SEB tømmer sessionStorage, så den nye økta får en ny fane-id, og Setika skjuler med vilje andres kopier
under SEB (`persist.ts` `openTab`, så neste elev ikke ser forrige elevs arbeid). KR11 kan bygges ved å
knytte kopien til kandidatnummeret (KR10): i eksamensprofilen tilbys bare kopier med samme
kandidatnummer og profil. Påstanden i `udir-krav.md` KR11 («SEB tømmer lagringen») stemmer ikke; det
er Setika som skjuler kopien. `docs/webapp.md` er riktig og ikke endret.

### Prøveverktøy

- `ui/e2e-ekte/wkwebview/prove.swift`: nye valg `--behold` (tøm bare det SEB tømmer ved start),
  `--drep` (SIGKILL) og `--krasj-side` (dreper innholdsprosessen via `_webProcessIdentifier`, laster om
  som SEB).
- `ui/e2e-ekte/wkwebview/lagring.sh [url] [ms]`: kjøring 1 skriver til alle lagringsveiene og to rader og
  dreper seg selv, kjøring 2 leser etter SEBs tømming, kjøring 3 krasjer innholdsprosessen. Kjørt med
  0, 400 og 2000 ms mot `serve:web` (port 4174) på denne grenens bygg.
- `seb/windows-prove/`: `prove.seb` (bare til prøven: VM tillatt, ingen egen skrivebordsflate,
  avslutning uten passord), `ui.ps1` (klikk, lagringsfilene), `jobb.sh`, `q.sh` (QEMU-skjermbilde),
  `tast.sh` (QEMU-tastetrykk). SEB stenger skjermopptak fra Windows og SendKeys; klikk virker.
- SEB 3.10.3 er installert i VM-en (`SEB_3.10.3.960_SetupBundle.exe /quiet`) og står der til fase 2
  (KR14). Øyeblikksbildet `snapshot-ren` er urørt.

## Ikke prøvd

- iOS-SEB, AAC-modus, SEB på macOS med ekte SEB (bare WKWebView med SEBs lageroppsett; SEB startes
  ikke på macen).
- Hva macOS-SEB gjør ved vanlig avslutning med Setikas `pagehide`-merke: merket gjør kopien «lukket»,
  og neste oppstart sletter den etter 60 s [kode, `persist.ts`]. Ikke kjørt.
- OPFS og Cache API på Windows (bare IndexedDB og localStorage, lest fra filene).

## Skisse for fase 2 (venter på PL)

Se rapporten i tråden; kort:
- **KR1:** `?profil=<navn>` leses ved oppstart i webappen; i appen velges profilen i «Start
  eksamensmodus». `EXAM_MODE_ENABLED` på; reglene i `ExamRules`. CSP-en har `connect-src 'self'`, så
  nettverk og `pip` fra PyPI er trolig sperret allerede i webappen; sjekkes og låses i `worker.ts`.
  Navnet i toppfeltet (dekket av KR1).
- **KR10:** dialog for kandidatnummer ved eksamensstart (dekket av D352), nummeret i dokumentet og
  filnavnet, levering sperret uten.
- **KR11:** kopien merkes med kandidatnummer og profil; etter kandidatnummeret tilbys samme elevs kopi
  med den gamle dialogen. Flagget for PL: hvem som helst som skriver et annet kandidatnummer på samme
  maskin og konto, får den elevens kopi.
- **KR2:** de første 8 tegnene av `SafeExamBrowser.security.configKey` etter `updateKeys` i toppfeltet
  (finnes i både macOS- og Windows-SEB [kode]).
- **KR14:** `.seb`-filer i `seb/`, prøvd i Windows-VM-en.

## Neste handling

Vent på PL for fase 2.

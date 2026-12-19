# Spor `eksamen`

Gren `t3/verify-seb-storage`, worktree fra `main` 45607101. Eier: se raden `eksamen` i `kjoring/plan.md`.

## Ferdig: fase 1, KR11 (hva SEB beholder etter krasj og avslutning)

### Resultat per lagringsvei

| Lagringsvei | macOS: SEB-klienten drept (SIGKILL), startet igjen | macOS: innholdsprosessen krasjer | Windows: SEB-klienten drept, SEB startet igjen | Windows: vanlig avslutning |
|---|---|---|---|---|
| sessionStorage | **borte** [kjørt WKWebView] (SEB tømmer den også ved start [kode]) | står [kjørt WKWebView] | ikke målt (SEB tømmer ikke den, men prosessen er ny) | – |
| localStorage | står [kjørt WKWebView] | står | står [kjørt SEB 3.10.3] | **slettet** [kjørt] |
| IndexedDB (Setikas kopi) | står [kjørt WKWebView] | står | står [kjørt SEB 3.10.3] | **slettet** [kjørt] |
| OPFS | står [kjørt WKWebView] | – | ikke målt | trolig slettet med profilen (ikke målt) |
| Cache API | står [kjørt WKWebView] | – | ikke målt | trolig slettet med profilen (ikke målt) |
| Nedlastet fil | blir liggende (SEB sletter ikke `~/Downloads`) [kode], ikke målt her | – | ikke målt | ikke målt |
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
  (den utrullede webappen, altså `origin/main`, ikke denne grenen). Appen startet og regnet `1+1`,
  `kr11 := 12345` og `3+4`. Fane-id-en sto igjen som nøkkel i IndexedDB og som merke i localStorage
  (lest fra leveldb-filene) etter at `SafeExamBrowser.Client` ble drept, etter at SEB selv avsluttet med
  «An unrecoverable error», og i neste SEB-økt (nå to fane-id-er). At innholdet kan leses tilbake, er
  ikke vist på Windows (kopien er binær). Den nye økta var tom og viste ingen gjenopprettingsdialog
  (QEMU-skjermbilde med nettleservinduet foran, andre runde). Klientkrasj avslutter hele SEB på Windows.
  Etter «Quit» var IndexedDB- og Local Storage-mappene borte, og bare `first_party_sets.db` sto igjen;
  SEB-loggen sa likevel «Failed to delete browser cache!».
- **`inSeb()` på Windows** [kode]: user agent slutter på `SEB/<versjon>`
  (`ConfigurationResponsibility.cs`), og `window.SafeExamBrowser` med `security.configKey` og
  `updateKeys` settes (`Content/Api.js`).
- **Ekte SEB 3.7.2 på macen** [SEB]: datamappa `~/Library/WebKit/org.safeexambrowser.SafeExamBrowser`
  har for `cas.lektorseland.no` fortsatt 2 kopier i IndexedDB (`copies`) og 2 merker i localStorage,
  begge med nuller (siden sa aldri fra at den ble forlatt), fra prøven 2026-12-19 som sluttet 02:25.
  Hvordan SEB ble avsluttet da, er ikke kjent. Lest fra kopier av filene; SEB ble ikke startet.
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
- VM-en: SEB 3.10.3 (med `SafeExamBrowser.Service`) er installert, og `kr11*`-filer ligger i Shared.
  Viktig for `utrulling` (installasjon uten administrator) og `uu` (NVDA).
- `seb/windows-prove/`: `prove.seb` (bare til prøven: VM tillatt, ingen egen skrivebordsflate,
  avslutning uten passord), `ui.ps1` (klikk, lagringsfilene), `jobb.sh`, `q.sh` (QEMU-skjermbilde),
  `tast.sh` (QEMU-tastetrykk). SEB stenger skjermopptak fra Windows og SendKeys; klikk virker.
- SEB 3.10.3 er installert i VM-en (`SEB_3.10.3.960_SetupBundle.exe /quiet`) og står der til fase 2
  (KR14). Øyeblikksbildet `snapshot-ren` er urørt. SEB er avsluttet.

## Ikke prøvd

- iOS-SEB, AAC-modus, SEB på macOS med ekte SEB (bare WKWebView med SEBs lageroppsett; SEB startes
  ikke på macen).
- Hva macOS-SEB gjør ved vanlig avslutning: dataene i ekte SEB tyder på at `pagehide` ikke kom (merkene
  er nuller), men avslutningsmåten er ikke kjent.
- Nedlasting til fil i krasjprøvene (bare [kode] på macOS).
- OPFS og Cache API på Windows (bare IndexedDB og localStorage, lest fra filene).

## Fase 2 (pågår, PL-avgjørelser i tråden)

### Ferdig
- `c2790397`: `ui/e2e/web-profil.test.mjs` «Webappen uten ?profil=» (grønn før flagget ble snudd).
- `eea7dbd2` motoren: `EXAM_MODE_ENABLED = true` (D351); `ExamProfile` (`matematikk`,
  `matematikk-uten-steg`) i `exam_policy.rs`, `Host::set_exam_profile` (låst, kan ikke byttes),
  `ExamRules.step_by_step` (protokollen sperret i `rpc.rs` når av), eksamensstart tar profil og
  kandidatnummer, PDF uten kandidatnummer avvises i eksamen og profil, nummeret står først i filnavnet.
- Webskiva (commit etter denne linja): `?profil=` festes i fanen (`ui/src/web/profile.ts`), workeren kaller
  `set_profile` (wasm), toppfelt med profil, kandidatnr. og SEB-kontrollkode (`ExamProfile.tsx`),
  dialog for kandidatnummer, ukjent profil stoppes med en dialog. KR11: kopier merkes med profil og
  kandidatnummer (`persist.ts`), tilbys bare samme kandidat og profil, profilkopier eldre enn 12 t
  slettes; umerkede kopier tilbys aldri i profilen. Desktop: startdialog med kandidatnummer og profil,
  «Åpne» skjult når filer er stengt. `sandbox_probe.py` prøver `pip` (micropip).
- Kjørt: `cargo nextest -p setika-api` 1539 ok, clippy ok, wasm-check ok, `pnpm -C ui build` ok,
  `unit` 192 ok, `e2e:web web-profil` 4/4, `e2e:files` settings/shell/python-sandbox/a11y/python-help-f1
  76/77 (menytesten i shell rettet etterpå, ikke kjørt på nytt).

- `26ff8ee5` webskiva. Etterpå kjørt: `e2e:files` shell/python-sandbox/settings 30/30, `e2e:web` web,
  web-lagring, web-profil, web-pyodide 81/81. Python-proben med micropip har null FAIL også i e2e:web
  (resten av python-sandbox er bare for appen).
- KR1: lenkene i «Om Setika» er tekst også i profilen (`examLocked` i `ui/src/state/exam.ts`), testet i
  web-profil. KR14: `seb/setika.seb`, `seb/setika-og-proveplattform.seb`, `seb/README.md`; `setika.seb`
  startet Setika i SEB 3.10.3 i VM-en (mot utrullet `main`, uten profil). Docs: `eksamensmodus.md`
  «Eksamensprofil», `webapp.md`, designsystemets README.

- Etter gjennomgang med advisor: KR11-krasjtesten kjører med `SafeExamBrowser` etterliknet, og
  gjenopprettingsdialogen viser ikke «Åpne en fil …» i profilen (web-profil og web-lagring 32/32).
  `setika-og-proveplattform.seb` har bare `cas.lektorseland.no` og `*.inspera.no` (Dugga-adresser ikke
  gjettet). KR2: JS-`configKey` er SHA-256(adresse + Config Key) på begge plattformer [kode];
  `seb/kontrollkode.sh` regner ut referansekoden. Docs for nettverk/pip rettet (CSP er sperren, workeren i
  tillegg). ARCHITECTURE og TESTING sier ikke lenger at eksamensmodus er av. `python:core` 69/69,
  `unit` 192, `build` ok.

- WKWebView-prøven med profilen [kjørt]: `sh ui/e2e-ekte/wkwebview/seb.sh "http://127.0.0.1:4175/?profil=matematikk" --seb`
  mot `serve:web` på grenen: `crossOriginIsolated` true, rader regnes, SEBs omlasting beholder radene.
  Med `?profil=matematikk-uten-steg`: `exam_status` gir profilen, `readFiles` false, `stepByStep` false,
  dialogen «Kandidatnummer» og toppfeltet vises.

- Rettingsrunden fra PL (R1–R5), `2e82fa5f` og R5-e2e:
  - R1: `start_exam_as` avviser tomt kandidatnummer med `exam.noCandidate` før loggen og dokumentbyttet
    (`start_exam` for tester bruker 1001).
  - R2: `self.tasks.changed()` etter at nummeret er skrevet.
  - R3: `openTab(profile)` tar ikke opp kopier fra en annen lagringsøkt (uten profil eller annen
    profil); den gamle fanen merkes «lever» og blir en forlatt fane, og fanen får ny id. `?profil=`
    skrives med små bokstaver som i motoren.
  - R4: utløpte eksamenskopier slettes hver for seg i `sweep`; `examCopyFresh` (0 ≤ alder < 12 t)
    brukes også i `offerExamCopies`.
  - R5: `delivery_set_header` avviser tomt nummer i eksamen og profil; `header.ts` henter
    eksamensstatus etter en bekreftet topptekst, så toppfeltet følger dokumentet.
  - Tester som feiler uten rettingene: 3 i `exam/tests.rs`, 4 i `ui/unit/web-persist.test.mjs`, R5-steget i
    `web-profil`.
  - Kjørt på sluttkoden etter fletting av `main`: setika-api 1542/1542, doc-tester, clippy, `unit` 196,
    `build`, `web-profil` og `web-lagring` 32/32, `e2e:files` shell, python-help-f1 og settings 32/33
    (1 hoppet over), `smoke` og `smoke:web` grønne, `e2e:app` 52/52.

### Gjenstår
Kjørt etter fletting av `main`: `e2e:app` 52/52, `smoke` og `smoke:web` grønne (smoke-sjekken for skallet
peker nå på menyvalget, `EXAM_SKIP` hopper over appens eksamenstester i webmodus). Rapport. Ikke prøvd: profilen og kontrollkoden i ekte SEB (krever
utrulling), `setika-og-proveplattform.seb` (T1).
- KR2: e2e-test med etterliknet `SafeExamBrowser` (web-profil 5/5), skjermbilde i `KR2/`. Ekte appen:
  `UI_REVIEW_SET=eksamen pnpm -C ui skjermbilder:app kjoring/skjermbilder/KR10` (startdialog og banner).

## Neste handling

Rapport til PL er levert; vent på PL.

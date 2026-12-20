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
- **PL, `riktighet` fase 1 (d666ef66):** Udirs sensorveiledninger har ingen svar, bare poengveiledning, så fasiten er
  løsningsforslag fra matematikk.net (KI-fasit fra eksamenssett.no i 10 sett, merket). Tall mot 45607101: NDLA 5636
  saker (3 ekte galt etter triage), gap 833 (0 ekte galt), eksamen 67 sett, 2220 saker (3 galt, 4 hull, 32 feilkode,
  84 fasit mistenkt). Fire klasser galt svar: G1 `Løs` med ensidig grense mister røtter, G2 ulikhet med `lg`, G3
  `Deriver` mister definisjonsmengden, G4 `navn(a)` blir stille multiplikasjon. Fase 2 delt: 2a = G1–G4 (flettes
  først), 2b = hull og feilkoder, sluttkjøring og `docs/riktighet.md`. Nye kommandoer (`IntegralMellom`, `SumUnder`,
  `Invers`, `erf`) er utenfor kjøringen, ført som S21 i `gjenstar.md`.
- **PL, fletting `eksamen`:** Astra-kontroll etter rettingsrunden: CLEAN (ingen regresjon uten profil). Flettet,
  contract uendret, `smoke:web` og `web-profil`/`web-lagring` (32/32) grønne på `main`. Første push stoppet i G3:
  `setika-app`-testen startet eksamen uten kandidatnummer (R1); PL rettet testen (to linjer). G3 bestått på 191 s,
  pushet 75026f20, webappen rullet ut. Worktreen ryddet med `rydd-worktrees.sh --nå`. Status for KR1, KR2, KR10,
  KR11, KR14 ført i `udir-krav.md`; P21 (ekte SEB) og P22 (URL-filteret og `blob:`) i `gjenstar.md`.
- **PL, `uu` startet** fra c-commit etter fletting av `eksamen` (Opus 5.5 medium). Windows-VM-en er nå `uu` sin (NVDA).
- **PL, `bygg` (3bcb32ba, Math-RAG 59baea0):** sporet foreslår KR3, KR9, KR13 oppfylt, KR6 oppfylt på macOS (to rene
  bygg, like sjekksummer for 99 filer), KR8 oppfylt for nn/en og samisk «kan ikke oppfylles i repoet», KR4 og KR5
  tilrettelagt. Astra-review: 7 funn, alle rettes (små): R1/R2 `--lock` kan låse V26 på et feilet forsøk og rydde en
  annen kjørings mappe; R3/R6 offsite-sjekken slipper uquoted HTML og hele W3C-verten; R4/R7 i18n-sjekken slipper
  kopiert bokmål uten ordlisteord og tomme oversettelser (godkjent liste med nøkkel og verdi); R5 tomt manifest gir
  «like». Avvik fra briefen godtatt: nn sjekkes med ordliste pluss godkjent liste, ikke «ulik nb» (770 tekster er
  like med rette).
- **PL, `riktighet` fase 2a (62b013e5):** G1–G4 rettet; benkene: NDLA lik 5388→5398, eksamen galt 3→2, ingen ekte
  regresjon (2 NDLA-saker er fasitfeil: svaret er nå avgrenset til definisjonsmengden). Astra-review bekreftet tre
  gjenstående tilfeller i samme klasser med `rad_runner`: R1 `Løs(Deriver(ln(x))=-1)` gir x=-1 (og G2-testen låser
  inn et galt svar), R2 `2*Deriver(...)(2)` blir fortsatt ganging, R3 røtter langt ute med ensidig grense. Alle rettes.
- **PL, Q1 fra `riktighet` (presisering av inntastingsreglene):** `x|y|z(...)` gir koordinaten når argumentet regnes
  ut til en vektor eller et punkt, ellers ganging som før. Samme regel som `x([...])`, avgjort ved utregning. Grunn:
  ellers gir `z(r(4))` et galt svar som ser riktig ut.
- **PL, fletting `bygg` (e00c6979):** Astra-kontroll etter rettingsrunden fant én regresjon: `build:web` satte
  Cargo-flagget med en Windows-sti som ugyldig TOML. PL rettet den på `main` (JSON-escapet streng, prøvd med Cargo)
  og flettet uten ny kontroll (regelen). G3 bestått på 191 s, pushet f6315f76, webappen rullet ut, worktreen ryddet.
  Status for KR3, KR4, KR5, KR6, KR8, KR9, KR13 ført i `udir-krav.md`. Math-RAG `setika-kr4-kr5` (cf50090) venter på
  eierens ja.
- **PL, `tao` startet** i plassen etter `bygg` (fase 1: T7 på hermes). Ikke `utrulling`, fordi «prøves først» der er
  installasjon i Windows-VM-en, som `uu` bruker nå (NVDA). `utrulling` starter når `uu` er ferdig med VM-en eller en
  plass blir ledig. Et Windows-installasjonsbygg krever en pushet gren; PL foreslår at `utrulling` flettes og pushes
  via `main` før VM-prøven, så ingen annen gren må pushes.
- **PL, `riktighet` 2a etter rettingsrunden (46ad4208):** R1, R2, R3 og Q1 rettet; eksamen galt 3→1 (den siste er en
  for snever fasit), NDLA 10 nye «galt» er alle fasitfeil (svaret avgrenset til definisjonsmengden). Gap-tallet er 765
  unike saker (833 var linjer med dubletter). Astra-kontroll: to regresjoner fra grenen, gjenskapt med `rad_runner`:
  F1 `x(f(2))^2` binder potensen til hele produktet (galt svar), F2 en definert funksjon `x` taper mot
  koordinatoppslaget. Sporet retter bare dem; flettes uten ny kontroll (regelen). Kvote: Claude 95 %.
- **eier via stedfortreder (D355):** bare nyeste versjon hostes; låste versjoner (KR4) etter public beta; Math-RAG
  `setika-kr4-kr5` tas ikke i bruk og flettes ikke, men står som forberedt. KR5 er «tilrettelagt» når en ny vert kan
  settes opp fra repoet og driftssiden uten Hostinger. Ført i `beslutninger.md`.
- **PL, KR5 sjekket:** driftssiden hadde bare et Caddy-eksempel uten HSTS, nosniff, komprimering og logg uten
  persondata; det ekte oppsettet lå i Math-RAG. PL la inn `deploy/Caddyfile` (hele oppsettet, domene og mappe fra
  miljøvariabler), `ui/unit/deploy-caddy.test.mjs` (CSP lik appens; feiler på et konstruert avvik) og avsnittet
  «Flytte hostingen» i `drift.md` (pre-push/`SETIKA_HOST`, DNS, landingssiden, logg). Prøvd med `caddy:2.11.9` i
  Docker over HTTP: headerne, `application/wasm`, spørrestrengen fjernes fra loggen, `sjekk:web` 99/99 like [kjørt].
  Ikke prøvd: HTTPS med ekte sertifikat og appen i nettleser mot fila. Status KR4 og KR5 oppdatert.
- **PL, riktighet 2a flettet:** F1 (`x(f(2))^2` ble koordinatkall foran potens) og F2 (elevens funksjon `x` tapte
  for koordinatoppslaget) rettet i `04778d27` med tester som feiler uten rettingen. Sporet: nextest 2666 bestått,
  benkene (NDLA 5646, gap 765, eksamen 2220) uten endret klasse. Flettet uten ny kontroll (regresjonsregelen).
  Kontrakten uendret. Utelatt og ført av sporet: `z(r(4))^2` er ganging som på main; `y([2,3])` med `y(t):=t+5`
  står uregnet (trolig fra main, ikke sjekket). Worktreen beholdes til fase 2b, som går i samme tråd.
- **PL, G3 stoppet pushen av riktighet 2a:** ⌘M-testen i `e2e:app` feilet én gang (System Events fant ikke
  vindu 1, «Invalid index»), etter tre grønne kjøringer samme kveld; flettingen rørte bare én feilkode i UI. Testen
  venter nå til vinduet er synlig for System Events før `AXMinimized` leses. `e2e:app` 52/52 [kjørt]. Ny push.
- **PL, riktighet 2b mottatt:** én retting (kumulativ binomisk eksakt, `e552f538`), triage av 37 eksamenssaker
  (16 fasit mistenkt, 13 rigg, 8 hull) og `docs/riktighet.md`; 0 galt etter triage i alle tre benkene. Hull
  10/5/3 og feilkoder 52/23/32 står igjen. PL: i 16 «fasit mistenkt» er SymPy enig med fasiten, ikke med
  Setika, så briefens regel (Setika og SymPy mot fasiten) er ikke oppfylt; det og de 10 NDLA-sakene som gikk fra
  lik til mistenkt etter G3 (definisjonsmengden) sjekkes uavhengig av Astra sammen med differansen. Hullene i
  utelatt-lista sto i briefen og går tilbake i rettingsrunden (utelatt mot briefen).
- **PL, Astra på 2b:** binomial-rettingen er ekvivalent, også ved grensene; 27 triagesaker ok, ingen galt svar
  fra motoren, de 10 NDLA-sakene etter G3 utelukker ingen gyldige løsninger. To saker var feilklassifisert som
  fasit mistenkt (endepunkt som ikke er minimum; negativ rot som tid) og skal være rigg. Rettingsrunden sendt:
  R1 de to sakene og tellingene, R2 hullene fra utelatt-lista i rekkefølge etter antall saker (trigonometri på
  arcus/grad, mellomrom som gangetegn i `Løs`-system, uregnede kall og `Sum`, `Løs` med parameter og
  `Normalfordeling`, `Plan`/`Projeksjon`/`cannotIntegrate`/`assumptionForm`). Feilkodene sporet kalte riktig
  oppførsel eller utenfor, er godtatt av PL. Merges etter rettingen med kontroll fra Astra.
- **PL, ⌘M-testen igjen:** uu så den feile etter `count of windows` ≠ 0 (kappløp mellom to kall). Testen spør nå
  om `AXMinimized` for alle vinduer i én spørring og gjentar til lista ikke er tom (`8e0f83d8`, `e2e:app` 52/52).
- **PL, uu (KR7) mottatt:** B1–B5 rettet, VoiceOver 13/13, NVDA mot webappen, utkast til erklæring; forslag
  «tilrettelagt». Utelatt: B6 (4.1.3), B10 (1.4.12), 1.4.13 ikke prøvd, B7, B9, B12, About-lenken. Astra-review
  startet. PL gir uu `AboutDialog.tsx` (bygg er flettet), `ui/src/cas/mathlive.ts` og `ui/scripts/affected.mjs`.
- **PL, Astra på uu:** F1 blokker (fokus på forkast-bekreftelsen, tastaturrepetisjon kan forkaste), F2 MathLive
  legger fortsatt engelsk talt tekst i feltnavnet (3.1.2 ikke oppfylt slik docs sier), F3 VoiceOver-testen godtar
  ethvert fokus etter Escape, F4 erklæringen overdriver axe-dekningen. Rettingsrunden sendt med F1–F4 og fra
  utelatt-lista B6, B10, 1.4.13, B12, About-lenken og `affected.mjs`. B7 og B9 ført som E133 og E134.
- **PL, T7 besvart (tao, `14093bc4`, `docs/tao.md`):** isolering i TAOs iframe virker når TAO sender COOP
  same-origin og COEP require-corp (ikke standard i TAO CE; `credentialless` virker ikke i WebKit), Setika sender
  `Cross-Origin-Resource-Policy: cross-origin` (cas.lektorseland.no gjør det ikke; krever ja), og rammen har
  `allow="cross-origin-isolated"` (PCI-en setter det). Uten headerne virker CAS, `print` og Stopp, ikke avbryt og
  `input()` [kjørt, Chromium; WebKit bare uten TAO]. TAO kjørte i OrbStack på macen (hermes har for lite minne);
  godtatt. Fase 2 (KR15) sendt. PLs valg: grunnlinje uten isolering; `/app/?tao=1`, webappen uendret uten den
  (e2e:web); ingen GPL-kode fra TAO i repoet, så forfatterdelen fjernes og oppgaven importeres som QTI-pakke;
  QTI 3.0 hvis TAO CE tar den, ellers det TAO tar og en notis; CORP i `deploy/Caddyfile` i repoet, ikke på
  serveren. Eskalert til stedfortrederen: CORP-headeren på cas.lektorseland.no (krever ja).
- **PL, uu flettet:** rettingsrunden rettet F1–F4, B6, B10, B12, B14 (1.4.13, tips som forsvant ved hover) og
  `affected.mjs`; lenken til erklæringen står i `NOTICE` (vises i «Om Setika»; skallet åpner bare adresser derfra,
  sporets valg). 3.1.2 merket ikke oppfylt (B13, MathLive har bare engelsk tale). Kontroll fra Astra: CLEAN; ett
  mindre testfunn ført som E135. Panikken i e2e-loggen (`guard.rs:89`) er testen som utløser en panic med vilje.
  KR7: tilrettelagt.
- **PL, uu pushet og ryddet:** G3 bestått, `75ff80d7` ute. En foreldreløs `sleep 480` fra uu-sporet holdt
  worktreen; stoppet på PID, worktreen fjernet (803 MB).
- **PL, utrulling (KR16) startet:** kvoten 96 %. PLs valg: signeringsnøkkel for oppdateringer er «krever ja», så
  oppdatering er av til eieren legger inn nøkkel og adresse; oppdatering skal kunne slås av sentralt (policy) og er
  av i eksamensmodus; personvern oppdateres for oppdateringssjekken. Windows-bygget går via PLs fletting og push av
  `main`, deretter installasjonsprøven i VM-en.
- **PL, riktighet rettingsrunde 2b mottatt (`57c67e99`):** hull NDLA 10→1, gap 5→0, eksamen 3→1; feilkode
  52→51, 23→9, 32→26; ingen sak fra riktig til noe annet. Utelatt med grunn: `assumptionForm` (ny svarform),
  integral med `sign(x)` (motoren nekter med vilje), `Plan` med `Kryssprodukt` inni og `Projeksjon(punkt, plan)`
  (ny betydning av kommandoen); PL godtar dem. Synlig endring: `u × v` uten navn blir `w = …` som `Enhetsvektor`.
  Kontroll fra Astra: blokker, regresjon fra grenen: `sin(90-acos(1.2))` gir `1.2` (arcus utenfor
  definisjonsmengden forenkles). Sendt tilbake for bare den, i alle omskrivingene fra R2.1; fletting uten ny
  kontroll etterpå.
- **PL, riktighet 2b flettet:** blokkeren rettet i `116f77dc` (`arcus_defined` før kvartomdreining og samme
  invers; tester i grad og radian; 524 trigonometrisaker uten endret klasse). Flettet uten ny kontroll.
  `sin(asin(x))` → `x` for symbolsk `x` som på main, ikke endret. KR12: oppfylt; benkene kjøres igjen i sluttserien.
- **PL:** `6fe78382` pushet (G3 bestått, webappen ute); riktighet-worktreen fjernet (15 GB). Igjen: `tao` (KR15) og `utrulling` (KR16); ingen flere spor å starte.
- **PL, utrulling mottatt (`19303606`):** updater som er av uten nøkkel, policy (register/ADMX, mobileconfig,
  `/etc/setika/policy.json`), bryter i Innstillinger, `pakking/` (Intune, MSIX, pkg, Flatpak), workflows,
  `docs/utrulling.md`; App Store-sandkassen prøvd på macen. Astra: F1 nedlasting kan starte under eksamen (blokker),
  F2 policy leses bare én gang (blokker), F3 Flatpak-manifestet bygger fra lokal `.deb` og oppfyller ikke en
  Linux-butikks krav (blokker), F4 VM-prøven feiler ikke på manglende filtilknytning eller krasj, F5 bryteren viser
  «på» der appen ikke kan oppdateres. Alle sendt i rettingsrunden, pluss skjermbilder i lyst tema. PLs valg for F3:
  sporet velger Flathub fra kilden eller Snap Store, der kravene kan oppfylles fullt i repoet.
- **Eieren 2026-12-19, ja til CORP:** PL la `header /app/* Cross-Origin-Resource-Policy cross-origin` i Math-RAG
  `deploy/Caddyfile` (`c40d62d`, validert med caddy 2.11.9), pushet Math-RAG `main`; CI grønn, serverens CD rullet
  ut. Sjekket: `/app/` sender headeren (og COOP, COEP, CSP som før), `/` uten den, Matteo `/api/health` ok,
  `sjekk:web` 99/99 like [kjørt]. `tao` er orientert. Rulles tilbake ved å reverte commiten i Math-RAG.
- **PL, utrulling flettet (`2d6a3a04`):** F1–F5 rettet (Snap Store i stedet for Flathub, sporets valg med grunn i
  `docs/utrulling.md`). Kontroll fra Astra: CLEAN for elever og lærere; ett funn i `prove-uten-admin.ps1`
  (anførselstegn i `-ArgumentList`), som ikke sendes ut og rettes når sporet kjører prøven i VM-en etter push.
- **PL, utrulling ferdig (`4c2a3a4a`):** VM-prøven som standardbruker bestått (installasjon per bruker, `.setika`,
  oppstart, `detect.ps1`, avinstallasjon), alle pakker bygget i CI på `21f85303` (snap fra kilden for første gang).
  Prøveskriptet rettet (Astras funn og utskrift i returverdien). Flettet uten ny review (bare prøveskript og docs).
  KR16: tilrettelagt. Brukeren `setikaprove` står i VM-en med vilje.
- **PL, tao står fast (`e9a1caf3`):** Setika-siden av KR15 er bygget (`?tao=1`, PCI med `getState`/`getResponse`,
  QTI 2.2 fordi TAO CE ikke tar 3.0, CORP i `deploy/Caddyfile`, `e2e:web` web-tao 2/2), men en importert oppgave
  laster ikke i TAOs gjennomføring («reading 'runtime'», tom `portableElements.json`, tom `data-version`). Fire
  forsøk uten fremgang. Etter mandatet («én time uten bedring») gis problemet til Astra (nå) og Fable (etter at
  Claude-vinduet nullstilles 01:00; kvoten 97 %), hver for seg, effort high.
- **PL, Fable og Astra på tao:** Fable (gjenskapt i TAOs deliver-parser på konstruert XML): prefikset `pci` på
  rotelementet gjør at parseren ikke finner modulene etter importen; `data-version=""` er et blindspor. Astra:
  sammenlign med eksport av T7-oppgaven, bygg registreringspakken fra samme kilde, unike navn på prøve og leveranse.
  Sendt til sporet, som velger veien. **PLs presisering av KR15:** TAO CE tar ikke QTI 3.0, så KR15 oppfylles med
  QTI 2.2 og IMS PCI i TAO CE; hva som mangler for 3.0, står i `docs/tao.md`. Står det fast etter O1–O3, blir KR15
  «tilrettelagt» med en egen PCI-vert. Claude-kvoten nullstilt 01:00 (0 %, neste 2026-12-27).
- **PL, tao: KR15 virker i TAO (`96bc6567`):** Fables O1 holdt (navnerommene i `qti.xml`). To TAO-innstillinger
  trengs for omlasting (`localItemState.triggerUpdate.interval`, `maxAttempts="0"`); filnavn uten mellomrom (TAOs
  `sscanf`). Kjørt i Chromium med og uten headerne: omlasting, levering, utdatert PDF. Astra: F1 gammel PDF etter
  omlasting, F2 enhver side kan bygge inn `?tao=1` og få besvarelsen, F3 advarselen ved lukking slås av før PCI-en
  har endringene, F4 PDF-en knyttes til feil revisjon, F5 sent håndtrykk kan skrive over tilstanden (alle blokkere),
  F6 kontrollproxyen sender CORP. Ingen regresjon uten `?tao=1`. Alle sendt i rettingsrunden; PLs valg for F2:
  tillatte foreldresider bestemmes av verten, og uten oppsett nekter `?tao=1` å starte.
- **PL, tao rettingsrunde (`5d07115e`) og kontroll:** F1–F6 rettet (SHA-256 av eksportert dokument, `tao.json`
  med tillatte foreldresider som verten eier og som er tom som standard, kvittering `lagret`, håndtrykk avsluttes ved
  tidsavbrudd, CORP fjernes i kontrollproxyen); web-tao 8/8, prøven i TAO bestått. Kontroll fra Astra: ingen
  regresjon i vanlig bruk; fire regresjoner fra grenen i TAO-inngangen (F3a/F3b/F3c advarselen ved lukking, F4
  gammel kopi når eksportkopien feiler). Sendt for bare dem; fletting uten ny kontroll etterpå.
- **PL, tao flettet (`d0634cbb`):** F3a/F3b/F3c/F4 rettet med fire nye tester (web-tao 12/12). Flettet uten ny
  kontroll. KR15: oppfylt i TAO CE med QTI 2.2 og vilkår for plattformen; T7 besvart i `udir-krav.md`. Alle spor er
  flettet; sluttserien starter etter push.
- **PL, sluttserien på `def3ba9f` [kjørt]:** G3 bestått ved push; full e2e 748 ok / 0 feil; Linux på hermes 53 ok /
  0 feil (første forsøk stoppet på `mise.toml` som ikke var godkjent i klonen; `kjor.sh` rettet); Windows-VM-en 50 ok /
  0 feil (bygg 50568808588); benkene NDLA, gap og eksamen 0 galt. Alle punkter i «Ferdig når» er nådd.
  `kjoring/sluttrapport.md` skrevet. Kjøringen stopper her.

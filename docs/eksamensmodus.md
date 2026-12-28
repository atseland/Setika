# Eksamensmodus

Eksamensmodus er på i appen (brukerens valg D351, 2026-12-19). Webappen har ingen
eksamensmodus, men en **eksamensprofil** (under). Flagget er `EXAM_MODE_ENABLED` i
`crates/setika-api/src/contract.rs`.

Eksamensmodus gjør det synlig at eleven arbeider i et rent Setika-vindu, og loggfører det
programmet selv kan se av avbrudd. **Setika er ikke en sikker eksamensnettleser.** Eksamensmodus
er et hjelpemiddel for tilsynet, ikke en sperre mot juks.

## Slik brukes den

1. Velg **Arkiv → Start eksamensmodus …**, skriv kandidatnummeret, velg profil og bekreft.
   Knappen er sperret til kandidatnummeret er skrevet (D352). Har dokumentet ulagrede endringer,
   blir du spurt om å lagre dem først.
2. Valget **Sperr innliming av tekst fra andre programmer** er på fra start og kan slås av før du
   starter. Det kan ikke endres underveis.
3. Appen åpner et nytt, tomt dokument. Grensesnittet lastes på nytt, så for eksempel historikken i
   kalkulatoren fra før eksamen er borte.
4. Mens eksamensmodus er aktiv vises et oransje banner med klokke, brukt tid og antall hendelser,
   og en oransje ramme rundt hele vinduet.
5. Velg **Avslutt eksamensmodus** i banneret og bekreft. Dokumentet blir stående, så det kan
   lagres. Oppsummeringen (start, slutt, varighet og hendelser) kan lagres som en tekstfil med
   **Lagre logg …**. Loggen skrives samtidig til appens datamappe. Lukkes eller krasjer appen før
   den er lagret, vises oppsummeringen igjen ved neste oppstart, og **Arkiv → Siste eksamenslogg …**
   henter den fram senere.

## Det eksamensmodus gjør

| Tiltak | Hvordan |
| --- | --- |
| Nytt, tomt dokument | Motoren tømmer dokumentet og sikkerhetskopien fra før eksamen, også filene i Python-delappen. |
| Eksisterende filer kan ikke åpnes | Motoren avviser alle filkommandoer som leser en fil («Åpne», import av CSV og verktøyfiler, og import av `.py`-filer og datafiler i Python-delappen) og gir en tom liste over nylig brukte filer. Eksamensmodus kan heller ikke startes mens en filkommando pågår. |
| Verktøybiblioteket er skjult | Egne verktøy lagret før eksamen kan ikke brukes eller kopieres. Nye kan lages i dokumentet. |
| Annen fritekst fra før holdes utenfor | Nye dokumenter får ikke aksetitlene fra appens standardvalg. Alt er tilbake etter eksamen. |
| Fullskjerm, øverst, uten minimering | Settes av appvinduet. Går vinduet ut av fullskjerm, settes det tilbake når det får fokus igjen. |
| Lukking stoppes | Lukkeknappen, «Avslutt» i menyen og i Dock (macOS, også ved utlogging) gjør ingenting; forsøket loggføres. Motoren avviser også å lukke vinduet. |
| Minimering | Blir vinduet likevel minimert, hentes det fram igjen, og forsøket loggføres. |
| Tapt fokus | Hver gang vinduet mister fokus, loggføres det og telles i banneret. |
| Filvelgere | Loggen viser når en av appens filvelgere kom fram, og hvor lenge den sto (står den ennå når eksamen avsluttes, regnes tiden fram dit). Fokustap i den tiden føres for seg og telles ikke i banneret: velgeren tar selv fokus, så det kan ikke skilles fra et programbytte. |
| Innliming utenfra (valgfritt) | Bare tekst som er kopiert eller klippet ut inne i appen under eksamen, kan limes inn. Dra og slipp utenfra stoppes. Forsøk loggføres. |
| Systemets høyreklikkmeny, skriveverktøy og «Look Up» | WebView-ens egen høyreklikkmeny vises ikke, heller ikke i felt: på macOS har den «Search with Google», «Look Up» og KI («Proofread», «Rewrite»). Appens egne menyer virker som før, og klipp, kopier og lim inn går med hurtigtastene. På macOS er også skriveverktøyene slått av: punktene i Rediger-menyen er grå, ikonet ved markert tekst vises ikke, og «Look Up» (⌃⌘D og hardt trykk) åpnes ikke (`system_tools_macos.rs`, #217, D397). |
| Omstart | Eksamensmodus lagres i appens datamappe. Avsluttes appen og startes igjen, er eksamensmodus fortsatt aktiv, og omstarten står i loggen. |
| Ingen nettverkstrafikk fra appen | Setika bruker ikke nettet, verken i eller utenfor eksamensmodus. Se «Nettverk» under. |

Python-delappen følger de samme reglene: dokumentet starter uten Python-filer, `python_open_file`
avvises som alle filkommandoer som leser, mens eksport av en fil og lagring av et bilde fra
programmet er skriving og virker. Innlimingssperren skal gjelde i Python-editoren også (den
bygges i grensesnittet, ikke i motoren).

Du kan fortsatt lagre og eksportere arbeidet ditt under eksamen, også animasjoner. Alt skrives bare
dit du velger i filvelgeren. En animasjonseksport som var påbegynt før eksamen, forkastes.

## Eksamensprofil

En eksamensprofil sier hva Setika stenger under en prøve (KR1, D351). Profilene står i motoren
(`ExamProfile` i `crates/setika-api/src/exam_policy.rs`):

| Profil | Adresse i webappen | Stenger |
| --- | --- | --- |
| Matematikk | `/app/?profil=matematikk` | filer som leses (Åpne, import, verktøybiblioteket), fritekst fra før |
| Matematikk uten Steg for steg | `/app/?profil=matematikk-uten-steg` | det samme, og Steg for steg (motoren avviser `protocol` med `exam.noStepByStep`) |

- **Appen:** profilen velges i «Start eksamensmodus …». Eksamensmodus kommer i tillegg (vindu, logg).
- **Webappen:** `?profil=` leses ved oppstart og festes i fanen (sessionStorage `setika.profil`), så en
  omlasting uten adressen beholder den. Profilen kan ikke byttes eller slås av i samme fane
  (`exam.profileLocked`). En ukjent profil gir en dialog, og appen åpnes ikke. Uten `?profil=` er
  webappen uendret (`ui/e2e/web-profil.test.mjs`). Lenkene i «Om Setika» står bare som tekst, og
  «Send tilbakemelding» er borte fra Arkiv (også i appen under eksamen; `examLocked` i `FileMenu.tsx`).
  Prøvd i WKWebView med `window.SafeExamBrowser` (`ui/e2e-ekte/wkwebview/seb.sh`) **[kjørt]**: profilen,
  reglene, kandidatdialogen, isolering og SEBs omlasting.
- **Nettverk og `pip`:** Python-proben (`ui/src/python/sandbox_probe.py`) prøver også å installere
  med `micropip`. Det stoppes av CSP-en (`connect-src 'self'`): i appen fra `src-tauri/tauri.conf.json`,
  i webappen fra Caddyfile (og `ui/scripts/serve-web.mjs` i testene). Sperren i Python-workeren
  (`lockDown` i `ui/src/python/sandbox.ts`) fjerner i tillegg WebSocket og andre veier CSP-en ikke
  dekker. Proben ga ingen FAIL i `e2e:files` (Chromium med appens CSP) og i `e2e:web` **[kjørt]**;
  i `e2e:web` feiler resten av `python-sandbox.test.mjs`, som bare gjelder appen. Ikke kjørt i den
  ekte appen (WKWebView), men CSP-en er den samme.
- **Kandidatnummeret** (KR10, D352) spørres om ved start og står i oppgavehodet, i toppfeltet og først i
  PDF-ens filnavn (`1234-<navn>.pdf`). PDF uten kandidatnummer avvises i eksamen og i profilen
  (`exam.noCandidate`).
- **SEB-kontrollkoden** (KR2): under SEB viser toppfeltet de første 8 tegnene av
  `SafeExamBrowser.security.configKey` etter `updateKeys`. SEB regner den som SHA-256 av sidens
  adresse og fila sin Config Key **[kode]**, så den er fast for en `.seb`-fil og en startadresse.
  Eksamensvakten sammenligner den med koden `sh seb/kontrollkode.sh` gir ([seb/README.md](../seb/README.md)).
  Den vises også under SEB uten profil. SEB for Windows 3.10.3 lager `SafeExamBrowser` først om lag
  2,5 s etter at siden har startet, så `seb.ts` ser etter den i opptil ett minutt (#119, [kjørt] i
  Windows-VM-en 2026-12-25 med grenens bygg). SEB for macOS kaller aldri funksjonen `updateKeys` får: den
  sender bare navnet på funksjonen videre, og en funksjon uten navn blir til en syntaksfeil **[kode]**.
  Derfor leser `seb.ts` nøkkelen selv til den er fylt. Prøvd i SEB 3.7.2 på macOS 2026-12-28 **[SEB]**:
  koden i toppfeltet var den `kontrollkode.sh` ga.

**Arbeidet etter krasj (KR11, forslag fra sporet `eksamen`, PLs avgjørelse 2026-12-19):** i profilen
merkes kopien i nettleseren med profil og kandidatnummer. Etter at kandidatnummeret er skrevet inn,
tilbys bare kopier med samme profil og samme kandidatnummer (mellomrom og store bokstaver telles
ikke), i den vanlige dialogen «Gjenopprette arbeid?». Umerkede kopier tilbys aldri i profilen, og
merkede kopier tilbys aldri utenfor den. Profilkopier eldre enn **12 timer** slettes ved oppstart
(`MAX_EXAM_COPY_AGE_MS` i `ui/src/web/persist.ts`): SEB på macOS tømmer aldri IndexedDB. Prisen: en
annen elev som skriver samme kandidatnummer på samme maskin innen 12 timer, får kopien. `.seb`-filene
har `removeBrowserProfile` på, så en vanlig avslutning av SEB på Windows sletter alt.

## Nettverk

- Appens egen kode åpner ingen nettverksforbindelser, og eksamensmodus slår derfor ikke av noe.
- Innholdsregelen i appvinduet (CSP) tillater bare appens egne ressurser og kommunikasjonen med
  Rust-delen, så grensesnittet kan ikke hente noe utenfra.
- Skrivebordsutgavene (macOS, Windows og Linux) bygges uten HTTP-bibliotek
  (`cargo tree -p setika-app --target <mål> -e normal` viser verken `reqwest` eller `hyper`).
- Bygges appen for iOS eller Android, tar Tauri med `reqwest` og `hyper` til sin egen
  utviklingsserver. Slike utgaver er ikke vurdert her.
- Nettlesermotoren operativsystemet stiller med (WebKit, WebView2 eller WebKitGTK) styres ikke av
  Setika og kan ha egen trafikk.
- Den automatiske testen kontrollerer at grensesnittet under en eksamen bare henter fra appen
  selv.

## Det eksamensmodus **ikke** garanterer

- **Den hindrer ikke bruk av andre programmer.** Eleven kan bytte program, bruke en annen skjerm,
  telefon eller en annen maskin. Programbytte på samme maskin vises normalt som «Fokus tapt», men
  ikke alt tar fokus (for eksempel varsler, flytende vinduer, verktøy for skjermdeling eller en
  annen skjerm man bare ser på).
- **Den slår ikke av nettet på maskinen.** At Setika selv ikke bruker nettet, sier ingenting om
  andre programmer.
- **Den ser ikke hva som skjer mens en filvelger står framme.** Bytter eleven program da, står det
  bare som tid med filvelger i loggen. Lang tid der bør tilsynet spørre om.
- **Den kan omgås av en som vil.** Appen kan tvangsavsluttes, datamappen kan endres eller slettes
  (da forsvinner både eksamensmodusen og loggen), en annen kopi av appen kan startes, og maskinen
  kan kjøre i en virtuell maskin.
- **Loggen er ikke signert og beviser ingenting alene.** Den er en vanlig tekstfil som kan
  redigeres etter at den er lagret. Klokkeslettene kommer fra maskinens klokke.
- **Innlimingssperren gjelder bare inne i appen.** Eleven kan alltid skrive av tekst for hånd.
- **Filer eleven lagrer under eksamen**, kan ikke åpnes igjen før eksamensmodus er avsluttet.
  Velger eleven «Ny» under eksamen, kan det forrige dokumentet derfor ikke hentes fram igjen før
  etterpå, og bare hvis det ble lagret. (Etter en omstart tilbys likevel den automatiske
  sikkerhetskopien av dokumentet eleven arbeidet i under eksamen.)

## Anbefaling til tilsynet

- Se at det oransje banneret og rammen er synlig under hele eksamen, og at «Brukt tid» stemmer
  med når eksamen startet. Et banner med kort brukt tid betyr at modusen er startet på nytt.
- La eleven avslutte eksamensmodus mens du ser på, og kontroller tallene for tapt fokus og
  omstarter, og hvor lenge filvelgere har vært framme. Lagre loggen sammen med besvarelsen.
- Trengs reelle sperrer, må de komme fra operativsystemet, enhetsadministrasjonen eller en egen
  sikker eksamensløsning.

## Teknisk

- Reglene står samlet i `crates/setika-api/src/exam_policy.rs` (`ExamRules`, og vinduet i
  `exam_policy/window.rs`), tilstanden og loggen i `exam.rs` (`exam/state.rs` og `exam/record.rs`). Grensesnittet får reglene med
  eksamensstatusen, og `src-tauri/src/exam.rs` gjør dem mot vinduet. En ny begrensning føres inn i
  `ExamRules`, ikke der den brukes.
- En ny filkommando føres inn i tabellen i `crates/setika-api/src/storage/files.rs` som lesende eller
  skrivende; en test går gjennom alle, og en ukjent kommando avvises under eksamen.
- Tilstanden ligger i `exam.json` i appens datamappe så lenge eksamen pågår. Ferdige logger ligger
  som `exam-log-<sluttid>.json` (`.ny.json` til de er lagret eller lukket) og slettes ikke av appen.
- Kan `exam.json` ikke leses, fortsetter eksamensmodus med en ny logg, den gamle fila tas vare på
  som `exam.damaged`, og det meldes fra. Lar den seg ikke flytte, overskrives den ikke, og eksamen
  kan da ikke avsluttes før den er ryddet bort. Når fila er borte, kan eksamen avsluttes uten at
  appen startes på nytt.
- Kjøres grensesnittet i en vanlig nettleser (bare for testing), meldes tapt fokus av nettsiden,
  og det finnes ingen fullskjerm- eller lukkesperre.
- Reglene for vinduet er enhetstestet, men selve vindushåndteringen (fullskjerm, lukking,
  minimering, «Avslutt» fra Dock, fokus rundt filvelgere) er ikke prøvd automatisk. Prøv den på hver
  plattform før den tas i bruk.

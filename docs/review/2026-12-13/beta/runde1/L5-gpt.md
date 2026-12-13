# L5 Robusthet og data

### L5-G-1: Lagre overskriver en nyere versjon av dokumentet uten varsel
- Alvor: blokker
- Hvor: Lagre i en delt eller synkronisert mappe, alle språk.
- Gjenskaping: Lagre «Øving æøå 1.skcas» i økt A. Åpne den i B. Legg til oppgaven «Fra A» i A og lagre. Legg til «Fra B» i B og lagre etter at A sin fil er på plass på disk. Åpne på nytt.
- Observert: B fikk Ok(()). Bare «Oppgave 1» og «Fra B» var igjen. Dette krever ingen samtidige skriveoperasjoner. En lærer som fortsetter i en gammel økt etter synkronisering kan miste det som ble gjort på en annen maskin.
- Forventet: Varsle om at filen er endret siden den ble åpnet og tilby å lagre en kopi.
- Bevis: [kjørt] bash /tmp/skolecas-beta-r1/L5-gpt/run med to Host-objekter på lokal disk. [kode] crates/skolecas-api/src/files.rs:108–123 sjekker dokumentet i minnet. host.rs:270–294 og crates/skolecas-doc/src/file.rs:218–227 erstatter filen uten å kontrollere diskversjonen.
- Forslag: Husk et avtrykk av bytene som ble åpnet eller sist lagret. Kontroller det ved ordinær lagring før erstatning.
- Sikkerhet: høy

### L5-G-2: To appøkter kan fjerne hverandres sikkerhetskopi
- Alvor: viktig
- Hvor: Gjenoppretting etter krasj, særlig ved flere Windows-prosesser med samme appdatamappe.
- Gjenskaping: Start X og Y med samme tomme appdatamappe før noen gjør endringer. Lag ulike oppgaver i hvert dokument. Kjør autolagring i X, deretter Y. Forkast X sin kopi, kjør autolagring i Y uten flere endringer og simuler omstart.
- Observert: Ny Host ga recoverable() = None. X fjernet Y sin kopi. Y husket at revisjonen alt var skrevet. Dette gjelder også to helt ulike dokumenter.
- Forventet: Y sin siste kopi skal fortsatt kunne gjenopprettes.
- Bevis: [kjørt] bash /tmp/skolecas-beta-r1/L5-gpt/run, andre forsøk i test.rs. [kode] src-tauri/src/lib.rs:533, crates/skolecas-doc/src/recovery.rs:23–30 og crates/skolecas-api/src/backup.rs:65–88. Ingen sperre mot flere prosesser funnet i oppstartskoden.
- Forslag: Gi hver økt egen sikkerhetskopi og identifiser avsluttede økter ved gjenoppretting. Alternativt håndhev én prosess per datamappe.
- Sikkerhet: høy for motoren, flere samtidige Windows-prosesser er ikke prøvd.

### L5-G-3: Et delvis skadet arkiv åpnes med tomt Python-program
- Alvor: viktig
- Hvor: Åpne .skcas, alle språk.
- Gjenskaping: Lagre oppgave 1 med print(42). Lag en testkopi av ZIP-arkivet uten python/1/main.py, med document.json urørt. Åpne kopien.
- Observert: Leseren godtar tom programtekst når JSON fortsatt angir et program. Ved neste lagring skrives en tom oppføring. Det finnes ingen indikasjon i resultatet på at arkivet var ufullstendig.
- Forventet: Varsle om at programmet mangler. Skriveren lager en oppføring også når programmet faktisk er tomt.
- Bevis: [kjørt] cargo test -p skolecas-doc --tests, format.rs:749–754, a_python_program_missing_from_the_archive_is_empty bekrefter dagens tilsiktede oppførsel med et slikt arkiv. [kode] crates/skolecas-doc/src/file.rs:61–65,149–161.
- Forslag: Skill manglende oppføring fra en oppføring på null byte. La læreren redde resten som kopi.
- Sikkerhet: høy

### L5-G-4: PDF-feil vises delvis på bokmål på engelsk og nynorsk
- Alvor: mindre
- Hvor: Besvarelse, PDF, en og nn.
- Gjenskaping: Velg engelsk. La WebView2 fullføre PrintToPdf med vellykket COM-kall og ok=false, eller la utskriften gå over 120 sekunder.
- Observert: Meldingsmalen gir «The PDF was not made (PrintToPdf feilet)» eller «The PDF was not made (utskriften ble ikke ferdig)».
- Forventet: Hele den appskrevne forklaringen følger valgt språk.
- Bevis: [kode] src-tauri/src/pdf.rs:83–97,158,278–284 og ui/src/i18n/errors/{en,nn}.json:761.
- Forslag: Bruk egne meldingsnøkler for kjente feil og behold fritekst for eksterne systemfeil.
- Sikkerhet: høy

**Dekket:** [kjørt] 38 dokumenttester, 80 API-tester i delivery, answers, surfaces, surface_per_call og tasks, fire panikktester, én avbruddstest og én CSV-test med CRLF besto. Dette omfatter eldre format, avkortet ZIP, skadet innhold, størrelsesgrenser, store dokumenter, skrivebeskyttelse, angre på ulike flater og PDF med testdobbel. To egne forsøk er beskrevet over. Språkene hadde samme 1317 UI-nøkler og 805 feilnøkler. [kode] Gjennomgått tempfil, sync_all og rename, angre/gjør om, CAS-budsjett og avbrudd, dialogfokus, tastatur og ARIA i besvarelsen. Kontrollert blant annet tasks.rs:464–508 der tom oppgaveliste får en økt før indeksering. guard.rs:42–79 fanger vanlige Rust-panikker. Lest Tauri-capabilities, CSP, filvelgere, nylige filer, SVG-escaping og Python-innlasting. Fant ingen automatisk kjøring av programkode fra en åpnet fil i disse løpene.

**Ikke dekket:** Full gjennomgang av alle indekser og panikksteder, alle matematiske løkkers avbruddspunkter, alle oversettelsers betydning, komplett sikkerhetsanalyse av Python og alle mulige filvarianter.

**Ikke verifisert:** Windows, OneDrive, Windows-fillåser, faktisk WebView2-utskrift, skjermleser, fysisk krasj under skriving og reell flerprosessoppstart. Stien med æøå og mellomrom ble prøvd på Mac. Ingen e2e eller utviklingsserver ble startet.

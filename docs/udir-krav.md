# Krav for at Udir, fylker og kommuner kan bruke Setika

Status: **brukerens valg 2026-12-19 (D350): kravene er absolutte.** Skal Udir vurdere Setika, må de
oppfylles; det som krever hosting på eierens domener, legges til rette for. Selve lista og hvordan hvert krav
bygges, er agentens forslag der ikke et D-nummer står. Hentet fra en kartlegging i SEB-repoet (seb-mac) og av
GeoGebras åpne repoer, se «Bakgrunn». Merker: **[kode]** er lest i koden, **[docs]** står i
dokumentasjon, **ikke sjekket** er ikke undersøkt.

Skjermbildene og sporfilene det vises til under `kjoring/`, er eierens lokale kjøringsfiler og ligger ikke lenger i
repoet (fra 2026-12-21). De finnes i git-historikken før commiten som tok dem ut.

## Tre nivåer
Hvert nivå bygger på det forrige. N1 krever ikke Udir.

| | Nivå | Hvem bestemmer |
|---|---|---|
| **N1** | Tillatt hjelpemiddel: kommunens liste (10. trinn, høyst 15 nettbaserte hjelpemidler) og fylkenes liste (Novari) | Kommune og fylke |
| **N2** | Inne i Udirs SEB: domenet står i Udirs SEB-oppsett og nettverksliste, slik geogebra.org gjør | Udir |
| **N3** | Inne i eksamenssystemet (EPS, som er TAO): Setika som QTI 3.0-oppgave (PCI) | Udir |

## Krav (KR) og status
Krav er det som kan bygges uten å vite mer først.

| | Krav | Nivå | Status 2026-12-19 |
|---|---|---|---|
| **KR1** | **Eksamensprofil.** En adresse som `?profil=…` låser det som gir tilgang utenfra: åpne og importere filer, `pip` og nettverk fra Python, og eventuelt Steg for steg. Python er **på** i matteprofilene (programmering er i læreplanene og har vært på eksamen). Profilen kan ikke endres i økten, og navnet vises for eksamensvakten. | N1 | **Oppfylt** (langkjøringen 2026-12-19, 75026f20, utrullet): profilene `matematikk` og `matematikk-uten-steg` i appen («Start eksamensmodus») og webappen (`/app/?profil=…`); stenger filer som leses, eventuelt Steg for steg; kan ikke byttes i økten; navnet i toppfeltet. Nettverk og `pip` sperres av CSP-en i begge. Uten profil er webappen uendret (`e2e/web-profil.test.mjs`) **[kjørt]**, [skjermbilder](../kjoring/skjermbilder/KR1/). Ikke prøvd i ekte SEB med profilen |
| **KR2** | **Kontrollkode i SEB.** Vis de første 8 tegnene av `window.SafeExamBrowser.security.configKey` (etter `updateKeys`) i toppfeltet, slik GeoGebra gjør. | N1 | **Tilrettelagt** (2026-12-19): kontrollkoden står i toppfeltet under SEB, også uten profil. SEB gir siden SHA-256 av adressen pluss Config Key, ikke Config Key selv **[kode]**; `seb/kontrollkode.sh` regner ut koden vakten skal se. Prøvd med etterliknet SEB **[kjørt]**, ikke i ekte SEB |
| **KR3** | **Ingen forespørsler til andre domener.** CSP `default-src 'self'` og en byggesjekk som feiler hvis koden peker ut av domenet. | N1 | **Oppfylt** (langkjøringen 2026-12-19, f6315f76): `ui/scripts/check-offsite.mjs` kjører sist i `build` og `build:web` og feiler på adresser utenfor domenet (også uquoted HTML og `srcset`); unntak med vert, fil og grunn. `e2e/web-domene.test.mjs` viser at webappen under `/v/V26/` ikke ber om noe utenfor domenet, også med numpy, matplotlib og scipy **[kjørt]**. CSP-en er uendret; `ipc.localhost` i webappens `connect-src` er ufarlig, men å fjerne det krever Caddyfile (krever ja) |
| **KR4** | **Låste versjoner med fast adresse** per eksamensperiode, `V26`, `H26` osv. (brukerens valg D353), som aldri endres. SEB-filer og kommunelister peker dit, ikke til `/app/`. | N1 | **Tilrettelagt, utsatt til etter public beta** (eierens valg D355, 2026-12-19): bare nyeste versjon hostes nå. Forberedt: webbygget kan serveres under `/v/V26/` (`serve-web.mjs --base`, `e2e/web-domene.test.mjs`) **[kjørt]**, og Math-RAG-grenen `setika-kr4-kr5` (cf50090) har `publish-setika.sh --lock` og CSP for `/v/*`, prøvd i en lokal Caddy-container **[kjørt]**. Grenen flettes ikke inn i Math-RAGs `main` før eieren sier det |
| **KR5** | **Hosting med reserve.** Et andre domene eller speil som kan stå på samme hviteliste, og en driftsside om hvordan Udir hoster en kopi selv. | N2 | **Tilrettelagt** (D355, 2026-12-19): en ny vert kan settes opp fra repoet og [drift.md](drift.md) uten noe fra Hostinger: bygg eller `pakke:web`, [`deploy/Caddyfile`](../deploy/Caddyfile) (hele oppsettet, CSP holdt lik appens av `ui/unit/deploy-caddy.test.mjs`) og `sjekk:web`. Prøvd med `caddy:2.11.9` lokalt over HTTP: headerne og alle 99 filer like **[kjørt]**; HTTPS og appen i nettleser mot fila ikke prøvd. Hva som må byttes ved flytting: «Flytte hostingen» i drift.md. Et andre domene eller speil er ikke satt opp |
| **KR6** | **Bygg alle kan gjenskape**, med publiserte sjekksummer, så en kopi kan bekreftes lik. | N2 | **Oppfylt på macOS** (2026-12-19): `rust-toolchain.toml` (1.100.1), node og wasm-bindgen i `mise.toml`, pnpm i `packageManager`; byggestier fjernes fra wasm-fila. `build:web` skriver `versjon.json` og `SHA256SUMS`; to rene bygg ga like sjekksummer for alle 99 filer **[kjørt]**. Ikke målt på tvers av OS |
| **KR7** | **Universell utforming:** WCAG 2.1 AA og en tilgjengelighetserklæring. | N1 | Tilrettelagt (PL 2026-12-19, sporet `uu`): bruddene B1–B14 er rettet eller ført, status per WCAG 2.1 A/AA-kriterium står i [universell-utforming.md](universell-utforming.md) **[kode]**; axe i lyst og mørkt tema, `a11y:voiceover` 13/13, `e2e:app` 52/52 og NVDA 2026.3.2 i Windows-VM-en mot webappen **[kjørt]**; skjermbilder i `kjoring/skjermbilder/KR7/`. Utkast til erklæring i [tilgjengelighetserklaering.md](tilgjengelighetserklaering.md), lenket fra «Om Setika». 3.1.2 (B13): formlene leses på appens språk med Speech Rule Engine fra 2026-12-20 **[kjørt]** (VoiceOver, NVDA i Windows-appen, Chromium, WKWebView, WebKitGTK, WebView2); NVDA i webappen prøves etter utrullingen. Kontaktpunktet er bygget 2026-12-21: skjemaet på `cas.lektorseland.no/tilbakemelding/` («Send tilbakemelding» i Arkiv, skjult under eksamen) og setika@lektorseland.no **[kjørt]**. Eieren må: utføre T5 med en ekte skjermleserbruker, fylle inn svarfristen, og publisere erklæringen (uustatus.no krever organisasjonsnummer og ID-porten). |
| **KR8** | **Språk:** bokmål, nynorsk og engelsk fullstendig, med en byggesjekk som feiler når en tekst mangler. Nordsamisk som fjerde språk, oversatt av et menneske med fagbegrepene fra den samiske læreplanen; feilmeldingene i `i18n/errors/` må med. Strategi: [#40](https://github.com/atseland/Setika/issues/40). | N1 | **Oppfylt for nn og en; samisk kan ikke oppfylles i repoet** (2026-12-19): `ui/scripts/check-i18n.mjs` i `build` feiler på bokmålsord i nn, nn lik nb utenfor den godkjente lista `ui/src/i18n/nn-lik-nb.json` (nøkkel og tekst), en lik nb utenfor bevisste unntak, og tomme oversettelser, også for feilmeldingene **[kode][kjørt]**. Nordsamisk krever en menneskelig oversetter med fagbegrepene ([#40](https://github.com/atseland/Setika/issues/40)); eieren må skaffe oversetteren |
| **KR9** | **Personvern på én side:** ingen informasjonskapsler, ingen bruksmåling, ingen lagring på serveren, ingen KI. | N1 | **Oppfylt i appen** (2026-12-19): personvern i «Om Setika» på nb, nn og en og [personvern.md](personvern.md) med bevis per påstand; e2e sjekker at webappen ikke setter informasjonskapsler **[kjørt]**, [skjermbilder](../kjoring/skjermbilder/KR9/). Landingssiden mangler lenke (eget repo, utrulling krever ja). Automatisk oppdatering (KR16) er beskrevet i personvern.md og «Om Setika»; bygget som sendes ut, har den ikke (PL 2026-12-20) |
| **KR10** | **Besvarelse som PDF inne i SEB**, uten utskriftsdialog, med kandidatnummer i filnavnet. Kandidatnummeret er en del av besvarelsen: eleven blir bedt om det ved eksamensstart, og i eksamensmodus kan besvarelsen ikke leveres uten (brukerens valg D352). | N1 | **Oppfylt** (2026-12-19): kandidatnummer kreves ved eksamensstart (motoren avviser tomt nummer, `exam.noCandidate`), står i banneret og først i PDF-navnet, og PDF uten nummer avvises **[kjørt]** (Rust-test, e2e, ekte app), [skjermbilder](../kjoring/skjermbilder/KR10/) |
| **KR11** | **Arbeidet overlever krasj i SEB.** | N1 | **Oppfylt i webappen, ikke prøvd i ekte SEB** (2026-12-19): SEB tømmer *ikke* IndexedDB eller localStorage ved krasj (macOS WKWebView, Windows SEB 3.10.3) **[kjørt]**; arbeidet gikk tapt fordi Setika skjulte kopien under SEB. Nå tilbys kopien i profilen når kandidatnummer og profil er like og den er under 12 timer gammel ([eksamensmodus.md](eksamensmodus.md)). Vanlig avslutning på Windows sletter profilen (`removeBrowserProfile`) |
| **KR12** | **Riktighet dokumentert:** en testpakke med Udirs tidligere eksamensoppgaver (MAT0015, 1P, 2P, 1T, R1, R2, S1, S2) og en offentlig resultatside. | N2 | **Oppfylt** (PL 2026-12-19, sporet `riktighet`): eksamensbenken (67 sett, 10. trinn, 1P, 1T, 2P, 2P-Y, R1, R2, S1, S2, 2023–2026, 2220 saker), NDLA-benken (5646) og gap-benken (765) er kjørt med `rad_runner`; 0 galt svar etter gjennomgang for hånd, og Astra har kontrollert gjennomgangen **[kjørt]**. Resultatsiden er [riktighet.md](riktighet.md) **[kode]**. Gjenstår: hull 1/0/1 og feilkoder som er riktig oppførsel eller utenfor kjøringen (S21). Forbehold: fasiten er løsningsforslag skrevet av mennesker (Udirs sensorveiledninger har ikke svar); for 10 sett finnes bare et maskinlaget løsningsforslag. Benkene kjøres på nytt på siste `main` i sluttserien. |
| **KR13** | **Rask oppstart:** motoren først, Python med numpy og matplotlib i bakgrunnen, scipy først når koden importerer den. | N1 | **Oppfylt** (2026-12-19): `PRELOAD = ["numpy", "matplotlib"]`; scipy lastes når koden importerer den. Bakgrunnslastingen er 16,9 MB i stedet for 32,8 MB **[kjørt]**. scipy trenger nett første gang den importeres. Ikke målt på billig PC (T8) |
| **KR14** | **Ferdige .seb-filer:** én med bare Setika, én med Setika og Dugga eller Inspera, med innstillingene i [webapp.md](webapp.md). | N1 | **Tilrettelagt** (2026-12-19): `seb/setika.seb` og `seb/setika-og-proveplattform.seb` ([seb/README.md](../seb/README.md)), uten passord (skolen setter det). `setika.seb` startet Setika i SEB 3.10.3 i Windows-VM-en **[kjørt]**. Plattformfila krever en Inspera- eller Dugga-prøve (T1) |
| **KR15** | **QTI 3.0-pakke (PCI) for TAO:** `getState` gir `.setika`-tilstanden, `getResponse` gir svaret (PDF eller PNG). | N3 | **Oppfylt i TAO CE med QTI 2.2** (PL 2026-12-20, sporet `tao`; PLs presisering: TAO CE tar ikke QTI 3.0, hva som mangler for 3.0 står i [tao.md](tao.md)): PCI-en (`qti/setika-pci/`) med `getInstance`, `getState` (`.setika`-tilstanden) og `getResponse` (PDF knyttet til dokumentet som ble eksportert) er importert som pakke i TAO; en elev løste oppgaven, lastet på nytt, fant arbeidet igjen og leverte, med og uten TAOs headere **[kjørt, Chromium]**; `e2e:web` web-tao 12/12 **[kjørt]**; skjermbilder i `kjoring/skjermbilder/KR15/`. Vilkår for plattformen: TAO må hente tilstanden jevnlig og tillate flere forsøk, og siden rundt må stå i `tao.json` (tom på cas.lektorseland.no, så `?tao=1` nekter der til eieren legger inn en adresse). Ikke prøvd: andre nettlesere i TAO, Udirs EPS. |
| **KR16** | **Utrulling på skolene:** stille installasjon uten administratorrettigheter, pakker skolenes styringsløsninger kan rulle ut (Intune o.l.), automatisk oppdatering som kan slås av, og appen i alle appbutikker. Avklares hvis Udir går for løsningen; vi legger til rette (brukerens valg D354). Udir: offline-programmer som en graftegner «må være lastet ned på hver PC i forkant av eksamen». | N1 | **Tilrettelagt** (PL 2026-12-20, sporet `utrulling`, D354): stille installasjon per bruker uten administratorrettigheter, installert, startet, `.setika` registrert og avinstallert med Intune-kommandoene som standardbruker i Windows-VM-en **[kjørt]**; NSIS, MSIX, `Setika.pkg`, AppImage, `.deb` og snap (fra kilden) bygget i CI på `21f85303` **[kjørt]**; App Store-sandkassen startet og regnet på macen **[kjørt]**; automatisk oppdatering som eleven, skolen (register/ADMX, mobileconfig, `/etc/setika/policy.json`) og eksamensmodus slår av, av i alle bygg uten nøkkel **[kode, tester]**. Oppskrift i [utrulling.md](utrulling.md). Ikke prøvd: oppdatering ende til ende, ekte skolepolicy, installasjon av MSIX, pkg og snap. Eieren må: lage nøkkel og adresse for oppdateringer, kodesignering, kontoer og innsending (App Store, Microsoft Store, Snap Store), opplasting til Intune og Jamf. |

## Tester (T)
Spørsmål bare en prøve kan svare på. Svaret avgjør hvordan et krav bygges.

| | Spørsmål | Avgjør |
|---|---|---|
| **T1** | Kan eleven laste opp en PDF fra Setika i en Dugga- eller Inspera-prøve i SEB? | KR14, heldagsprøver |
| **T2** | Virker isolering (COOP/COEP), Python og PDF i Udirs SEB-versjoner: Windows 3.10.2 og iPad? | KR10, KR13 |
| **T3** | Virker Setika på Chromebook i Udirs låste Google-oppsett? | Om 10. trinn er innenfor |
| **T4** | Hvor mange elever samtidig tåler serveren, og hvor mange en CDN? | KR5 |
| **T5** | VoiceOver og NVDA etter sjekklisten i [universell-utforming.md](universell-utforming.md), av et menneske. | KR7 |
| **T6** | Gir Setika riktig svar på Udirs eksamensoppgaver? | Innholdet i KR12 |
| **T7** | Får Setika isolering (SharedArrayBuffer) inne i TAOs iframe? Uten den virker ikke Python og avbryt. Risikoen som mest sannsynlig velter N3; prøves først, i TAO Community Edition. **Besvart 2026-12-19 [kjørt]:** ja når TAO sender COOP same-origin og COEP require-corp (ikke standard i TAO CE), Setika sender `Cross-Origin-Resource-Policy: cross-origin` (cas.lektorseland.no gjør det fra 2026-12-19) og rammen har `allow="cross-origin-isolated"`. Uten headerne virker CAS, `print` og Stopp, ikke avbryt og `input()`. Se [tao.md](tao.md). | Om KR15 er mulig |
| **T8** | Minne og fart på billig PC og iPad. | KR13 |

## Sjekket mot Udir og Novari (2026-12-19)
Lest på udir.no og novari.no 2026-12-19, ikke hos Udir direkte.
- **Grunnskolen:** «minimum ett faglig relevant nettbaserte hjelpemiddel per fag», og «en øvre grense på 15
  forskjellige nettbaserte hjelpemidler totalt». Ingen endring i hjelpemiddelordningen i matematikk
  ([Nasjonale føringer](https://www.udir.no/eksamen-og-prover/eksamen/nasjonale-foringer-nettbaserte-hjelpemidler/)).
- **Videregående:** fylkenes felles oversikt «kan ikke inneholde kommersielle aktører»; ingen kommunikasjon,
  KI, åpen tilgang til internett eller reklame; lenker til YouTube og lignende skal ikke virke; fylket tester
  ressursene ([Novari](https://novari.no/tjenester/hjelpemiddelordningen-til-skriftlig-eksamen/)).
- **Følger skolen ikke føringene,** kan Udir annullere eksamen. Det gjør KR4 og KR5 viktige.
- **SEB:** «Todelt eksamen skal ikke gjennomføres i sikker nettleser»
  ([Udir](https://www.udir.no/eksamen-og-prover/eksamen/slik-endrer-vi-eksamen/eksamensfag-med-sikker-nettleser/)).
  Matematikk er todelt, så KR2, KR10, KR11 og KR14 gjelder i dag lokale prøver i SEB og modellen Udir arbeider mot.
  Om MAT0015 går i SEB i 2027, er ikke sjekket i eksamensplanen.
- **Del 2 i vgs uten datamaskin fra våren 2027**
  ([Udir](https://www.udir.no/eksamen-og-prover/eksamen/slik-endrer-vi-eksamen/)). Endrer ikke målet (D350).
- **Ikke i føringene:** universell utforming, personvern, hosting og riktighet. KR7 følger av forskriften om
  universell utforming av IKT og offentlige anskaffelser (WCAG 2.1 AA), ikke lest på Lovdata.
- Udir bruker TAO (HK-dir); ingen kilde funnet om at Udir bruker PCI.

## Ikke krav til koden
- **Hvem står bak.** Setika er et privat prosjekt under Apache 2.0 (`github.com/atseland/Setika`, personlig konto, ikke et firma). Det taler for Novari-kriteriet om at aktørene ikke skal være kommersielle; vurderingen er fylkenes. GeoGebra er derimot bare gratis til ikke-kommersiell bruk og ikke fri programvare som helhet (`geogebra/legal`) **[docs]**.
- **Hvem som svarer** når noe feiler, og hvem som overtar hvis eieren ikke kan.
- **Innspill til Udirs hjelpemiddelmodell** (KD-oppdraget om eksamen med og uten hjelpemidler). Lista over tillatte ressurser for 2027 ventes fra Udir i desember eller januar (Bergen kommune).
- **Uavklart:** hvordan programmeringsoppgaver løses på videregående når del 2 skrives for hånd fra 2027.

## Bakgrunn: hvor langt GeoGebra er kommet (lest 2026-12-19)
- I SEB: ferdige .seb-filer (`geogebra/SEB`, sist endret januar 2024, merket «work in progress»), og
  appen viser «Safe Exam Browser (8 tegn av configKey)» (`GlobalHeader.java`) **[kode]**.
- Eksamensprofiler for Nederland, Bayern, Tyskland, Niedersachsen, Vlaanderen og IB, ingen for Norge
  (`ExamType.java`) **[kode]**.
- Svaret ut: eksamensarbeidet ligger i et midlertidig lager som tømmes når eksamen avsluttes
  (`ExamController.java`), og .seb-filene slår av utskrift og opp- og nedlasting **[kode]**.
  TAO-tillegget deres er fra 2017 og forlatt.
- Udirs hinder for GeoGebra på eksamen er trolig levering og kombinasjonen av del 1 og del 2 i
  eksamenssystemet, ikke at GeoGebra ikke virker i SEB. Det er en slutning, ingen kilde sier det rett ut.

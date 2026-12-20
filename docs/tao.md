# Setika i TAO (N3, T7, KR15)

Udirs eksamenssystem (EPS) bygger på TAO. Spørsmålet i T7 ([udir-krav.md](udir-krav.md)) er om Setika får
isolering (`crossOriginIsolated`, `SharedArrayBuffer`) inne i en TAO-oppgave. Uten isolering virker ikke
avbryt og `input()` i Python. Prøvd 2026-12-19 av sporet `tao` i langkjøringen.

## Svar på T7

**Nei i TAO slik den kommer. Ja når TAO sender to headere og Setika sender én.** I TAO Community Edition
virket isolering, CAS-rad, avbryt, Python med `input()` og Stopp i en PCI i elevens gjennomføring når de
fire vilkårene under var oppfylt **[kjørt]**. Uten headerne i TAO virker Setika også, men uten avbryt og
`input()` (se «I TAO»). Den versjonen er grunnlinjen for KR15, og isolering kommer i tillegg der EPS
sender headerne. Vilkårene:

1. **TAO sender `Cross-Origin-Opener-Policy: same-origin` og `Cross-Origin-Embedder-Policy: require-corp`**
   på sidene sine. TAO CE gjør det ikke som standard. Det kan settes i TAOs egen Caddyfile
   (`/etc/tao-ce/config/Caddyfile`, samme mappe som `tao.yaml`, som dokumentasjonen sier kan monteres inn).
   Det er en endring i TAOs oppsett, ikke en innstilling TAO dokumenterer. `credentialless` i stedet for
   `require-corp` virker i Chromium, men ikke i WebKit (Safari, SEB på macOS og iPad) **[kjørt]**.
2. **Setika sender `Cross-Origin-Resource-Policy: cross-origin`.** Uten den blokkerer nettleseren hele
   Setika-rammen så snart TAO har COEP (`chrome-error`, ingenting vises) **[kjørt]**. cas.lektorseland.no
   sender den fra 2026-12-19 (Math-RAG `c40d62d`, eierens ja), og `deploy/Caddyfile` for egen hosting har den.
3. **Rammen har `allow="cross-origin-isolated"`.** Uten den er rammen ikke isolert, selv om TAO og Setika
   har headerne **[kjørt]**. PCI-en setter attributtet selv, og TAO lar det stå **[kjørt]**.
4. **Hver ramme mellom TAO-siden og Setika har COEP og gir `allow` videre.** I gjennomføringen
   (`/deliver-fe`) ligger PCI-en rett i toppsiden, så det er bare én ramme. I forhåndsvisningen i
   backoffice er det en `about:blank`-ramme imellom, uten `sandbox`. Den arver TAOs headere, og isoleringen
   virket der også **[kjørt]**. HTTPS (sikker kontekst) trengs uansett.

Udir og HK-dir måtte gjøre vilkår 1 i EPS. Om EPS sender headerne, eller kan, er ukjent: EPS-versjonen
er ikke kjent, og Udir er ikke spurt. COEP på hele TAO stopper også bilder, video og skript fra andre
domener i oppgavene, med mindre de sender CORP. Det må Udir vurdere. For KR15 må EPS i tillegg hente og
lagre PCI-ens tilstand mens eleven arbeider, ellers mister en omlasting arbeidet (se «Setika i en
QTI-oppgave»).

## Målt

### Uten TAO: regler i nettleseren

`qti/proving/ramme.mjs` viser Setika i en ramme på et annet nettsted (`127.0.0.1` rundt `localhost`) og
varierer headerne. Setika kommer fra den utrullede webappen gjennom en proxy som kan legge til CORP.
Målt med `matrise.mjs` (Playwright, Chromium og WebKit fra `ui/node_modules`) **[kjørt]**:

| Siden rundt | Setika | `allow` | Chromium | WebKit |
|---|---|---|---|---|
| COOP + COEP `require-corp` | CORP | ja | isolert | isolert |
| COOP + COEP `require-corp` | uten CORP | ja | rammen blokkert | rammen blokkert |
| COOP + COEP `require-corp` | CORP | nei | ikke isolert | ikke isolert |
| bare COEP | CORP | ja | ikke isolert | ikke isolert |
| bare COOP | CORP | ja | ikke isolert | ikke isolert |
| COOP + COEP `credentialless` | CORP | ja | isolert | ikke isolert |
| COOP + COEP `credentialless` | uten CORP | ja | rammen blokkert | ikke isolert (rammen lastes) |
| to rammer, mellomrammen uten headere | CORP | ja | mellomrammen blokkert | mellomrammen blokkert |
| to rammer, mellomrammen med headere og `allow` | CORP | ja | isolert | isolert |

`funksjon.mjs` (via `maal.mjs`) målte det eleven bruker, i rammen **[kjørt]**:

| | Isolert (Chromium og WebKit) | Ikke isolert (Chromium) |
|---|---|---|
| CAS-rad (`Løs(x^2-5x+6=0)`) | riktig svar | riktig svar |
| Avbryt en lang utregning (som Avbryt-knappen) | avbrutt etter 0,3 s | ikke avbrutt; tidsgrensen slo inn etter 4 s |
| Python `print` | virker | virker |
| Python `input()` | virker | Setika sier «Programmet kan ikke spørre om svar her» |
| Python Stopp i en evig løkke, så ny kjøring | stoppet på 30–200 ms | stoppet på 4 s |
| `localStorage` og IndexedDB i rammen | virker | virker |

WebKit uten isolering ga ulikt utfall i to kjøringer for `input()` og Stopp. Det er ikke stabilt målt.
Uten isolering virker altså CAS og Python uten `input()`, men en lang utregning kan ikke avbrytes. Det `webapp.md` sier om avbryt uten global `SharedArrayBuffer`, gjelder en isolert side der
bare den globale er borte, ikke en side uten isolering.

### I TAO

TAO Community Edition 2026.05 (portalen viser `2026.05-v1.1.2`, backoffice `2026.07`; image
`quay.io/tao-ce/tao-ce@sha256:9093b534…`) i containere, med Setika som IMS PCI (`qti/setika-pci/`) i en
oppgave, i en test, publisert og startet som elev (`demo01`–`demo05`). Målt med `elev.mjs` og
`forhandsvisning.mjs` i Chromium, med TAOs service worker registrert **[kjørt]**:

| TAO | Setika | Isolert | CAS-rad | Avbryt | `print` | `input()` | Stopp |
|---|---|---|---|---|---|---|---|
| som den kommer | med CORP | nei | virker | nei (4 s) | virker | nei, Setikas melding | 190 ms |
| med COOP og COEP | med CORP | ja | virker | 0,3 s | virker | virker | 35 ms |
| med COOP og COEP | uten CORP (som cas.lektorseland.no før 2026-12-19) | rammen blokkert | – | – | – | – | – |
| forhåndsvisning, med COOP og COEP | med CORP | ja | virker | 0,3 s | virker | virker | 40 ms |

Med COEP på hele TAO virket innlogging, innholdsbanken, testforfatting, forhåndsvisning, publisering,
økter, gjennomføring og TAOs service worker. PCI-opplastingen og forfatteringen av oppgaven ble gjort før
headerne kom på, og er ikke prøvd med COEP. Ikke prøvd med COEP heller: proctoring, retting, rapporter,
LTI og oppgaver med ressurser fra andre domener. Meldingen «Your browser does not meet the technical
requirements to run TAO» står i backoffice, men skjult (`hidden`), med og uten COEP.

Loggene ligger i `<git-common-dir>/testkjor/tao-t7/` (`matrise.log`, `funksjon.log`, `tao-med-headere.log`,
`tao-uten-headere.log`, `tao-uten-corp.log`). Skjermbilder: [kjoring/skjermbilder/T7/](../kjoring/skjermbilder/T7/).

## Oppsettet

TAO CE kjørte i OrbStack på macen, ikke på hermes som briefen sa. TAO krever minst 8 GB RAM og 4 kjerner
(tao-ce-dokumentasjonen), og stacken brukte 4,4 GB. Hermes har 7,6 GB totalt, og med Windows-VM-en
(4 GB) var 2,2 GB ledig og swap full. TAO lytter bare på `127.0.0.1:443`.

```sh
sh qti/tao/tao.sh start        # TAO med COOP og COEP (Caddyfile fra imaget pluss én header-blokk)
sh qti/tao/tao.sh start-uten   # TAO slik den kommer
sh qti/tao/tao.sh stopp        # stopper, beholder data
sh qti/tao/tao.sh fjern        # fjerner containere og volumer (all TAO-data)
node qti/proving/ramme.mjs     # siden rundt (8700) og Setika-proxyen med CORP (8701) og uten (8702)
```

Første start henter compose-fila fra releasen `2026.05-v1.1.1-public` og imagene, og TAO svarer etter
et par minutter. Nettleseren når TAO på `https://community.tao.internal` med
`--host-resolver-rules=MAP community.tao.internal 127.0.0.1` og `--ignore-certificate-errors`
(`qti/proving/tao.mjs`). Uten det siste nekter Chromium TAOs service worker. Skriptene i `qti/proving/`
bruker `playwright-core` og nettleserne fra `ui/node_modules` (`pnpm -C ui install`). Standardbrukerne er `admin` og `demo01`–`demo05`, med passordet `password`
fra TAO CE. Oppsettet er bare til prøving.

Oppgaven ble laget for hånd i TAO, med skript i nettleseren:

1. **PCI-en:** pakk `qti/setika-pci/` som zip (`cd qti/setika-pci && zip -r ../setika-pci.zip .`) og last
   den opp under Settings → Portable Custom Interactions → Add Interaction.
2. **Oppgaven:** Items → New item → Authoring, dra «Setika» fra Custom Interactions inn i oppgaven og
   lagre. Adressen i PCI-en er `http://localhost:8701/app/` (proxyen med CORP).
3. **Testen:** Tests → New test → Authoring, legg oppgaven i seksjonen, lagre og Publish til
   «Assembled Delivery».
4. **Økten:** portalen → Sessions → Create session med gruppen Demo og leveransen. Hver måling startet
   økten med en elev som ikke hadde startet den før («T7 Setika» og «T7 Setika 2»).

## Setika i en QTI-oppgave (KR15)

**Slik virker det.** Oppgaven er en QTI 2.2-pakke med en IMS PCI (`qti/`). PCI-en viser Setika i en ramme
med `?tao=1` og `allow="cross-origin-isolated"`. Med `?tao=1` eier PCI-en tilstanden, ikke nettleseren
(`ui/src/web/tao.ts`): Setika sier «klar», får tilstanden fra forrige gang, sender ny tilstand etter hver
endring, og «Eksporter PDF» sender PDF-en (bildeveien, som i SEB) til PCI-en i stedet for å laste den ned.
Endres dokumentet etter leveringen, sier Setika «utdatert», PCI-en glemmer PDF-en, og eleven får beskjed
om å eksportere på nytt. Da finnes aldri en gammel PDF som ser ut som besvarelsen. Meldingene står i
`qti/setika-pci/setika/runtime/setika.js`. PCI-en leser bare meldinger fra rammen med Setikas opprinnelse.
Uten `?tao=1` er webappen uendret. Vernet, alt prøvd i `ui/e2e/web-tao.test.mjs` **[kjørt]**:

- **Bare godkjente plattformer.** Setika godtar «start» bare fra en opprinnelse i `tao.json` ved siden av
  appen, som verten bestemmer ([drift.md](drift.md), «Prøveplattformer»). Uten fila eller med tom liste
  (som i bygget) nekter `?tao=1` å starte og viser en melding; ingenting sendes, heller ikke «klar». En
  side som ikke står i lista, får bare «klar», uten innhold. Prøve-TAO-en får sin `tao.json` fra proxyen
  (`qti/proving/ramme.mjs`, `TAO_OPPRINNELSER`, standard `https://community.tao.internal`).
- **Sent svar.** Svarer ikke PCI-en innen 10 sekunder, starter Setika tomt, avslutter håndtrykket og sender
  aldri noe. Et svar som kommer etterpå, låser ingenting, så den tomme motoren kan ikke skrive over
  tilstanden prøven har.
- **PDF-en hører til ett dokument.** Tilstanden har `levert`, SHA-256 av dokumentet PDF-en ble laget fra.
  Motoren sender kopien før svaret på eksporten, så `levert` er dokumentet som ble eksportert, også rett
  etter en endring. Etter eksporten sendes tilstanden på nytt med `levert`, så koblingen overlever en
  omlasting: en endring etterpå gir «utdatert», også etter omlasting. Lot kopien seg ikke ta ved
  eksporten (for eksempel ved filgrensen), leveres ingenting, og eleven får beskjed.
- **Advarsel ved lukking.** Hver tilstand har et nummer, også den som følger besvarelsen, og PCI-en svarer
  «lagret» når plattformen har hentet den med `getState()`. Nummereringen begynner på nytt ved hvert «klar».
  Til da, og når kontakten mangler, spør nettleseren før siden lukkes eller lastes på nytt. Det motoren
  startet med, regnes som lagret. Med TAO-oppsettet under hentes tilstanden hvert tredje sekund.

- `getInstance(dom, config, state)`: rammen, og tilstanden fra `state` gis til Setika ved «klar».
- `getState()`: `{tilstand, svar}`. `tilstand` er JSON med dokumentet (`.setika`, base64), innstillingene,
  verktøyene og `levert`. Kallet er også kvitteringen «lagret» til Setika.
- `getResponse()`: `{base: {file: {data, mime: "application/pdf", name}}}`, eller `{base: null}` før
  levering og etter en endring. PNG trengs ikke: PDF-en lages alltid som bilder av sidene.

**Bygge og prøve:**

```sh
PROVE=Setika-1 SETIKA_URL=https://cas.lektorseland.no/app/ sh qti/bygg.sh   # setika-qti.zip og setika-pci.zip
node qti/proving/registrer.mjs     # PCI-en i TAOs register (qti/setika-pci.zip)
node qti/proving/importer.mjs qti/setika-qti.zip --prove && PROVE=Setika-1 node qti/proving/publiser.mjs
PROVE=Setika-1 node qti/proving/okt.mjs "Økt 1"    # økt for gruppen Demo
OKT="Økt 1" ELEV=demo01 node qti/proving/kr15.mjs   # løs, lever, last på nytt, lever inn (MODUS: lever,
                                                     # uten-eksport, endret)
```

**Funn [kjørt]:**

- **QTI 3.0 går ikke i TAO CE 2026.05.** Importen avviser enhver QTI 3.0-oppgave: TAOs eget skjema
  (`taoQtiItem/model/qti/data/qtiv3p0/`) lar seg ikke kompilere (MathML3- og SSML-importene peker feil;
  `xmllint` gir 441 feil i skjemaet uten noen oppgave). Pakken er derfor QTI 2.2 med IMS PCI. For QTI 3.0
  trengs en TAO med rettet skjema; oppgaven må da skrives om til `qti-portable-custom-interaction`.
- **Import uten forfatterdel virker.** Pakken importeres uten at PCI-en er registrert, og TAO registrerer
  en PCI med bare kjøredel (`runtimeOnly`). Forfatterdelen (`widget.js`, `states.js`) er fjernet (GPL),
  og med den feilen `unknown target state : sleep`.
- **Resultat 2026-12-20.** Demo-elever løste oppgaven i TAOs gjennomføring (Chromium) med `kr15.mjs`, med og
  uten TAOs headere. I alle forsøkene var raden tilbake etter omlasting: før eksport, etter eksport, og
  etter eksport fulgt av en endring. Ved innlevering («Finish the test») godtok TAO svaret (200, prøven
  lukket): med PDF-en når den var levert, og uten fil når dokumentet var endret etterpå. Med headerne var
  rammen isolert (`crossOriginIsolated` sant), uten dem ikke. Skjermbilder i `kjoring/skjermbilder/KR15/`.
- **Navnerommet til PCI-en må stå på elementet.** Med `xmlns:pci` på roten og `pci:`-prefiks kompilerte
  TAO oppgaven med tom PCI-liste (`portableElements.json` = `{"pci":[]}`), og runneren stoppet med
  `Cannot read properties of null (reading 'runtime')`. Backoffice skriver PCI-noden om uten prefiks ved
  import, men deliver-delen leter etter modulene med prefikset fra roten. Med standard-`xmlns` på
  `portableCustomInteraction` og XHTML som standard-`xmlns` på `markup` kommer PCI-en med. PCI-en må
  fortsatt være i TAOs register (`registrer.mjs`).
- **Plattformen må hente og lagre tilstanden mens eleven arbeider (vilkår for KR15, ikke for isolering).**
  IMS PCI har ingen måte å si fra om endringer på; plattformen kaller `getState()` når den selv vil. TAO CE
  gjør det med standardoppsettet bare når eleven går videre, så en omlasting midt i oppgaven mistet
  arbeidet (0 rader). To innstillinger trengs i TAO, begge prøvd:
  - `localItemState.triggerUpdate.interval` (3000 ms) i oppsettet for gjennomføringen: TAO henter
    tilstanden jevnlig. `qti/tao/tao.sh` setter det i prøve-TAO-en, ved å endre malen oppsettet lages fra.
  - Ubegrenset antall forsøk (`itemSessionControl maxAttempts="0"`, i `qti/pakke/setika-prove.xml`): TAO
    lagrer tilstanden på tjeneren (`saveState`) bare da. Med ett forsøk legger TAO bare nettleserens kopi
    tilbake, og bare når oppgaven er besvart, så arbeidet før første eksport gikk tapt.
  Ikke prøvd: at arbeidet overlever en annen nettleser eller maskin.
- **Filnavnet i svaret kan ikke ha mellomrom.** TAO (qtism) lagrer et fil-svar som `id : navn` og leser
  det med `sscanf("%s : %s")`. «Uten navn.pdf» ble «Uten», og neste steg i prøven feilet («Unexpected
  error»). PCI-en bytter mellomrom med bindestrek.
- **Størrelse.** PDF-en (base64, omtrent 150 kB for én side) ligger både i `getState()` og `getResponse()`,
  og TAO henter begge hvert tredje sekund og sender dem til tjeneren med 5 til 20 sekunders mellomrom. En
  besvarelse med mange sider er ikke målt.
- **Lagring i rammen.** `localStorage` og IndexedDB virker i en ramme fra et annet nettsted, men brukes
  ikke med `?tao=1`.
- **Andre nettlesere i TAO.** TAO er bare prøvd i Chromium (Playwrights WebKit når ikke
  `community.tao.internal` uten `/etc/hosts`, og Firefox er ikke installert).
- **«Unable to post message»** i konsollen kommer ikke fra `tao.ts`; den sto der også i T7 uten
  `?tao=1`. Årsaken er ikke funnet. I gjennomføringen kommer i tillegg noen «target origin does not match»
  når PCI-en svarer på «klar». Antakelsen er at TAO flytter rammen mens den lastes, så svaret går til en
  tom ramme; den er ikke sjekket. Tilstanden kom fram i alle forsøkene.

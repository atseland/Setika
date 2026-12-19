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
2. **Setika sender `Cross-Origin-Resource-Policy: cross-origin`.** Den utrullede webappen gjør det ikke i dag.
   Da blokkerer nettleseren hele Setika-rammen så snart TAO har COEP (`chrome-error`, ingenting vises)
   **[kjørt]**. Endringen er én linje i Caddyfile i Math-RAG og krever eierens ja.
3. **Rammen har `allow="cross-origin-isolated"`.** Uten den er rammen ikke isolert, selv om TAO og Setika
   har headerne **[kjørt]**. PCI-en setter attributtet selv, og TAO lar det stå **[kjørt]**.
4. **Hver ramme mellom TAO-siden og Setika har COEP og gir `allow` videre.** I gjennomføringen
   (`/deliver-fe`) ligger PCI-en rett i toppsiden, så det er bare én ramme. I forhåndsvisningen i
   backoffice er det en `about:blank`-ramme imellom, uten `sandbox`. Den arver TAOs headere, og isoleringen
   virket der også **[kjørt]**. HTTPS (sikker kontekst) trengs uansett.

Udir og HK-dir måtte gjøre vilkår 1 i EPS. Om EPS sender headerne, eller kan, er ukjent: EPS-versjonen
er ikke kjent, og Udir er ikke spurt. COEP på hele TAO stopper også bilder, video og skript fra andre
domener i oppgavene, med mindre de sender CORP. Det må Udir vurdere.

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
| med COOP og COEP | uten CORP (som i dag) | rammen blokkert | – | – | – | – | – |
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

## Funn til KR15

- **QTI-versjon.** Importen i denne TAO tar «QTI/APIP Content Package» og «QTI/APIP XML Item Document»,
  altså QTI 2.x. PCI-registeret tar IMS PCI (`imsPciCreator.json`, AMD-moduler). Om TAO CE tar imot en
  QTI 3.0-pakke, er ikke prøvd **[kjørt]**.
- **Forfatterdelen av PCI-en** gir feilen `unknown target state : sleep` i forfatterverktøyet. Oppgaven
  ble lagret og kjører likevel **[kjørt]**. Skal rettes i KR15.
- **Lisens.** Forfatterdelen (`widget.js`, `states.js`) laster og utvider TAOs moduler (TAO er GPL, TAO CE
  AGPL) og følger mønsteret i TAOs likert-eksempel, uten å kopiere kode. Om det er greit i et repo under
  Apache 2.0, bør eieren avgjøre før KR15. Kjøredelen bruker bare IMS PCI-grensesnittet.
- **Andre nettlesere i TAO.** TAO er bare prøvd i Chromium. WebKit og Firefox i TAO er ikke prøvd:
  Playwrights WebKit kan ikke peke `community.tao.internal` mot `127.0.0.1` uten endring i
  `/etc/hosts`, og Firefox er ikke installert i `ui/node_modules`. Reglene i WebKit er målt uten TAO (over).
- **WebKit** skrev «Unable to post message to http://localhost:8701. Recipient has origin
  http://127.0.0.1:8700» i konsollen da Setika lå i rammen. Funksjonene virket. Årsaken er ikke funnet;
  `postMessage` til forelderen finnes ikke i `ui/src` **[kode]**.
- **Lagring i rammen.** `localStorage` og IndexedDB virker i en ramme fra et annet nettsted **[kjørt]**.
  Chromium skiller lagringen etter nettstedet rundt (partisjonering), så Setikas kopi i TAO er en annen
  enn på cas.lektorseland.no. Ikke målt for seg.

## Plan for KR15

1. **Setika:** en egen inngang for TAO, for eksempel `/app/?tao=1` (eller en egen side), som snakker med
   PCI-en over `postMessage` med fast opphav. Uten parameteren er webappen uendret.
2. **PCI-en (`qti/setika-pci/`):** `getState` ber rammen om `.setika`-tilstanden og gir den videre;
   `getInstance(dom, config, state)` gir tilstanden tilbake til rammen, så arbeidet følger eleven mellom
   oppgaver og ved ny innlogging. `getResponse` gir svaret som fil (PDF fra «Eksporter PDF», ellers PNG),
   i base64 i `base.file`. Adressen til Setika er en egenskap i PCI-en.
3. **Pakken:** en QTI-pakke med oppgaven og PCI-en, prøvd med import i TAO CE. QTI 3.0 hvis TAO tar den,
   ellers QTI 2.2 med IMS PCI og et avvik i rapporten.
4. **Krever eierens ja:** CORP-headeren på cas.lektorseland.no (vilkår 2). Uten den virker PCI-en bare i
   en TAO uten COEP, og da uten avbryt og `input()`.

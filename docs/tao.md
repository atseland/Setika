# Setika i TAO (N3, T7, KR15)

Udirs eksamenssystem (EPS) bygger på TAO. Spørsmålet i T7 ([udir-krav.md](udir-krav.md)) er om Setika får
isolering (`crossOriginIsolated`, `SharedArrayBuffer`) inne i en TAO-oppgave. Uten isolering virker ikke
avbryt og `input()` i Python. Prøvd 2026-12-19 av sporet `tao` i langkjøringen.

## Svar på T7

**Ja, under fire vilkår.** I TAO Community Edition virket isolering, CAS-rad, avbryt, Python med `input()`
og Stopp inne i en PCI i elevens gjennomføring **[kjørt]**. Vilkårene:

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
| bare COEP | CORP | ja | ikke isolert | ikke målt |
| bare COOP | CORP | ja | ikke isolert | ikke isolert |
| COOP + COEP `credentialless` | CORP | ja | isolert | ikke isolert |
| COOP + COEP `credentialless` | uten CORP | ja | rammen blokkert | ikke målt |
| to rammer, mellomrammen uten headere | CORP | ja | mellomrammen blokkert | ikke målt |
| to rammer, mellomrammen med headere og `allow` | CORP | ja | isolert | isolert |

`funksjon.mjs` målte det eleven bruker, i rammen **[kjørt]**:

| | Isolert (Chromium og WebKit) | Ikke isolert (Chromium) |
|---|---|---|
| CAS-rad (`Løs(x^2-5x+6=0)`) | riktig svar | riktig svar |
| Avbryt en lang utregning (som Avbryt-knappen) | avbrutt etter 0,3 s | ikke avbrutt; tidsgrensen slo inn etter 4 s |
| Python `print` | virker | virker |
| Python `input()` | virker | Setika sier «Programmet kan ikke spørre om svar her» |
| Python Stopp i en evig løkke | stoppet på 40 ms | ikke målt |
| `localStorage` og IndexedDB i rammen | virker | virker |

Uten isolering virker altså Setika med CAS og Python uten `input()`, men en lang utregning kan ikke
avbrytes. Det `webapp.md` sier om avbryt uten global `SharedArrayBuffer`, gjelder en isolert side der
bare den globale er borte, ikke en side uten isolering.

### I TAO

TAO Community Edition 2026.05 (portalen viser `2026.05-v1.1.2`, backoffice `2026.07`; image
`quay.io/tao-ce/tao-ce@sha256:9093b534…`) i containere, med Setika som IMS PCI (`qti/setika-pci/`) i en
oppgave, i en test, publisert og startet som elev (`demo01`–`demo05`). Målt med `elev.mjs` og
`forhandsvisning.mjs` i Chromium **[kjørt]**:

| TAO | Setika | Isolert | CAS-rad | Avbryt | Python `input()` | Stopp |
|---|---|---|---|---|---|---|
| som den kommer | med CORP | nei | virker | nei (4 s) | nei, tydelig melding | ikke målt |
| med COOP og COEP | med CORP | ja | virker | 0,3 s | virker | 40 ms |
| med COOP og COEP | uten CORP (som i dag) | rammen blokkert | – | – | – | – |
| forhåndsvisning, med COOP og COEP | med CORP | ja | virker | 0,3 s | virker | 40 ms |

Med COEP på hele TAO virket det som ble brukt: innlogging, innholdsbanken, forfatterverktøyet,
forhåndsvisning, publisering, økter og gjennomføring. Ikke prøvd med COEP: proctoring, retting, rapporter,
LTI og oppgaver med ressurser fra andre domener. Skjermbilder: [kjoring/skjermbilder/T7/](../kjoring/skjermbilder/T7/).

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
`--host-resolver-rules=MAP community.tao.internal 127.0.0.1` og godtar det selvsignerte sertifikatet
(`qti/proving/tao.mjs`). Standardbrukerne er `admin` og `demo01`–`demo05`, med passordet `password`
fra TAO CE. Oppsettet er bare til prøving.

Oppgaven ble laget for hånd i TAO, med skript i nettleseren:

1. **PCI-en:** pakk `qti/setika-pci/` som zip (`cd qti/setika-pci && zip -r ../setika-pci.zip .`) og last
   den opp under Settings → Portable Custom Interactions → Add Interaction.
2. **Oppgaven:** Items → New item → Authoring, dra «Setika» fra Custom Interactions inn i oppgaven og
   lagre. Adressen i PCI-en er `http://localhost:8701/app/` (proxyen med CORP).
3. **Testen:** Tests → New test → Authoring, legg oppgaven i seksjonen, lagre og Publish til
   «Assembled Delivery».
4. **Økten:** portalen → Sessions → Create session med gruppen Demo og leveransen.

## Funn til KR15

- **QTI-versjon.** Importen i denne TAO tar «QTI/APIP Content Package» og «QTI/APIP XML Item Document»,
  altså QTI 2.x. PCI-registeret tar IMS PCI (`imsPciCreator.json`, AMD-moduler). Om TAO CE tar imot en
  QTI 3.0-pakke, er ikke prøvd **[kjørt]**.
- **Forfatterdelen av PCI-en** gir feilen `unknown target state : sleep` i forfatterverktøyet. Oppgaven
  ble lagret og kjører likevel **[kjørt]**. Skal rettes i KR15.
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

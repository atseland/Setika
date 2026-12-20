# Tilgjengelighetserklæring for Setika (utkast)

Utkast skrevet av sporet `uu` 2026-12-19 (KR7). Agentens forslag, ikke godkjent av eieren. Tallene og
bruddene kommer fra bruddlista i [universell-utforming.md](universell-utforming.md).

## Hvem erklæringen er for

- **Plikten ligger hos skolen, kommunen eller fylket**, ikke hos leverandøren. En offentlig virksomhet
  som tar Setika i bruk mot elevene, skal ha Setika med i sin egen erklæring på uustatus.no.
  Private virksomheter skal som hovedregel ikke ha erklæring. Kilder: [uutilsynet.no, ofte stilte
  spørsmål](https://www.uutilsynet.no/tilgjengelighetserklaering/ofte-stilte-sporsmal-om-tilgjengelighetserklaeringen/894),
  [forskrift om universell utforming av IKT § 4e](https://lovdata.no/forskrift/2013-06-21-732/§4e).
- **Setika som leverandør** kan legge inn en *leverandørvurdering* i Tilsynets leverandørportal.
  Skolene bruker den som grunnlag for sin erklæring. Den publiseres ikke selv. Innlogging krever et
  norsk organisasjonsnummer, ID-porten og en PIN fra Tilsynet (post@uutilsynet.no). Kilde:
  [Slik bruker du leverandørportalen](https://www.uutilsynet.no/tilgjengelighetserklaering/slik-bruker-du-leverandorportalen/2880).
  **Dette krever eierens organisasjonsnummer og innlogging; agentene har ikke gjort det.**
- Webappen er en nettløsning og omfattes av forskriften. Om desktopappen (Mac, Windows, Linux)
  omfattes, er ikke avklart: § 2 nevner nettløsninger og mobilapplikasjoner. Erklæringen under gjelder
  begge, fordi appen og webappen har samme grensesnitt.

## Erklæringen (teksten skolen eller leverandørvurderingen kan bygge på)

**Løsning:** Setika, CAS- og matteprogram. Webappen på https://cas.lektorseland.no/app/ og
desktopappen for macOS, Windows og Linux, versjon fra `main` 2026-12-19.

**Krav:** WCAG 2.1 nivå A og AA.

**Samsvarsstatus (forslag):** delvis i samsvar. Ingen kjente brudd er funnet med automatisk testing,
men ikke alt er prøvd av et menneske med skjermleser, og noen punkter er åpne (under).

**Metode:** egenvurdering av leverandøren, 2026-12-19:
- axe-core (regelsettene for WCAG 2.0 og 2.1, A og AA) på visningene og de vanlige dialogene i lyst og
  mørkt tema, i appen og webappen, og på eksamensprofilen i webappen (kandidatnummer, toppfeltet,
  gjenoppretting og bekreftelsen av forkasting) i begge temaer. Ikke alle tilstander i alle dialoger
  er prøvd.
- Tekstavstand (WCAG 1.4.12, verdiene i kriteriet) i alle seks visninger: ingen tekst kuttes.
- Automatiske tester av tastatur, fokus, kontrast på fargene i lerretene, trykkflater, forstørret
  visning (640 og 320 piksler bredde), mønstre for fargeblinde og redusert bevegelse.
- VoiceOver på macOS mot den ekte appen (13 automatiske flyter), og NVDA 2026.3 i Edge på Windows mot
  webappen (startsiden, hopplenken, en utregning, eksamensprofilen).
- Ikke gjort: en full manuell gjennomgang med skjermleser av et menneske, og JAWS.

**Innhold som ikke er universelt utformet:**

| Krav | Hva | Alternativ |
|---|---|---|
| 1.4.3 og 1.4.11 Kontrast | Farger eleven velger selv på objekter og bakgrunn kontrolleres ikke. Standardfargene har minst 4,5 : 1. | Bruk standardfargene, eller «Mer kontrast» i systemet. |
| 1.4.10 Reflow | Regnearket, grafikkfeltet og 3D er todimensjonalt innhold og må rulles i begge retninger på smale skjermer (unntatt i kriteriet). | Objektlisten og CAS gir det samme som tekst. |
| 3.1.2 Språk på deler | Formler i matematikkfeltet leses på appens språk (bokmål, nynorsk eller engelsk). Det er prøvd med VoiceOver, men ikke med NVDA på Windows. Navn på egne funksjoner med flere bokstaver kan bli lest bokstav for bokstav. | Svaret på raden leses på norsk etter Enter. |
| 1.1.1 Ikke-tekstlig innhold | Bildet i utskriftsvisningen har bare en kort tekst; objektene står som tekst under. Opplest matematikk dekker vanlige uttrykk; sjeldne kommandoer leses som «navn av argumenter». | CAS-raden og objektlisten har teksten. |

**Tilbakemelding:** [kontaktpunkt fylles inn av eieren: e-post eller skjema]. Vi svarer innen
[frist, fylles inn av eieren].

**Klage:** Er du ikke fornøyd med svaret, kan du melde fra til Tilsynet for universell utforming av ikt
(uutilsynet.no).

**Oppdatert:** 2026-12-19 (utkast). Erklæringen skal oppdateres minst én gang i året.

## Hva eieren må gjøre

1. Bestemme kontaktpunkt og svarfrist for tilbakemeldinger, og lenke erklæringen fra landingssiden.
   «Om Setika» lenker alt til denne fila i det offentlige repoet (en linje i `NOTICE`, som vises rett
   under personvernet; skallet åpner bare adresser derfra). Lenken virker når `main` er pushet. Flyttes
   erklæringen (for eksempel til uustatus.no), byttes adressen i `NOTICE`.
2. Be Tilsynet om tilgang til leverandørportalen (organisasjonsnummer, ID-porten) og legge inn
   leverandørvurderingen.
3. La et menneske gå gjennom sjekklista i [universell-utforming.md](universell-utforming.md) med
   VoiceOver og NVDA (T5) før status endres til «i samsvar».

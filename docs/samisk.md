# Nordsamisk i Setika: strategi for oversetting

Status: **forslag, ikke vedtatt.** Brukeren ba 2026-12-19 om en strategi basert på et svar fra
ChatGPT. Strategien under er det svaret, kortet ned og sjekket. Påstandene om kilder og verktøy er
merket **[sjekket]** (funnet i kilden 2026-12-19) eller **[ikke sjekket]**. Agentens tillegg er
merket. Hører til KR8 i [udir-krav.md](udir-krav.md).

## Prinsipp
Oversett begrepet, ikke ordet. Språkmodeller (LLM) brukes til å finne, sammenstille og kontrollere
nordsamisk terminologi som allerede finnes, ikke til å lage nye termer. Bokmål, nynorsk og engelsk
gjør hvert begrep entydig. Et menneske godkjenner hver term.

## Hva som skal oversettes (agentens tillegg, lest i koden 2026-12-19)
| Del | Hvor | Omfang |
|---|---|---|
| Grensesnitt | `ui/src/i18n/nb.json` (+ `nn`, `en`) | 1472 tekster |
| Feilmeldinger | `ui/src/i18n/errors/nb.json` | 950 tekster |
| Parameterord i kommandohjelpen | `crates/setika-api/src/commands_help/localize.rs` (`WORDS: [[&str; 3]]`) | 109 rader |
| Skjermlesertekster for objekter | `crates/setika-api/src/a11y.rs` | lages av motoren per språk |
| Python-hjelpen | `ui/src/components/python/pythonHelp.json` | ikke telt |
| Kommandonavn | `crates/setika-expr/src/commands.rs` (`Language::Norwegian`/`English`) | se Q1 |

Motoren har tre språk innebygd (`Language { Nb, Nn, En }` i `crates/setika-doc/src/model.rs:730`, og
`[&str; 3]` i `localize.rs`). Et fjerde språk er en kodeendring i motoren, ikke bare en ny JSON-fil.

## Kilder, i prioritert rekkefølge
Ved flere gyldige termer går terminologien fra norsk skole foran svensk og finsk side.

| Kilde | Bruk | Merke |
|---|---|---|
| [satni.org](https://satni.org) (Sámi Giellagáldu, Divvun, Giellatekno) | Normert fagterminologi fra termwikien. Innholdet er oppgitt å være tilgjengelig via et REST-API, men dokumentasjonen ble omtalt som «kommer» på en eldre side | [sjekket], API-et [ikke sjekket] |
| «Termliste – Matematikk», 914 godkjente begreper | Matematikkbegreper med forklaring | [ikke sjekket]: tallet og lista ble ikke funnet |
| Udirs nordsamiske læreplan og Sametingets samiske læreplan i matematikk 1–10 (gjelder fra 1.8.2026) | Termene skolen bruker | [sjekket] at læreplanene finnes |
| [Skolverket: Termer för matematikundervisning, svenska–nordsamiska](https://www.skolverket.se/download/18.2718f7ec18e35c3ef1558/1761564587233/Termer%20f%C3%B6r%20matematikundervisning_nordsamiska.pdf) | Svensk–nordsamisk, laget med NCM. Markerer selv ord som mangler på nordsamisk | [sjekket] |
| *Matematihkkasánit* (1991) | Norsk–samisk matematikkordbok | [sjekket] at den finnes, ingen digital utgave funnet |
| Korp / SIKOR (Giellatekno, UiT) | Autentisk språkbruk. ChatGPT oppga 39 millioner ord; en eldre kilde sier 25 millioner | tallet [ikke sjekket] |
| Lokalisering av MediaWiki og Wikipedias mobilapper | Vanlige programord (Lagre, Angre, Innstillinger) | [ikke sjekket] |

## Språkteknologi
| Verktøy | Bruk | Merke |
|---|---|---|
| [giellalt/lang-sme](https://github.com/giellalt/lang-sme) | Morfologisk analyse og bøying. GPL-3.0, aktivt (endret 2026-12-19) | [sjekket] |
| [GramDivvun](https://divvun.no/en/korrektur/gramcheck.html) | Stave- og grammatikkontroll | [sjekket] |
| [apertium-sme-nob](https://github.com/apertium/apertium-sme-nob) | Nordsamisk til bokmål. Bare til tilbakeoversettelse som kontroll, aldri fasit. GPL-2.0 | [sjekket] |

**Lisens (agentens tillegg):** GPL-verktøyene brukes bare som verktøy i arbeidet. De bygges aldri inn
i Setika, som er Apache 2.0. Vilkårene for å gjenbruke termbanker og lokaliseringsfiler sjekkes før
noe importeres i bulk.

Nordsamisk bøyer mye. En riktig term i grunnform er ikke nødvendigvis riktig i en setning, så hver
tekst kontrolleres i sin sammenheng, ikke bare termen.

## Tre slags tekst, tre metoder
| Slag | Eksempler | Metode |
|---|---|---|
| Matematiske termer | derivert, vektor, integral | Normerte termer og læremidler |
| Programord | Lagre, Angre, Innstillinger | Konvensjoner fra lokalisert programvare |
| Pedagogisk tekst | «Velg to punkter for å tegne en linje» | Oversettelse i sammenheng og språklig revisjon |

## Begrepsliste
Hvert begrep får en språkuavhengig id, for eksempel `math.calculus.derivative`, med:
- bokmål, nynorsk og engelsk,
- en kort faglig definisjon,
- fagområde og hvor det brukes i appen,
- forslag på nordsamisk, kilde og alternativer,
- klasse (under), og et felt for godkjent term.

Tvetydige ord skal skilles eksplisitt:
- **rot:** nullpunkt eller kvadratrot,
- **uttrykk:** matematisk eller språklig,
- **verdi:** funksjonsverdi eller innstilling,
- **normal:** normalvektor, normalfordeling eller standard,
- **Løs:** kommandoen, ikke adjektivet.

## Kildeklasser
Klassen sier hvor godt termen er belagt. Modellens egen sikkerhet brukes ikke.

| Klasse | Kriterium |
|---|---|
| **A** | Normert term med samme faglige betydning |
| **B** | Belagt i relevant matematisk faglitteratur |
| **C** | Belagt språkbruk, men usikker betydning eller flere konkurrerende termer |
| **D** | Forslag fra modellen uten godt nok kildegrunnlag |
| **E** | Ingen forsvarlig kandidat. Modellen skal kunne la være å foreslå noe |

At flere modellfamilier er enige, er ikke dokumentasjon. De kan ha lært de samme feilene.

## Arbeidsflyt
1. Trekk begrepene ut av språkfilene og motoren, sammen med definisjon og sammenheng.
2. Søk i kildene: eksakt oppslag, så normalisert, så semantisk søk.
3. La en LLM vurdere kandidatene bare der et treff må tolkes, og alltid med kildehenvisning.
4. Klassifiser A–E.
5. Kontroller stavemåte og bøying med GiellaLT og GramDivvun.
6. Revisjon av en profesjonell oversetter og en nordsamisktalende matematikklærer.

## Første steg: mål dekningen før noe bygges
Mål hvor stor del av matematikktermene i Setika som finnes i satni.org og Skolverkets liste. Er
dekningen høy, trengs ingen stor arbeidsflyt.

Før arbeidsflyten kjøres på alt, prøves den på et evalueringssett:
1. Velg 100–200 godkjente begreper.
2. Hold fasiten utenfor søket.
3. Kjør arbeidsflyten og sammenlign med fasiten. Legitime alternativer godtas.

Mål:
- om betydningen er riktig,
- samsvar med normert terminologi,
- om termene er brukt likt,
- feil kildehenvisninger,
- om arbeidsflyten lar være å foreslå når grunnlaget mangler.

## Til oversetteren
Oversetteren skal ikke få en ferdig JSON-fil. Oversetteren skal få begrepslista med:
- de tre språkene,
- forslaget og definisjonen,
- skjermbilde eller hvor teksten brukes,
- kilde, alternativer og usikkerhet,
- et felt for godkjent term.

## Termer som lages, leveres tilbake (agentens tillegg)
Sametingets veiledningshefte for terminologiarbeid (2024) sier at termer et prosjekt lager, skal
leveres elektronisk til Sametinget og Sámi Giellagáldu når prosjektet er ferdig. Det gjelder termer i
klasse D og E som blir godkjent. [sjekket], gjengitt fra et søkeresultat; heftet er ikke lest i sin
helhet. Heftet er også metoden å følge:
[terminologiarbeid-veiledningshefte-2024.pdf](https://sametinget.no/_f/p1/i20e057ac-3cea-4dcc-8387-f9a224b4cc5b/terminologiarbeid-veiledningshefte-2024.pdf).

## Finansiering og samarbeid
- Sametinget har en strategiplan for samiskspråklig læremiddelutvikling 2025–2028, revidert med
  prioriteringer for 2027–2028. Planen prioriterer digitale læremidler og gir tilskudd til dem
  [sjekket]: [strategiplanen](https://sametinget.no/_f/p1/ie3ba64f5-c002-4aab-919a-44a3ece3c013/sametingets-strategiplan-for-samiskspraklig-laremiddelutvikling-2025-2028.pdf).
- Om Setika kvalifiserer, er ikke undersøkt. Det mest naturlige å søke om er den profesjonelle
  kvalitetssikringen.
- Mulige samarbeidspartnere: Sametinget, Sámi Giellagáldu og Giellatekno/Divvun ved UiT.

## Åpne spørsmål
- **Q1 Kommandonavn.** Skal kommandoene få nordsamiske navn, eller skal eleven skrive de norske
  (`Løs`, `RegLin`) med nordsamisk grensesnitt rundt? Det avgjør om parseren (`commands.rs`) må endres,
  og hvordan oppgaver og løsningsforslag skrives. Brukerens valg.

  **Agentens anbefaling (2026-12-19, ikke vedtatt): norske kommandonavn, og alt rundt dem på
  nordsamisk** (grensesnitt, hjelpetekst, parameterord og feilmeldinger). Ingen kilde svarer direkte;
  anbefalingen er en slutning fra dagens praksis:
  - Samiske elever skriver allerede norske kommandoer: GeoGebra har ikke samisk (`Language.java`)
    [kode], og ingen samisk språkpakke for Excel ble funnet (Divvun lager bare stavekontroll).
  - Matteeksamen på 10. trinn (MAT0010) ble i 2019 laget på bokmål, nordsamisk og nynorsk
    ([eksamensveiledning 2019](https://marienlyst.osloskolen.no/siteassets/bildekarusell/eksamen-19/eksamensveiledning-i-matematikk_2019_bokmal.pdf));
    oppgaveteksten er samisk, verktøyene norske. Ikke sjekket mot 2027.
  - Sametinget skriver at lærebøker oversatt til samisk ofte har nettressurser på norsk.
  - GeoGebra slår opp i språkets egen tabell og godtar ellers alltid de interne engelske navnene
    (`Localization.java:941`, `getReverseCommand`) [kode]. Setika godtar norske og engelske navn og
    lagrer det norske for konstruksjonskommandoer (`commands.rs:16`) [kode].

  Begrunnelse: eleven slipper å lære om; kommandoer er kode og trenger én fast form, mens nordsamisk
  bøyer mye og mange kommandoer trolig ville havnet i klasse C–E; et samisk navn i elevenes filer må
  støttes for alltid, mens samiske alternativer er billige å legge til senere.

  Det som kan endre svaret: den samiske læreplanen (2026) legger vekt på samiske begreper, og Hedy
  (programmeringsspråk for elever) har nøkkelord på elevens språk
  ([diskusjon](https://github.com/hedyorg/hedy/discussions/776)). Vil samiske mattelærere ha
  kommandoer på samisk, legges de til som alternativer der det finnes en normert term (klasse A),
  mens de norske navnene alltid virker. Minste test som avgjør: spør to–tre nordsamisktalende
  mattelærere.
- **Q2 Når en tekst mangler.** Agentens forslag: vis bokmål og logg hvilke tekster som mangler, i
  stedet for å vise nøkkelen.
- **Q3 Lule- og sørsamisk.** Skolverket har også en lulesamisk liste. Ikke vurdert.

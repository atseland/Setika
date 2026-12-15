# Visuell eval: 20 NDLA-oppgaver løst i webappen som en elev (2026-12-14)

Spørsmålet: hva treffer en elev som løser vanlige oppgaver i appen, som programmatiske tester ikke fanger?
Oppfølging av [ndla-eval.md](ndla-eval.md), som testet motoren alene.

## Kort svar

20 oppgaver fra NDLAs oppgavesider (1P, 2P, 1T, R1, R2, S1, S2) ble løst av Sonnet-agenter som klikket og
skrev i webappen. Alle 20 ble fullført helt eller delvis; der agenten modellerte riktig, stemte appens svar
med fasit. Funnene etter orkestratorens triage:

| Alvor | Antall | Koder |
|---|---|---|
| Blokker | 2 | U2, U3 |
| Følger av et valg (står, brukerens valg 2026-12-14) | 1 | U1 |
| Viktig | 12 | U4–U15 |
| Mindre | ca. 60 | samlet under U16 |

Det mest overraskende er **U1**. Skriver eleven en eksponent med parentes uten mellomrom etterpå, havner
resten av raden i eksponenten. Tre av 20 oppgaver traff det og fikk en feilmelding. Med andre tall blir
svaret galt uten melding: `2^(3)+1` gir 16. Oppførselen følger brukerens valg 2026-12-11.

## Metode

- **Utvalg:** 20 oppgaver med løsningsforslag, valgt for bredde i appen: CAS, grafer, glidere,
  konstruksjon, 3D, regneark, regresjon, Python, sannsynlighetspanelet, besvarelse og PDF. Oppgavetekst,
  rapporter og skjermbilder ligger lokalt utenfor repoet (brukerens valg Q1 i eval-settet). Eksemplene
  under er skrevet om.
- **Kjøring:** webappen bygd fra `main` 517577b3 (`pnpm -C ui build:web`), servert lokalt, i Chromium
  1440×900 styrt med `agent-browser`. Hver oppgave startet i et blankt dokument.
- **Agentene:** fem Sonnet-agenter etter én pilot. De brukte bare det appen viser (menyer, hjelp,
  feilmeldinger), ikke kode eller docs, leste fasit først etter at svarene var levert, lagde deloppgaver,
  fylte besvarelsen og sjekket PDF-forhåndsvisningen.
- **Triage:** orkestratoren gikk gjennom alle 122 funn og slo sammen like funn på tvers av oppgaver.
  U1 er kjørt på nytt med ekte tastetrykk (Playwright, 80 ms mellom tastene). U2, U4, U9, U10 og
  binomialfunnet i U16 er kjørt med `gap_runner` med egne tall. U2, U3 og U5 er sett i agentenes
  skjermbilder.
- **Orkestratorens nedgradering:** agenten meldte `1 - Binomisk(…, sann)` som blokker. Det står som mindre
  kanttilfelle (U16), fordi feilen bare viser seg ved svært små sannsynligheter.

### Begrensninger
- Webappen i Chromium, ikke den ekte appen (WKWebView, WebView2). Inntastingsfeltet er det samme, men
  filer, vinduer og ekte PDF-eksport er ikke prøvd.
- `agent-browser` setter inn tekst i stedet for å sende tastetrykk. U1 er derfor kjørt på nytt med ekte
  tastetrykk. Funn om tastatur (Escape, fokus i søkefeltet) kan være spor av verktøyet.
- Agentene er flinke elever: de vet hva svaret skal bli og leser feilmeldinger nøye. Svakere elever
  treffer trolig flere hindringer.
- Én kjøring per oppgave. Funn merket «sett av agenten» er ikke gjentatt av orkestratoren.

## Følger av et valg

### U1 Eksponent med parentes fanger resten av raden (3 oppgaver) [kjørt med ekte tastetrykk]
- Brukerens valg 2026-12-11 ([ARCHITECTURE.md](../../ARCHITECTURE.md), «LaTeX-inngangen»): eleven blir i
  eksponenten til hen går ut med pil eller mellomrom. Bare et siffer i en tom eksponent hopper ut av seg
  selv (`ui/src/cas/mathlive.ts`).
- I evalen skrev agentene lineært, slik man gjør i GeoGebra og på papir. Alle tre treff ga en feilmelding,
  for eksempel gir `h(r):=500*(1-(1+r)^(-5))/r` (kjørt på nytt med
  egne tall) «Forventet «)», men fant slutten av uttrykket». Meldingen
  viser bare starten av raden.
- Med andre tall blir det et stille galt svar: `2^(3)+1` gir 16, og `f(x):=e^(-x)+1` gir `e^(1-x)` og
  `f(0) = e`. Feltet viser eksponenten hevet mens eleven skriver, så en elev som ser etter, kan oppdage det.
- e2e-testene setter teksten direkte i feltet (`fill`) og skriver ikke tast for tast, så dette fanges ikke.
- Avgjort av brukeren 2026-12-14: `)` skal ikke avslutte eksponenten; valget står.

## Blokkere

### U2 Desimalkomma inni en parentes gir stille et par (1 oppgave) [kjørt med gap_runner, sett i skjermbilde]
- `G(x) := (1200 + 0,45*x)/x` gir `G(x) = (1200/x, 45)` uten melding, og ingen graf. Besvarelsen viser det
  som en vanlig definisjon.
- Uten parentes gir desimalkomma en god melding («Bruk punktum som desimaltegn»). Hintet «Komma skiller tall»
  (brukerens valg O1, statistikk og summering) kom heller ikke. Samme mekanisme som N4 i
  [ndla-eval.md](ndla-eval.md) (`Løs(x + 0,5x = 30; x)` gir `{}`). Norske elever skriver komma.

### U3 «Lag glidere» gjør tidligere symbolske svar om til tall (1 oppgave) [sluttilstanden sett i skjermbilde av PDF-en, forløpet fra agenten]
- En elev regnet a) med parametrene a og k (`Løs(f'(x) = 0; x)` gir x = 1/k), og trykket så «Lag
  glidere a, k» for c). Gliderne kom øverst, og alle radene i a) ble regnet om med tallene. I besvarelsen
  og PDF-en står nå tallsvar der eleven hadde regnet med a og k. Det kom ingen advarsel.
- Gliderne settes rett over raden som spurte (H1 i [en-flate.md](../../en-flate.md)), så radene under
  ser dem. Brukerens valg 2026-12-14 (G1): gliderne skal eies av raden som lagde dem (V21).

## Viktige

### U4 Navn med flere bokstaver blir stille et produkt eller en funksjon [kjørt med gap_runner]
- `spart=1500*1.04` gir likningen `s*p*a*r*t = 1560`. Med `:=` blir det en variabel. Et navn som inneholder
  en funksjon, blir til et funksjonskall (agenten fikk `k*o*n*tan(t)`).
- `acosd(3/5)` gir `3 acos(d)/5` og tilbyr en glider for d.
- Hører til N4 i ndla-eval.md. [forslag] Varsle når en rad med `=` eller et ukjent funksjonsnavn deles opp
  i bokstaver.

### U5 Grafer i besvarelsen og PDF-en viser feil utsnitt (8 oppgaver) [sett av agentene]
Utsnittet følger ikke det eleven så: smale, sammenpressede striper, utsnitt
langt unna kurven, avkuttede kurver, tangent og trekant som mangler, aksenavn som overlapper tall. Henger sammen med
E38 (9). Dette er den vanligste klagen i runden. Sett i skjermbildene av PDF-forhåndsvisningen.
Trolig årsak (ikke sjekket): grafikkfeltet blir smalt når Besvarelse er åpen, og en agent så at utsnittet
endret seg da panelet ble åpnet.

### U6 Utsnittet i grafikken er tungvint å få riktig (4 oppgaver)
- Ingen knapp for å vise alle objektene. Zoom skjer rundt origo, så et toppunkt langt fra origo falt ut.
- 3D starter uten punktene og linja i bildet.
- Med «Lås forholdet x:y til 1:1» på holdt ikke Vinduoppsett y-området, og agenten fant ikke hvordan
  låsen slås av.
- «Innstillinger for grafikken» åpner de generelle innstillingene, ikke grafikkfanen.

Rettet 2026-12-15: 3D rammer inn objektene første gang visningen åpnes og har «Vis alt»; et utsnitt eleven har
flyttet selv står. `Vinduoppsett` med fire tall holder begge områdene når låsen x:y er av; med låsen på sier en
beskjed hva utsnittet ble, med knapp til innstillingene. «Innstillinger for grafikken» åpner fanen Grafikk. Se
E47 U6 i [gjenstar.md](../../gjenstar.md).

### U7 Python passer ikke inn i besvarelsen (2 oppgaver)
- Python-fanen har ingen «Ny deloppgave», og det er ett program per oppgave, så koden fra a) forsvinner
  når eleven skriver om til b).
- Utskriften fra kjøringen kommer ikke med i besvarelsen eller PDF-en. Koden står på en egen side bakerst.

### U8 Hjelpen finner ikke vanlige ord (6 oppgaver)
Søk på «stykkevis», «grader», «radianer», «lån», «rente», «omvendt», «periode» og «definisjonsmengde» ga
ingen eller tilfeldige treff. Agentene meldte også at Escape ikke lukker kommandohjelpen, og at søkefeltet
ikke får fokus; det kan være spor av verktøyet.

Rettet 2026-12-15: hver hjelpeoppføring kan ha søkeord (`terms`) som ikke står i navn eller tekst, og de ordene som
agentene søkte på, treffer nå Hvis, sin/cos/tan, Vekstfaktor, GeometriskSum, Løs, Invers og RegSin. Se E47 U8 i
[gjenstar.md](../../gjenstar.md).

### U9 Semikolon og komma varierer, og meldingene viser ikke riktig form (6 oppgaver)
- `Hvis` og `Tangent` tar komma, `Integral(f; x, a, b)` semikolon og komma. `Integral(f; x; 0; 1)` gir
  «kan bare ha ett semikolon» uten riktig form.
- Et likningssett skrevet `Løs({x + y = 5, 2x = 1}; {x, y})` gir «Feil bruk av «Løs». Bruk:
  Løs(likning; variabel)», som ikke nevner systemer. Riktig er `…; x, y`.
- Hører til E38 (7).

### U10 Navnet på et punkt alene lager en kopi med nytt navn [kjørt med gap_runner]
`P := (4, -1)` og så `P` gir `A = (4, -1)`: et nytt punkt oppå P i grafikken, og «A = (4, -1)» som svar i
besvarelsen. Eleven ville bare se P.

### U11 Elevene finner ikke definisjonsmengde for en graf (2 oppgaver)
To agenter ville tegne en funksjon bare for x ≥ 0 og fant ikke måten (`f(x) := …, x >= 0`) i menyer
eller hjelp.

### U12 En linje i rommet på parameterform blir ikke tegnet (1 oppgave)
En linje skrevet som `l: (1, -2, 3) + t*(2, 0, 1)` blir definert, men «Vis i grafikk» gir «Ugyldig uttrykk:
uttrykket gir ikke et tall» (sett av agenten, med oppgavens tall). Lærebøkene skriver linja slik.
`Linje(punkt, punkt)` virker.

**Bygget** (gjenstar.md E47 U12): med skrivemåten `(a, b, c)` for punkt og `[a, b, c]` for vektor skrives linja
`l: (1, -2, 3) + t*[2, 0, 1]` og lages som et `Linje`-objekt som tegnes. Boka sin `t*(2, 0, 1)` gir en feil med
knapp som skriver om til `[2, 0, 1]`.

### U13 En funksjon kan ikke endres ved å definere den på nytt (1 oppgave) [sett av agenten]
`G(x) := …` en gang til gir «G er alt definert i rad 2» med knappen «Gå til rad 2». Oppgaven ba eleven
endre modellen, og eleven brukte nye navn (D2, D3). Avgjort av brukeren 2026-12-14: slik skal det være. En ny funksjon må ha
nytt navn i samme oppgave, også når oppgaveteksten bruker samme navn.

### U14 Mangekant navngir sidene uten skolens konvensjon (1 oppgave)
I en trekant fikk sidene navnene a, b og c etter rekkefølgen de ble tegnet. Skolen bruker a om siden
overfor A. `c^2` ga derfor kvadratet av en katet, ikke av hypotenusen.

### U15 Regnearket mangler vektet sum (1 oppgave)
Gjennomsnitt fra en frekvenstabell trenger SUMPRODUKT eller tilsvarende. Det finnes ikke, og feilmeldingen
forklarer ikke hva eleven kan bruke i stedet.

Rettet 2026-12-15 (brukerens valg A7): `SummerProdukt`/`SumProduct`, og et ukjent funksjonsnavn i regnearket
foreslår en hjelpekolonne. Se B22 A7 i [gjenstar.md](../../gjenstar.md).

## U16 Mindre funn (samlet)
- Lange rader kuttes med «…» i besvarelsespanelet, og en lang utvidelse er nesten uleselig i PDF-en.
- Punktum i svarene og komma i teksten; `≈` på eksakte verdier; mange desimaler i `Løs` og `NLøs`.
- Definisjoner vises omskrevet (`−x²·0.01 + 0.85x`), og tall som 2.20 blir 2.2.
- Et uttrykk uten navn blir stille til en funksjon `g(x)` og tegnes.
- `Nullpunkt` og `Ekstremalpunkt` i CAS tegner ingen punkter, selv med «Vis i grafikk».
- Ingen fortegnslinje, ingen kommando for omvendt funksjon eller periode.
- «Sett inn i besvarelsen» fra sannsynlighetspanelet legger posten i siste deloppgave og viser resultatet
  to ganger. Grafen kommer ikke med (B20 sier at grafen ikke skal med).
- `1 - Binomisk(40, 0.2, 31, sann)` gir 5.55·10⁻¹⁶, mens `Sum(Binomisk(40, 0.2, k); k, 32, 40)` gir
  5.90·10⁻¹⁶ (kanselleringsfeil ved svært små sannsynligheter, kanttilfelle). I oppgaven hadde NDLAs fasit
  det samme gale tallet som appen. `Binomisk(n, p, a, b)` med fire tall gir
  ≈ 1 uten melding (står i E24).
- Ingen åpne og lukkede endepunkter ved sprang i en stykkevis graf; vektorer tegnes uten tydelig pil.
- Glidere har området −5 til 5 som standard; tilgjengelighetsnavn med rå markup.

## Ikke funn
- `Ekstremalpunkt` og `Toppunkt` tar ikke med endepunkter. Det er brukerens valg 2026-12-12 (`Maks` og
  `Min` gir globale verdier). Agenten fikk et annet svar enn fasit fordi NDLA regner endepunkter med.
- Ctrl+A markerer ikke alt på macOS (Cmd+A gjør det).
- Tre deloppgaver ble feil fordi agenten modellerte feil; appen regnet riktig.

## Forslag til prioritering (forslag fra orkestratoren, ikke besluttet)
1. U2 (stille feil). Rettingen er trolig liten.
2. U5 og U6: grafer i besvarelsen og PDF-en, og utsnittet. Det er det læreren ser.
3. U4, U9 og U8: inntasting og hjelp, som stopper elever oftest.
4. U7 og U3 når Python og glidere skal være en del av besvarelsen.

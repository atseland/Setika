# Eval-sett fra NDLA: SkoleCAS mot Giac og SymPy (2026-12-14)

Spørsmålet: klarer CAS-radene i SkoleCAS det elevene må regne i 1P, 2P, 1T, R1, R2, S1 og S2, sammenlignet
med Giac, SymPy og NDLAs fasit? Svaret er tenkt som backlog for motoren. Den forrige gap-analysen er
[gap-giac.md](../2026-12-06/gap-giac.md) (lærebøker og eksamen, 759 saker).

## Kort svar

5636 delspørsmål fra 2397 oppgaver på NDLAs oppgavesider ble kjørt. Maskinell kategori per fag:

| Fag | Saker | Lik | Bare desimalsvar | Hull¹ | Feil | Uavklart |
|---|---|---|---|---|---|---|
| 1P | 924 | 912 | 9 | 3 | 0 | 0 |
| 1T | 1431 | 1367 | 38 | 12 | 7 | 7 |
| 2P | 382 | 351 | 22 | 7 | 2 | 0 |
| R1 | 836 | 780 | 12 | 22 | 13 | 9 |
| R2 | 855 | 744 | 3 | 70 | 8 | 30 |
| S1 | 821 | 760 | 28 | 23 | 6 | 4 |
| S2 | 387 | 359 | 3 | 18 | 1 | 6 |
| Sum | 5636 | 5273 (93,6 %) | 115 | 155 | 37 | 56 |

¹ Inkludert én sak uten svar fra noen av motorene (1T).

Mot NDLAs fasit (5582 saker har fasit):

| Fag | Med fasit | SkoleCAS = fasit | Giac = fasit | SymPy = fasit | Fasit mistenkt |
|---|---|---|---|---|---|
| 1P | 910 | 884 | 880 | 885 | 22 |
| 1T | 1415 | 1369 | 1376 | 1384 | 19 |
| 2P | 378 | 354 | 362 | 363 | 15 |
| R1 | 828 | 736 | 752 | 749 | 5 |
| R2 | 853 | 739 | 816 | 816 | 7 |
| S1 | 814 | 760 | 780 | 778 | 4 |
| S2 | 384 | 342 | 357 | 358 | 17 |
| Sum | 5582 | 5184 (92,9 %) | 5323 (95,4 %) | 5333 (95,5 %) | 89 |

- 1P, 1T og 2P er i praksis dekket. Avstanden til Giac og SymPy ligger i R1, R2, S1 og S2.
- R2 har de fleste hullene: linjer, plan og kuler i rommet (N6), rekker og uegentlige integraler.
- 16 saker ga et svar som ser riktig ut, men er galt (N1–N4). Det er de alvorligste funnene. I tillegg
  ga agentenes førsteforsøk 147 stille feil i inntastingen (N4).
- «Fasit mistenkt» betyr at Giac og SymPy er enige med hverandre og ikke med fasit. Stikkprøver viser
  avrunding, ombyttede deloppgaver og fasit i en annen form. De er ikke talt som feil i motoren.

## Metode

- **Utvalg:** alle sider med ressurstypen «Oppgaver og aktiviteter» i NDLAs matematikkfag (lisens
  CC BY-SA 4.0), hentet lovlig. Fagstoffsider er ikke med (brukerens valg). Bevis, drøfting, figuroppgaver
  og ja/nei-spørsmål er hoppet over.
- **Oversetting:** 29 Sonnet-agenter skrev hver oppgave som CAS-rader slik en elev ville skrevet dem, og den
  samme utregningen i Giac og SymPy. Agentene fikk rette skrivefeil og bruksfeil, men måtte logge første
  forsøk. Oppgavetekst og saker ligger lokalt utenfor dette repoet (brukerens valg). Eksemplene under er
  skrevet om med egne tall og kjørt på nytt.
- **Kjøring:** `crates/skolecas-api/examples/gap_runner.rs` på `main` (519e2c85) kjører hver sak i en ny
  økt med 10 s tidsgrense, i rommet når saken krever det (`space`). Giac 2.0 og SymPy 1.14 (conda-forge,
  pixi) er brukt lokalt som testverktøy. De er ikke en del av bygget, og kildekoden er ikke lest.
- **Sammenligning:** som i [gap-giac.md](../2026-12-06/gap-giac.md): verdier i to faste punkter,
  ubestemte integraler etter derivasjon, ulikheter som sannhetsverdier over et rutenett, og avrundet fasit
  med en halv enhet i siste siffer som toleranse. SkoleCAS regnes som lik når svaret stemmer med fasit,
  Giac eller SymPy.
- **Gjennomgang:** agentene gikk gjennom alle saker som ikke ble regnet som like i sin bolk. Orkestratoren
  gikk gjennom alle «feil» og grupperte hull etter feilkode, og kjørte eksemplene under på nytt.

### Begrensninger
- Sammenligningen ser ikke om svaret er forenklet. `Forenkle(ln(2) + ln(3))` gir `ln(2) + ln(3)` og teller
  som lik (N9).
- Gradtegn leses som radianer i sammenligningen. 8 «feil» med gradtegn inni uttrykket (som
  `sin(30°)^2 + cos(30°)^2`, som gir 1) er riktige i SkoleCAS og ikke talt som funn.
- Agentene satte numerisk modus på mange avrundede svar. En del av «bare desimalsvar» er derfor støy fra
  oversettelsen, ikke motoren.
- Uavklart (56) er mest grenser i sammenligningen: plan- og sirkellikninger, komplekse potenser,
  flerlinjesvar. De er ikke gått gjennom enkeltvis.
- Enkelte NDLA-sider finnes både i S1 og R1 med ulike ID-er. Antallene under teller saker, med dubletter.
- Syntaksfunn viser hvordan agentene skrev, ikke nødvendigvis hvordan elever skriver.
- Saker merket «lik» er bare stikkprøvd.

## Funn, sortert etter alvor og hyppighet

Eksemplene er verifisert med `gap_runner` 2026-12-14. Antall er saker i utvalget.

### N1 Stille feil: definisjonsmengden ignoreres (7–8 saker, R1, S1)
Brukerens beslutning 2026-12-07 er at alle kommandoer regner innenfor definisjonsmengden. Det holder for
`Løs(f(x) = 3; x)`, men ikke for disse:
- `f(x) := x^2 + 2x, x >= -1` og `Løs(f(x) = y; x)` gir begge greinene, også `x = -sqrt(4y + 4)/2 - 1`,
  som ligger utenfor. Typisk oppgave: finn den omvendte funksjonen.
- `T(x) := 0.5x^2 - 4x + 25, x >= 5` og `NLøs(T(x) = 20)` gir også x ≈ 1,55.
- `f(x) := x^3 + 3x^2, -1 <= x <= 4` og `Løs(f'(x) > 0; x)` gir `{x < -2, x > 0}`. Fortegnslinja
  skal bare dekke definisjonsmengden.
- Trolig samme feil: `NLøs` på en likning med et integral fra 0 til T ga også en negativ T.

### N2 Stille feil: `Deriver(f(t))` deriverer med hensyn på feil variabel (6 saker, R1)
Uten variabel velger `Deriver` en variabel ut fra uttrykket, ikke ut fra funksjonen.
- `g(s) := 5x^2 + s^3 - 2s` og `Deriver(g(s))` gir `10x`. `g'(s)` gir riktig `3s^2 - 2`.
- `k(x) := 7c` og `Deriver(k(x))` gir `7`. Riktig er 0, fordi k ikke avhenger av x.

Oppgavene øver nettopp på hvilken bokstav som er variabelen, så dette treffer det eleven skal lære.

### N3 Stille feil: `Vinkel` i gradmodus med en vektor fra en funksjon (1 sak, R2)
- I rommet med grader: `r(t) := (t, 2t, 5t)` og `Vinkel(r(3), (0, 0, 1))` gir
  `atan(sqrt(5)/5)*(π/180)`, numerisk 0,4205. Det er vinkelen i radianer, uten varsel. Riktig er ca. 24,1°.
- Skrevet direkte gir `Vinkel((3, 6, 15), (0, 0, 1))` riktig svar, 24,09°.
- **Rettet** (gjenstar.md E46 N3): vektorer fra funksjoner, navn og `[a, b]` leses i grader.

### N4 Stille feil i inntasting (147 førsteforsøk, 1 sak i resultatet)
Agentene rettet disse før kjøring, så de teller ikke som feil. En elev får et svar uten varsel. Bokstaver
ved siden av hverandre leses som produkt; funnet er at det skjer uten varsel, ikke regelen selv:
- **Enheter:** `40 cm * 15 cm` gir `600*c^2*m^2`. Den vanligste stille feilen i førsteforsøkene.
- **Navn med flere bokstaver** som ikke er definert: `2 fart` gir `2*f*a*r*t`. Definerte navn virker.
- **`root`:** `root(27, 3)` gir `(27*r*o^2*t, 3*r*o^2*t)` (23 førsteforsøk). Riktig navn er `nroot`.
- **Desimalkomma i `Løs`:** `Løs(x + 0,5x = 30; x)` gir `{}` uten melding. Den samme raden uten `Løs`
  gir `decimalComma`.

### N5 Flere ulikheter i `Løs` (15 saker, 1T–R2)
G1 fra forrige gap-analyse er rettet: `Løs(cos(x) = 1/2, x > 0, x < 2pi; x)` gir π/3 og 5π/3, også med
mengdeklammer. Det som gjenstår:
- **Skrivemåte (7 saker):** flere ulikheter etter hverandre uten mengdeklammer gir feil.
  `Løs(6/x <= 2, x > 0; x)` gir `cas.assumptionOneEquation` og `Løs(x + 1 > 0, x - 3 > 0; x)` gir
  `cas.assumptionForm`, mens `Løs({6/x <= 2, x > 0}; x)` gir `x >= 3`. Meldingen sier hva eleven skal
  gjøre, men likninger godtar begge formene.
- **Hull (8 saker):** fortegnskrav for to trigonometriske funksjoner på et intervall,
  `Løs({sin(x) < 0, cos(x) > 0, 0 <= x < 2pi}; x)`, gir `cas.oneOnInterval`. En likning med vilkår i
  grader gir `cas.boundUndecided`, og et likningssystem med positive ukjente gir
  `cas.oneVariableInequality`.
- **Bygget** (gjenstar.md B23 N5/N9): alle åtte hullene er `lik` i settet (seks med to trigonometriske fortegnskrav, likningssystemet med positive ukjente og gradsaken).

### N6 Linjer, plan og kuler (ca. 50 saker, mest R2)
G2 (vektorer) er løst på romflaten: lengde, vinkel og kryssprodukt virker. Objektene som bygger på dem
virker ikke i CAS-radene:
- `Avstand((1, 2, 3), Plan(2x - y + 2z = 4))` og `Avstand` til en linje i rommet blir stående uregnet,
  også med planet som eget navn (19 saker med `Avstand`).
- `Sentrum(Kule((1, -2, 3), 4))` gir `space.planeOnly` (7 saker). `Radius` og `Skjæring` står uregnet.
- I planet blir `Stigning(Linje((1, 2), (3, 8)))` og `Stigning(y = 3x - 1)` stående uregnet (9 saker).
  Med en navngitt linje, `l := Linje((1, 2), (3, 8))` og `Stigning(l)`, kommer 3.
- **Bygget** (gjenstar.md B23 N6): `Avstand`, `Vinkel`, `Radius`, `Sentrum` og `Stigning` på linjer, plan og kuler
  skrevet rett ut eller med navn, `Plan(likning)` og `Skjæring(linje, Plan(z = 0))`. Rester står i E61.

### N7 Manglende kommandoer (37 saker)
- `Asymptote(f)` for funksjoner gir `geo.arguments`, fordi den bare tar kjeglesnitt (16 saker, R1, S1).
  Se også E38 (5).
- Ingen kommando som skriver et tall på standardform (11 saker). Agentene gjettet `Standardform`.
  Visningen bruker tierpotens bare utenfor 10^-7 til 10^15 (B18), så `1200000` vises ikke som `1.2*10^6`.
- Ingen kommandoer for typetall, øvre og nedre trappesum, trapesmetoden og areal mellom grafer
  (10 saker, 2P, R2, S2).

### N8 Analyse som mangler (ca. 30 saker, R2, S2)
- Rekker: `Sum(1/n^2; n, 1, inf)` gir `cas.noClosedForm` (8 saker; G7 står fortsatt).
- Uegentlige integraler: `Integral(e^(-x^2); x, -inf, inf)` gir `cas.improperUnknown` (5 saker).
- Integral av rotuttrykk: `Integral(sqrt(x^5); x)` gir `cas.cannotIntegrate`, mens `x^(5/2)` virker
  (6 saker med `cannotIntegrate`).
- Funksjonsdrøfting med parameter: `f(x) := a x^2 - 4a x` og `Toppunkt(f)` gir `cas.eval`, «ukjent
  navn a» (3 saker).
- Regning med lister: `{4, 5, 6}*10` gir `cas.notList` (4 saker).
- `Løs` med for store mellomtall (`cas.tooLarge`, 3 saker), for eksempel en tiendegradslikning med
  desimaler.
- **Bygget** (gjenstar.md B23 N8): lister ledd for ledd, rotuttrykk, uegentlige Gauss-integraler og divergens, rekker med delbrøker, og topp-, bunn- og vendepunkter med parametre. Av de 23 sakene med N8-feilkodene er 18 `lik` (notList 3 av 4, cannotIntegrate 4 av 6, improperUnknown 2 av 3, noClosedForm 8 av 8, cas.eval 1 av 2); de fem andre er rester, se E63. Rester i E63.

### N9 Eksakte svar som desimaltall, og svar som ikke er forenklet (minst 20 saker)
- `Binomisk(10, 1/2, 3)` gir `0.1171875` (eksakt 15/128). Det samme gjelder `Hypergeometrisk`.
  Lav prioritet for sannsynligheter, som i G3.
- Linjelikninger, vendepunkt, røtter i tredjegradslikninger, vinkel mellom plan og midtpunkt i rommet gir
  desimaltall der fasit er eksakt (meldt av agentene).
- Integral av `abs(...)` kan gi en brøk med rundt 70 sifre.
- `Forenkle` slår ikke sammen logaritmer, og `Utvid` skriver ikke ut summer i sin og cos. Sammenligningen
  teller dem som like.
- **Bygget** (gjenstar.md B23 N5/N9): linjelikninger, `Stigning`, midtpunkt, sentrum og avstand punkt–linje i planet, midtpunkt i rommet, `Vendepunkt` med definisjonsmengde, `abs`-integral (kort desimaltall), `Forenkle` av logaritmer, `Utvid` av `sin`/`cos` av summer, `Binomisk` og `Hypergeometrisk` som brøk. [kjørt] 24 `bare_numerisk`-saker og én `hull`-sak (avstand punkt–linje) er `lik` etter bygget. Vinkel mellom plan var allerede eksakt. Rester (røtter i tredjegradslikninger med tre irrasjonale røtter, `sin(π/12)`, desimaltall i numerisk modus) i E64.

### N10 Skrivemåter agentene snublet i (førsteforsøk, ikke talt som feil)
Agentene rettet disse. Tallene viser hvor ofte en elev kan bli stoppet:
- `parse.walrusLeft` for en funksjon som heter `i` (22).
- `parse.decimalComma` (10), `‰` gir `unknownCharacter` (8), `:` som deletegn gir `misplacedColon` (8).
- Blandet tall og `(…)2` gir `missingOperator` (8).
- `fn.secondVariable` for `Følge(2n + 1; n, 1, 5)` (8). Riktig form er `Følge(2n + 1; 1 <= n <= 5)`.
  `docs/inntasting.md` viste den gale formen; rettet i samme commit som denne rapporten.
- `cas.usageOptions` når `e` brukes som ukjent, eller en ukjent har flere bokstaver (9).

## Ikke motorfeil (fra gjennomgangen)
- `Toppunkt` og `Bunnpunkt` tar ikke med endepunkter (7 saker der NDLA regner endepunkter som topp- eller
  bunnpunkt). Det følger brukerens valg 2026-12-12: bruk `Maks(f)` og `Min(f)` for globale verdier.
  `f(x) := cos(x), 0 <= x < 2pi` gir `Toppunkt(f) = {}` og `Maks(f) = 1`.
- `Løs` med en parameter gir tilfelleanalyse (for eksempel «når b ≠ -3»). Det er riktig.
- `Løs(Sum(2k + 1; k, 1, n) = 120; n)` gir bare n = 10, ikke den negative roten. Det er forsvarlig, fordi
  n er et antall.
- `Løs(y = 4x^2, x >= 0; x)` gir også greina `x = -sqrt(y)/2 når sqrt(y) ≤ 0 og y ≥ 0`. Den gjelder bare
  y = 0 og er riktig, men forvirrende å lese. Sammenligningen telte den som feil.
- `cas.noLimit` (6), `cas.seriesDiverges` (2), divergent integral og `tan(90°)` udefinert er riktige svar.
- `Skjæring` med to svar på hver sin linje og gradtegn (se Begrensninger) er grenser i sammenligningen.

## Sammenlignet med gap-analysen 2026-12-06
- G1: rettet. Flere ulikheter krever mengdeklammer, og fortegnskrav for to trigonometriske funksjoner
  mangler (N5).
- G2: vektorer i rommet virker på romflaten. Linjer, plan og kuler gjør det ikke (N6).
- G3: sannsynligheter gir fortsatt desimaltall (N9).
- G7: ζ(2) og lignende rekker mangler fortsatt (N8).
- G8: delvis integrasjon er ikke prøvd her. Integral av rotuttrykk skrevet med `sqrt` er nytt (N8).
- Nytt: N1–N4 (stille feil) og N7 (manglende kommandoer).

## Forslag til prioritering (forslag fra agenten, ikke besluttet)
1. N1 og N2: stille feil i oppgaver alle R1- og S1-elever møter. Trolig avgrensede rettelser.
2. N3 og N4: stille feil. Enheter og udefinerte navn med flere bokstaver bør i det minste gi et varsel.
3. N6: linjer, plan og kuler i CAS. Den største klyngen i R2.
4. N7: `Asymptote` for funksjoner og standardform av tall.
5. N5, N8 og N9 etter behov.

Sakene kan kjøres på nytt med `kjor.py` i den lokale arbeidsmappa når motoren endres.

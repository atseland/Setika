# Inntasting og delt forskrift

Design for skrivemåten eleven taster, og for funksjoner med delt forskrift. Status 2026-12-07: avgjort; bølge 2A (CAS-kommandoene per bit, løfting, semikolon-form for valg i alle kommandoer) er bygd.
Merket **(bruker)** er brukerens beslutninger. Merket **(forslag)** er orkestratorens forslag til detaljer.

## Prinsipper (bruker)
- Regnemotoren skal ikke gjøre det faglige for eleven. Den fjerner friksjon i inntastingen.
  Kontinuitet i et punkt: eleven definerer f, setter de to ensidige grensene lik hverandre og løser. Det finnes ingen `Kontinuerlig`-kommando.
- **R1.** Vanlige parenteser er de eneste klammene eleven må skrive. `{}` og `[]` er aldri påkrevd. Unntak fra 2026-12-15: `[a, b]` er vektor (Q3 under). `Vektor((3, 4))` gir samme vektor som `[3, 4]`, så `[]` aldri er påkrevd (forslag fra orkestratoren, bygget).
- **R2.** Komma skiller elementer. Semikolon skiller grupper, både rader (delt forskrift, matrise) og «hva» fra «hvordan» i en kommando.
  Valgene står alltid etter semikolon (`Deriver(f; x)`, U1); komma foran valgene gir en feilmelding med riktig skrivemåte, også med bare ett element foran (`Deriver(f, x)`).
- **R3.** `{…}` godtas, men kreves aldri. Svar viser `{…}` der matematikken bruker det (løsningsmengde).
- **Q1 (bruker, 2026-12-14).** Lister er et eget matematisk objekt, og der er `{…}` riktig. Svar og inndata kan vise lister som `{1, 2, 3}`; eksempler med `{…}` rundt en liste av tall er greie.
- **Q2 (bruker, 2026-12-14).** I listekommandoene står indekser, vilkår, variabelvalg, antall og x/y-kolonner etter semikolon, som regresjonen (`RegPoly(…; 2)`, `RegEksp(0, 1, 2; 2, 5, 13)`). Etter U1 gir kommaformen en feilmelding med riktig skrivemåte. Bygd (`commands.rs`, `Layout::After(1)`):
  `Element(l; 2)`, `Element(M; 1, 2)`, `Del(l; 2)`, `Del(l; 2, 3)`, `Filtrer(l; x > 3)`, `Filtrer(l; k < 3, k)`, `Histogram(l; 4)`, `Histogram(grenser; frekvenser)`, `Punkter(xs; ys)`, `Forklaringsgrad(data; f)`. `Kombiner(l1, l2)` og `Zip` er uendret.
- **Løse punkter (forslag).** `Polylinje((1, 2), (3, 4), (5, 1))`, `Polylinje(A, B, (4, 1))` og `Forklaringsgrad((0, 1), (1, 3), (2, 4); f)` virker som `RegLin((0, 1), (1, 3), (2, 4))`; `Polylinje` leses av parseren som `Polylinje({…})`.
- **Histogram med to lister (E24, PLs valg 2026-12-16).** `Histogram(a; b)` leses som rådata `a` med klassegrensene `b`, eller som klassegrensene `a` med én frekvens per klasse i `b`. Uten ord brukes den lesningen som går: grupperte data krever én grense mer enn frekvenser, stigende grenser og ingen negativ frekvens; rådata krever stigende grenser og at alle verdiene ligger innenfor dem. Går begge, gis `geo.histogramAmbiguous` med begge skrivemåtene ferdig utfylt; motoren gjetter aldri. Ordet til slutt avgjør: `Histogram(a; b, rådata)` (også `data`) eller `Histogram(a; b, frekvenser)` (også `frekvensar` og `frequencies`; ordet for grupperte data er geo-sporets forslag). Ordet står etter komma, som andre valg etter semikolonet. Rådata utenfor grensene gir `geo.histogramOutside` i stedet for at verdier faller bort. Lesningen står fast etter inntastingen: et histogram uten ord er grupperte data, og velges rådata uten ord, legges `rådata` inn i definisjonen. Gjør en glider eller en liste med ny lengde formen ugyldig, er histogrammet udefinert; det bytter ikke til den andre lesningen (G1, P1, geo-sporets valg: gruppert inntasting står som skrevet, og en CAS-rad uten ordet følger objektet sitt). En CAS-rad som skrives på nytt, er ny inntasting og velger lesningen på nytt. «Kopier til grafikk» fra regnearket skriver alltid `frekvenser`.
- **A6 for listekommandoer.** Feil antall argumenter i `Sorter`, `Snu`, `Unik`, `Filtrer`, `Del`, `Element`, `Kombiner`, `Punkter`, `Histogram` og `Boksplott` (`Sorter(3, 1, 2)`, `Boksplott(1, 2, 3, 4)`), og et tall der det skal stå en liste (`Boksplott(3)`), gir `list.required`, ikke et uregnet kall.
- Ingen bakoverkompatibilitet: det finnes ingen lagrede filer. Gamle skrivemåter som blir overflødige, fjernes.

## Skrivemåter (bruker)
| Hva | Skrivemåte |
|---|---|
| Likningssett | `Løs(x + y = 2, x − y = 0)` |
| Velge ukjente | `Løs(a x + y = 2, x − y = 0; a, x, y)`. Uten `;` gjetter motoren stille. |
| Søkeintervall | som betingelse i settet: `Løs(sin(x) = 1/2, 0 <= x <= 2π)` (formen `x, a, b` fjernes) |
| NLøs | alias for `Løs` (A9, bruker 2026-12-15). Finner `Løs` ingen eksakt løsning, svarer den med et tallsvar merket ≈ og merknaden «ingen eksakt løsning funnet». Området gis som betingelse: `Løs(sin(x) = 0.5, 6 <= x <= 12)`. |
| Delt forskrift | `f(x) := x² − 1, x < −1; 1 − x², −1 <= x < 1; x² − 1, x >= 1` |
| Én bit (definisjonsmengde) | `f(x) := x², 0 <= x < 5` (uendret, én rad) |
| Rekke og sum | `Sum(k²; k, 1, 10)`. `Sum(1, 2, 3)` summerer tallene. Det samme gjelder `Produkt` og `Følge(2n + 1; 0 <= n <= 5)`. |
| Regresjon | punkter `RegLin((0, 1), (1, 3))`, kolonner `RegLin(0, 1, 2; 1, 3, 4)`, grad `RegPoly((0, 1), (1, 3), (2, 9); 2)` |
| Liste som verdi | `l := Liste(1, 2, 3)`. Ingen nakne komma-lister, som også beskytter mot desimalkomma. |
| Regning med lister (forslag fra implementer, ikke brukerens valg) | `{4, 5, 6}*10`, `{1, 2, 3} + 1`, `10 - {1, 2, 3}` og `{1, 2}^2` regner ledd for ledd. To lister regnes parvis (`{1, 2} * {3, 4}`), og ulik lengde gir `cas.listLength`. Samme regel for en liste med navn (`l*2`). Punktlister følger punktreglene. |
| Matrise | `Matrise(1, 2; 3, 4)` |
| Intervall (Q3, bruker 2026-12-15) | bare som ulikhet: `0 <= x < 5`, `x >= 3, x < 7`. Ulikheten er språket eleven oversetter bokens intervaller til. `x ∈ [a, b]`, `⟨a, b⟩` og `D_f = …` i inndata gir en feil med riktig form («Skriv 0 <= x <= 5»). Svar viser intervaller som ulikheter. |
| Vektor (Q3, Q4, bruker 2026-12-15) | `[3, 4]` og `[1, 2, 3]`, i inndata og i svar og PDF. `[[1, 2], [3, 4]]` er en matrise. Fra punkter: `Vektor(A, B)`; posisjonsvektoren: `Vektor(A)`. |
| Linje og plan i rommet (parameterlinje uten navn: brukerens valg 2026-12-15; resten forslag fra implementer, ikke brukerens valg) | Linje på parameterform: `l: (1, -2, 3) + t*[2, 0, 1]` (bare i rommet, bare uten parameterliste, og `t` må ikke være definert fra før) blir `l = Linje((1, -2, 3), [2, 0, 1])` og tegnes. Uten navn (`(1, -2, 3) + t*[2, 0, 1]`) blir den en linje med automatisk navn (`g`), som andre rader uten navn som viser noe (brukerens valg 2026-12-15). I 2D finnes ikke regelen, fordi `Linje` der tar to punkter. Bokens `(1, -2, 3) + t*(2, 0, 1)` gir `space.pointTimesNumber` med forslag om `[2, 0, 1]`. `Plan(P, [n])` er plan gjennom P med normalvektor n; `Plan(P, (a, b, c))` gir `space.pointAsNormal`. `Plan(3x - 2y + 6z = 5)` er et plan. |
| Punkt og vektor (Q5, Q8, bruker 2026-12-15) | notasjonen avgjør: `(a, b)` er et punkt, `[a, b]` en vektor. Punkt + vektor gir et punkt, tall · vektor gir en vektor (`2u`). `A + B` gir en feil. `B − A` gir hintet «Skriv Vektor(A, B)». `A*B` og `2A` gir en feil med forslaget `Vektor(A)`; `A − u` og `u + A` gir et punkt (Q12, bruker 2026-12-15). `A/2`, `−A` og `A^2` gir samme feil som `2A`, og `(A + B)/2` foreslår `Midtpunkt(A, B)` (orkestratorens valg 2026-12-15, følger av Q12). Appen regner bare i euklidsk rom, aldri affint (bruker). Vektorfunksjoner og den deriverte av en punktfunksjon er åpne (V23 i gjenstar). |
| Lengde mellom punkter (Q7, Q8, bruker 2026-12-15) | `AB`, der A og B er punkter, er lengden av linjestykket. Det gjelder også med O: ingen origo-regel, ingen unntak i motoren. Vektoren skrives `AB := Vektor(A, B)`; elevens egen definisjon av `AB` går foran lengden. For nummererte punktnavn brukes `Avstand(A1, B1)`. |
| Gangetegn mellom bokstaver (Q2 = B, bruker 2026-12-15) | `2x` er lov. Mellom to bokstaver kreves `*`; mellomrom teller ikke som gange (Q14, bruker 2026-12-15: god vane, og den samme som i Python). Unntak: én bokstav ganger x, y eller funksjonens egen variabel leses som produkt (`ax`, `kx`, `by`, `xy`, `kt` i `f(t) := a e^(kt)`), og π og e trenger ikke gangetegn (Q11, bruker 2026-12-15: `2πr`, `xe^x`, som B18). Andre ukjente navn med flere bokstaver gir en feil med rett-knapp: «Ukjent navn ab. Mente du a*b?». Innebygde funksjoner virker uten parentes og gangetegn (`sin x`, `x ln x`, `xsin(x)`). Står et ukjent ord alene foran `=`, foreslås `ord := …` (`spart = 5`). Et innebygd navn (`sqrt`, `ln`, `sin`, `e`, `π`) kan ikke få en verdi, verken med `=` eller `:=`; `=` gir `parse.reservedName`, også i grafikken (W21, forslag fra implementereren). Q16 (bruker 2026-12-15, bygget): unntaket gjelder også navn med indeks (`v_0 t`, `k_1 x`) og variabelen `Løs` og `LøsODE` løser for (`Løs(at^2 = 8; t)`, `k N(500 − N)`). |
| Desimalkomma i et par (A1/Q1, bruker 2026-12-15) | `(1200 + 0,45x)` gir et par og hintet «Tolket som et par. Mente du 0.45? Bruk punktum». Hintet kommer bare når sifferet foran kommaet står etter et regnetegn i samme del av paret. `(1, 2)`, `(1,2)` og `3*(1,2)` får ikke hint. Utvider O1 under. Q10 (bruker 2026-12-15): hintet gjelder også i `Løs` og sannsynlighetskommandoene når et tall som `0,5` står rett foran en bokstav eller tett inntil et annet tall (`Løs(0,5x = 30; x)`, `Binomisk(10,0,3,2)`), som ga stille feil svar. Bygget (forslag fra implementereren om grensen): hintet kommer også når de andre argumentene er skilt med «, » (`Binomisk(10, 0,3, 2)`, `Normal(0, 1, 1,96)`, `Normal(0, 1, -1,96)`) og for et tall alene etter et regnetegn i `Løs` (`Løs(x^2 = 2,25)`). Med semikolon mellom argumentene (`Normal(0; 1; 1,96)`) sier feilen «Bruk punktum» i stedet for å foreslå fem argumenter. |
| Tall der `kumulativ` står (E24) | Et tall som siste argument i en fordelingskommando avvises, i CAS, grafikk og regneark. `Binomisk(10, 0.3, 3, 4)` foreslår P(3 ≤ X ≤ 4) skrevet ut. `1` og `0` avvises også (`Binomisk(10, 0.3, 3, 1)`), men meldingen sier at kumulativ skrives sann eller usann og viser kallet med `sann` eller `usann` (PLs valg 2026-12-16, R6). |
| Regneark | følger Excel som før (`;` = argumentskille). Egen verden. |
| Tierpotens (B18, brukerens valg 2026-12-13) | skrives `2*10^(-3)`, og e-notasjon leses som det samme: `1e-8`, `2E3`, `2e-3`, `1.5e10`. Bare et tall direkte fulgt av `e`/`E` og et heltall med valgfritt fortegn, uten mellomrom. Svar og visning skriver `10^n`, aldri `e`. `2e`, `2e+x`, `e^2`, `2*e-3`, `2 e-3` og `xe-3` har Eulers tall; med en bokstav rett etter eksponenten (`2e3x`, `2e-3x`) er det heller ingen e-notasjon (forslag fra implementereren, samme regel som regnearkets formler). Raden og kalkulatoren sier fra at tallet er lest som en tierpotens («2e-1 = 2*10^(-1)», `cas.scientificReading`; implementererens forslag, E38 (14)). Regnearkets formler ber fortsatt eleven velge (`cell.exponent`). Heltall fra 10^15 i et CAS-svar står med tierpotens (`format::large_whole_in_powers`; forslag fra implementereren): numerisk modus gir `≈ 3.01*10^24`; eksakt modus gir `= 3.01*10^24` og `= 3*10^20` når mantissen har høyst ti gjeldende siffer, ellers står sifrene (`2^60`) med desimalverdien under. Bare visningen av svaret: `$n` og radene under regner med heltallet. |
| Manglende kommandoer (N7; navn og skrivemåter er forslag fra implementereren, ikke brukerens valg; at de bygges er brukerens valg i B23) | `Asymptote(f)` og `Asymptote(f; x)` gir en liste med likninger: loddrette `x = c` (stigende), så vannrette og skrå `y = …`, alle eksakte. Funksjonens definisjonsmengde gjelder (`f(x) := …, 0 <= x <= 5`). Rasjonale funksjoner, `e^x` og `ln` støttes. Uten avgrenset definisjonsmengde gir `tan`, `cot`, `sec`, `csc` og nevnere med `sin` eller `cos` en familie med heltallsparameter (`Asymptote(tan(x))` = `x = π/2 + k·π (k ∈ ℤ)`); hvert medlem nær null kontrolleres med de ensidige grensene, og er bare noen av dem asymptoter (`x/sin(x)`, hevet i 0), gir kallet `cas.asymptotePeriodic` (E62 (2), forslag fra sporet cas2). Har funksjonen ukjente tall (`(2x + a)/(x - 3)`), gir `Asymptote` `cas.asymptoteParameters`, som peker på `Grense(f(x); ∞)` (W21, forslag fra implementereren). `Tangent(1, f)` med ukjente tall i `f` gir `y = stigningstall·x + konstantledd`, hver faktorisert (`y = a*e^-k*(1 - k)*x + a*k*e^-k`; W21, forslag fra implementereren); med bare tall er formen som før. `Asymptote(h)` på et kjeglesnitt er som før. `Standardform(tall)` og `Standardform(tall; siffer)` skriver `a*10^n` med 1 ≤ \|a\| < 10; uten siffer må tallet ha endelig mange siffer, med siffer rundes det først (5 eller mer runder opp). Svaret får stå som `a*10^n` også på en rad med desimaltall; visningen ellers (B18) er uendret. `Typetall(liste)` gir alltid en liste (`{2}`, eller `{1, 2}` ved flere like hyppige). `NedreTrappesum(f; a, b, n)`, `ØvreTrappesum(f; a, b, n)` (også `OvreTrappesum`) og `Trapesmetoden(f; a, b, n)` (også `Trapessum`) tar n like brede deler (1 til 1000) og gir eksakt svar; variabelen kan stå først (`f; x, a, b, n`). Engelsk: `LowerSum`, `UpperSum`, `TrapezoidalRule`, `ScientificNotation`, `Mode`. Valgene står etter semikolon (U1): `Standardform(5, 2)` gir `parse.optionsSemicolon`. Areal mellom to grafer trenger ingen egen kommando: `Integral(abs(f(x) - g(x)); x, a, b)`. |

## A8: ett navn, én betydning (bruker, 2026-12-07)
Gjelder CAS-raden og kalkulatoren. Regnearket beholder Excel-navnene, men regner med den felles koden.
- **A1.** `Sum`/`Produkt` med semikolon er rekke (`Sum(k²; k, 1, 10)`). Uten semikolon summeres elementene (`Sum(1, 2, 3)`, `Sum(l)`).
- **A2.** `Min`, `Maks`, `Snitt`, `Median`, `Standardavvik` og `Varians` tar tall eller liste: `Maks(4, 2, 9)` = `Maks(l)`. Komma skiller alltid elementer (R2), så desimaler skrives med punktum overalt.
- **A3.** Samme betydning uansett store og små bokstaver. `max`, `min`, `sum` og `product` blir alias for kommandoene.
- **A4.** Trekantmedianen heter bare `Medianlinje`/`TriangleMedian`. `Median` er bare statistikk.
- **A5.** `Lengde` er bare geometrisk lengde. Antall elementer heter `Antall`. `Antall`, `Kvartil1` og `Kvartil3` finnes også for lister.
- **A6.** En form som ikke finnes, gir en feilmelding med riktig skrivemåte, aldri et stille uregnet kall. `Maks` er ikke funksjonsmaksimum (det er `Toppunkt`).
- **A7.** Én eier per regning: CAS eier eksakte svar, `setika-num` desimalsvar. Regnearket og rekkeutvidelsen i geo kaller den felles koden.
- Delte navn som er samme begrep på ulike objekter (`Tangent`, `Nullpunkt`, `Vektor`, `Avstand` osv.) beholdes.
- **Nynorske skrivemåter** (stedfortreder 2026-12-16 for `Løys`; utvalget er forslag fra sporet `cas`): der nynorsk har en annen vanlig form, godtas den som skjult alias (ikke foreslått i fullføringen): `Løys`, `NLøys`, `KLøys`, `LøysODE`, `NLøysODE`, `Botnpunkt`, `Skjering`, `GrafSkjering`, `SkjeringYAkse`, `Stiging`, `Følgje`, `Rekkje`, `Antal`, `Viss`, `Einingsvektor`, `GeometriskStad`, `InnskrivenSirkel`, `OmskrivenSirkel`. A-infinitiv (`Forenkla`, `Derivera`) er ikke tatt med.

Status (bygd 2026-12-07, A1–A7): `Sum`, `Produkt`, `Min`, `Maks`, `Snitt`, `Median`, `Kvartil1`/`Kvartil3`, `Varians`, `Standardavvik` og `Varians` (deler på n), `UtvalgStandardavvik` og `VariansUtvalg` (deler på n − 1) og `Antall` tar én liste eller flere ledd. Rekken skrives med `;` (`Sum(k²; k, 1, 10)`). Med komma er `Sum` summen av leddene, og `Sum(k^2, k, 1, 10)` gir feilen `error.list.seriesForm` med riktig skrivemåte.

**Brukerens valg O1 (E31, 2026-12-12).** Komma skiller fortsatt argumenter. CAS og kalkulatoren viser svaret og et klikkbart forslag når to tall i en slik kommando står tett rundt kommaet. `Sum(2,5, 4)` gir 11 og forslaget `Sum(2.5, 4)`. Etter klikk gir det 6.5. `Sum(2, 5, 4)` gir 11 uten forslag. Forslaget gjelder ikke komma inni lister, koordinater eller indeksgrenser etter semikolon, bortsett fra hintet for et par i tabellen over (A1, 2026-12-15).

## Delt forskrift: modell K2 (bruker)
Den delte forskriften hører til funksjonsdefinisjonen, som definisjonsmengden fra P1. `Node` i setika-cas endres ikke.

- **Lagring (forslag).** `Expr::Assign.domain: Option<Box<Expr>>` erstattes av `pieces: Vec<Piece>`, der `Piece { value: Expr, condition: Option<Expr> }`.
  - Én bit uten betingelse er en vanlig funksjon. Én bit med betingelse er P1.
  - Samme endring gjelder `Binding::Function` (geo) og `cas::engine::Definition` (api).
- **Kontroll ved inntasting (forslag).** Hver betingelse leses med `domain::bounds` til et intervall i parameteren. Intervallene sorteres. Overlapp gir en feil med egen `msg!`-kode. Hull er lov, og hullet ligger da utenfor definisjonsmengden.
- **Kommandoene deler opp per bit (forslag).** Hver kommando som støtter delt forskrift kjører per bit med bitens betingelse (samme vei som `keep_domain`/`restricted_solve` i dag), og slår svarene sammen.
  - `f(a)` velger biten der a ligger. Ligger a utenfor alle biter, gis `fn.outsideDomain`.
  - `Grense(f(x), x, a, −/+)` velger biten som grenser til a fra den siden. Uten side brukes begge sider, og svaret gis bare hvis de er like.
  - `Løs`/`NLøs`/`Nullpunkt`/`Topp`/`Bunn`/`Terrasse`/`Vendepunkt`/`Ekstremalpunkt` regnes per bit og slås sammen.
    Et knekkpunkt kan være topp- eller bunnpunkt når f er definert der (lukket ende hos én bit). Svaret følger samme regel for endepunkter som P1.
  - `Deriver(f)` gir en ny delt forskrift, derivert per bit. Knekkpunktene er ikke med, fordi det er elevens jobb å undersøke dem.
  - Bestemt `Integral` deles ved knekkpunktene. Ubestemt integral skjøtes med én felles konstant der intervallene henger sammen og funksjonen er kontinuerlig. Hull gir uavhengige konstanter. Ved sprang forklarer en melding hvorfor det ikke finnes en antiderivert gjennom spranget.
  - Grafen tegner hver bit med fylt eller åpen ring i endene.
  - Et uttrykk der f står inni noe annet (`f(x) + 1`, `2 f(x)`) løftes til en delt forskrift med operasjonen i hver bit. To delte forskrifter i samme uttrykk (`f(x) + g(x)`) deles på felles knekkpunkter.
  - En kommando som ikke støtter delt forskrift ennå, gir en tydelig melding, aldri et stille feil svar.
  - `Tangent(a, f)` bruker biten a ligger i. I et knekkpunkt finnes tangenten bare når bitene på hver side gir samme linje; ellers gis `cas.tangentBreak` (E42, forslag fra sporet `cas`).
- **Tangent gjennom et punkt** (E21, forslag fra sporet cas2):
  - `Tangent((x0, y0), f)` med punktet på grafen gir tangenten i punktet, som før. Ligger punktet utenfor grafen, er svaret tangentene gjennom punktet, etter stigende røringspunkt (`Tangent((0, -1), x^2)` = `y = -2*x - 1 ∨ y = 2*x - 1`). `Tangent(P, f, n)` gir tangent nr. n, som for en sirkel, og i grafikken blir hver tangent en egen linje (`Tangent(P, f, 1)`, `Tangent(P, f, 2)`), også fra tangentverktøyet.
  - Bare et endelig sett røringspunkter godtas. Ellers (`sin(x)`, eller en likning motoren ikke løser sikkert, som for `e^x` fra `(0, 2)`) gis `cas.tangentsFromPoint`, som ber eleven skrive x-verdien. Ingen tangent gir `cas.noTangentFromPoint`; et for stort nummer `cas.tangentNumber`.
  - En kurve gitt ved en likning i x og y (`c: x^3 + y^3 = 3x y`, også en sirkel skrevet som likning) har tangenten fra gradienten i punktet: `Tangent((3/2, 3/2), c)` = `y = 3 - x`, en loddrett tangent er `x = x0`. Et punkt utenfor kurven gir `cas.tangentOffCurve`, et punkt der kurven krysser seg selv eller har en spiss `cas.tangentSingular`. Tangenter fra et punkt utenfor en sirkel lages av geometrien som før.
  - `f(x) := Hvis(vilkår, a, b)` og `Hvis(vilkår, a)` med én ulikhet om parameteren er den samme delte forskriften i kommandoene som `a, vilkår; b, motsatt vilkår`. `f` alene i et uttrykk er `f(x)`, med definisjonsmengden og bitene (E42, forslag fra sporet `cas`). `Hvis(x > 0, x^2)` uten navn på en CAS-rad gir fortsatt `cas.ifUndecided`, som ber eleven gi funksjonen et navn.
- **≈ med parametere** (E85 (3), forslag fra sporet cas2): et svar med frie navn eller betingelser har også en desimalform når et tall i det blir desimaltall: `sqrt(2) a` ≈ `1.414*a`, `Løs(a x = sqrt(2); x)` gir `x = 1.414/a når a ≠ 0, {} når a = 0`, og periodiske løsninger får `k·6.283`. Betingelsene står i svaret (`x = -1.414*sqrt(a) når a ≥ 0, …`), også i det som lagres og eksporteres. I et dokument med desimalsvar står slike svar som desimaltall fra starten (`2 pi r` ≈ `6.283*r`). `x = sqrt(a)`, `x/2 + a` og funksjonsdefinisjoner har ingen ≈-knapp.
- **Visning (forslag).** Klamme med én rad per bit, i CAS-raden. Semikolon i inndata vises som ny linje.

## Avgjort etter gjennomgangen (bruker)
- U1: valgene står alltid etter semikolon i alle kommandoer (`Deriver(f; x)`, `Integral(f; x, 0, 1)`). Komma foran valgene gir en feilmelding med riktig skrivemåte.
- A8 tas før denne runden (se A8 over).
- Følger (bruker): egen kommando `Følge`, som U1. Eksplisitt `a(n) := Følge(2n + 1; n >= 1)`, rekursiv `a(n) := Følge(2a(n − 1), a(1) = 2; n >= 2)`, endelig `Følge(2n + 1; 1 <= n <= 5)` (vises som ledd), og uten valg n ≥ 1. Uten `Følge` er `a(n) := …, n >= 1` alltid en vanlig funksjon, og gjettingen av følger ut fra formen (F9) er fjernet. `Følge(e, n, a, b)` og den rekursive kommaformen er erstattet (bygd; feil gir `error.parse.sequence*` og `error.list.sequence*`).

## Avklart av brukeren 2026-12-12
- U1 gjelder der en kommando har valg. Skriv `Deriver(f; x)`. Se `semicolon.rs`.
- Biter kan ha parametre og symbolske grenser. Når grensene har verdi, brukes den til å velge bit.
- `Grense(f'(x); x, -1, -)` og motsatt side testes i `piecewise_commands.rs`.
- Uten `Følge` er `a(n) := 2n + 1, n >= 1` en funksjon med reell definisjonsmengde.
- `Løs` og `NLøs` er samme kommando. En betingelse (`Løs(x³ − x = 0.2, x >= 0.5, x <= 2)`) gir det samme som intervallformen (`u1_solve.rs`, `solve_numeric.rs`). Et tallsvar uten eksakt løsning har merknaden «ingen eksakt løsning funnet» og vises med 12 siffer. Et søk uten treff er en feil, ikke `{}`; `{}` gis bare når en eksakt metode har vist at det ikke finnes løsning.

## Akseptkontrakt (forslag)
Eksamensoppgavene om kontinuitet i gap-settet skal kunne løses slik eleven gjør det for hånd: definer f, ta ensidige grenser, sett dem lik og løs. Det gjelder r1-eks-2026h-d2-o2a, r1-eks-2025h-d2-o2b-ab, r1-eks-2025h-d2-o2b-ck, r1-eks-2025v-d2-o3 og s1-eks-26h-d2-2. Bare uttrykkene står i testene, aldri oppgavetekst.

## Porter (forslag)
- Bølge 1 inneholder en test som kjører hver kommando i `COMMANDS` på en f med to biter. Den skal enten regne riktig eller gi meldingen om manglende støtte, aldri et stille svar.
- Gap-settet skrives om mekanisk til ny syntaks før bølge 1 flettes inn. Porten er at `vaar_svar` er uendret for hele settet.
- Tester for skrivemåter som fjernes, skrives om, de slettes ikke. Det gjelder F21 og trig på intervall.
- E2e for de berørte filene kjøres på dagens main før parseren endres, som grunnlinje.

## Rekkefølge (forslag)
Delte filer har én eier per bølge (CLAUDE.md). Parseren og `Expr` er delt av alt, så de bygges først av én agent.
1. **Bølge 1, én agent, i to steg etter hverandre.** Steg 1a er parser, AST, lagring, visning og porten for kommandoer. Steg 1b er kommandoenes argumentformer, hjelpetekster og gap-sakene.
   - parser og AST: `;`-grupper i kall og definisjoner, `Piece`, `Liste(…)`, `Matrise(…)`, kontroll av overlapp
   - lagring i `Binding`/`Definition`, visning med klamme
   - hjelpetekster og eksempler skrives om
   - kommandoer som får ny argumentform: `Løs`/`NLøs` uten intervall og startverdi, `Sum`/`Produkt`/`Følge` med `;`, regresjon
2. **Bølge 2, parallelt:**
   - **A.** Delt forskrift i CAS-kommandoene: evaluering, Grense, Løs og punktkommandoer, Deriver, bestemt Integral, løfting.
   - **B.** Delt forskrift i grafen og CAS-radene: tegning, ringer, punktsøk.
   - **C.** Likningssett: `når a ≠ −1`-betingelser (L5) og visning med klamme (L2).

## Likningssett med parameter: casedrøfting (bruker, 2026-12-07, «ja for nå»)
- `Løs` på lineære sett med parametre gir generelt svar og unntakstilfellene i `når`-form: `{x = 2/(a+1), y = 2/(a+1)} når a ≠ −1`, `{} når a = −1`. Nullrader (`0 = a − 2`) gir `{} når a ≠ 2` og løsningen med fri ukjent når a = 2.
- Fri ukjent vises uttrykt ved den andre ukjente (`x = 2 − y`), ikke med ny parameter t.
- Ikke-lineære sett: bare der unntaksverdiene kan finnes eksakt, ellers melding som i dag.
- Bygget i `crates/setika-cas/src/solve/cases.rs`: tilfellene danner en oppdeling (`a = 2`, så `a ≠ 2 og b = 1`), frie ukjente er de siste i rekkefølgen etter `;`, maks 24 tilfeller (ellers melding `cas.tooManyCases`). Ikke-lineære sett får unntakstilfeller bare for divisorer med eksakte røtter; ellers står bare betingelsene som før.

### Visning og én likning (bruker, 2026-12-07; utført)
- Svar med flere tilfeller (ulike betingelser, alle med `når`) vises i latex som klamme med én rad per tilfelle (`cases_block` i `setika-expr/src/latex.rs`, brukt av `condition.rs`). Teksten (`answer`) har fortsatt én linje. Flere løsninger under samme betingelse (`x = -√a når a ≥ 0, x = √a når a ≥ 0`, hver for seg slik at `Element($1, 2)` er forutsigbar) og unioner (`x = 0, x = √a når a ≥ 0`) er ikke tilfeller og vises som før.
- Produkt og kvotient av røtter vises under én rot når det er en ekvivalens (`sqrt(2)*sqrt(E/m)` som `sqrt(2*E/m)`, `sqrt(p)/sqrt(q)` som `sqrt(p/q)`): alle radikander i telleren er positive konstanter eller oppgitt ≥ 0, i nevneren > 0. Faktorer som ikke er røtter (`2`, `1/3`) blir utenfor. Bare visning (`joined_roots` i `condition.rs`), per løsning.
- Alle verdier er løsning: vises som `x ∈ ℝ` for én ukjent og `x, y ∈ ℝ` for flere (kallet `Alle(x, y)`, `condition::ALL`), også med betingelse og for `Løs(x = x)` og `Løs(x^2 + 1 > 0)`.
- Én likning får full casedrøfting som et sett bare med nøyaktig én parameter, lineær i den ukjente og uten definisjonsbetingelser på den (`Løs(a x = a; x)`; `parametric::linear_cases`, brukerens valg). Med flere parametre (`Løs(p V = n R T; T)`) gis det generelle svaret med betingelser som før. Likningssett drøftes alltid fullt. Unntak (forslag fra sporet `cas`, 2026-12-16, E35): blir likningen `0 = 0` for bestemte parameterverdier mens en rot fortsatt gjelder der (`Løs(a x^2 + b x = 0; x)`: `x = 0` uten vilkår), får svaret grenen `x ∈ ℝ når a = 0 og b = 0`, ellers ser `x = 0` ut som hele svaret, også etter `Bytt`. Gjelder ingen rot der (`y = a x + b`, `E = m v^2/2`), sier betingelsene alt og formelen står som før (`parametric::identity_cases`). `Bytt` inn i en slik gren gir bare `x ∈ ℝ`.
- Sum med nøyaktig to ledd der det første er negativt og det andre positivt, skrives med det positive først i svar (`2 − y`); gjort i `convert::to_expr`, ikke i `Node`. Summer med flere ledd beholder rekkefølgen.

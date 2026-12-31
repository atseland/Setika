# Kjeglesnitt og 3D

## Kjeglesnitt

### Inntasting

En likning av andre grad i `x` og `y` blir et **kjeglesnitt**: `x^2/9 + y^2/4 = 1`, `y^2 = 4x`,
`x y = 1`, `x = y^2` og generelt `a x^2 + b x y + c y^2 + d x + e y + f = 0` (frie bokstaver blir
glidere; `e` er Eulers tall). Undertypen (sirkel, ellipse, hyperbel, parabel eller utartet: to
linjer, én linje, ett punkt, ingen punkter) følger verdiene og kan skifte når en glider dras.
Undertypen avgjøres av koeffisientene slik eleven skrev dem: en liten koeffisient nulles aldri, så
`x^2 + 0.00000000001y^2 = y` er en ellipse, ikke en parabel (#103). Bare avrundingsrester
(`0.1y^2 + 0.2y^2 - 0.3y^2`) regnes som null. Drukner en koeffisient i avrundingen, ganges likningen
ut på nytt i eksakte brøker når tallene i den er rasjonale (#219). Er kurven dreid og den minste
egenverdien så liten at flyttallene ikke kan skille den fra null, blir det ingen kurve, og raden sier
«Ikke definert»: heller ingen kurve enn en gal.

Nær en berøring, en asymptote eller to parallelle linjer kan ikke flyttallene avgjøre om kurvene
møtes, eller hvor. Da avgjør likningene slik de er skrevet, regnet i eksakte brøker
(`setika_cas::exact_crossings`): `y = 1.0000000000000001` møter ikke `x^2 + 4y^2 = 4`, og to
møtepunkter får hver sitt punkt samme hvor tett de ligger. Det gjelder linjer, sirkler og to
kjeglesnitt av alle slag, også `Linje(A, B)`, `Sirkel(A, r)` og `Parabel(F, y = 1)` med navngitte
punkter. Med røtter, π eller logaritmer i koeffisientene regnes det med 1000 biter. Kan heller ikke
det skille en berøring fra to tette punkter, kommer punktet fra flyttallene, og raden sier at det er
funnet numerisk (`cas.searchedPoints`). Figurer uten kjent likning har bare flyttallene.

Likningen kan få et navn med kolon, `k: x^2/16 + y^2/4 = 1`, og navnet brukes i kommandoer:
`Skjæring(k, y = x/2 + 1)`. Argumenter kan skrives rett inn i alle kommandoer i planet:
`Parabel((1, 4), y = 2)`, `Skjæring(Linje(A, B), Sirkel(C, 2))`. Har kommandoen skrevet inni flere
løsninger, sier raden at eleven må velge (`geo.nestedAmbiguous`), også i mål som
`Stigning(Tangent(P, c))`; appen velger aldri for eleven, og sier ikke at noe ikke møtes.

En bue skjærer som sirkelen sin, begrenset til buen. Følger to buer, eller en bue og en graf, samme
sirkel, avgjør delen på buen: ingenting felles, bare en ende, eller en strekning uten et bestemt punkt.

Eksplisitte grafer som `y = x^2 - 4` er fortsatt **grafer**, med nullpunkter, ekstremalpunkter og
forslag. Kommandoene for brennpunkt, aksepunkt, akser og de andre virker likevel på dem.

### Andre likninger i `x` og `y`

Kurven spores der `venstre − høyre` skifter fortegn. `(y - x^2)^2 = 0` og `abs(y - x) = 0` gjør
aldri det, så likningen deles i faktorer (`setika-geo/src/graph/factors.rs`) som tegnes hver for seg,
uten potensen og absoluttverdien. Tegning, treff, `PunktPå`, ulikheter og flater i 3D bruker de samme
delene, og en likning uten noe å ta bort går den vanlige veien.

- **Definisjonsmengden følger med.** Motoren faktoriserer bare uttrykk som har en verdi overalt. Ellers
  deles bare det eleven har skrevet som et produkt, og hver del tegnes bare der resten har en verdi:
  `sqrt(x)*(y - 1)^2 = 0` har ingen punkter for x < 0.
- **Ulikheter** får bare den randen som skiller noe: `(x - y)^2 >= 0` gjelder overalt og får ingen
  strek, `(x - y)^2 > 0` får en stiplet. I en sammensatt ulikhet er bare randen til de strenge delene
  stiplet: `y <= 2x + 1 og y > x^2 - 3` har en heltrukket linje og en stiplet parabel.
- **Det som ikke kan deles**, som `cos(x - y) = 1`, får merknaden `cas.undrawnSolutions`. Den kommer når
  et søk nær origo finner et nullpunkt uten fortegnsskift. Søket er uavhengig av utsnittet, så en vanlig
  kurve utenfor det får ingen merknad. Det er numerisk: en løsning langt fra origo, eller et enkeltpunkt
  ved siden av en kurve som tegnes, meldes ikke.

### Kommandoer

| Norsk | Engelsk | Gir |
|---|---|---|
| `Ellipse(F1, F2, a)`, `Ellipse(F1, F2, P)` | samme | ellipsen med stor halvakse `a`, eller gjennom `P` |
| `Hyperbel(F1, F2, a)`, `Hyperbel(F1, F2, P)` | `Hyperbola` | hyperbelen med halv hovedakse `a`, eller gjennom `P` |
| `Parabel(F, g)` | `Parabola` | parabelen med brennpunkt og styrelinje |
| `Kjeglesnitt(A, B, C, D, E)` | `Conic` | kjeglesnittet gjennom fem punkter |
| `Brennpunkt(k)` | `Focus` | brennpunktene |
| `Aksepunkt(k)` | `AxisPoint` | endepunktene på aksene (ellipse: storaksen først) |
| `Asymptote(k)` | samme | asymptotene til en hyperbel |
| `Styrelinje(k)` | `Directrix` | styrelinjene |
| `Akse(k)` | `Axes`, `Axis` | symmetriaksene |
| `Eksentrisitet(k)` | `Eccentricity` | eksentrisiteten |
| `Sentrum(k)` | `Center` | sentrum |
| `Tangent(P, k)` | samme | tangentene fra `P`, nummerert med klokka om kurven, eller tangenten i `P` når den ligger på kurven |
| `Polarlinje(P, k)` | `Polar` | polarlinjen |
| `Skjæring(g, k)`, `Skjæring(k, m)` | `Intersect` | opptil to punkter med en linje, fire mellom to kjeglesnitt |
| `PunktPå(k, t)` | `PointOn` | punkt på kurven, kan dras langs den |

En kommando uten nummer lager de løsningene som finnes; `Brennpunkt(k, 2)` velger én, og et nummer kurven ikke har, gir en melding, ikke en tom rad
(`Construction::missing_answer`). Linje mot
kjeglesnitt nummereres langs linjen. To kjeglesnitt nummereres etter `x`, så `y`; bytter antallet
mens noe dras, kan et nummerert punkt hoppe til et annet.

Verktøyene Ellipse, Hyperbel, Parabel og Kjeglesnitt gjennom fem punkter ligger i verktøykolonnen i 2D.

### Visning

CAS-raden viser standardformen, med brøker når alle tallene er det (også for dreide kurver med
rasjonale akser: `x y = 1` vises som `(x + y)^2/4 - (x - y)^2/4 = 1`). Menyen på raden bytter til
generell form og tilbake; valget lagres med dokumentet. Kurvene tegnes fra parametriseringen, ikke
sporet i et rutenett, så ellipsen er lukket og hyperbelen har to adskilte grener. Asymptoter
tegnes når de lages med `Asymptote`.

## 3D

### Nøstede kommandoer

Argumenter i rommet kan selv være kommandoer: `Skjæring(Plan(A, B, C), Linje(D, E))`,
`Kule(Midtpunkt(A, B), 2)`, `Volum(Kube(A, B))`, `Avstand(P, Plan(A, B, C))`. De indre objektene
lages ikke som egne objekter, men punktene i dem er foreldre, så alt følger med når de dras.

### Kuler, sentrum og avstand

`Midtpunkt(kule)` og `Midtpunkt(sirkel)` i rommet er sentrum, som et punkt i figuren.
`Sentrum(…)` i rommet gjelder bare kule og sirkel; for en linje eller et linjestykke gir den samme
feil om argumentene som i planet (`space/command.rs` `centre_name`).

`Avstand` med en kule måler til kuleflaten: punkt `|d − r|`, linje og plan 0 når de treffer kulen,
og mellom to kuler 0 når flatene møtes, ellers avstanden mellom flatene (også når den ene ligger
inni den andre).

`Skjæring` mellom en kule og et tangentplan er punktet de har felles. Objektet er en sirkel (`Circle3`) som viser et
punkt så lenge planet tangerer (`GeoObject::shown_kind`); flyttes planet, er det en sirkel igjen. Sirkelen to kuler har felles,
lages ikke; raden sier det (`space.twoSpheres`), eller at kulene er like eller ikke møtes.

### Eksakte svar i rommet

Figuren regner med flyttall. `setika_geo::exact_space` leser den samme figuren på nytt med eksakte tall: et punkt, en
linje, et plan, en kule, en sirkel, en mangekant eller et legeme er tallene det er bygd av, enten det har navn, er
skrevet rett inn i kallet eller er laget av en annen kommando. Koordinater, likninger, avstander og størrelser regnes av
denne formen, og svaret er eksakt bare når det også stemmer med figuren. Kan noe av det ikke regnes eksakt, står
svaret med svarrundingen og ≈. Skriv ikke en egen eksakt regel for ett par av figurer; gi figuren en form der. CAS-raden
(`cas/rows/exact_space.rs`) og `Skjæring` i figuren bruker samme leser.

`Skjæring` avgjør med de eksakte tallene det flyttallene ikke kan: om to figurer berører hverandre, om et treff på en
kurve er innenfor grensene i mengden, og om alle tre koordinatene finnes der. Lar det seg ikke avgjøre, er objektet
udefinert med `space.crossingTooClose`, også inne i et annet kall; «skjærer ikke» sies bare når det er avgjort.

En kurve kan ha mange punkter felles med det andre. Da er raden som i planet: ett objekt per punkt, med nummeret i
kallet, og raden eier dem alle. Får kallet flere løsninger mens en glider eller et punkt dras, lager økta dem for radene
uten nummer, i planet og rommet (`cas/rows/groups.rs::add_missing_solutions`), og en rad som ikke hadde noen løsning da
den ble skrevet, tegnes når den får en (`sync_solutions`). Punktene er eksakte når parameteren er løsningen av en
likning (`space/crossing.rs::exact_point`), og om koordinatene finnes der, avgjør CAS av uttrykkene slik de er skrevet:
`(t^2 - 2)/(t^2 - 2)` har et hull i `sqrt(2)`.

### Parameterframstilling

En linje kan skrives `P + t*v`, eller som likning (D402): `(x, y, z) = P + t*v`, `[x, y, z] = …`, `X = P + t*v` og
`{x = 1 + t, y = 2 + 3t, z = 3 + t}`, med navn foran (`l: …`) eller uten. Det samme gjelder i planet med to
koordinater (agentens forslag). Alle blir `Linje(P, v)` før raden regnes (`cas/rows/parameter_line.rs`), så linjen
tegnes og måles som andre linjer, og raden viser den med parameteren eleven skrev. I likningene kan høyresiden være et
hvilket som helst uttrykk av punkter, vektorer og tall som er lineært i parameteren slik det er skrevet (`A - t/2*v`).

Grensene er valgt så noe annet aldri blir en gal linje (agentens forslag):

- **Nøyaktig én ukjent.** To parametre er et plan og en koordinat som mangler, er ukjent, ikke null; begge står som
  likningen eleven skrev, uten figur. Det gjør også `t^2/t`, som ikke er definert for alle `t`.
- **Parameteren er definert fra før:** raden gir ett punkt, med merknaden `row.parameterDefined`. `P := A + t*v` med
  en glider `t` er et punkt eleven flytter, og får ingen merknad.
- **Ulikt antall koordinater** på de to sidene gir `row.coordinateCount`.
- **Uten klammer** (`x = 1 + t, y = 2, z = 3 - t`) gir `row.parameterBraces`, og en definisjonsmengde etter linjen gir
  `row.parameterDomain` med vektorfunksjonen `r(t) := …, 0 <= t <= 2`, som har definisjonsmengden med seg. Begge har
  en rett-knapp.

Raden husker likningen: `Bytt(l; t = 2)` gir punktet for `t = 2`, og i rommet er `l` alene og i `Løs` likningen
(`with_equations`). I planet er navnet likningen i `x` og `y`, som for andre linjer (D376).

### Mangekanter og grunnflater

Reglene for en mangekant er de samme som i planet (L3-G-4): krysser sidene hverandre, finnes det ikke noe areal, og
et prisme eller en pyramide over den er ikke definert. Kryssingen avgjøres i planet hjørnene ligger i. Hjørnene må
ha et felles plan, og feilen sier det når de ikke har det (`setika_geo::corner_fault`). Er koordinatene avrundet
(`0.333` og `0.667`), får hjørnene ligge så langt fra planet som en halv siste siffer flytter dem (agentens forslag):
elever skriver av avrundede svar, og hele tall, brøker og røtter må stemme helt.

### Punkt eller vektor

`(1, 2, 3)` er et **punkt**. `Vektor(1, 2, 3)` (og `Vektor((1, 2, 3))`) er **vektoren** fra origo.
Menyen på raden bytter mellom de to («Gjør om til vektor» / «Gjør om til punkt»). Byttet avvises
når noe bygger på objektet slik det er.

### Kameraet

Musehjulet og klyp zoomer mot pekeren: stedet under pekeren, i planet gjennom midten av boksen,
står i ro (`zoomToward` i `ui/src/space/camera.ts`, agentens valg). Knappene og tastene zoomer om
midten.

Kameraet lagres med dokumentet (`views.view3d` i `.setika`): `target` er midten av boksen, og
`distance` er `6,6 ·` halve sidekanten. `cameraSaved` skiller et lagret kamera fra formatets
standardverdier. Å snu på visningen gjør ikke dokumentet ulagret. Dokumenter uten lagret kamera starter i
utgangsvisningen.

### Eksport og utskrift

Arkiv → Eksporter har «3D-grafikk» som visning: PNG i 1×, 2× eller 4×, valgfritt med
gjennomsiktig bakgrunn, og kopi til utklippstavlen. Bildet bruker det lyse temaets farger og
kameraet slik det står. SVG finnes bare for grafikkvisningene. Utskriftsvisningen tar med
3D-bildet når 3D-panelet er fremme.

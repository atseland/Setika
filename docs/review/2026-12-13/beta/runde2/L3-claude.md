# L3 geometri, grafikk og 3D: Claude (Opus 5.5), runde 2

Grunnlag: `main` på 3022a5ca (samme kode som e0e2b101 for L3). Eksperimentene kjørte mot `Session` fra et eget crate i `/tmp/skolecas-beta-r2/L3-claude/exp` (samme tolk som i runde 1: `in`, `move`, `slider`, `undo`, `show`, `draw`, `tool`, `space`, og nå tid per kommando med `T=1`). Sampleren ble kjørt direkte med `/tmp/skolecas-beta-r2/L3-claude/samp`. CAS-radene gikk gjennom `cargo run -q -p skolecas-api --example gap_runner`. Skriptene ligger som `t*.txt` og `c1.jsonl` i samme mappe. Tidsmålinger er fra et release-bygg av tolken (`target/release/l3exp`) med mindre annet står.

R-GEO-rettingene som er prøvd: `tidy_coordinates` (L3-C-2), toleransen i `same_graph` (L3-C-6), `crosses_itself`/`polygon_area` (L3-G-4), `exact_crossings`/`numeric_beside_exact` (L3-G-2), `clip_segment` (L3-C-1) og avstandene i 3D (L3-G-1).

### L3-C-1: Flyttallsstøy vises fortsatt i linjelikninger, tall og punkter nær origo (L3-C-2 er bare delvis rettet)
- Alvor: viktig
- Hvor: 2D, algebrafeltet, etikettene og CAS-rader med figurobjekter, alle språk
- Gjenskaping: `A=(1,0)`, `O=(0,0)`, `C=Roter(A,O,90°)`, `D=Roter(C,O,90°)`, `g=Linje(A,D)`. Eller `B=Roter(A,O,180°)`, `M=Midtpunkt(A,B)`, `d=Avstand(M,O)`, `s=Stigning(Linje(A,B))`, `n=Avstand(B,Linje(O,A))`.
- Observert: `g: y = 6.123233996·10^-17`, `M = (0, 6.123233996·10^-17)`, `d = 6.123233996·10^-17`, `s = -6.123233996·10^-17`, `n = 1.224646799·10^-16`. `Midtpunkt(E, Roter(E,O,180°))` med `E=Roter((2,1),O,90°)` gir `(-1.110223025·10^-16, 0)`. Det samme står i CAS-raden `Midtpunkt(A,B)` og `Linje(A,B)`, både eksakt og numerisk.
- Forventet: `y = 0`, `(0, 0)`, `0`. Å rotere et punkt to ganger 90° eller 180° og trekke en linje er en vanlig oppgave i 1T og 1P.
- Bevis: [kjørt] `t2.txt` og `printf "in A=(1,0)\nin O=(0,0)\n…" | target/release/l3exp`, `c1.jsonl` (sakene `m1`, `m2`). [kode] `crates/skolecas-api/src/format.rs:167-174`: `tidy_coordinates` skjuler en komponent bare relativt til den største i samme punkt. Når begge er støy (midtpunktet), er den største selv støy, og ingenting skjules. Linjelikninger, tall (`Avstand`, `Stigning`) og koeffisienter går ikke gjennom funksjonen.
- Forslag: rett ved kilden (eksakte sin/cos for multipler av 90° i `Roter`, og fjern støy fra rotasjonsmatrisen), i stedet for i visningen. Alternativt: en felles absolutt støygrense i visningen av punkter, koeffisienter og tall som er avledet fra konstruksjonen.
- Sikkerhet: høy

### L3-C-2: Tangering mellom graf og sirkel med desimalradius gir to nesten like punkter eller støy (L3-G-2-rettingen virker bare med «pene» tall)
- Alvor: viktig
- Hvor: 2D og CAS-rader, `Skjæring(f, sirkel)`
- Gjenskaping: `g(x)=x^2`, `k=Sirkel((0,0.7),0.7)`, `Skjæring(g,k)`. Eller `k2=Sirkel((0,1.3),sqrt(1.05))`, `Skjæring(g,k2)`.
- Observert: For `k`: tre punkter, der berøringspunktet i origo vises som `B = (-1.224744871·10^-8, 1.5·10^-16)`. Med `GrafSkjæring(g,k,i)` finnes fire punkter: `(±1.224744871·10^-8, 1.5·10^-16)` og `(±0.632455532, 0.4)`. For `k2`: fire punkter, to par som skiller seg i 8. siffer: `(-0.8944272007, 0.8000000173)` og `(-0.8944271813, 0.7999999827)`. `Skjæring` lager bare nummer 1 og 3. Med `Sirkel((0,7/10),7/10)` er svaret riktig og eksakt (`(-sqrt(10)/5, 2/5)`, (0, 0), …).
- Forventet: (0, 0) og (±√10/5, 2/5) for `k`, og to berøringspunkter (±2/√5, 0.8) for `k2`.
- Bevis: [kjørt] `t5.txt`, `t6.txt`, `c1.jsonl` (sakene `tan1`–`tan4`). [kode] `crates/skolecas-geo/src/graph.rs`, `circle_equation`: `num(radius * radius)` kvadrerer i flyttall før tallet gjøres eksakt. 0.7·0.7 = 0.48999999999999994, så dobbeltroten blir to komplekse røtter, og bare det numeriske søket står igjen. Kjeglesnitt skrevet som likning (`x^2/4+(y-0.3)^2=1`) er ikke rammet.
- Forslag: lag `literal(radius)` og kvadrer det symbolsk, og bruk de opprinnelige uttrykkene for sentrum og radius når de finnes. Slå sammen numeriske punkter som ligger nærmere hverandre enn søkets toleranse.
- Sikkerhet: høy

### L3-C-3: Like grafer skrevet på ulik form gir 50 skjæringspunkter (2^x og e^(x·ln 2))
- Alvor: blokker
- Hvor: 2D og CAS-rader, `Skjæring(f, g)`
- Gjenskaping: `f(x)=2^x`, `g(x)=e^(x*ln(2))`, `Skjæring(f,g)`. Det samme gjelder `1.05^x` mot `e^(x*ln(1.05))` og `10^x` mot `e^(x*ln(10))`.
- Observert: 50 punkter blir laget, for eksempel `A = (-9.986455545, 0.0009857739346)` og `B = (-9.955496791, 0.001007156231)`, tett i tett langs grafen. Uten feil eller varsel. I CAS gir `Løs(f(x)=g(x))` riktig `{x ∈ ℝ}`, mens `Skjæring(f,g)` i neste rad lager de 50 punktene.
- Forventet: meldingen `geo.sameGraphs` («grafene faller sammen»), slik `(x+1)^2` og `x^2+2x+1` allerede får. Å skrive en eksponentialfunksjon på formen e^(kx) og vise at grafene er like, er en standardoppgave i R1 og S1 (vekstfaktor og vekstrate).
- Bevis: [kjørt] `printf "in f(x)=2^x\nin g(x)=e^(x*ln(2))\nin Intersect(f,g)\nshow\n" | target/release/l3exp` (50 punkter). [kjørt] `gap_runner` med saken `e1` (`owns` 50, `Løs` gir `{x ∈ ℝ}`). [kode] `crates/skolecas-geo/src/input.rs:653-664`: `same_graph` kalles bare fra `nothing_in_range`, altså bare når søket ikke fant noe. Her finner det numeriske søket fortegnsskifter i avrundingsstøyen. Avviket mellom `powf` og `exp(x·ln 2)` er også større enn 64 ulp, så `same_graph` ville uansett svart nei. Jeg har ikke kjørt koden fra før R-GEO, så jeg vet ikke om dette er en regresjon. Rettingen av L3-C-6 dekker det i alle fall ikke.
- Forslag: sjekk `same_graph` (eller CAS-svaret «alle x») før punktene lages, ikke bare når søket er tomt. Bruk en relativ toleranse på omtrent 1e-12 i stedet for 64 ulp.
- Sikkerhet: høy for observasjonen, middels for alvoret (punktene er mange og ser rare ut, men hvert av dem vises som et ekte skjæringspunkt)

### L3-C-4: Det går tregt å dra når en skjæring mellom graf og sirkel avhenger av punktet (ny symbolsk løsning ved hver omregning)
- Alvor: viktig
- Hvor: 2D, draing av sentrum eller glider for en sirkel med `Skjæring(f, k)`
- Gjenskaping: `f(x)=x^3-2x` (eller `0.3x^5-x^3+x`), `M=(0,0)`, `k=Sirkel(M,2)`, `Skjæring(f,k)`, og dra M.
- Observert: i release-bygg (Mac mini M5 Pro) tar hver omregning ved draing 47–66 ms for tredje- og fjerdegradspolynomer, og 180 ms for `0.3x^5-x^3+x`. Uten skjæringen tar et dra 0,5 ms. I debug-bygg tar hvert dra 908 ms, som er tre ganger tidsgrensen på 300 ms. `sin(x)+x^2/4` er rask (4 ms), fordi motoren gir opp straks.
- Forventet: flytende draing. På en vanlig lærer-PC med Windows, og i webappen, blir dette trolig to til tre ganger tregere, altså 5–10 bilder per sekund.
- Bevis: [kjørt] `T=1 target/release/l3exp < t12.txt` og `T=1 target/debug/l3exp < t11.txt`. [kode] `crates/skolecas-geo/src/graph.rs`, `exact_crossings`: `with_time_limit(300 ms, …)` kjøres ved hver omregning og for hvert `GrafSkjæring`-objekt. Det er ny oppførsel fra R-GEO, siden sirkler og kjeglesnitt før bare hadde det numeriske søket.
- Forslag: bruk bare det numeriske søket under draing, og gjør den eksakte kontrollen når draingen slutter. Alternativt kan svaret mellomlagres per definisjon og verdi, slik at alle punktene fra samme `Skjæring` deler én løsning.
- Sikkerhet: middels (målt på Mac, ikke på Windows eller i nettleseren)

### L3-C-5: En mangekant med gjentatt hjørne regnes som «krysser seg selv» (regresjon fra L3-G-4-rettingen)
- Alvor: mindre
- Hvor: 2D og CAS, `Mangekant` skrevet inn
- Gjenskaping: `A=(0,0)`, `B=(4,0)`, `C=(4,3)`, `p=Mangekant(A,B,C,A)`, `Areal(p)`. Eller i CAS: `Areal(Mangekant((0,0),(4,0),(4,3),(0,0)))`. Eller `Mangekant(A,B,B,C)`.
- Observert: CAS gir «mangekanten krysser seg selv, så arealet er ikke entydig». I 2D vises `?`, og mangekanten får ingen verdi. Før R-GEO ga `signed_area` 6, fordi kanten A→A ikke bidrar.
- Forventet: 6. Den som er vant til GeoGebra, avslutter ofte en mangekant med første punkt.
- Bevis: [kjørt] `t3.txt`, `c1.jsonl` (saken `p1`). [kode] `crates/skolecas-geo/src/geom.rs:254-272`: kanten (C, A) og kanten (A, B) regnes ikke som naboer når siste hjørne er likt det første, og de deler A. Verktøyet lukker uten å gjenta punktet (`tools/session.rs`, `closes`), så dette gjelder bare innskrevne mangekanter.
- Forslag: fjern hjørner som er like naboen sin (også siste mot første) før `crosses_itself`.
- Sikkerhet: høy

### L3-C-6: Arealet av en kryssende mangekant blir «?» uten forklaring i 2D, også etter draing
- Alvor: mindre
- Hvor: 2D, algebrafeltet (`a=Areal(p)`) og mangekantens egen verdi
- Gjenskaping: `A=(0,0)`, `B=(4,0)`, `C=(4,3)`, `D=(0,3)`, `r=Mangekant(A,B,C,D)`, `ar=Areal(r)`, og dra C til (0, −3).
- Observert: `ar` blir `?` uten feilkode, og `r` mister verdien. Meldingen `geo.polygonCrosses` kommer bare i CAS-rader (`cas_rows.rs:1126`).
- Forventet: samme forklaring som i CAS, slik GPT foreslo i L3-G-4 («også etter drag»).
- Bevis: [kjørt] `t3.txt`. [kode] `crates/skolecas-geo/src/compute/measure.rs:31-32` gir `None` uten grunn.
- Forslag: la objektet få en feil (`geo.polygonCrosses`) når arealet er udefinert fordi mangekanten krysser seg selv.
- Sikkerhet: høy for observasjonen. Middels for hvordan UI-et viser `?` (ikke sett i appen).

### L3-C-7: Vinkelen mellom to linjer går ikke i 2D, verken skrevet eller med verktøy
- Alvor: viktig
- Hvor: 2D og CAS, `Vinkel(l, m)` og vinkelverktøyet
- Gjenskaping: `l=Linje((0,0),(1,1))`, `m=Linje((0,0),(1,0))`, `Vinkel(l,m)`. Eller vinkelverktøyet med klikk på de to linjene.
- Observert: «Vinkel forventer tre punkter, fikk 2 argumenter.» Det samme skjer i CAS. Verktøyet tar bare punkter (`tools/slots.rs:100`). `Vinkel(u,w)` for vektorer virker (90°), og i 3D virker vinkelen mellom linjer.
- Forventet: 45°. Vinkelen mellom to linjer er en standardoppgave i 1T og R1. Meldingen sier ikke at vektorer eller tre punkter er veien rundt.
- Bevis: [kjørt] `t14.txt`, `gap_runner` (sakene `a` og `a2`). [kode] `crates/skolecas-expr/src/commands.rs:926` (`build("Angle", &[O, O, O], 3, …)`). Søk i `docs/gjenstar.md` og `LIMITATIONS.md` ga ingen treff på dette.
- Forslag: la `Vinkel` med to rette linjer (linje, stråle, linjestykke) gi den minste vinkelen mellom retningene, slik som i 3D. Ta det samme med i verktøyet.
- Sikkerhet: høy

### L3-C-8: `Skjæring(f, g)` i CAS for like grafer gir uttrykket tilbake uregnet
- Alvor: mindre
- Hvor: CAS
- Gjenskaping: `f(x):=x^2`, `g(x):=x^2`, `Skjæring(f,g)`
- Observert: raden viser `Skjæring(x^2, x^2)` med likhetstegn («equals»), uten feil. I 2D gir det samme `geo.sameGraphs`.
- Forventet: samme melding som i 2D.
- Bevis: [kjørt] `gap_runner`, saken `sg`.
- Forslag: la CAS-veien bruke samme kontroll som `nothing_in_range`.
- Sikkerhet: høy

## Kontrollert uten funn

[kjørt], skript i `/tmp/skolecas-beta-r2/L3-claude/`:
- **Poler (L3-C-1-rettingen):** 15 funksjoner med poler (`1/x^2`, `1/(x-0.5)^2`, `-1/x^2`, `tan x`, `1/(x^2-4)^2`, `1/sin(x)^2`, `exp(1/x)`, `1/(x-1)^2+1/(x+1)^2` m.fl.) i seks utsnitt og fire bredder (600–1366 px) gir ingen loddrette streker og ingen uklippede punkter. De eneste bratte stykkene er `ln|x|` mot klippekanten, og de er riktige.
- **Avstand i 3D (L3-G-1-rettingen):** linjestykke mot plan (1), mot linjestykke på samme akse (2), skeive og parallelle linjestykker (√2, √5, 1.118, 1), linjestykke mot linje (√26), og et linjestykke som krysser planet (0). Alle stemmer med håndregning.
- **Like grafer (`same_graph`):** `(x+1)^2`/`x^2+2x+1`, `sin²+cos²`/`1`, `ln(x^2)`/`2ln x`, `e^(2x)`/`(e^x)^2`, `sqrt(x^2)`/`abs x`, `0.1x+0.2`/`(x+2)/10`, `(x^2-1)/(x-1)`/`x+1`, `sin 2x`/`2 sin x cos x` og grafer med `If` gir alle `geo.sameGraphs`. Unntaket er eksponentialfunksjonene (L3-C-3).
- **Tangering med heltall og eksakte data:** parabel mot sirkel og ellipse, kjeglesnitt skrevet som likning med desimaler, `e^x`/`x+1`, `ln x`/`x-1`, `cos x`/`1-x²/2`, `sin x`/`x`, `sqrt x`/`x/2+1/2`, `sin²x`/`0`, `x²`/`10^-8` og `x²`/`2x-1±10^-6`. Alle gir riktige punkter.
- **Mangekanter:** konvekse, ikke-konvekse og mangekanter med kolineære hjørner har areal. Sommerfuglformen gir `?` eller en melding.
- **Annet:** vinkler på 0°, 180° og 270°, og `?` for et sammenfallende vinkelbein. Ulikhetsregioner, retningsfelt og parametrisk kurve tegnes uten NaN i tegnelisten. Glidende tangent med glider (`P=(a,f(a))`, `Tangent(P,f)`) følger glideren. Kule ∩ plan i 3D, og angre/gjør om i 3D.

**Dekket:** alle seks R-GEO-rettingene, med varianter nær de testede tilfellene: desimaler, origo, rotasjon i flere trinn, eksponentialformer, høyere grad, draing og tidsbruk, og innskrevne mangekanter. Fra «Ikke dekket» i runde 1: `Vinkel(linje, linje)`, nesten tangerende grafer, regioner, retningsfelt, parametriske kurver, glidende tangent med glider, vinkelbuer, angre i 3D og kryssende mangekanter.

**Ikke dekket:** draing i 3D og 3D-verktøyene (tolken har bare 2D-draing). Pek og treff (`pick`). ODE-løsning med semikolonform. Store 3D-modeller. Bildet i appen.

**Ikke verifisert:** tidene i L3-C-4 på Windows og i webappen (bare målt på Mac mini, release-bygg av en egen tolk, ikke Tauri-appen). Om L3-C-3 fantes før R-GEO (jeg har ikke kjørt eldre kode). Hvordan UI-et viser `?` uten feilkode (L3-C-6). Ingen e2e eller app er kjørt.

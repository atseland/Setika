# L3 geometri, grafikk og 3D: Claude (Opus 5.5), runde 1

Eksperimentene kjørte mot `Session` fra et eget crate i `/tmp/skolecas-beta-r1/L3-claude/exp`. Det er en liten tolk med kommandoene `in <tekst>` (`eval_input_with`), `move`, `slider`, `undo`/`redo`, `save` (`to_document` → `to_bytes` → `from_bytes` → `load_document` i en ny `Session`), `draw` (`draw_list("graphics", …)`, 800×600 px), `tool`, `space` og `scene`. Sampleren ble også kjørt direkte (`/tmp/skolecas-beta-r1/L3-claude/samp`, `skolecas_num::sample_function`). Skriptene ligger som `t*.txt` i samme mappe.

### L3-C-1: Falsk loddrett strek fra x-aksen ved poler av like orden (1/x², 1/(x−1)²)
- Alvor: blokker
- Hvor: 2D, grafikkfeltet. Gjelder alle språk og vinkelenheter.
- Gjenskaping: skriv `f(x)=1/(x-1)^2` med utsnittet x ∈ [−5, 5] eller [−10, 10]. Det samme gjelder `1/x^2`, `1/x^2-3`, `1/x^4`, `(x+1)/(x-2)^2` og `exp(1/(x-1))`, som gir flere streker.
- Observert: grafen får en ekstra polylinje med to punkter, `(1.0000122, 0)` → `(1.0000122, 6.7·10^9)`. Det blir en tykk strek i grafens farge, loddrett langs asymptoten, fra x-aksen og opp ut av bildet. Grafen ser ut til å treffe x-aksen i (1, 0). For `1/x^2` ligger streken oppå den positive y-aksen. Toppunktet er heller ikke klippet (y = 6.7·10^9). Med standardutsnittet [−10, 10] skjer det for `1/x^2` ved alle bredder jeg prøvde (640 til 1920 px), og for `1/(x-2)^2` ved 11 av 13 bredder.
- Forventet: to grener uten forbindelse og ingen loddrett strek. En lærer som viser asymptoter for klassen, får en graf som er feil og ser riktig ut.
- Bevis: [kjørt] `l3samp "1/(x-1)^2" -5 5 800` gir `2 pts first=(1.00001220703125, 0.0) last=(1.00001220703125, 6710886399.95)`. [kjørt] `draw -5 5 -4 4` i `exp` gir samme element som `type: polyline, object: 1` i `draw_list`. [kode] `crates/skolecas-num/src/sample.rs:247-298` (`clip`/`clip_segment`).
- Årsak (hypotese, ikke bekreftet trinn for trinn): utløseren er at polen havner nøyaktig på et samplingspunkt. Med symmetrisk utsnitt og et partall prøver er det x = 0 eller et heltall. `join`/`domain_edge` gir da et punkt rett ved polen med y rundt 10^30, ved siden av et punkt med y rundt 10^9. I Liang–Barsky (`clip_segment`) kansellerer `d.1` mot `a.1`, slik at `lo ≈ hi ≈ 1`. Segmentet, som ligger helt over klipperammen, blir derfor ikke forkastet. `start = at(lo)` blir y ≈ 0 etter kansellering, og `end = b` returneres uklippet. Det forklarer også hvorfor `even_pole_is_not_bridged` (polen i 0.0123, ikke på et samplingspunkt) ikke fanger feilen.
- Forslag: i `clip_segment`, forkast segmenter der begge endepunktene ligger utenfor samme side av rammen før parametrene regnes ut, og klipp `end` også når `hi ≥ 1`. Legg til en test med polen nøyaktig på et samplingspunkt (`1/x^2` på [−5, 5], 1000 px).
- Sikkerhet: høy (gjenskapt). Årsaken er middels sikker.

### L3-C-2: Flyttallsstøy vises som koordinater (6.123233996·10^-17)
- Alvor: viktig
- Hvor: 2D, algebrafeltet og etikettene, med standard avrunding (10 gjeldende siffer).
- Gjenskaping: `A=(1,0)`, `O=(0,0)`, `B=Roter(A,O,90°)`. Eller `el: x^2/9+y^2/4=1`, `c=Sirkel((0,0),2)`, `Skjæring(el,c)`. Eller dra et punkt så en linje tangerer en sirkel (t5: `P` til (−3, 3) med `d=Linje(P,Q)` og `c=Sirkel((0,0),2)`).
- Observert: `B = (6.123233996·10^-17, 1)`, `Skjæring(el, c, 1) = (8.498308346·10^-16, -2)`, `S = (-4.440892099·10^-16, 2)` og `Midtpunkt(S, O) = (-2.220446049·10^-16, 1)`.
- Forventet: `(0, 1)`, `(0, -2)` osv. Å rotere et punkt 90° er en av de vanligste skoleoppgavene, og eleven ser her et «tall» som ikke betyr noe.
- Bevis: [kjørt] `t6.txt`, `t3.txt` og `t5.txt`. [kode] `crates/skolecas-api/src/format.rs:126` (`decimal_text` formaterer hver komponent for seg med gjeldende siffer). [kode] `crates/skolecas-api/src/settings.rs:25` (`DEFAULT_ROUNDING` = 10 gjeldende siffer).
- Forslag: når et punkt eller en vektor formateres, sett komponenter som er mindre enn omtrent 10^-12 ganger den største komponenten (eller absolutt under 10^-13) til 0. Alternativt kan `Roter` snappe sin/cos for multipler av 90°.
- Sikkerhet: høy

### L3-C-3: `1e-8` leses som `1·e − 8`
- Alvor: viktig (gjelder også L2)
- Hvor: inntasting i 2D og CAS
- Gjenskaping: `k9: x^2+y^2=1e-8`, eller `Sirkel((1e-9,0),2)`. I CAS: `1e-8` og `2E3`.
- Observert: kjeglesnittet blir `x^2 + y^2 = 1*e - 8` og vises som ∅. Sentrum blir (e − 9, 0) ≈ (−6.28, 0). CAS viser `e - 8` og `2*E3` (E3 som navn med indeks). Tolkningen står i definisjonsteksten, men svaret ser ellers gyldig ut.
- Forventet: e-notasjon er det kalkulatorer og regneark viser, og lærere limer slike tall inn. Enten bør `<siffer>e<±siffer>` leses som 10-potens, eller så bør det komme en tydelig melding.
- Bevis: [kjørt] `t15.txt` (k9) og `t3.txt` (k3). [kjørt] `cargo run -q -p skolecas-api --example gap_runner < sci.jsonl` gir `"output":{"text":"e - 8"}` og `"text":"2*E3"`.
- Forslag: les e-notasjon som tall i parseren når `e`/`E` står rett etter et siffer og etterfølges av et (eventuelt fortegnet) heltall. Gi en avklaring hvis det blir tvetydig med Eulers tall.
- Sikkerhet: høy

### L3-C-4: Punkt på en funksjonsgraf går ikke, verken skrevet eller med verktøy, og tangentverktøyet godtar ikke grafer
- Alvor: viktig
- Hvor: 2D, verktøyene «Punkt på objekt», «Punkt» og «Tangenter», og kommandoen `PunktPå`
- Gjenskaping: `f(x)=x^2-2`, så `K=PunktPå(f,1)`. Eller verktøyet `pointOnObject` med klikk på (2, 2), som ligger på grafen. Eller verktøyet `point` med klikk på (1, −1), som ligger på grafen. Eller verktøyet `tangents`, med et punkt og deretter grafen.
- Observert: `PunktPå` gir «forventer en kurve og et tall, fikk «f», som er en funksjon». `pointOnObject` gir `Ignored`. `point` lager et fritt punkt (1, −1) som ikke følger grafen. `tangents` gir `Ignored` på grafen.
- Forventet: et punkt som glir langs grafen, med tangenten i punktet, er en standarddemonstrasjon i 1T/R1 (stigningstall og derivert). Den skrevne `Tangent((1,1), f)` virker, men ikke med et punkt som kan dras. Omveien med en glider `a` og `P=(a, f(a))` virker, men en lærer finner den neppe uten hjelp.
- Bevis: [kjørt] `t16.txt` og `tool`-kjøringene i `exp`. [kode] `crates/skolecas-geo/src/definition.rs:72-83` (`is_path` tar ikke med `Function`). [kode] `crates/skolecas-geo/src/tools/slots.rs:101-103` (`Tangents` krever `is_circle`). Jeg har ikke funnet dette i `docs/gjenstar.md` eller `LIMITATIONS.md`.
- Forslag: la `Function` (og grafer av `Equation`) være en bane for `PointOnObject` med x som parameter, og la tangentverktøyet godta en graf.
- Sikkerhet: høy for det som er observert. Middels for at dette er en bevisst avgrensning (ikke funnet i dokumentasjonen).

### L3-C-5: Navnene `e` og `ln` gir en villedende feilmelding
- Alvor: mindre
- Hvor: 2D, inntasting
- Gjenskaping: `e=Linje((0,2),(1,2))` eller `ln=Avstand((0,0),Linje((1,0),(1,5)))`
- Observert: «Ugyldig uttrykk: en likning må inneholde x eller y.» Inntastingen tolkes som en likning med Eulers tall eller ln.
- Forventet: en melding om at navnet er reservert. Automatisk navngiving hopper riktignok over `e` (sidene a, b, c, d, f), men læreren skriver ofte `e` for en ellipse.
- Bevis: [kjørt] `t2.txt` og `t4.txt`
- Forslag: sjekk om venstresiden i `navn = …` er et reservert navn før tolkningen som likning, og gi `invalidName`, slik som for `z`.
- Sikkerhet: høy

### L3-C-6: Like grafer gir «Zoom ut» i stedet for «grafene er like»
- Alvor: mindre
- Hvor: 2D, `Skjæring(f, g)`
- Gjenskaping: `f(x)=x^2`, `g(x)=x^2`, `Skjæring(f,g)`
- Observert: «fant ingen skjæringspunkter i det synlige utsnittet (numerisk søk). Zoom ut.»
- Forventet: en melding om at grafene faller sammen. Å zoome ut hjelper ikke.
- Bevis: [kjørt] `printf 'in f(x)=x^2\nin g(x)=x^2\nin P=Intersect(f,g)\n' | l3exp` gir `geo.noGraphIntersections`
- Forslag: sjekk om f − g er identisk null på samplingspunktene før søket, og gi en egen melding.
- Sikkerhet: høy

### L3-C-7: 3D-definisjoner beholder kommandonavnet slik det ble skrevet (blanding av engelsk og norsk)
- Alvor: mindre
- Hvor: 3D, algebrafeltet, bokmål
- Gjenskaping: i rommet, `k=Sphere(B,2)`, `v=Volume(k)`, `p=Plane(B,C,D)`
- Observert: definisjonene vises som `Sphere(B, 2)`, `Volume(k)` og `Plane(B, C, D)`. I 2D blir `Circle(A,B)` til `Sirkel(A, B)`. Skrives `Kule(B,2)`, vises `Kule(B, 2)`.
- Forventet: kanonisk form på valgt språk, slik som i 2D.
- Bevis: [kjørt] `t7.txt` og `t8.txt`
- Forslag: oversett kommandonavnet i 3D-definisjonsteksten med det samme registeret som i 2D.
- Sikkerhet: høy for observasjonen. Middels for at UI-et viser denne teksten uendret.

## Kontrollert uten funn

[kjørt], skript i `/tmp/skolecas-beta-r1/L3-claude/`:
- Konstruksjon, dynamikk og avhengigheter (t1, t11, t12): en linje gjennom to punkter som faller sammen, gir `?` på linjen og skjæringene. Når punktet dras tilbake, kommer verdiene igjen. Det samme gjelder omsirkel, midtnormal og halveringslinje når hjørnene faller sammen. En glider som gjør en sirkel for liten, gir `?` hele kjeden nedover og verdier igjen etterpå. Angre og gjør om etter en glider gir riktige verdier. Sykliske redefinisjoner avvises med `circular`. Sletting og angre gjenoppretter mangekant, sider, sirkel og vinkel.
- Skjæringer (t2, t3, t5, t14): linje–sirkel, sirkel–sirkel (også tangering), ellipse–hyperbel (4 punkter), parabel–sirkel, funksjon–funksjon, funksjon–linje, tangering mellom grafer (`x^2` og `2x-1` gir (1, 1)) og `x^3` mot x-aksen. Linjen y = 2.0000001 mot en sirkel med r = 2 gir `?`, og y = 1.9999999 gir de to nære punktene. Skjæringsnummer 1 og 2 beholder identiteten under draing i de tilfellene jeg prøvde.
- Plotting (`an.py`): `1/x`, `tan x`, `1/sin x`, `floor x`, `If(x<1, x, x+2)`, `sqrt x`, `ln x`, `x^(1/3)`, `(x^2-1)/(x-1)`, `sin(50x)`, `sin(1/x)`, `exp(-1000x^2)` og `exp(-100000x^2)` (toppen nås med y = 1), `sqrt(1-x^2)`. Ingen forbindelser over sprang eller asymptoter, bortsett fra L3-C-1.
- Nullpunkter og ekstremalpunkter (t10): dobbel rot, trippel rot, `x^3-6x^2+9x+1`, `x·e^-x`, `sin`, `tan`, `sqrt` (endepunkt), `abs`, og at røtter utenfor utsnittet (±20) blir funnet.
- Kjeglesnitt (t15): linjepar, dobbel linje, tomt (∅), rotert parabel, forskjøvet ellipse og `xy = 1` får riktig normalform.
- Måling: avstand, vinkel (90° og 270° med retning), areal av mangekant og sirkel, avstand punkt–linjestykke.
- 3D (t7, t9): volumene av pyramide (2), prisme (6), sylinder og kjegle (π·√14 og π·√14/3) og kule (32π/3) er riktige. Det samme gjelder vinkelen mellom linje og plan (53.30°), avstanden punkt–plan (3) og skjæringen linje–plan. Ingen NaN i meshene for `x^2-y^2`, `1/(x^2+y^2)`, `sqrt(4-x^2-y^2)` og `sin(xy)`.
- Tillegg: angre etter tre drabevegelser, to med samme bevegelses-id og én med en ny, går tilbake ett steg per bevegelse og så til inntastingen. `Nullpunkt(x^2-a)` med glideren a fra 4 til −1 og tilbake gir `?` og så (±2, 0) igjen. `Ekstremalpunkt(x^n-1)` finner (0, −1) for n opptil 20 (n = 100 finner ingenting, utenfor skolebruk). Et plan gjennom tre punkter på linje gir `?`, kule ∩ plan gir riktig sirkel (M = (0, 0, 1), r = √3), og et verktøylaget `GrafSkjæring(g, f, 2, -10, 10)` kan skrives inn igjen. En smal topp utenfor samplingspunktene med bredde 0.1 px (`exp(-100000(x-0.0137)^2)` i [−10, 10]) blir ikke tegnet. Med bredde rundt 1 px (`exp(-10000(…))`) når toppen y = 0.9987. Det første regner jeg som akseptabelt.
- Lagring og gjenåpning (t1, t9, t16): objektlisten er identisk før og etter rundtur for punkter, mangekant, glider, funksjon med definisjonsmengde, `If`, nullpunkter, ekstremalpunkter, kjeglesnitt, skjæringer, `PunktPå` på en sirkel, tangent fra punkt og geometrisk sted, og for 3D.

**Dekket:** konstruksjoner og avhengigheter med draing gjennom udefinert og tilbake, skjæringer (linje, sirkel, kjeglesnitt, funksjoner, tangering, nesten tangering), funksjonsplott (asymptoter, sprang, smale topper, rask svingning, definisjonskanter), null- og ekstremalpunkter, kjeglesnitt inkludert degenererte, måling, 3D-legemer og -flater (volum og mesh-sjekk), angre og gjør om etter inntasting, sletting, redefinering og glider, og lagring og gjenåpning i 2D og 3D.

**Ikke dekket:** draing og angre i 3D, 3D-verktøyene, `Vinkel(linje, linje)` i 2D (avvist med «forventer tre punkter»; jeg har ikke sjekket om det finnes en annen vei), areal 0 for en mangekant som krysser seg selv, nesten sammenfallende sirkler og nesten tangerende grafer (prøvene mine brukte `1e-9`, som ble lest som `e − 9`, se L3-C-3). Parametriske kurver, ODE, regioner, ulikheter, glidende tangent med glider, pek og treff (`pick`) og tegning av vinkelbuer er ikke sjekket.

**Ikke verifisert:** hvordan UI-et viser L3-C-1 (jeg har bare sett tegnelisten fra motoren, ikke bildet i appen) og om lerretet klipper en polylinje med y = 6.7·10^9. Om UI-et oversetter 3D-definisjonsteksten selv (L3-C-7). Årsaken til L3-C-1 er en hypotese ut fra koden, og jeg har ikke fulgt verdiene trinn for trinn. Tidsmålinger er fra et debug-bygg.

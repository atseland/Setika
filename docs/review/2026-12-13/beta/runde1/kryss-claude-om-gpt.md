# Krysskontroll: Claude (Opus 5.5) om GPT-6.3s funn i runde 1

Jeg har sett på alle de 21 funnene i `L1-gpt.md` til `L5-gpt.md` hver for seg. Skrivefilene ligger i `/tmp/skolecas-beta-r1/kryss-claude/`:
- `l2.jsonl`, `l2b.jsonl` og `l3.txt` med utdata, kjørt gjennom `gap_runner` og en egen Session-binær (`geo/src/bin/sess.rs`).
- `l3p.txt` for kurvetegning (`geo/src/main.rs`).
- `geo/src/bin/l4.rs` og `l4b.rs` for histogram, regneark og avrunding.
- `geo/src/bin/l5.rs` for to Host-økter.

Merkene betyr:
- **[kjørt]:** jeg har gjenskapt funnet selv.
- **[kode]:** jeg har lest koden.
- **[docs]:** jeg har lest dokumentasjonen.

Når jeg endrer alvorlighetsgraden, er det **mitt forslag** etter definisjonen i README. Det er ikke avgjort.

Fasit for flyttall er regnet med mpmath (40 sifre) og NumPy. Avrundingsregelen er den norske skoleregelen: siffer 5 eller mer rundes opp.

---

## L1-G-1: Kalkulatoren kan skjule svar og inntasting
- **Dom:** delvis
- **Gjenskapt:** bare lest [kode]. Skjermbildet `15-kalkulator.png` (1366 × 768) viser at alt får plass: tre historikkrader, der den øverste er rullet halvveis ut, slik den skal. Ingen av oss har målt vinduet ved 125 eller 150 %.
- **Alvor:** viktig hvis det bekreftes, ellers mindre.
  - Utregningen til GPT holder bare når innholdsbredden er under 1100 px. Da stables tallene under funksjonstastene (`ui/src/styles/calculator.css:177`).
  - 1920 × 1080 ved 150 % gir 1280 px bredde. Da står tastene side om side, og det trengs omtrent 540 px fast høyde.
  - Tilfellet som kan slå til, er 1366 × 768 ved 125 % (cirka 1093 × 535 etter tittellinje og oppgavelinje) med talltastene på. Windows anbefaler 100 % for den oppløsningen.
- **Fasit:** ikke relevant (layout).
- **Rotårsak:**
  - `.kalk-tastatur` har `flex: none` (`calculator.css:110`).
  - `.kalk-historikk` er det eneste som krymper.
  - Ingen regel lar tastaturet rulle.
  - Siden blir rullbar først ved høyde ≤ 480 px (`ui/src/styles/a11y.css:169`).
- **Retting:** bekreft først med én test i Playwright eller `e2e:app` ved 1093 × 535, med talltastene på. Bekreftes det, kan tastaturet få `flex: 0 1 auto; min-height: 0; overflow-y: auto` når høyden er lav. Risikoen er liten, men fokusringen kan bli klippet i kanten av området som ruller.

## L1-G-2: PDF-hjelpen sier at utelatte rader ikke er med, også når loggen legges ved
- **Dom:** delvis
- **Gjenskapt:** bare lest [kode], pluss `23-eksport.png`. Teksten `delivery.leftOut` står fast under avkryssingen (`ui/src/components/DeliveryPreview.tsx:93`), og loggen tar med alle rader (`crates/skolecas-api/src/delivery.rs:151-160`).
- **Alvor:** mindre, ned fra viktig. Det er et bevisst valg at loggen tar med alt (Q8, `docs/besvarelse.md:25`, `DeliveryPages.tsx:236`). Avkryssingen heter «Legg ved CAS-loggen», og det er rimelig å vente at en logg er fullstendig. Det som mangler, er presis tekst, ikke oppførsel.
- **Fasit:** ikke relevant.
- **Rotårsak:** `ui/src/i18n/nb.json:1283` (og nn/en), samme tekst uansett valg.
- **Retting:** GPTs forslag til tekst er bra. Vis tillegget bare når `casLogAttached` er på, og legg det inn på alle tre språk. Retting av ren tekst, uten følgefeil.

## L1-G-3: PDF-knappen ser klar ut mens eksporten pågår
- **Dom:** enig
- **Gjenskapt:** bare lest [kode].
  - `exporting` er en vanlig variabel og ikke et signal (`ui/src/delivery.ts:114-117`).
  - Knappen i `TaskTabs.tsx:217-223` har ingen `disabled` eller `aria-busy`.
  - Et dobbelttrykk blir ignorert. Det er trygt, men ingenting vises.
- **Alvor:** mindre.
- **Fasit:** ikke relevant.
- **Rotårsak:** som over. I forhåndsvisningen er feltene deaktivert uten lastetekst (`DeliveryPreview.tsx:70`, `<Show when={view()}>`).
- **Retting:** gjør `exporting` til et signal, sett `aria-busy` og `disabled` på knappen og vis «Lager PDF …». Liten risiko. Sjekk e2e-filen `besvarelse.test.mjs`, som kan klikke knappen.

## L1-G-4: Filknappen forklarer ikke hva den åpner
- **Dom:** enig
- **Gjenskapt:** bare lest [kode]. Verktøytipset på filknappen er `${name()}. ${status()}` (`ui/src/components/FileMenu.tsx:118`), og menyknappen har «Meny» (`nb.json:928`).
- **Alvor:** mindre.
- **Fasit:** ikke relevant.
- **Rotårsak:** som over. Oppsettet med to knapper er brukerens valg (2026-12-08, `FileMenu.tsx:15`). Retting av teksten rører ikke det valget.
- **Retting:** GPTs forslag. Ren tekst på tre språk.

## L2-G-1: Løs gir et helt intervall der ingen verdier er lovlige
- **Dom:** delvis. Feilen er der, men halvparten er en kjent begrensning.
- **Gjenskapt:** ja [kjørt]. `Løs(sqrt(x)^2=x,x<0;x)` → `{x < 0}`, `Løs((x^2-1)/(x-1)=x+1,0<=x<=2;x)` → `{0 <= x and x <= 2}` og `Løs(ln(x^2)=2*ln(x),-2<=x<=-1;x)` → `{-2 <= x and x <= -1}`.
  - **Uten intervall** gir alle tre `{x ∈ ℝ}`, og `Løs(x/x=1;x)` likeså. Det står som kjent begrensning i `crates/skolecas-cas/LIMITATIONS.md:178` («alle reelle tall … der uttrykket er definert») [docs].
  - **Med intervall** er svaret galt selv etter den dokumenterte lesemåten: snittet av definisjonsmengden og intervallet er tomt eller mangler x = 1.
  - Det strider også mot `LIMITATIONS.md:166-168`, som lover at likningsløseren bruker betingelsene fra det opprinnelige uttrykket.
  - Ikke-identiteter håndteres riktig: `Løs((x^2-1)/(x-1)=2;x)` → `{}`.
- **Alvor:** viktig, ned fra blokker.
  - Den vanlige oppgaven om definisjonsmengde stilles uten intervall, og det tilfellet er dokumentert.
  - Varianten med intervall og en identitet er sjelden i undervisningen.
  - Jeg mener likevel at den dokumenterte `{x ∈ ℝ}` for `(x²−1)/(x−1)=x+1` er det største hullet her. Det bør vurderes for betaen, fordi en lærer som viser definisjonsmengde, ser «alle reelle tall».
- **Fasit:** ved prøvepunkt. √(−1) er ikke reelt, så første likning har ingen løsning for x < 0. Ved x = 1 er nevneren 0, og ln(x) er ikke definert for x ≤ 0. Altså {}, [0,1)∪(1,2] og {}.
- **Rotårsak:**
  - `crates/skolecas-cas/src/solve/candidates.rs:556-557`: `if p.is_identity(var) { return Ok(Roots { list: Vec::new(), all: true }) }` kaster `p.conditions`, altså definisjonsmengden fra `Prepared::new`.
  - Samme årsak gir `{x ∈ ℝ}` uten intervall.
- **Retting:** la identitetsgrenen gi definisjonsbetingelsene (`p.conditions`) som løsningsmengde, og la intervallkoden ta snittet.
  - Følgefeil: `sin²x+cos²x=1` skal fortsatt gi ℝ, siden betingelsene er tomme.
  - Svar som i dag er `{x ∈ ℝ}`, blir mengder med betingelser. Det kan endre visningstester og e2e i `cas.test.mjs`.

## L2-G-2: Tallfølgen som skal nærme seg e, faller til 1
- **Dom:** enig, og litt verre enn rapportert.
- **Gjenskapt:** ja [kjørt].
  - Numerisk modus: n = 10¹² → 2.718523496, 10¹⁵ → 3.035035207 og 10¹⁶ → 1, alle med ≈.
  - `Numerisk((1+10^-12)^(10^12))` gir samme tall med **likhetstegn** (`sign: equals`).
  - Allerede **n = 10⁸ gir 2.718281798 (fasit 2.718281815)**, og n = 10¹⁰ gir 2.718282053 (fasit 2.718281828). Det er galt i 7.–8. siffer, mens 10 siffer vises.
  - n = 10⁶ er riktig.
- **Alvor:** blokker (samme som GPT). Scenario: læreren viser at (1+1/n)ⁿ → e og øker n med tierpotenser forbi 10⁸. Da vises feil sifre uten forbehold, og ved 10¹⁵–10¹⁶ blir konklusjonen gal.
- **Fasit:** mpmath (40 siffer): 10⁸ → 2.7182818148676…, 10¹⁰ → 2.7182818283231…, 10¹² → 2.7182818284577…, 10¹⁶ → 2.7182818284590451…
- **Rotårsak:**
  - Appen regner rent IEEE-dobbelt. Python gir nøyaktig de samme gale tallene. Feilen er altså et hull i appens egen vakt.
  - `crates/skolecas-cas/src/numeric.rs:46-58` (`cancellation`) måler bare utslokning i summer, det vil si |sum|/største ledd.
  - I `1+10^-16` slukes det lille leddet, forholdet blir 1, og `reliable` gir `Good` (`numeric.rs:86-87`). `trusted_digits` (`:410-419`) slipper alle sifrene gjennom.
  - Forsterkningen i potensen med stor eksponent måles ikke.
  - `LIMITATIONS.md:40` og `:230` lover avslag eller høy presisjon for slike tilfeller, ikke et stille galt tall.
  - **Samme rotårsak som L2-G-3.**
- **Retting:** gi `reliable` et kondisjonsestimat for `Pow` (relativ feil ≈ |eksponent|·ε·|grunntall|/|grunntall−1| nær 1), `sin/cos` nær nullpunkt og `ln` nær 1. Er kondisjonen for dårlig, prøv `precise::evaluate` og ellers `cas.unreliableDecimal`, slik `1-cos(10^-9)` allerede gjør.
  - Et bedre alternativ er å regne konstante uttrykk med intervallaritmetikk eller flerpresisjon, med et eksisterende bibliotek.
  - Risiko: flere avslag i dag riktige tilfeller. Kjør L2-korpusene til begge modellene på nytt.

## L2-G-3: Differansekvotienten for sinus får feil fortegn
- **Dom:** enig i feilen, uenig i alvoret.
- **Gjenskapt:** ja [kjørt].
  - h = 10⁻¹⁶ gir 1.224646799 og `ln(1+10^-15)/10^-15` gir 1.110223025, også i `Numerisk(...)` med likhetstegn.
  - Til og med `sin(π+10^-16)` alene gir +1.22·10⁻¹⁶, med feil fortegn.
  - h = 10⁻³ og 10⁻⁶ gir −0.9999998333 og −1, som er riktig.
  - h = 10⁻¹⁰ gir −0.9999988581, der bare 6 av 10 viste siffer er riktige.
- **Alvor:** viktig, ned fra blokker. Fortegnsfeilen krever h ≤ cirka 10⁻¹⁵. En lærer som viser numerisk derivasjon, bruker typisk h = 0,1 til 10⁻⁶, og der er svarene riktige. Rettes uansett med L2-G-2.
- **Fasit:** mpmath: (sin(π+h)−sin π)/h for h = 10⁻¹⁶ = −0.99999999999999999999999978, og ln(1+10⁻¹⁵)/10⁻¹⁵ = 0.9999999999999995.
- **Rotårsak:** samme som L2-G-2 (`numeric.rs:46-58, 79-97`): sin nær π og ln nær 1 er dårlig kondisjonert, men summen π+h utløser ikke vakten.
- **Retting:** se L2-G-2. GPTs forslag om å redusere eksakte multipler av π før overgangen til flyttall er et godt tillegg for trig.

## L2-G-4: Gradtegnet forsvinner når vilkåret står i en liste
- **Dom:** enig
- **Gjenskapt:** ja [kjørt]. `Løs({sin(x)=1/2,0<=x<=180};x)` gir `x = 30 ∨ x = 150`. Formen med komma og `Løs({sin(x)=1/2};x)` gir gradtegn.
- **Alvor:** mindre. Overlapper i ordlyd med `LIMITATIONS.md:222`, men den ukjente *er* en vinkel her, så det er en feil i gjenkjenningen og ikke den dokumenterte begrensningen.
- **Fasit:** 30° og 150°.
- **Rotårsak:**
  - `crates/skolecas-cas/src/angle.rs:203`: `first` er hele lista.
  - `only_angle` (`angle.rs:88-102`) ser `x` utenfor trig i grensen `0<=x` og svarer nei.
- **Retting:** når `first` er en liste, sjekk bare likningene og hopp over ulikheter og grenser. Liten risiko. Legg til en test for liste med grense i gradmodus.

## L3-G-1: Avstand fra linjestykke til plan eller annet linjestykke blir null
- **Dom:** enig, og verre enn rapportert.
- **Gjenskapt:** ja [kjørt].
  - GPTs to saker gir 0.
  - Et *skrått* linjestykke (0,0,1)–(1,0,2) mot z = 0 gir også 0 (fasit 1).
  - Linjestykkene (0,0,0)–(1,0,0) og (3,1,0)–(3,2,0) i samme plan gir 0. Fasit √5 ≈ 2,236, fordi linjene skjærer i (3,0,0).
  - Punkt mot linjestykke tar hensyn til endepunktene (`Avstand(P,s)` = 3).
  - I 2D avvises linjestykke mot linjestykke og linjestykke mot linje med en tydelig feil, så 2D er trygt.
- **Alvor:** viktig, ned fra blokker. Det er vanskelig å finne en vanlig skoleoppgave som treffer feilen:
  - Sidekanter som berører grunnflaten, gir 0 riktig.
  - Kanter parallelle med planet gir riktig avstand.
  - Kanter på en kube som er vindskjeve, har felles normal innenfor kantene.
  - Den slår til ved skrå linjestykker som ikke når planet, og ved linjestykker på samme linje. Svaret 0 er galt og vises som riktig.
- **Fasit:** regnet for hånd og nevnt over: 1, 2, 1 og √5.
- **Rotårsak:** `crates/skolecas-geo/src/space/measure.rs:90-101`. Kommentaren «Linjer og linjestykker måles som hele linjer» viser at det er bevisst fra WIP-commit 848a2047, men det står ikke i brukerdokumentasjonen.
- **Retting:** minimer over parameterintervallene, slik `point_straight` (`:76-87`) allerede gjør. For linjestykke mot plan holder det å ta min(|d(A)|, |d(B)|) når endepunktene ligger på samme side, og ellers 0. Liten risiko for følgefeil, men test stråler også.

## L3-G-2: Skjæring utelater berøringspunktet mellom parabel og sirkel eller ellipse
- **Dom:** enig
- **Gjenskapt:** ja [kjørt].
  - Med enhetssirkelen gir f(x) = 1 − x² bare (±1, 0), uten (0, 1). f(x) = x² − 1 gir bare (±1, 0), uten (0, −1).
  - Med ellipsen gir f(x) = 2 − x² bare punktene med y = −14/9, uten (0, 2).
  - f(x) = 1 gir `Skjæring(f, c)` uregnet, uten punkter og uten feil. Linjen `g: y=1` gir derimot (0, 1).
- **Alvor:** blokker (samme som GPT). Scenario: læreren illustrerer tangering med en funksjon som berører en sirkel eller ellipse. Funksjonen f(x) = 1 mot enhetssirkelen gir ingen punkter, og parabelen viser to av tre punkter som om svaret var fullstendig.
  - Klassen «røtter uten fortegnsskifte» er kjent for numerisk søk i generelle uttrykk (`docs/gjenstar.md:37` E20a, `LIMITATIONS.md:99-103`) [docs].
  - Her er begge kurvene polynomer, så svaret kan og bør være eksakt. Derfor regner jeg det som beta-relevant selv om klassen er kjent.
- **Fasit:** x² + (1−x²)² − 1 = x²(x²−1) gir x = 0, ±1, altså også (0, 1). For ellipsen gir x²/9 + (2−x²)²/4 = 1 at x = 0 er en dobbeltrot, altså (0, 2).
- **Rotårsak:**
  - `crates/skolecas-geo/src/graph.rs:747-752` (sirkel) og `:754-763` (kjeglesnitt) søker numerisk etter nullpunkter i `difference` med `roots_in_checked` (`crates/skolecas-num/src/search/roots.rs:281-298`).
  - En dobbeltrot gir ikke fortegnsskifte, og den finere oppdelingen gir samme antall og derfor «complete».
- **Retting:** send polynomielle f mot sirkel og kjeglesnitt til den eksakte likningsløseren, slik `Løs` gjør. Ellers: søk også etter lokale minima av |difference| nær null.
  - Risiko: punktene kan få ny rekkefølge eller nye navn (A, B, C), og det rører `cas_names` og lagrede dokumenter. Test også at drag ikke bytter punktidentitet.

## L3-G-3: En smal topp og en hel sinuskurve tegnes som x-aksen
- **Dom:** delvis
- **Gjenskapt:** ja [kjørt].
  - Med 800 px er største y for `exp(-100000(x−0.012)²)` 5.6·10⁻⁷, og for `sin(40πx)` 3.4·10⁻¹³.
  - Ekstremalpunktet blir likevel (0.012, 1).
  - `sin(39.9πx)` (800 px), `sin(40πx)` (1600 px) og `exp(-10000…)` tegnes riktig.
- **Alvor:** mindre, ned fra viktig.
  - Sinustilfellet krever at perioden passer nøyaktig med prøverutenettet. Ved 800 prøver på [−10, 10] er steget 0,025, en halv periode, så alle prøvene treffer nullpunkter.
  - En kurve med periode på 2 px er uansett ikke lesbar.
  - Den smale toppen er under én piksel bred.
  - Smale topper er en kjent klasse (E20a, `docs/gjenstar.md:37`), om enn for CAS.
- **Fasit:** maks 1 i begge.
- **Rotårsak:**
  - `crates/skolecas-num/src/sample.rs:352` (`sample_curve`: `samples = px_width`, gav 801 punkter her). GPT viste til `:331`, som er en annen vei.
  - Flathetstesten i `refine` (`:118-141`) godtar tre kolineære prøver.
- **Retting:** forskyv rutenettet litt (fast, ikke tilfeldig, så tegningen er stabil), og legg kjente ekstremalpunkter inn som prøver. Lav risiko, men det kan endre tegnetester som sammenligner antall punkter.

## L3-G-4: Kryssende firkant får areal 0 uten forklaring
- **Dom:** enig, og verre enn rapportert.
- **Gjenskapt:** ja [kjørt]. GPTs symmetriske sak gir 0. Den **asymmetriske** A(0,0), B(4,3), C(0,3), D(1,0) gir `9/2` som eksakt svar, som er et troverdig, men galt tall.
- **Alvor:** viktig (samme som GPT). Scenario: læreren klikker hjørnene i feil rekkefølge, og firkanten krysser seg selv. Den synes på tegningen, men tallet ser gyldig ut.
- **Fasit:** for den asymmetriske firkanten skjærer kantene AB og CD hverandre i (0.8, 0.6). Trekantene har arealene 0,3 og 4,8, så fylt areal er 5,1. Skolelisseformelen gir |4,8 − 0,3| = 4,5.
- **Rotårsak:** `crates/skolecas-geo/src/compute/measure.rs:31` tar `signed_area(p).abs()` (`crates/skolecas-geo/src/geom.rs:225-228`).
- **Retting:** oppdag selvkryss (O(n²) test av kanter), og gi «udefinert» eller en melding om at mangekanten krysser seg selv. Det er tryggere enn å regne fylt areal. Risiko: drag gjennom kryssing gir udefinert areal i et øyeblikk, og avhengige objekter blir udefinerte. Det er greit.

## L3-G-5: To atskilte enhetssirkler får skjæringspunkter
- **Dom:** delvis
- **Gjenskapt:** ja [kjørt]. 2.000000001 gir A = B = (1.0000000005, 0). 2.00001 gir udefinert, og 2 gir (1, 0).
- **Alvor:** mindre (samme som GPT), og kanskje ingen retting.
  - Toleransen `EPS·(1+r)` = 2·10⁻⁹ (`crates/skolecas-geo/src/geom.rs:9, 184`) er et bevisst valg som gjør at tangering overlever drag og avrunding.
  - Avstanden i saken er 10⁻⁹, akkurat innenfor.
  - Ingen lærer skriver 2.000000001.
- **Fasit:** ingen skjæring.
- **Rotårsak:** `geom.rs:181-194`.
- **Retting:** la stå, eller stram inn til cirka 10⁻¹²·(1+r). Risikoen ved innstramming er at tangeringspunkter etter drag eller import blir udefinerte. Den er større enn gevinsten.

## L4-G-01: Histogrammet mister største observasjon
- **Dom:** enig
- **Gjenskapt:** ja [kjørt].
  - `histogram_equal_width([0.2, 0.9], 2)` gir [1, 0].
  - Systematisk: av par med hundredeler fra 0,00 til 0,99 og 2–7 klasser mister **360 av 29 700 kombinasjoner (1,2 %)** en observasjon. Med heltall 0–59 skjer det i 0 av 10 620.
- **Alvor:** blokker (samme som GPT). Scenario: læreren limer inn målinger med to desimaler i regnearket og åpner statistikk. Omtrent ett av 80 slike datasett får et histogram der søylene summerer til n − 1, og største verdi mangler uten varsel.
- **Fasit:** NumPy `np.histogram([0.2, 0.9], 2)` gir [1, 1], fordi NumPy tar med siste kant.
- **Rotårsak:**
  - `crates/skolecas-num/src/lib.rs:61` (`linspace`): 0.2 + 0.7·1.0 = 0.8999999999999999.
  - `crates/skolecas-num/src/stats.rs:217` sammenligner `x == end` eksakt.
  - **Samme rotårsak som L4-G-03.**
- **Retting:**
  - Sett siste kant lik `hi` i `histogram_equal_width` (`stats.rs:233`), eller la den siste klassen ta med `x >= start`.
  - Ikke endre `linspace` selv. Den brukes også av `implicit.rs:108-109`, `probability/chart.rs:152,210` og `api/stats.rs:261`.
  - Legg til en invariant-test: summen av frekvensene er n.

## L4-G-02: AntallHvis teller samme verdi som både lik og større
- **Dom:** enig i feilen, uenig i alvoret.
- **Gjenskapt:** ja [kjørt].
  - B1 = `=0.1+0.2` gir: `=0.3` → 1, `">0.3"` → 1, `">=0.3"` → 1, `"<=0.3"` → 0, `"<0.3"` → 0.
  - Med tallet 0.3 skrevet inn er alt riktig.
  - Direkte sammenligning `=B1>0.3` gir også 1.
- **Alvor:** viktig, ned fra blokker. Det krever en utregnet verdi med avrundingsstøy som havner nøyaktig på en grense. Med heltall (karakterer, poeng) og innskrevne tall skjer det ikke. Det skjer ved summer av desimaltall, så det kan treffe, men det er ikke vanlig bruk av AntallHvis.
- **Fasit:** 0.1 + 0.2 = 0.3 eksakt. Forventet 1, 0, 1, 0 for =, >, ≤, <.
- **Rotårsak:**
  - `crates/skolecas-sheet/src/statistics.rs:23-31`: bare `Equal` og `Unequal` bruker `approx`.
  - `count_sorted` (`:47-59`) har samme skjevhet.
- **Retting:** la `<` bety `v < w && !approx` og `<=` bety `v < w || approx`, og tilsvarende for `>` og `>=`.
  - Risiko: `=B1>0.3` blir da uenig med AntallHvis. Velg én regel for regnearket og bruk den også i sammenligningsoperatorene, eller dokumenter forskjellen.
  - Sjekk `sheet.test.mjs`.

## L4-G-03: Observasjon på indre klassegrense havner i feil søyle
- **Dom:** delvis
- **Gjenskapt:** ja [kjørt]. [0.1, 0.2, 0.3, 0.4] med 3 klasser gir [1, 2, 1], og kanten er 0.30000000000000004.
- **Alvor:** mindre, ned fra blokker.
  - NumPy gir **også** [1, 2, 1] for samme data. «1, 1, 2» er riktig i eksakt regning, men ikke det standardverktøy gir.
  - Med Sturges' regel og ekte data er indre kanter sjelden «runde», så en observasjon treffer sjelden nøyaktig på en kant.
- **Fasit:** eksakt: kantene er 0.1, 0.2, 0.3 og 0.4, og med [a, b) blir det 1, 1, 2. NumPy (flyttall) gir 1, 2, 1.
- **Rotårsak:** samme som L4-G-01 (`linspace` + eksakt `<` i `stats.rs:216-217`).
- **Retting:** regn klassen som `floor((x − lo)/w)` med en liten relativ toleranse, eller rund kantene til et fornuftig antall desimaler før sammenligningen. Middels risiko: endrer histogrammer i eksisterende tester.

## L4-G-04: Avrunding til fast antall desimaler runder 9/8 til 1.12
- **Dom:** enig, og **mye verre enn rapportert**.
- **Gjenskapt:** ja [kjørt], både i kalkulatoren og i numeriske CAS-rader:

  | Innstilling | Inndata | Appen gir | Skoleregelen gir |
  |---|---|---|---|
  | 2 desimaler | 9/8 | 1.12 | 1.13 |
  | 2 desimaler | 5/8 | 0.62 | 0.63 |
  | 2 desimaler | 0.125 | 0.12 | 0.13 |
  | 2 desimaler | 0.045 | 0.04 | 0.05 |
  | 2 desimaler | 1.005 | 1 | 1.01 |
  | 1 desimal | 1/4 | 0.2 | 0.3 |
  | 1 desimal | 0.35 | 0.3 | 0.4 |
  | 0 desimaler | 1/2 | 0 | 1 |
  | 0 desimaler | 5/2 | 2 | 3 |
  | 2 gjeldende siffer | 0.125 | 0.12 | 0.13 |
  | 2 gjeldende siffer | 1.25 | 1.2 | 1.3 |

  - Det er halv-til-partall pluss binær representasjon: 0.45 gir 0.5, men 0.35 gir 0.3.
- **Alvor:** blokker, opp fra viktig. Scenario: læreren velger 0, 1 eller 2 desimaler, som er vanlig for kroner og måltall, og regner 5/2, 1/4 eller 5/8. Svaret er galt etter skoleregelen og vises som riktig.
- **Fasit:** skoleregelen er at siffer 5 eller mer rundes opp, og for negative tall vekk fra null: 2,5 → 3, 0,125 → 0,13.
- **Rotårsak:**
  - `crates/skolecas-expr/src/format.rs:81` (`format!("{value:.places$}")`, fast antall desimaler).
  - `format.rs:31` (`round_significant` via `{:e}`).
  - Rusts formatering runder eksakt binærverdi med halv-til-partall.
  - Alle tallflatene går gjennom dette (`crates/skolecas-api/src/format.rs:126-131`).
- **Retting:**
  - Rund fra eksakt brøk når den finnes: kalkulatoren og CAS har `BigRational`.
  - Ellers rund fra den korteste desimalrepresentasjonen (`{}`), med halv-opp på strengen.
  - Risiko: alle viste tall går gjennom dette. Det berører regneark, sannsynlighet og 2D-etiketter, og trolig mange e2e-forventninger. Test negative tall, 9.995 → 10.00 og overgang til tierpotens.

## L5-G-1: Lagre overskriver en nyere versjon uten varsel
- **Dom:** enig i feilen, uenig i alvoret.
- **Gjenskapt:** ja [kjørt] (`l5.rs`, to Host-økter, filnavn med æøå). B får `Ok(())`, og på disk står bare «Oppgave 1» og «Fra B».
- **Alvor:** viktig, ned fra blokker.
  - Det er datatap, men bare når samme fil er åpen i to økter, eller en gammel økt lever videre etter synkronisering fra en annen maskin.
  - Det er ikke vanlig bruk for én lærer på én PC.
  - De fleste skriveprogrammer for skolen oppfører seg likt.
  - OneDrive har versjonshistorikk som demper skaden.
  - Det bør likevel rettes før betaen, fordi lærere som jobber på skole-PC og hjemme-PC kan treffe det.
- **Fasit:** ikke relevant.
- **Rotårsak:**
  - `crates/skolecas-api/src/files.rs:107-122` sjekker bare dokumentet i minnet (`same_whole_document`).
  - `crates/skolecas-api/src/host.rs:270-284` skriver uten å se på disken.
- **Retting:**
  - Husk endringstid, størrelse og hash fra åpning og siste lagring, og sjekk dem før vanlig lagring. Ved avvik: «Filen er endret siden du åpnet den. Lagre som kopi?»
  - Risiko: falske varsler når synkroniseringsklienter rører filen eller endrer endringstiden. Bruk hash av innholdet, ikke bare tiden.

## L5-G-2: To appøkter kan fjerne hverandres sikkerhetskopi
- **Dom:** enig, og verre enn rapportert.
- **Gjenskapt:** ja [kjørt].
  - GPTs scenario gir `recoverable = false`.
  - I tillegg: en **tredje økt som startes mens to kjører, ser den levende kopien som en kopi fra et krasj** (`recoverable = true`). Den tilbyr å gjenopprette et dokument som er åpent i et annet vindu, og «Forkast» der sletter kopien til den andre økten.
- **Alvor:** viktig (samme som GPT).
  - På Windows starter et nytt trykk på snarveien en ny prosess.
  - Det finnes ingen vakt mot flere instanser [kode]: grep etter `single_instance` i `src-tauri/` gir ingenting, og det finnes ingen `fileAssociations`.
  - Faktisk Windows-oppførsel er ikke verifisert.
- **Fasit:** ikke relevant.
- **Rotårsak:**
  - Én fast fil `autosave.skcas` per datamappe (`crates/skolecas-doc/src/recovery.rs:23-25`).
  - `crates/skolecas-api/src/backup.rs:68-72` sletter den når egen økt er ren.
  - Oppstarten leser den som en kopi fra et krasj (`backup.rs:25`).
- **Retting:** enklest er `tauri-plugin-single-instance`, som fokuserer det åpne vinduet. Det løser også den tredje økten. Alternativet er en kopi per økt med en låsefil eller PID. Lav risiko med pluginen, men den må testes på Windows (VM-en).

## L5-G-3: Et delvis skadet arkiv åpnes med tomt Python-program
- **Dom:** uenig i alvoret.
- **Gjenskapt:** bare lest [kode].
  - `crates/skolecas-doc/src/file.rs:149-160`: en manglende oppføring gir tomt program, og det er bevisst (testen `a_python_program_missing_from_the_archive_is_empty`, som GPT viser til).
  - Skriveren lager alltid en oppføring når `python` er `Some` (`file.rs:61-65`), også når teksten er tom.
- **Alvor:** mindre, ned fra viktig. Et arkiv med intakt `document.json` og en manglende oppføring oppstår ikke ved avbrutt skriving, som gir skadet sentralkatalog og blir avvist, eller ved vanlig lagring. Det krever at noen redigerer ZIP-filen for hånd.
- **Fasit:** ikke relevant.
- **Rotårsak:** som over.
- **Retting:** gi et varsel som ikke stopper åpningen («Programmet i oppgave N manglet i fila») i stedet for å stille tomt program. Sjekk først om testen dekker eldre filer uten oppføring. I så fall må varselet bare komme for formatversjoner som alltid skrev oppføringen.

## L5-G-4: PDF-feil vises delvis på bokmål på engelsk og nynorsk
- **Dom:** enig, og litt bredere enn rapportert.
- **Gjenskapt:** bare lest [kode]. Fem faste norske tekster går inn i `export.pdfFailed`: «en utskrift pågår fortsatt» (`src-tauri/src/pdf.rs:83`), «utskriften ble ikke ferdig» (`:94`), «utskriften stoppet» (`:97`), «utskriften feilet» (`:158`, macOS) og «PrintToPdf feilet» (`:279`, Windows).
- **Alvor:** mindre (samme som GPT).
- **Fasit:** ikke relevant.
- **Rotårsak:** fritekst i `text` i stedet for egne meldingskoder.
- **Retting:** egne koder (`export.pdfBusy`, `export.pdfTimeout` osv.) i `ui/src/i18n/errors/{nb,nn,en}.json`, og fritekst bare for systemfeil. `cargo test` fanger koder som mangler. Liten risiko.

---

## Annet funnet under krysskontrollen
- **[kjørt]:** `Avstand((3,0), s)` og `Avstand((0,0,5), s)` med et punkt skrevet rett inn og et linjestykke blir stående uregnet, uten feil (2D og 3D). Med et navngitt punkt `P` virker det. Jeg har ikke funnet årsaken. Det hører hjemme i L3 og er ikke vurdert for alvor.

## Felles rotårsaker
- **L2-G-2 og L2-G-3:** `numeric.rs:46-97`. Vakten måler bare utslokning i summer, ikke forsterkning i dårlig kondisjonerte funksjoner.
- **L4-G-01 og L4-G-03:** `linspace` + eksakt sammenligning i `skolecas-num/src/stats.rs:204-234`.
- **L5-G-1 og L5-G-2** har ikke samme rotårsak, men samme tema: flere økter mot samme fil eller mappe.

## Ikke verifisert
- Windows, WebView2 og faktisk vindusstørrelse ved 125 og 150 %: L1-G-1.
- Det ekte grensesnittet. Alle mine kjøringer er gjort mot motoren: Session, Host og Construction. UI-funnene er lest i koden og på skjermbildene.
- Flere samtidige prosesser på Windows: L5-G-2.
- Om eldre filformater mangler Python-oppføringen: L5-G-3.

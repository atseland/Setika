# Krysskontroll av L2-Claude, runde 1

Jeg foreslår **to blokkere, seks viktige og fem mindre**. Dommen gjelder selve funnet. Alvor og retting er mine forslag etter beta-README. Alle 13 er gjenskapt på 87f4eed7. Filstier uten prefiks er relative til `crates/skolecas-cas/src/`.

[kjørt] `cargo run -q -p skolecas-api --example gap_runner < saker.jsonl` og `uv run --with sympy python f.py`. Inndata, svar og fasit ligger i `/tmp/skolecas-beta-r1/kryss-gpt-l2/` som `saker.jsonl`, `svar`, `f.py` og `fasit`. SymPy kontrollerer matematikken. Vurdering av meldinger og vanlig lærerbruk er min.

### L2-C-1 · Sumlikninger
**Enig · gjenskapt ja [kjørt] · blokker, opp fra viktig.** Å finne antall ledd er vanlig i S2/R2. `Sum(2k; k, 1, -11)` gir 0, mens løseren godtar −11 for summen 110. Enda tydeligere er `Løs(Sum(k;k,1,n)=56;n)`. CAS gir begge røttene (−1 ± √449)/2, også den positive, selv om ingen heltall passer. SymPy med heltallig n ≥ 0 gir tom mengde. For de fire opprinnelige likningene er svarene 10, 10, 10 og 20. Ulikheten krever heltall n ≥ 14. En lærer skal kunne stole på løsningsmengden selv når feilen er lett å se.

[kode] `series.rs:126–135` returnerer den lukkede formen direkte. `school.rs:128–132,182–194` godtar symbolsk antall og gir et polynom uten antallskrav. Før heltallskravet videre og kontroller kandidatene mot opprinnelig sum. Bevar tom sum for omvendte heltallsgrenser og krev minst ett ledd i AritmetiskSum. Bare en nedre grense slipper fortsatt gjennom positive brøkrøtter.

### L2-C-2 · Store tall
**Enig · gjenskapt ja [kjørt] · viktig.** `Numerisk(2^60)` viser = 1152921505000000000.0 mot 1152921504606846976. De ti gjeldende sifrene er riktig avrundet. Visningen skjuler presisjonstapet. Numerisk modus bruker ≈ for 2^64.

[kode] `numeric.rs:390–405` avrunder før konvertering til desimaltall, og `crates/skolecas-expr/src/number.rs:44–52` legger til .0. Vis standardform med ≈ ved avrunding, eller bevar eksakt heltall.

### L2-C-3 · Inverse funksjoner i grader
**Enig · gjenskapt ja [kjørt] · viktig.** Alle fire svar mangler desimallinje. Første gir asin(2/3) og 180° − asin(2/3), matematisk riktig i gradmodus. SymPy gir 41,8103° og 138,1897°. Ulik merking gjør en vanlig vinkeloppgave vanskelig å lese.

[kode] `angle.rs:323–335` utelater gradtegn på ledd med inverse funksjoner. `crates/skolecas-api/src/cas_rows.rs:1088–1096` har egen desimalberegning i numerisk modus. Bruk den også for ekstralinjen i eksakt modus og merk hele vinkelverdien. Nøyaktig avslag i ekstralinjen er ikke sporet.

### L2-C-4 · Avgrenset trigonometrisk likning
**Enig · gjenskapt ja [kjørt] · viktig.** Alle fem gir `cas.veryManySolutions`. Første har fire røtter, π/12, 5π/12, 13π/12 og 17π/12. Brøkene gir henholdsvis {π/2} og {0, 2π}. Meldingen villeder i vanlige R2-oppgaver.

[kode] `solve/candidates.rs:534–545,228–238` går til globalt søk uten intervall når symbolsk løsning svikter. `solve/forms.rs:386` omskriver dobbel vinkel i motsatt retning. Gjenkjenn produktet som sin(2x)/2, løs teller med nevnerkontroll og avgrens reservesøket før antallet vurderes.

### L2-C-5 · Polynomdivisjon
**Enig · gjenskapt ja [kjørt] · viktig.** Begge gir `cas.polynomialDivision`. SymPy deler i x og gir kvotient x² + 2x + k + 4 med rest 2k + 2, og ax + a med rest a + b. Feilmeldingen beskriver en vanlig parameteroppgave feil.

[kode] `parts.rs:84–91` avviser mer enn ett symbol før divisjonen. Opplys om begrensningen til tallkoeffisienter. Ved støtte for parametere kan divisoren angi variabelen når den er entydig.

### L2-C-6 · Bytt med usant vilkår
**Enig · gjenskapt ja [kjørt] · viktig, ikke blokker.** Alle fire reelle løsningsmengder er tomme. Etter `Løs(sqrt(x)=a;x)` og `Bytt($1;a=-2)` er verdien {x = 4}, men resultatlinjen har også `condition.text = når -2 ≥ 0`. Dermed hevder svaret aldri at 4 gjelder ubetinget. Det er lett å overse vilkåret i en vanlig demonstrasjon med parameter.

[kode] `ui/src/components/ResultLines.tsx:38–44` viser vilkåret separat. `lib.rs:466–481,134–165` fjerner bare sanne tallvilkår. Etter innsetting bør en løsningsliste miste grener med beviselig usanne vilkår, beholde uavgjorte og vise {} når alle faller bort.

### L2-C-7 · Kompleks absoluttverdi
**Enig · gjenskapt ja [kjørt] · mindre.** Også Numerisk lar abs(3 + 4i) stå. Fasit er 5, og abs(1 + i) er √2. Sjeldent i målgruppen og ingen falsk verdi.

[kode] `node/functions.rs:270–286` unntar uttrykk med i fra talltesten og særbehandler i alene. Bruk reell og imaginær del til å beregne modulen når begge er kjente reelle tall. At e^(iπ) står uregnet er også gjenskapt, men krever en egen regel.

### L2-C-8 · Arg
**Enig · gjenskapt ja [kjørt] · mindre.** π/4 og −3π/4 tilsvarer 45° og −135°. Riktig vinkel, uventet enhet i et sjeldent emne.

[kode] `parts.rs:110–111` lager atan2 som kan forenkles til en radianverdi før visning. La Arg følge valgt enhet også når atan2 allerede er forenklet.

### L2-C-9 · Grenser
**Enig · gjenskapt ja [kjørt] · mindre.** ≈ 0.5 og ≈ 3.14159 er korrekte tilnærminger til 1/2 og π. [kode] `calculus.rs:486–519` har numerisk reservevei ved uendelig. Hvilket symbolsk steg som svikter er ikke isolert. Rasjonaliser rotdifferansen og bruk sin(u)/u → 1. Unngå å gjøre et numerisk treff til eksakt bevis.

### L2-C-10 · Hvis
**Enig · gjenskapt ja [kjørt] · mindre.** Alle fire gir `cas.ifUndecided`. Med delt forskrift fikk jeg venstregrense 1, derivert 2x før 1 og 2 ellers, integral 7/3 og røtter −1 og 1, som i SymPy. Omveien virker.

[kode] `convert.rs:81–87` avviser uavgjort vilkår. Vis eksempelet `g(x) := x^2, x < 1; 2x - 1, x >= 1` i hjelpen for meldingen.

### L2-C-11 · Gangetegn
**Enig · gjenskapt ja [kjørt] · mindre.** Begge gir `parse.expected` ved tallet. Tolket som produkt har likningen roten ≈ 0,6411857445 og rekken sum 2. [kode] `crates/skolecas-expr/src/parser/pratt.rs:222–235` godtar ikke tall som neste implisitte faktor. Foreslå eksplisitt * ved bokstav etterfulgt av mellomrom og tall.

### L2-C-12 · Ugyldig logaritmebase
**Enig · gjenskapt ja [kjørt] · blokker, opp fra mindre.** En lærer som viser hvorfor grunntallet må være positivt og ulikt 1, kan naturlig prøve akkurat 1 og −2. CAS svarer x = 1 og x = 4 uten vilkår. Selv `log(1,1)` gir 0. I reell matematikk er begge basene ugyldige. SymPy gir ln(1) = 0 og ln(−2) = ln(2) + iπ. Ingen av dem kan brukes som nevner i den reelle basebytteformelen. Med parameter a viser CAS selv begge kravene.

[kode] `constraint.rs:189–192,290–294` filtrerer bort krav som ikke avhenger av x før inversjonen i `solve/inversion.rs:79`. Separat avviser `arith.rs:328–332` eksakt beregning, men `node/functions.rs:140–152` forenkler deretter log(b,1) til 0. Valider kjente baser før både inversjon og forenkling. Meld ugyldig grunntall og behold vilkårene for symbolsk base.

### L2-C-13 · Nullintervall i ulikhet
**Enig · gjenskapt ja [kjørt] · viktig, opp fra mindre.** Alle tre får `cas.infinitelyManySolutions`. For <, ≥ og ≤ er fasiten henholdsvis ∅, ℝ og [−1,1]. Avstandssummen til −1 og 1 er et enkelt undervisningseksempel. Feilmeldingen påstår det motsatte av fasiten for <, men er markert som feil.

[kode] `inequality.rs:168–192` videresender feilen fra nullpunktsøk. Del ved knekkpunktene og test også hele intervaller der differansen er null. Gi ellers en nøytral melding om at ulikheten ikke kunne løses.

## Overlapp med L2-gpt og kryss-claude-om-gpt

Ingen bekreftet felles rotårsak som tilsier sammenslåing.

- C1, C6 og C12 gjelder vilkår, men mister dem ved ulike steg eller lar dem stå. G1 returnerer alle tall ved identitet i `solve/candidates.rs:556–557` etter at vilkårene er samlet inn.
- C2 viser riktig avrundede sifre med misvisende presisjon. G2/G3 taper presisjon før visning (`numeric.rs:46–58,79–97`). L4-G-04 gjelder avrundingsretning ved halvverdier. 2^60 er ingen slik halvverdi.
- C3 kommer fram til gradvisningen og utelater merket på inverse ledd. G4 stanser tidligere ved `only_angle` for lister i `angle.rs:88–102,203`. C8 går via Arg i `parts.rs`.

**Dekket.** 42 økter med alle 13 hovedfunn og utvalgte kontroller, inkludert delt forskrift og symbolsk logaritmebase.

**Ikke dekket.** Hele det opprinnelige korpuset, andre flater og e2e.

**Ikke verifisert.** Faktisk visning i appen, hvor ofte lærere bruker eksemplene og de uavklarte kodeveiene i C3 og C9.

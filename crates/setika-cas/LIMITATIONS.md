# Kjente begrensninger i setika-cas

Prinsippet er at et galt svar er mye verre enn «kan ikke løse». Der motoren ikke kan stå for
svaret, gir den en feilmelding eller et desimalsvar merket som tilnærming (`exact: false`).

## Tilfeller som avvises med feilmelding

| Eksempel | Hvorfor |
|---|---|
| `Løs(sin(x)/x = 0)`, `Løs(sin(5x)/sin(x) = 0)`, `Løs(sin(6x)/cos(x) = 0)` | Periodisk løsningsfamilie med unntak kan ikke skrives som ett uttrykk. Meldingen sier «svært mange løsninger». Med intervall telles løsningene opp: `Løs(sin(6x)/cos(x) = 0, 0 <= x <= π; x)`. |
| `Løs(tan(x) = 2sin(x))` og andre trigonometriske likninger uten kjent metode | Uendelig mange løsninger; en liste med de 20 nærmeste ville sett komplett ut. |
| `Løs(x^2 = cot(x + 3))`, `Løs(x = e^(-x) + cot(x))` | Én rot ved hver pol gir uendelig mange. Lenger ute ligger de tettere inntil polene enn søket kan se. Bruk `Løs` med intervall (`Løs(likning, a <= x <= b)`). |
| `Løs(e^x = x)`, `Nullpunkt(e^x - 2x)`, `Løs(e^x = 2x, 0 <= x <= 5)`, `Nullpunkt(e^x - 2x, 0, 5)` | Et søk som ikke finner noe, beviser ikke at det ikke finnes løsninger. Meldingen oppgir intervallet. Tom løsningsmengde gis bare når de symbolske metodene viser det (`Nullpunkt(x^2 + 1, -3, 3)`). |
| `Løs(sin(1/x) = 0)` | Løsningene hoper seg opp mot 0. |
| Trigonometriske ulikheter uten intervall der den ukjente står utenfor sin, cos, tan og cot, eller vinklene har ulik vinkelfart (`Løs(sin(x) + sin(2x) > 0)`) | Bare ett vindu som gjentas med perioden kan skrives som løsningsmengde (`Løs(sin(x) > 0)` gir intervaller med en heltallsparameter). Oppgi ellers et intervall: `Løs(sin(x) + sin(2x) > 0, 0 <= x <= 2π; x)`. |
| `Løs(sin(x) = a, x, 0, 2π)`, `Løs(x = x, x, 0, 1)`, intervaller med over 1000 løsninger, og ulikheter der nullpunktene eller definisjonsmengden ikke finnes eksakt (`Løs(max(x, 0) > 0, x, -1, 1)`) | På et intervall må alle løsninger kunne telles opp sikkert. Parametre må settes inn som tall først. |
| `Invers`, `Rang`, `Trappeform` og `Løs` av matriser med bokstaver eller irrasjonale tall | Et pivotelement kunne vært null. `Determinant` med bokstaver støttes opp til 6×6; `+`, `−`, produkt og potens går alltid. |
| `Løs(A x = b, x)` der `A` er singulær og systemet har uendelig mange løsninger | Matriselikningen har ingen entydig løsning. `Løs([[…]])` med totalmatrisen viser dem. Matriser kan høyst være 20×20. |
| `Taylor(ln(x), x, 0, 3)`, `Taylor(sqrt(x), x, 0, 1)`, `Taylor(abs(x), x, 0, 1)`, `Taylor(sin(x)/x, x, 0, 2)`, funksjoner med sprang | Funksjonen må være definert og deriverbar i en omegn av utviklingspunktet, kontrollert på uttrykket slik det er skrevet (også hevbare hull avvises). Orden høyst 20. |
| Ulikheter med `floor`, `ceil`, `round`, `sign`, `mod`, `If` | Løsningsmengden har sprang som ikke finnes av fortegnsskjemaet. |
| `Løs((x - 10^20)(x - 10^20 - 1) < 0)` | Delepunktene er samme flyttall, så fortegnet mellom dem kan ikke etterprøves. Likningen løses eksakt. |
| `Løs(floor(x) = 2)`, `Løs(abs(x - 3) + abs(x + 1) = 4, -5 <= x <= 5)` | Hele intervaller er løsninger. For `abs` uten søkeområde gir `Løs` intervallet (`-1 <= x <= 3`), funnet som der både `<=` og `>=` holder; med søkeområde står meldingen om at likningen gjelder på et helt intervall. |
| `Nullpunkt(nroot(abs(x) - x, 3), -5.5, 6.25)`, `Løs(abs(x) = x, -5 <= x <= 5)` | Funksjonen er null på et helt intervall, så nullpunktene kan ikke listes opp. Meldingen oppgir et slikt stykke. |
| `Løs(sqrt(sin(x)) = a, x)`, `Løs(floor(x) = a, x)` og andre parameterlikninger der betingelsene ikke kan stilles opp eller ikke består kontrollen | Et svar uten riktige betingelser ville vært galt for noen parameterverdier. |
| `Løs(x^2 = a, x, a > 1)` og andre antakelser enn fortegn (`> 0`, `>= 0`, `< 0`, `<= 0`, `!= 0`), antakelser på systemer og ulikheter, `Løs(sin(x) = 0, x, x > 0)` | Antakelsen kan ikke brukes. |
| `Polynomdivisjon(x^2 + 1, k x + 1)`, `Polynomdivisjon(a^2 + k, a - 1)` | Med bokstaver som koeffisienter må divisoren ha et tall som ledende koeffisient i `x` (ellers kunne den vært null), og den variable må hete `x`. Uten bokstaver kan variabelen hete hva som helst. |
| `Løs(Sum(k; k, 1, n) = 12; n)`, `Løs(Sum(k; k, 1, n) = a; n)` | Et antall ledd må være et helt tall som ikke er mindre enn startverdien. Er grensen et uttrykk (`Sum(k; k, 1, 2n)`, `AritmetiskSum(1, 2, n - 1)`), er det grensen som må være et helt tall, ikke `n`: `AritmetiskLedd(3, 4, 2n) = 43` gir `n = 11/2`. Et intervall i `n` står da som det er, også når det ikke har hele tall. Finnes ingen slik løsning, sier meldingen det; avhenger den av en bokstav, gis ikke noe svar. I ulikheter tas intervaller uten hele tall bort. En antakelse (`n > 0`) i en likning brukes ikke på grensen, men løsningene kontrolleres mot den. `NLøs` godtar bare en rot der grensen eksakt er et helt tall, og den eksakte verdien må passe i likningen og i søkebetingelsene (`0 <= n <= 1`). Gjelder `Løs` og `NLøs`. Står summen i en definisjon (`S(n) := Sum(2k; k, 1, n)`) eller en tidligere rad (`$1`), leses antallet fra den skrevne summen. I et system gjelder det når én av de ukjente står i grensene (`Løs({Sum(2k; k, 1, n) = a, a = 110}; n, a)`). Et negativt forhold i `GeometriskLedd` (`Løs(GeometriskLedd(2, -3, n) = -54)` gir `n = 4`) leses som en hel eksponent; passer ingen hel `n`, gis `cas.cannotSolve`. |
| `NLøs(f(x) = 0, x = 2)`, `Løs(f(x) = 0, x = 2)` | `x = 2` er ikke en startverdi: `Løs` søker selv, og en likning til med den eneste ukjente ville gitt et system uten løsning. Gir meldingen `cas.solveStart`. Et søkeområde skrives `Løs(f(x) = 0, 1 <= x <= 3)`. Med ukjente etter semikolon (`Løs(x^2 = 4, x = 2; x)`) er det et system som før. |
| `Delbrøk(1/(x^3 - 2))`, `Delbrøk(1/(x - a))` | Delbrøkoppspalting støtter bare brøktall som koeffisienter og faktorer av grad 1 og 2. |
| `Toppunkt(a x^2 - 4a x)`, `Bunnpunkt(c x^4)`, `Toppunkt(x^3 - 3 b x)`, `Bunnpunkt(c^2 x^(2/3))`, `Vendepunkt(a x e^(-k x), x >= 0)` | Topp-, bunn- og vendepunkter med parametre regnes symbolsk og gjelder generelt (`a ≠ 0`), uten betingelser i svaret, som `Nullpunkt`. Avhenger typen av fortegnet til en parameter, eller finnes løsningen bare for noen verdier, gis `cas.parameterSign`. Typen følger av den første deriverte over første orden som ikke er null i punktet (til åttende orden; ellers `cas.derivativeTestUndecided`), så `Bunnpunkt(x^4 + c)` og `Terrassepunkt(x^3 + c)` gis. En definisjonsmengde, `abs`, brøkpotenser av `x` og andre knekkpunkt gir `cas.parameterDomain`. En radglider på parameteren gir `cas.sliderNeedsValue`. |
| `ln({1, 2})`, `{(1, 2)} + 1` | Lister regnes ledd for ledd bare med regneartene (`+ - * / ^`) og minustegn, ikke gjennom funksjonskall. Ulik lengde gir `cas.listLength`. |
| `Sum(1/k, k, 1, n)`, `Produkt(k, k, 1, n)` | Lukkede former finnes bare for polynomer, geometriske rekker, polynom ganger `r^k` (`Sum(k·2^k, k, 1, n)` gir `2(n·2^n − 2^n + 1)`; med bokstav som kvotient gjelder svaret for `r ≠ 1`) og delbrøker som går opp (`Sum(1/(k(k+1)), k, 1, n)`), og ikke for produkter. Uten lukket form står en endelig sum eller et produkt uregnet; en uendelig rekke gir meldingen i raden under. |
| `Sum(2^k, k, 0, ∞)`, `Sum(1/n^3, n, 1, ∞)`, `Sum(1/(n^2 + 1), n, 1, ∞)` | Rekken konvergerer ikke (`cas.seriesDiverges`), eller det finnes ingen lukket form her (`cas.noClosedForm`). Uendelige rekker kjennes igjen når leddet er geometrisk, `n^d·r^n`, eller en brøk av polynomer i `n` med lineære faktorer (teleskop, ζ(2k), annenhvert ledd med `(-1)^n`). Odde ζ (`ζ(3)`) og andregradsfaktorer uten reelle røtter gis ikke. Med bokstav som kvotient gis summen med vilkåret `\|r\| < 1`. |
| Summer uten lukket form og produkter med over 100 000 ledd, produkter som går ut av flyttallenes område, og numeriske summer der leddene nuller nesten ut hverandre | Vakt mot heng og upålitelige desimaltall. |
| `Løs((-2)^x = -9)` | Negativt grunntall gir ingen reell eksponentialfunksjon. Finner det numeriske søket røtter (`(-2)^x = 4`), gis de som tilnærming. |
| `Løs(x = sqrt(-4))`, `Løs(sqrt(ln(1/2))^2 = x)` | Inndata inneholder tall som ikke er reelle. |
| `KLøs(e^x = -1)` og andre ikke-rasjonale likninger | `KLøs` støtter bare polynom- og rasjonale likninger. |
| `Grense(x sin(x), inf)`, `Grense(sin(2πx), inf)` | Ingen grense. |
| `Grense(sin(tan(x))/x^2, inf)` (sann verdi `0`), `Grense(1/(x (1 + sin(x))), inf)` | Har en nevner (eller argumentet til `ln`) ledd som svinger langt ute eller nær punktet (`sin`, `cos`, `tan` eller sprang med et argument uten endelig grense), må det bevises at den ikke har nullpunkter der; ellers gis `cas.noLimit` i stedet for et anslag (#50, #98). Beviset er fortegnet nevneren til slutt får, eller `N + B` med `B` begrenset av `sin` og `cos` og `N` borte fra null: `1/(x (2 + sin(x)))` gir `0`, `1/(x (1 + sin(x)))`, `1/(x abs(sin(x)))` og `tan(ln(x)/2)/x^4` gir `cas.noLimit`. En begrenset teller over en slik nevner (`sin(tan(x))/x^2`) gir også `cas.noLimit`, selv om grensen finnes. |
| `Grense(e^(a x), inf)` og andre grenser mot `±∞` med ukjente tall som ikke er en brøk av polynomer | `cas.limitParameter`: svaret avhenger av de ukjente. En brøk av polynomer der en ledende koeffisient har ukjent fortegn eller kan bli null, med én ukjent, gis i tilfeller (`Grense(a x, inf)`: `∞ når a > 0, −∞ når a < 0, 0 når a = 0`; `Grense(b x/(b x + 1), inf)`: `1 når b ≠ 0, 0 når b = 0`; E65). Med flere ukjente i de ledende koeffisientene (`(a b x^2 + 1)/(b x + 1)`) gis meldingen. `1^∞`-former (`(1 + 1/x)^x`, `(cos x)^(1/x^2)`) regnes eksakt gjennom `v·ln(u)` når den grensen er eksakt. |
| `Grense((2^x + 3^x)^(1/x), inf)` (sann verdi 3) | Overløp før verdiene har stabilisert seg. |
| `Grense(sin(ln(x))/10^6, inf)`, `Grense(ln(x) - x^(1/20) + sin(x), inf)` og andre sakte forløp som vekstrangeringen ikke dekker | Mot `±∞` rangeres logaritmer, potenser og eksponentialfunksjoner symbolsk. Ellers må stikkprøvene vise tydelig konvergens (relativt til størrelsen på verdiene), og for sakte forløp må prøver helt ut til `10^200` stemme. |
| `Grense(1/sqrt(x), x, -inf)`, `Grense(asin(x), inf)` | Funksjonen er ikke definert når variabelen går den veien. |
| Faktorisering av heltall over 200 biter, eller med to svært store primfaktorer | Et sammensatt tall skal aldri vises som primfaktor. |
| `Numerisk(1 - cos(10^-9))` | Leddene nuller ut hverandre; bare uttrykk med tall, røtter, π og e regnes med høy presisjon. |
| `Numerisk(10^400)`, `Numerisk(1/10^400)`, `Numerisk(e^(-745))` | Utenfor flyttallenes område, eller under det minste normale flyttallet, der nesten alle sifre er borte. |
| `Numerisk((sin(π + 10^-16) - sin(π))/10^-16)`, `Numerisk(acos(cos(10^-8)))` og andre uttrykk der feilgrensen viser at ingen sifre kan stoles på | Et desimaltall med feil fortegn eller feil størrelse ville sett riktig ut. I en eksakt rad utelates da ≈-linja. Nær en pol eller kanten av definisjonsmengden (`tan(π/2 - 10^-10)`, `acos(1 - 10^-12)`) vises bare sifrene feilgrensen holder. Store tall gis i standardform (`1.152921505·10^18`) i stedet for med oppdiktede sifre, også avrundede heltall fra 10^10 (`2^35` i numerisk modus gir `3.435973837·10^10`). |
| `Numerisk(sin(10^23))`, `Numerisk(sin(10^6 π + 1/3))`, `Integral(cot(e^30) x, x, 3, 7)` | Argumentet til en trigonometrisk funksjon er over `10^6` og ikke et eksakt flyttall, så desimalene ville vært meningsløse. `abs` av slike står uregnet, og integralet av en konstant (`Integral(cot(e^30), x, 3, 7)`) gis eksakt. |
| `Faktoriser(x^105 - 1)` | Faktorisering stopper ved grad 100. |
| `Deriver(f, x, 25)`, `Sum(k, k, 1, 10^13)` | Høyst orden 20, og summegrenser høyst `10^12` i tallverdi. |
| Uttrykk dypere enn 600 nivåer eller med over 20 000 noder | Vakt mot stakkoverløp. |
| Beregninger over arbeidsbudsjettet (ca. 4 s), f.eks. `Utvid((x+y+z+w)^100)` | Vakt mot heng og minnebruk. Tunge oppgaver nær grensen (`Løs((x+1)^100 = 2)`) kan gå på en rask maskin og avvises på en treg eller i debug-bygg. |
| Polynomlikninger av høy grad uten kjent metode, der røttene ikke kan bevises eksakt og det numeriske søket heller ikke finner noen | Hver numerisk polynomrot (opp til grad 40) må gi eksakt fortegnsskifte, og antallet må stemme med Sturms setning. |
| `KLøs` av høyere grad uten eksakt metode, når de komplekse tilnærmingene ikke består kontrollen (gjelder bl.a. grad over 40) | Samme grunn. |
| `Nullpunkt(sin(x), 0, 100000)`, `Løs` med intervall og over 1000 røtter | En avkortet liste ville sett komplett ut. |
| `Tangent` i et punkt der det opprinnelige uttrykket ikke er definert (`Tangent(2, (x^2-4)/(x-2))`) | Det finnes ingen tangent der. |
| `Tangent(P, f)` fra et punkt utenfor grafen der røringspunktene ikke er et endelig sett motoren finner sikkert (`sin(x)`, `e^x` fra `(0, 2)`) | `cas.tangentsFromPoint`; eleven skriver x-verdien. For en kurve i `x` og `y` (`Tangent((2, 0), x^2 + y^2 = 1)`, også `Sirkel((0, 0), 1)` med senter og radius eller senter og punkt) løses røringspunktene eksakt for kjeglesnitt; går ingen tangent gjennom punktet, gis `cas.noTangentFromPoint`, og kan de ikke finnes sikkert, `cas.tangentOffCurve`. Et objekt laget med én tangent får ikke flere linjer når punktet dras dit det går flere (da står det udefinert), som for en sirkel. |
| Bestemte integraler der integranden er udefinert i en del av intervallet | Integralet finnes ikke selv om en antiderivert kan settes inn i endepunktene. |
| Sterkt svingende numeriske integraler som ikke konvergerer | Kvadraturen krever relativ feil under `1e-8`. |
| `Integral(sin(x), x, 0, inf)`, `Integral(1/(1 + x^4), x, 0, inf)`, `Integral(e^(-a x^2), x, -inf, inf)` med ukjent fortegn på `a` | Uegentlige integraler gis når antideriverten har eksakte grenser, for `P(x)·e^(-a x² + b x + c)` med `a > 0` (over hele linja for alle `b`, ellers med `b = 0`), og som `cas.divergentIntegral` når `x·f(x)` har en grense som ikke er null. Andre konvergente integraler uten antiderivert gir `cas.improperUnknown`. Motoren antar ikke `s > 0` fra en annen rad, så `Integral(e^(-x^2/(2s^2)), x, -inf, inf)` gir `abs(s)` der fasit har `s`. |
| `Integral(e^(-e^(10 (x - 7.123456)^2 + sin(x))*10^6), x, -900, 1000)` | De stasjonære punktene kan ikke finnes, og oppdelingene ser bare null: en smal topp kunne blitt oversett. |
| `Integral(e^(-10^12 (atan(x) - 1)^2 - 1), x, -900, 1000)`, `Integral(1/sqrt(abs(x - sqrt(2))), x, 0, 3)` | Kvadraturen når ikke feilkravet (avrundingsstøy, eller en integrerbar singularitet inne i intervallet). Meldingen sier at integralet ikke kunne regnes ut nøyaktig nok. «Divergerer» meldes bare når integranden vokser minst som `1/\|x − c\|` mot et punkt, eller en antiderivert går mot `±∞`; en divergens med verdier utenfor flyttallene (`e^(1/x)`) får derfor også den første meldingen. |

## Differensiallikninger (`LøsODE`)

Støttet: `y' = g(x)`; lineære likninger av første orden; separable likninger der `y`-siden er et
andregradsuttrykk (også den logistiske), `(a y + b)^n` med `n` lik −1, 1/2, 2 eller 3, eller
`e^(k y)`; lineære likninger av andre orden med konstante koeffisienter, med høyreside satt sammen
av polynomer, eksponentialfunksjoner, sinus og cosinus (og `y'' = f(x)`). Hvert svar settes inn i
likningen i tallpunkter før det gis.

Avvises med feilmelding:

| Eksempel | Hvorfor |
|---|---|
| `LøsODE(y' = x + y^2)`, `LøsODE(y' = cos(y))`, `LøsODE(y' = y (1 - y)(2 - y))`, `LøsODE(y' = y^4)` | Verken lineær eller en separabel form som støttes. Bruk `NLøsODE`. |
| `LøsODE(y'' + x y = 0)`, `LøsODE(y'' + y = tan(x))`, systemer og høyere orden | Ingen støttet metode. |
| `LøsODE(y'' + k^2 y = 0)`, `LøsODE(y' = y^2 - a)` | Løsningsformen avhenger av fortegnet til bokstavene. |
| `LøsODE(y' + y = ln(x))` | Integrerende faktor gir et integral motoren ikke finner. |
| `LøsODE(y'' + y = 0, y(0) = 0, y(π) = 0)`, `LøsODE(y' = sqrt(y), y(0) = 0)` | Betingelsene gir ingen entydig løsning. |
| Andre orden med bare én betingelse | Oppgi to eller ingen. |

Merk:

* Konstante løsninger konstanten ikke gir, står som egne ledd i svaret (`y' = y^2` gir
  `{y = -1/(C_1 + x), y = 0}`). Når koeffisienten foran `y'` har andre nullpunkter enn `y = 0`
  (`(y - 1) y' = y - 1`), kan en konstant løsning mangle.
* En løsning med startverdi gjelder på det største intervallet rundt startpunktet der formelen er
  definert og deriverbar (`y' = y^2, y(0) = 1` gir `-1/(x - 1)`, gyldig for `x < 1`). Intervallet
  oppgis ikke.
* Bokstaver i likningen forutsettes å gi det generiske tilfellet (`y' = k y (1 - y/M)` forutsetter
  `k ≠ 0` og `M ≠ 0`).
* Uten `x` eller `t` i likningen er variabelen `x`; skriv `dN/dt` eller `N'(t)` for en annen.
* Tolken leser `dy/dx` (to forskjellige enkeltbokstaver) som `y'(x)` overalt, med mindre `d`,
  `dy` eller `dx` er definerte navn. `dv/dt` er altså en derivert, ikke en brøk av produkter.
* En løsning uten frie konstanter tegnes når den defineres som funksjon (`f(x) := LøsODE(y' = 2y,
  y(0) = 3)`); står den alene, vises likningen `y = …` uten figur. En generell løsning har
  konstantene `C_1`, `C_2`: alene vises den som likningen `y = C_1·e^(2x)`, og definert som funksjon
  (`g(x) := LøsODE(y' = 2y)`) står den som `g(x) = C_1·e^(2x)`. Den tegnes ikke, heller ikke når
  `C_1` har en verdi, så raden har ikke øye, konstantene får ingen glider, og merknaden
  `cas.ode.general` ber om en startverdi (`LøsODE(y' = 2y, y(0) = 1)`; test
  `ode::a_general_solution_defined_as_a_function_is_not_drawn` i `setika-api`).

Den numeriske kurven fra `NLøsODE` stopper ved
singulariteter og når den har gått langt utenfor utsnittet; svært stive likninger kan stoppe før
sluttverdien (grensen er 20 000 skritt i hver retning).

## Svar som kan være ufullstendige eller unøyaktige

Disse gjelder tilnærmede svar (`exact: false`). De er sjeldne, men kan ikke utelukkes. Når et svar
bygger på et numerisk søk som ikke kan garantere en fullstendig liste (også eksakte røtter som
søket fant), får raden merknaden `cas.searchedSolutions` eller `cas.searchedPoints`. Det gjelder også
`Skjæring`, `Nullpunkt` og `Ekstremalpunkt` som objekter i figuren (`S := Skjæring(f, g)` med
`f(x) := sin(x)`, `g(x) := x/10`); en skrevet `Sirkel(…)` eller `Linje(…)` gir eksakte punkter uten merknad:

* **Numerisk rotsøk** dekker `[-10^6, 10^6]` (tett i `[-100, 100]`). Røtter utenfor oppdages bare
  når funksjonen skifter fortegn i utvalgte fjerne punkter. To røtter tettere enn prøveavstanden
  (0,01) uten pol, definisjonskant eller derivert nullpunkt i nærheten finnes bare når prøvene
  viser en dump ned mot null (`|f| < 1`) mellom dem, og kan ellers overses.
  For dobbeltrøtter prøves også større verdier når tre prøver ligner en parabel som
  tangerer aksen. Søket kan fortsatt overse en dobbeltrot eller en spiss rot som ikke er
  rot i en egen del av uttrykket (`abs(cbrt(x^2 - 2) + x - sqrt(2))`).
* **Verdier nær flyttallsstøyen**: en funksjon som går ned til under `10^-12` i en lukket kant
  av definisjonsmengden, eller har en dump under
  `10^-10` som går minst hundre ganger dypere enn nabopunktene (`Nullpunkt((x - 0.3)^2 +
  10^(-18), -1, 1)`), meldes som nullpunkt. Hull (brudd på `≠ 0` eller `> 0`) meldes ikke; en
  ekte rot nærmere en pol eller en åpen kant enn omtrent `10^-12` regnes som del av hullet
  (`Løs(ln(x - 1) + 27 + x = 0, 0 <= x <= 3)` gir `x = 1.0000000000006914`, med 17 siffer så roten ikke leses som polen).
* **Spisser og knekk**: den deriverte søkes ikke tettere inntil en knekk enn `10^-6`
  (relativt). Et annet ekstremal- eller vendepunkt nærmere enn omtrent `2·10^-6` vises ikke, og
  knekken kan da feilaktig stå i lista (`Ekstremalpunkt((x - 1 - 10^(-7))^2 + abs(x - 1)/10^8,
  0, 3)` har `Bunnpunkt = (1, 10^-14)`). En spiss flatere enn omtrent `abs(x - a)^(1/180)` kan ikke skilles
  fra et sprang og tas ikke med. Et flatt knekkpunkt som bare finnes numerisk, kan mangle når
  den deriverte er avrundingsstøy rundt det (`Ekstremalpunkt(abs(e^x - x - 2)^3, 0, 3)` mangler
  bunnpunktet `(1.14619322062, 0)`).
* **Røtter svært nær en pol eller definisjonskant** (avstand rundt `10^-10`) har færre riktige
  sifre enn de 12 som vises; innsetting kan da gi stort avvik.
* **`Løs` med intervall (numerisk søk)** øker oppløsningen til antall røtter står stille. Svært tette røtter kan
  likevel gå tapt.
* **Polynomer over grad 40** løses med det numeriske søket uten kontroll av antall røtter.
* **Funksjonsdrøfting**: nullpunkter, topp-, bunn-, terrasse- og vendepunkter bygger på de samme
  søkene. Topp-, bunn- og terrassepunkter klassifiseres etter fortegnet til `f'` på hver side
  (ikke `f''`, som er null i `x^4` og `x^3`). Lokale ekstremalpunkter utelater endepunktene.
  `Maks(f)` og `Min(f)` tar med lukkede ender, grenser mot åpne ender og mot ±∞, og punktene der
  funksjonen får eller mister definisjon (`cas::domain_breaks`): endepunkter som `x = ±1` i
  `sqrt(x^2 - 1)`, poler og hull, der grensen bare nærmes (`Min((x-1)^3/(x-1))` gir `fn.notAttained`).
  Det gjelder også uten definisjonsmengde (`Min(x^2)` = 0, `Maks(sin(x))` = 1, `Min(sqrt(x))` = 0). Finnes
  verdien ikke, gir de `fn.maxUnbounded`/`fn.minUnbounded` (vokser eller avtar uten grense) eller
  `fn.notAttained` (en grense som bare nærmes), med råd om å avgrense definisjonsmengden. To kandidater
  som ligger tettere enn desimaltallene skiller (`10^16 + x` med `x > 0`), sammenlignes eksakt. Kan
  punktene ikke finnes eksakt og alle sammen (`tan(x)` på hele tallinja), eller svinger funksjonen
  uten grense (`Maks(x sin(x))`), gir de `fn.extremeUnknown`. Med begge ender på definisjonsmengden
  teller bare punktene der (`tan(x)` på `[0, 1]` gir `Min` = 0, på `[1, 2]` `fn.minUnbounded`).
  `Maks(f, a, b)` gir `list.summaryInterval` (intervallet hører på funksjonen), og `Snitt`, `Median` og de
  andre oppsummeringene på en funksjon gir `list.summaryFunction`. Et terrassepunkt krever at `f'` er null der; en knekk eller
  loddrett tangent uten fortegnsskifte er ingen av delene. Eksakte punkter i et intervall
  brukes bare når de svarer ett for ett til det numeriske søket. `Toppunkt(f)` er en liste (ikke punkter på grafen); det er `Ekstremalpunkt(f)` som lager punkter, og
  søket grafen bruker, ser bare på det indre og på topp- og bunnpunkter. `Ekstremalpunkt(f)` gir
  aldri terrassepunkter. `Nullpunkt(f, n)` og `Ekstremalpunkt(f, n)` lager punkt nummer n
  i figuren; nummeret må være et helt tall fra 1 (`cas.pointNumber`), og et intervall etter nummeret
  (`Ekstremalpunkt(f, 1, -20, 20)`) gir `cas.intervalRemoved` som de andre intervallformene (E106,
  forslag fra sporet `rest2`). En variabel som ikke står i funksjonen (`Ekstremalpunkt(f, a)` med
  `f(x) := x^3 - 3x`) gir `cas.foreignVariable`, som sier hvilken variabel funksjonen har, i stedet for
  svaret for en konstant funksjon (`{}`). Det gjelder punktene og `Asymptote` også for uttrykk uten navn,
  og `Derivert`, `Integral`, `Grense`, `Taylor` og trappesummene for funksjoner med navn; `Derivert(x^2; a)`
  er fortsatt `0`, og en annen bokstav som står i funksjonen er lov (`Deriver(g(s); x)`, N2) (forslag fra
  sporet `rest2` etter PLs krav).
* **Generelle løsninger på grafen**: familier med heltallsparameter (`sin(x) = 0`, `f' = 0`)
  gir eksakte punkter i utsnittet, høyst 100 om gangen (de nærmest midten). Topp og bunn fra
  familier krever at alle nullpunktene til `f'` er familier, lineære i parameteren, og at `f` ikke
  har knekk; ellers (og med halvåpen definisjonsmengde) søkes det numerisk i utsnittet.
  `Ekstremalpunkt(sin(x))` i CAS-visningen har ingen generell form og gir `cas.infinitelyManyPoints`.
* **Nullintervaller** gjenkjennes når et stykke på minst en tusendel av intervallet er null og
  uttrykket forenkles til null der etter at `abs`, `min`, `max` og funksjonene med sprang er
  skrevet ut. Kortere stykker, og stykker der forenklingen ikke strekker til, behandles som før
  (vanligvis «fant ingen løsning»).
* **`Numerisk` med delvis utslokning** viser færre sifre enn bedt om (`Numerisk(1 - cos(0.0001))`
  gir `0.000000005`).
* **Numeriske grenser** (6 sifre) er anslag fra stikkprøver, ikke bevis, også når svaret er `∞`
  eller `-∞`. Går verdiene ut av flyttallenes område før tre tierpotenser er prøvd
  (`Grense((1 + 1/x)^(x^2)/e^x, inf)`, sann verdi `e^(-1/2)`), avvises grensen. En funksjon som først endrer seg langt ute (f.eks. et ledd som `x/10^12`) kan lure
  anslaget.
* **Numerisk integrasjon** bruker en felles periode når variabelen bare inngår i sinus
  og cosinus med samme absolutte rasjonale frekvens. Hele perioder og resten regnes hver for seg.
  Uten kjent oversikt over stasjonære punkter søker motoren i opptil åtte indre uttrykk.
  Kjente hjelpepunkter fordeles på høyst 32 delintervaller med opptil 60 punkter i hvert.
  Ved overskredet grense eller uenighet mellom oppdelingene får eleven en melding.
  En ukjent topp mellom alle prøvepunktene kan fortsatt overses.
* **Røtter nær åpne kanter og poler** undersøkes på hver side av lineære grenser
  og rasjonale nullpunkter til polynomer opp til grad 12. For grad 2–12 prøves også
  irrasjonale grenser med eksakt forskyvning rundt en tilnærmet rot. Numerisk søk kan overse en grense.
  Motoren flytter origo til grensen med brøkregning og halverer intervaller med fortegnsskifte.
  Ekstrakontrollen støtter korte uttrykk med rasjonale tall, sum, produkt, heltallspotenser
  fra −12 til 12 og naturlig logaritme. For positive heltallspotenser av hele differansen søker den også i grunntallet. Den finner ikke nødvendigvis røtter uten
  fortegnsskifte, flere røtter svært tett sammen eller røtter som avrundes til selve kanten.
  Logaritmen bruker flyttall med en sikkerhetsmargin, så kontrollen er ikke et formelt bevis.

## Definisjonsmengder

* Forenklingen utvider av og til definisjonsmengden, som i andre CAS: `x/x → 1`,
  `sqrt(x)^2 → x`, `e^(ln x) → x`, `(x^2 - 1)/(x - 1) → x + 1`. Svaret får ingen merknad om
  kravene svaret ikke viser (D345 B1); eleven skal selv kjenne begrensningene, og appen sier fra
  når en ugyldig verdi regnes ut: «Ikke definert for x = −1», og «Ikke definert» uten variabel.
  Kravene finnes med `lost_conditions` (prøvd i nullpunktene til kravene og ellers med
  stikkprøver). En definisjon der forenklingen tok bort et krav (`h(x) := x/x`,
  `f(x) := (x+1)/(x^2-1)`), vises og regner videre slik den er skrevet, så `h(0)` er ikke
  definert (D345 H1). En likning eller ulikhet med eller uten navn følger samme regel
  (`(x^2-4)/(x-2) = 4`, D345 Q1a). Det samme gjelder visningen av en brøk forenklingen forkortet uten at et
  krav forsvant (`(2x+4)/2`, `(x^2+1)/(x^2+1)`); da regnes det videre med det forenklede. Kjente
  verdier settes inn i den skrevne formen (`(a x + 3)/3` med `a := 3` gir `(3*x + 3)/3`). Andre
  definisjoner vises forenklet (`q(x) := 2x+3x` gir `5*x`; agentens forslag). Likningsløser, ulikheter, grenser mot `±∞` og bestemte integraler bruker
  betingelsene fra det opprinnelige uttrykket (én tabell for alle funksjoner, også `cot`, `sec`,
  `csc` og `nroot(x, n)`), og betingelser som er en del av svaret, står (D345 B2).
* En irrasjonal eksponent krever `grunntall ≥ 0` (`x^π`), og `> 0` når den er negativ
  (`x^(-π)`), likt i skrevne og forenklede uttrykk.
* `nCr(n, k)` og `nPr(n, k)` er definert for hele tall med `n ≥ 0` (og er `0` når `k < 0` eller
  `k > n`), likt i `Forenkle` og i `eval_f64`. Utenfor står de uregnet, i flyttall `NaN`. Mer enn
  1000 faktorer regnes ikke ut.
* Kjerneregelen gir `0/0` der en radikand er null på et helt stykke: den deriverte av
  `nroot(abs(x) - x, 3)` er `0` for `x > 0`, men formelen som vises, har ingen verdi der.
* Heltallsparameteren i periodiske løsninger får et navn som ikke står i likningen.
* For identiteter svarer `Løs` med alle tall der uttrykket er definert (`Løs(x/x = 1)` gir
  `x < 0, x > 0`), også med grenser på den ukjente.
* `Løs` av én likning med parametre gir betingede svar: `Løs(sqrt(x) = a, x)` gir
  `x = a^2 når a ≥ 0`. Betingelsene utledes av omformingene og definisjonsmengdene og
  kontrolleres med stikkprøver av begge fortegn. En betingelse fjernes bare når den er bevist ut
  fra uttrykket eller antakelsene (`Løs(v = sqrt(2gh), h, v > 0)`).
* Betingelsene sier når de listede løsningene gjelder, ikke hva som skjer ellers:
  `Løs(a x = 1, x)` gir `1/a når a ≠ 0` uten å si at det ikke finnes løsninger når `a = 0`, og
  `Løs(a x = 0, x)` nevner ikke at alle tall er løsninger da. Enkeltpunkter der to parametre er
  like, kan ha flere løsninger enn betingelsene dekker. `Bytt($n; a = 0)` på en slik rad løser
  likningen på nytt med verdien satt inn, så svaret der er riktig (`{}` eller alle tall; forslag
  fra spor cas, E38 (20)).
* Betingelsene er ikke alltid de enkleste mulige (`b^2/a^2 når b/a ≥ 0 og a ≠ 0`), noen kan
  følge av de andre, og motstridende antakelser kan gi en løsning med betingelser som aldri holder
  (`Løs(sqrt(a) sqrt(x) = b, x, {x < 0, b > 0})`) i stedet for `{}`.
* En eksponent med bokstaver forutsetter positivt grunntall (`a^x = b` gir `a > 0`). Det
  gjelder også når den ukjente står i grunntallet: `Løs(x^n = a, x)` gir bare `a^(1/n)` når
  `a > 0`, og `Løs(x^n = 16, x)` nevner ikke `-2` for `n = 4`. En antakelse om at den ukjente er
  negativ avvises da, og det samme gjør likninger uten positiv løsning (`Løs(x^n = -4, x)`,
  `Løs(x^n = 0, x)`) i stedet for å svare `{}`.
* Der definisjonsmengden inneholder ukjente funksjoner (`x + g(a) = 0`), er svaret generisk uten
  betingelser. `KLøs`, `Nullpunkt` og lineære systemer med parametre gir fortsatt generiske svar;
  systemene forutsetter at determinanten ikke er null.
* I appen leses en bokstav med tall foran en parentes (`K0 (1 + r/100)^n`) som et produkt når
  navnet ikke er en definert funksjon. Motoren brukt alene (`setika_expr::parse`) leser det som
  et kall; `Løs` tolker det da som et produkt når argumentet er en sum, differanse eller brøk uten
  den ukjente, og med den ukjente i argumentet bare for startverdier (`K0`, `N0`) foran en potens
  med bokstaver i eksponenten.
* Summer med bokstaver som grenser forutsetter hele tall der øvre grense er minst én under nedre.

## Mangler

* Faktorisering søker etter andre- og tredjegradsfaktorer med heltallskoeffisienter.
  `Faktoriser` prøver rasjonale røtter i t når polynomet kan skrives i t = x^k,
  for eksempel (x^9 + 2)(x^9 + 3). Kommandoen prøver i tillegg grad 4–8 for polynomer i én variabel med Newton-interpolasjon
  av divisorverdier og eksakt divisjonskontroll. Likningsløseren bruker det kortere søket.
  Søket kan stoppe ved mer enn 20 000 kandidater eller når regnebudsjettet er brukt opp.
  For polynomer av partallsgrad fra 8 til 64 prøves også A² − B² når graden til B²
  er mindre enn graden til A og A og B har heltallskoeffisienter.
  Andre faktorer av høyere grad uten rasjonale røtter kan bli stående samlet. Er en faktor som står
  igjen, ikke vist irredusibel (søket ga opp, eller metodene dekker ikke formen, som `x^3 y^3 + 1`),
  får raden merknaden `cas.factorUnproven`: faktorene som vises er riktige, men en av dem kan ha
  flere faktorer. Det samme gjelder når en potens med eksponent over 200 ikke er skrevet ut
  (`Faktoriser(x^300 - 1)`).
* `Løs` slår sammen logaritmer med samme grunntall (`ln`, `lg` eller `log(b, u)` med et tall som grunntall) og
  løser eksakt: `Løs(log(2, x) + log(2, x - 2) = 3)` gir `x = 4` uten merknad. Med ulike grunntall
  (`Løs(log(2, x) + ln(x) = 1)`) løses likningen med søket og får merknaden.
* `Forenkle` slår sammen logaritmer bare når alle argumentene er positive rasjonale tall med samme
  grunntall (`ln(2) + ln(3)` blir `ln(6)`, `ln(6) - ln(2)` blir `ln(3)`); `ln(x) + ln(y)` står urørt, fordi
  det ikke gjelder for alle x og y. `Utvid` skriver ut `sin` og `cos` av en sum med 2–4 ledd
  (`sin(x + y)`, også `sin(x + 30)` i gradmodus), men ikke av et multiplum (`sin(2x)`).
* Tredjegradslikninger med rasjonale koeffisienter og tre irrasjonale reelle røtter gis i `Løs` og
  `Nullpunkt` på cosinusform (`x^3 - 3x + 1 = 0` gir `2*cos(2*π/9)` m.fl.); vinkelen står som `acos(…)/3`
  når den ikke er en kjent vinkel. Brukt videre inne i motoren (grensene i `Integral(abs(…))`) regnes
  røttene som desimaltall, fordi uttrykkene ellers blir svært lange. Med én reell rot (`x^3 + x + 1 = 0`)
  er svaret et desimaltall; Cardanos formel brukes ikke. En rot fra det numeriske søket vises eksakt bare
  når den er en brøk med nevner høyst 12 som gir null ved eksakt innsetting (`Løs(acos(x) - 2 asin(x) = π)`
  gir `-1/2`); andre eksakte røtter (`sqrt(2)`, `π/5`) står som desimaltall med ≈. Eksakte verdier av
  `sin`, `cos` og `tan` finnes for multipler av π/12 (15°).
* `Asymptote` uten avgrenset definisjonsmengde gir polene til `tan`, `cot`, `sec`, `csc` og nevnere med
  `sin`/`cos` som en familie (`x = π/2 + k·π`). Familien avgjøres for hver k bare når funksjonen er bygd
  av deler som gjentar seg (trigonometriske funksjoner av `a·x + b`, også `ln(cos(x))`) og algebraiske
  faktorer uten `sin`/`cos` (`x - 3π`, `x^2 + 1`), satt sammen med `·` og `/`, eller med `+` helt ytterst
  der hvert ledd er det ene eller det andre. Da kan bare nullpunktene og polene til de algebraiske delene
  være unntak; de prøves med ensidige grenser og står som `k ≠ n` (`(x - 3π)/sin(x)` gir
  `x = k·π (k ∈ ℤ, k ≠ 3)`). Prøvemedlemmene k = −4 til 4 avgjør resten. Andre former (`x·tan(x) −
  3π·tan(x)`, `ln(x)·tan(x)`, `e^x·tan(x)` der grensen ikke finnes), blandede prøvemedlemmer og
  algebraiske faktorer med bare numeriske nullpunkter gir `cas.asymptotePeriodic` med råd om et avgrenset
  definisjonsområde. Familier som er asymptoter bare for annenhvert medlem deles ikke opp.
* `Løs` med grenser på den ukjente og en rot med én parameter gir roten med vilkåret på parameteren
  (`Løs(5/2 x + 1 = y, 0 <= x <= 4; x)` gir `x = 2y/5 - 2/5 når 1 ≤ y ≤ 11`). Flere røtter
  (`x^2 = a`) eller flere parametre (`a x + b = 0`) gir fortsatt `cas.boundUndecided`.
* Fortegnskrav for to trigonometriske funksjoner på et intervall (`Løs(cos(x) < 0, sin(x) > 0, 0 <= x <
  2pi; x)`) og likningssystem med vilkår (`p > 0, q > 0`) løses ved å prøve de eksakte løsningene mot
  vilkårene. Kommer løsningene fra et numerisk søk, gis svaret som desimaltall.
* Et likningssystem der den siste ukjente bestemmes av én periodisk likning, gir den generelle formen
  (`Løs({y = sin(x), y = 0}; x, y)` gir `{x = k·π, y = 0} (k ∈ ℤ)`; E102, forslag fra sporet cas4). Må den
  periodiske løsningen settes inn i en likning til (`{y = sin(x), x = y}`), går systemet til søket som før.
* Midtpunkt, sentrum, linjelikning og avstand punkt–linje i planet og midtpunkt i rommet gis eksakt når
  inndataene er hele tall eller brøker (`(5/2, 4)`, `y = -2x/3 - 1/3`); med desimaltall eller et punkt
  som er dratt, står svaret som desimaltall, og det samme gjelder koordinater med funksjoner (`cos(90)` i gradmodus). Et mål av et punkt motoren ikke
  kan skrive eksakt (`Avstand(Midtpunkt(A, B), O)`, `Midtpunkt(Segment(A, B))` inni en annen kommando,
  eller `Avstand(M, O)` med `M := Midtpunkt(A, B)` på en CAS-rad) gir tallet i figuren merket `≈`. En
  senere rad kan regne videre med navnet på målet (`d + 1`); målet er tallet i figuren og alltid tilnærmet,
også når det ser helt ut (E93).
* En linje med ukjente tall i retningen (`l: (1, 2) + t*[0, a]`, `Linje((1, 0, 0), [a, 0, 0])`) gjelder bare når
  retningen ikke er nullvektoren. Raden får vilkåret (`l: x = 1 når a ≠ 0`; med flere ukjente
  `a^2 + b^2 ≠ 0`), og mål på linjen i rader under tar det med (`Avstand((0, 0), l)` = `1 når a ≠ 0`). Vilkåret
  løftes i rom- og linjekommandoene (`space_exact::command`), og et svar med vilkår kan regnes videre i
  vanlig regning: `Avstand((0, 0), l) + 1` gir `2 når a ≠ 0` (E61 (12), `map_parts.rs::without_when`; forslag fra
  sporet cas4). Inne i andre kommandoer enn mål (`Løs`, `Deriver` …) står vilkåret ikke løftet.
* `Binomisk` og `Hypergeometrisk` med eksakte inndata gir en brøk i eksakt modus når nevneren er høyst 1000
  (`Binomisk(10, 1/2, 3)` gir `15/128`), ellers desimaltall, og bare når kallet står alene (ikke inni
  en sum eller et produkt). En kumulativ sum med store brøker (`Binomisk(2000, 1/6, 300, sann)`) gis som
  desimaltall; numerisk modus gir alltid desimaltall. Sannsynlighetspanelet er uendret.
* Integral av `abs(...)` med nullpunkter som ikke kan skrives eksakt gir et kort desimaltall, ikke en
  brøk med mange sifre.
* Matriser tegnes ikke som egne figurer. For `A := [[1,2],[3,4]]` virker
  `f(x) := Determinant(A)*x`. Bruk `A*[[1],[2]]` for et kolonneprodukt.
  I 2D og 3D kan en kvadratisk matrise virke på punkter og vektorer med samme dimensjon.
  `A*(1,2)` gir punktet `(5,11)`. `Element(A; 1,2)` gir 2. Rad og kolonne telles fra 1.
  Hele figurer transformeres ikke.
* Et avrundet svar i eksakt modus gis videre med 15 gjeldende siffer, ikke med de ti som vises
  (`N := 8*10^9*1.01^100`, så `N/8 ≈ 2704813829`); radene som bruker det, får `≈`. Små differanser
  mellom store avrundede tall (`N - 21638510640 ≈ -4.6278`) har bare de sifrene 15 siffer i `N`
  gir. Et heltall i en ≈-rad med mer enn 15 sifre, eller med nuller i stedet for de siste
  sifrene, står på standardform. Numerisk modus gir det eksakte svaret videre.
* `abs` regnes ut for tall på formen `a + bi` (`abs(3 + 4i) = 5`). Andre komplekse uttrykk
  (`abs(e^i)`, `abs(sqrt(i))`) står uregnet.
* I gradmodus står `Løs(sin(x) = sin(40))` som `asin(sin(40))` uten gradtegn.
  Løsninger med `asin`, `acos` eller `atan` av andre tall får en ≈-linje i grader.
* I gradmodus får løsninger gradtegn bare når spørsmålet er en `Løs`- eller `NLøs`-kommando og
  den ukjente selv er en vinkel (også når trigonometrien står i en definert funksjon av én
  variabel).
* I appen setter geometrilaget inn dokumentets definisjoner før motoren får uttrykket: en
  definert løpevariabel i `Produkt`/`PartialFractions` kan komme i veien.
* Dype uttrykk (inntil 600 nivåer) regnes på en egen tråd med stor stakk. Enkelte operasjoner
  på slike, f.eks. integrasjon av hundrevis av nøstede funksjoner, kan ta inntil ca. 10 s i
  debug-bygg før de gir opp.
* Verdier utregnet i flyttall utenfor motoren (`setika_expr::eval_f64`) kan miste presisjon ved
  utslokning, f.eks. i den eksakte roten `10^7 - 3·sqrt(11111111111111)`. `Numerisk` regner slike
  med høy presisjon.

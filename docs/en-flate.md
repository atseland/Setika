# Én flate: CAS-loggen eier objektene

Mål (brukerens valg 2026-12-09): Utforsk (panel `algebra`), Graf og Geometri er fjernet. Alt de kunne,
gjøres i én flate med CAS-logg og grafikk, der CAS håndterer objektene: én handling gir én rad, og
raden eier objektet.

## Valg

Brukerens valg 2026-12-09 (anbefalt av orkestratoren, godtatt av brukeren):
- **3D** har CAS-panelet i stedet for Utforsk, og romverktøyene gir rader.
- **Sortering og gruppering etter type** (fantes bare i Utforsk) droppes. Loggen står i rekkefølgen
  eleven skrev.
- **Objekter fra Python, regneark, tastaturvalg og egne verktøy** får en figurrad. En punktliste er
  én rad.
- **Vis ved Enter:** alt som kan tegnes, vises når raden lagres, slik funksjoner gjør. Navn på
  objekter uten navn gis i samme steg. Glidere lages ikke ved Enter (se «Glidere» under).
- Standarddelapp og reserveverdi for `SubApp` er `cas`.

Grafikken følger det som er synlig i deloppgaven (E80; prinsippet er stedfortrederens 2026-12-17, utformingen PLs i
langkjøringen): en sending til grafikken som kommer alene («Send til grafikk», «Kopier til grafikk»), setter aksenavn
og målestokk og husker objektene den laget (`GraphicsView::axes_from`, format 3.12, alle seriene i et linjediagram).
Vises ingen av dem lenger (skjult eller slettet), går aksene tilbake til x og y, og målestokken låses 1:1. En sirkel
eller mangekant som tegnes mens målestokken er ulåst, låser 1:1. Opphavet følger et nytt navn, og angre tar tilbake
objektene og aksene i samme steg. Endrer eleven aksenavn eller målestokk selv, står elevens valg
(`crates/setika-api/src/panels/axes_origin.rs`).

Orkestratorens valg (kan endres av brukeren):
- **Én handling, én rad, også når verktøyet lager flere objekter.** Raden skal lage det samme som
  når eleven skriver den inn selv (skjæring gir begge punktene, mangekant gir sidene, speiling gir
  hjørnene). `adopt` sletter ikke det teksten ville laget.
- **Rene tall blir ikke objekter**, og CAS regner eksakt (`sin(30)` står).

Regresjonstesten `cas_all_tools.rs` låser at hvert verktøy gir én rad som leses inn igjen til det
samme og slettes med alt den laget.

## Glidere

Brukerens valg 2026-12-09:
- **Glidere ved Enter (Å4):** lages ikke automatisk. Raden spør eleven med «Lag glidere», fordi
  automatiske glidere gjør `Løs(f(1) = 3, f(2) = 9; a, b)` umulig.
- **Glider-raden** får være høyere enn 75 px (106 px), så glideren kan dras presist.

Brukerens valg 2026-12-14 (G1, etter visuell eval U3):
- **Gliderne eies av raden som lagde dem.** «Lag glidere a, k» på en rad gir glidere raden eier, og
  bare den radens graf følger dem. Utforskningen skjer i den raden. a og k forblir frie navn i alle
  andre rader, så generelle svar forblir generelle (`Løs(f'(x) = 0; x)` gir `1/k` også etter at
  gliderne er dratt).
- **Slik er det bygd (`cas/rows/row_sliders.rs`).** Gliderne er vanlige tall-objekter med glider og
  et skjult navn (`a_r1`, `a_r2`, …; understreken i et navn som `w_1` faller bort), merket
  `auxiliary`. Radens graf er definert med glidernavnene byttet inn (`source::with_own_sliders`), og
  `Row::sliders` (`RowSlider {name, id}`) sier hvilke glidere raden eier. Det lagres i filen som
  `CasRow::sliders` (format 3.6) og i økta som `&navn=#id` sist i radens tag. Ingen rader settes
  inn over raden, og ingen rad får gliderne som objekt (`give_rows` hopper over dem).
  `CasRowDto::row_sliders` gir navn, objekt og verdi/grenser til UI. `give_rows_above` setter
  fortsatt inn rader over for andre objekter.
- **Knappen «Lag glidere» (`undefined_names`) tilbys bare på en rad som selv tegner noe som avhenger
  av navnene** (`f(x) := a x e^(-k x)`). Den tilbys ikke på `f(1/k)` eller `Løs(…)`; et `a` definert
  over raden gjør det ikke udefinert, og da er det ingen knapp. `SLIDERS_ON_ENTER` er
  `Reject`.
- **En rad som skrives om, gir det samme som i et nytt dokument** (D366), også når et navn mangler
  (`f(x) = a x^2` over en vist `f`, `B := (3, k)` over et punkt, en sirkel, et plan eller en kule):
  objektet tas ut av figuren, så ingen annen rad, liste eller tegning ser den gamle verdien, og det
  som bygger på det, går. Raden tilbyr «Lag glidere», som tegner den nye definisjonen. Retter
  eleven raden, kommer objektet tilbake med id-en og stilen; et objekt eleven selv har skjult i
  Egenskaper, står skjult (E40 (7)). Til da holder konstruksjonen det på radens venteplass
  (`Construction::rest`, i fila `CasRow::resting`). Det gjelder også når raden får flere eller færre
  løsninger, eller blir et annet slag (`Tangent((0, -1), x^2)` til `Tangent((0, -4), x^2)`, et punkt
  til `Skjæring(Kule(…), Linje(…))`): alle løsningene tegnes, og de som ikke finnes lenger, går med
  det som bygger på dem. Har eleven skjult figuren, står også de nye løsningene skjult.
  Tester: `tests/it/edited_as_fresh.rs`.
- **Å skjule og vise en rad endrer aldri hva den betyr (#126).** Bygger noe på objektet (glideren
  `a := 2` under `f(x) := a x^2`), står det skjult og hører fortsatt til raden, så øyet viser det
  igjen og en lagret fil åpnes uten ekstra rad (`sync.rs::set_shown_with`). Øyet følger om
  objektet er synlig, for alle slags objekter: et objekt skjult i Egenskaper har øyet av, og øyet
  viser det igjen (`present.rs`, `shown`; agentens valg, S30). Er figuren selv svaret (en sirkel, et
  plan, et skjæringspunkt), står den skjult og raden beholder svaret (#258,
  `sync.rs::answers_by_figure`); et skrevet punkt, en vektor og en funksjon regner motoren ut uten
  figuren, og objektet fjernes når ingen bygger på det. Agentens forslag: navnet er opptatt så
  lenge figuren er skjult, så den vises igjen med samme navn.
- **Rader under ser ikke radens glidere**: `a + 1` og `Løs(f'(x) = 0; x)` står symbolsk.
  Unntaket er en rad som bygger på funksjonen og er en funksjonsdefinisjon (`g(x) := f(x) + 1`,
  `d(x) := f'(x)`, også via en annen funksjon; #124), et tall (`b := f(2)`, `f(2)`, `f'(1)`) eller
  et punkt (`P := (1, f(1))`; #142, eierens valg 2026-12-24): svaret viser glidertallene, som med en
  global glider (R2, D15), og følger gliderne når de dras. Et tall eller et punkt teller bare når
  raden er skrevet av tall, regning, innebygde funksjoner og definerte navn, uten ukjent
  (`number_or_point`): `f(x)`, `Løs(f(x) = 0)` og `Tangent(1, f)` står med
  navnene for alle verdier, så svaret ikke blir et tall bare fordi glideren står på 0.
  Kommandoene som gir et tall, et punkt eller en liste av dem, teller også (#149, eierens valg
  2026-12-24; `command_number`): `Integral` og `IntegralMellom` med tallgrenser, `Sum` og `Produkt`
  med tallgrenser, med tall (`Sum(f(1), -g(1))`) eller en liste, `Grense` mot et tall (også
  ensidig), trappesummene og `Trapesmetoden`, `Nullpunkt`,
  `Ekstremalpunkt`, `Toppunkt`, `Bunnpunkt`, `Vendepunkt` og `Terrassepunkt`, når funksjonen er et definert navn
  eller et uttrykk der variabelen er det eneste ukjente navnet. Ubestemt `Integral(f)`,
  `Deriver(f)`, `Løs`, `Tangent`, `Integral(f(x); 0, b)` og `Integral(f(x) + c; 0, 1)` står med
  navnene. En slik kommando regnes bare med glidertallene, én gang per dragning: det symbolske
  svaret gjelder bare for de fleste verdier (`x = -k/a`), så raden viser og gir videre svaret med
  glidertallene (`$n`, `I := …`; også en sum med navngitt grense, ikke summen slik den er
  skrevet), eller feilen fra det. Kan en rad ikke regnes med tallene, og to eierrader har en glider
  med samme navn, gir raden `cas.sliderNameTwice` når navnet ikke står igjen i det symbolske
  svaret (`Løs(f(1) - g(1) = x)` ville gitt `x = 0`); et svar med navnet står (review S20). Ved a = 0 gir `Ekstremalpunkt(f)` `{}`.
  For de andre gjelder bare visningen: det raden gir videre (`$n`, `g(2)`), er symbolsk (`values_scope` i
  `cas/rows/slider_values.rs`); radene under et vist tall (`b + 1`) viser tallet gjennom navnet, mens
  `$n` står med navnene. Eier to rader hver sin `a`, viser `h(x) := f(x) + g(x)` og `f(1) + g(2)`
  hver sin verdi, og en `a` raden skriver selv, er et fritt navn (`m(x) := f(x) + a` gir `2x + a`).
  Det symbolske svaret slår de to a-ene sammen (`f(1) - g(1)` blir 0), så et tall eller et punkt
  følger regningen med glidertallene: gir den en feil (`sqrt(f(1) - g(1))` med 2 og 3), viser raden
  feilen, og feiler bare den symbolske (`1/(f(1) - g(1))`), viser raden tallet og gir det videre
  (review S19 F1, F2). Bygger tallet på to eiere eller flere, gir raden alltid videre det den
  viser, så `$n` og navnet under følger tallet (review S19b F1). Gir tallene en feil i en
  funksjonsdefinisjon (`u(t) := f(1)/f(1) + t` ved a = 0), viser raden feilen, som med en global
  glider, og radene under regner funksjonen med glidertallene, så `u(3)` gir feilen og ikke 4.
  Rader som leser funksjonen uten å være tall (`u(t)`, `Løs(u(x) = 4)`, `k(t) := u(t) + 1`), gir
  også feilen, ikke det forkortede `t + 1` (#181). Et `Bytt` av glideren (`Bytt(u(3); a = 2)`)
  regnes med verdien eleven valgte, også gjennom en annen funksjon; et `Bytt` av et annet navn
  slår ikke av glidertallene (review S33 F1, F2). Det som står utenfor et `Bytt` av glideren,
  regnes med glidertallene: `u(t) := f(1)/f(1) + t + Bytt(f(1); a = 2)` gir feilen ved a = 0
  (#190). Hvert bytte beholder sin verdi: et bytte regnes med svaret sitt (et tall, eller et
  uttrykk der gliderne det ikke bytter, regnes med tallene: `1/(f(x) + Bytt(f(x); a = 1))` gir
  feilen ved a = −1, #192), og bare et svar som ikke er et rent uttrykk, eller der et glidernavn
  ikke peker på én glider, får et eget nytt navn. En `$n` med svaret fra en rad som bærer glideren
  (`$2/$2` under `f(x)`), regnes med glidertallet til den glideren raden bærer
  (`Carried::hidden`), også når en annen rad har en glider med samme navn (#193). Det samme
  gjelder et navn som holder et uttrykk med glideren (`k := f(x)`, så `k/k`), og `k/m` med
  `m := g(x)` gir `cas.sliderNameTwice`. Et `Bytt` slår bare av den regelen for navnene det setter
  tall for, inne i byttet (`k/m + Bytt(m; a = 1)` gir feilen, #194), og et bytte regnes med
  gliderne det selv bærer. Bruker hver del bare én av gliderne (`$3/$3 + $4/$4`), regnes raden
  også med de skjulte gliderne som hver sitt frie navn; står ingen av dem igjen, står svaret (2,
  #195). Det gjelder alle navnene som kolliderer, samtidig. Bærer én `$n` eller ett navn begge
  (`$7/$7` med `f(x) + g(x)`), eller står en av dem inne i et `Bytt` (`Bytt(f(x)/g(x); b = 1)`),
  gir raden feilen. Bærer `$n` i
  raden to glidere med samme navn (`$3/$4` under `f(x)` og `g(x)`), gjelder `cas.sliderNameTwice`
  som over.
  En rad som står med navnene (`f(x)/f(x)`, `Deriver(…)`, `Løs(…)`), er udefinert når
  glidertallene gjør den udefinert (D375, #189): raden regnes også med tallene, og gir det
  «ikke definert», viser raden den feilen. Ellers står svaret med navnene, også når tallene gir
  en annen feil; `f(x)/x` ved a = 0 gir `a`, fordi den bare er udefinert for x = 0.
  En fri a under en glider a (#154): a er både glideren i en rad over og et fritt navn raden
  skriver (D14), og det symbolske svaret slår dem sammen (`f(1) - a` ble 0). Et tall, et punkt
  eller en kommando fra lista over, med a som navn, regnes derfor med glidertallene og viser og gir
  videre det svaret (`f(1) - a` gir `2 - a`, også `b := f(1) - a`, `Integral(f(x); 0, 1) - a` og
  `f(2) + a`). En funksjonsdefinisjon (`g(x) := f(x) + a`) viser tallene som før. Andre rader
  (`Løs(f(x) = a)`, `Løs(g(x) = 0)`, `f(x) - a`), og rader der glideren kommer gjennom `$n` eller
  et navn uten glidertall (`d := f(x) + 1`, så `Løs(d = a)`), gir `cas.sliderNameFree`. Gir
  regningen med glidertallene en feil om a (`Ekstremalpunkt(f(x) + a x^2)`), gjelder den den frie
  a-en, og raden sier `cas.parameterSignSlider`, ikke `cas.sliderNeedsValue` (#160): meldingen
  sier at glideren ikke gjelder i raden (#163).
  En parameter med glidernavnet (`h(a) := f(a) + a`, `q(a) := f(a)`, #158) er alt satt inn for
  glideren i den symbolske definisjonen (`h(t)` ga `t^2 + t`), og ingenting under, heller ikke
  `Bytt(h(t); a = 3)`, kan skille dem igjen. Raden gir `cas.sliderNameFree` (`h(u) := f(u) + u`
  står). Faller glideren bort når funksjonene er satt inn og parameteren har fått et eget navn
  (`h(a) := f(0) + a`, der `f(0)` er 0 uansett a), slås ingenting sammen, og raden regnes
  (`h(a) = a`, #162). Radene under ser objektet raden eier, som etter andre feil, men h bærer de sammenslåtte
  navnene (`Carried::merged`, som `Bytt` ikke fjerner), så hver rad som leser h, gir samme feil, også
  når h-raden gjenbrukes. Det samme gjelder en a eleven definerer under gliderraden (`a := 5`,
  #159): det symbolske svaret satte 5 inn for glideren (`Løs(x = f(1))` ga `x = 5` mens `f(1)`
  viste 2). Den definerte a regnes som et fritt navn: tall,
  punkter og kommandoer regnes med glidertallet (`f(1) + a` gir 7), `f(x)` og `Løs(x = f(1))` gir
  `cas.sliderNameFree`, og en funksjon som bygger på begge (`g(x) := f(x) + a`), står ikke, og
  heller ikke radene som leser den.
  `cas/rows/carried.rs` sporer hvilke glidernavn og frie navn hver definisjon og hver `$n` bærer,
  så sammenslåingen ikke slipper gjennom et navn eller en `$n`; et svar bærer bare navnene det har
  (`f(0)` gir 0, så `$2 - a` gir `-a`). En blandet funksjonsdefinisjon bærer begge videre også når
  det symbolske svaret har mistet dem (`r(x) := f(x) + a - a x - a` er `0` symbolsk, så `r(t)` gir
  en feil, #158). `Bytt` med verdi for a (`Bytt(f(1) - a; a = 3)`, også inne i et uttrykk:
  `Bytt(f(1); a = 3) - a` gir `3 - a`) setter eleven selv tallet for a-ene i `Bytt` og står
  (review S20b F2, S21 F2).
  Låst av `a_free_name_below_a_row_with_sliders_is_never_merged_with_the_slider`,
  `a_parameter_with_the_slider_name_is_never_merged_with_the_slider`,
  `a_defined_name_with_the_slider_name_is_never_merged_with_the_slider` og
  `rows_below_a_merged_function_give_the_error_when_the_function_row_is_reused`.
  En rad med egne glidere og `Bytt` står som før. En rad under som tegner noe bygget på funksjonen
  (`Tangent(1, f)`, `P := (1, f(1))`), har objektet `f` som forelder, så figuren følger gliderne
  til `f`. Låst av `a_definition_below_a_row_with_sliders_shows_the_slider_values`,
  `two_rows_owning_a_slider_with_the_same_name_give_their_own_values_below`,
  `points_and_numbers_below_a_row_with_sliders_show_the_slider_values`,
  `a_number_below_two_rows_owning_a_slider_named_a_never_shows_a_wrong_value`, testene
  `a_number_below_two_owners_*`, `commands_below_a_row_with_sliders_follow_the_slider_values` og
  `a_command_below_two_rows_owning_a_slider_named_a_uses_each_value`.
  En kommando som trenger tallverdier og ikke er blant dem over (`Ekstremalpunkt(f(x) + c)` med c
  fritt), svarer med `cas.sliderNeedsValue` («`a` er en glider på en rad over …») i stedet for
  «Ukjent navn». Objektets egen verdi (`exactValue`, egenskaper) følger gliderne (`d` gir `6*x` ved a = 3), mens svaret i raden er symbolsk.
  `Bytt(f(x); a = 3)` på en slik funksjon bytter nøkkelen til de skjulte navnene i grafen
  (`source::with_foreign_keys`): alle glidere med navnet `a` som grafen hviler på, også via andre
  funksjoner, får hver sin likning, så `g` ikke følger `f`. «Lag glidere» rydder glidere raden ikke
  bruker lenger (en rad skrevet om fra `a x` til `b x`) i samme angresteg.
- **Skjulte navn vises aldri.** Alt eleven ser (objekttekst og LaTeX, svarlinjer, feilmeldinger,
  a11y-lista, Forklaring, navneforslag) har `a`, ikke `a_r1` (`Display` i `row_sliders.rs`);
  radgliderne står ikke i `Session::objects()`, bare i `CasRowDto::row_sliders`.
- **Skjulte navn kan ikke skrives (agentens forslag, W42).** `names_row_slider` i geo avgjør det: tekst
  eleven skriver (CAS-raden, egenskapsfeltene og andre felt gjennom `Construction::parse`) gir
  `unknownName` når den bruker eller definerer `a_r1`, egne verktøy tar det ikke som argument
  (`find_written`), og en celle (`#NAVN?`, `CellEnv` i `setika-geo/sheet.rs`) og `%a_r1` i en tekst
  leser det som ukjent. Det skjulte navnet hopper over navn eleven alt har skrevet i en rad
  (`a_r1 + 1` står som før), og får et objekt det skjulte navnet i Egenskaper, får objektet det og
  glideren et nytt (`Construction::rename`; E51, forslag fra sporet cas2).
  Filåpning (`parse_stored`) og radens egen graf slår det opp som andre navn. Python har ingen vei
  til figuren utenom «Send til grafikk», som lager navn uten understrek. En radglider kan heller ikke
  være inngang i et eget verktøy (prosjektlederens beslutning 2026-12-17, B33; egne verktøy er slått
  av med `CUSTOM_TOOLS_ENABLED = false`): den er ikke blant kandidatene (`tool_ancestors`), og
  `capture_tool` svarer `notFound` om den sendes.
- **Slett og skriv om.** Å slette raden tar gliderne med i samme angresteg. Å skrive raden om uten et
  navn fjerner glideren som ikke brukes lenger (`drop_unused_sliders`).
- **Verdiene brukes videre med `Bytt`.** `cas_use_values(row)` gir teksten
  `g(x) := Bytt(f(x); a = 3, k = 2)` med neste frie funksjonsnavn i oppgaven og desimalpunkt (komma
  gir feil, U2). Raden kjøres ikke; UI legger teksten i inntastingsfeltet (knappen «Bruk verdiene» under radens glidere).
- **En glider eleven skriver selv (`a := 2`) er global** (brukerens valg
  2026-12-16, B33): radene under bruker verdien (`f(3)` med `f(x) := a x` gir `6`). Det samme gjelder
  en glider et verktøy lager. Gliderne fra «Lag glidere» hører til raden (G1 over): `k + 1` på en rad
  under står med `k`. Låst av
  `row_sliders::a_written_slider_is_global_and_a_made_one_belongs_to_its_row`. R2 under gjelder
  bare de globale.
- **Et tall i en konstruksjon som følger en glider (#185, D378).**
  D364 sier at en konstruksjon følger tallet sitt. For parameteren i `PunktPå(f, a)` og retningen
  i `PunktIAvstand(A, 2, v)` lagres kommandoen da som skrevet (`InlineDef`), og tallet regnes ut
  på nytt fra uttrykket ved hver omregning (`command::current_values`). Tallene uttrykket nevner,
  er foreldre, så punktet følger glideren og slettes med den. Hvilke plasser som følger et tall,
  står ett sted: `commands::follows_number` i registeret. Et ukjent navn der tilbyr «Lag glider»
  (D364, Orkestratorens valg 2026-12-26); `x`, `y`, `z` og `t` gir fortsatt «Ukjent navn». På en
  implisitt kurve er tallet i `PunktPå(k, a)` et fast x, så der er en ukjent `a` et ukjent navn
  (`follows_here` i `cas/rows/reading.rs`).
  En vinkel regnes én gang i vinkelmålet (`GeoEnv`) og gjøres om til radianer etterpå. Har tallet
  ingen verdi nå (`1/a` med a = 0), er punktet udefinert, og kontrollen av definisjonen ved
  åpning av en fil, også nøstet i en annen kommando, bruker 0 i stedet, så filen kan åpnes. 0 vises
  aldri: definisjonen beholder uttrykket og regnes ut på nytt.
  D378: et punkt som følger en glider, kan ikke dras, fordi draingen
  ville skrevet over glideren; eleven drar glideren. Et løsningsnummer, et antall og grensene i et søk
  (`Skjæring(f, g, n)`, `Tangent(P, c, n)`, `RegulærMangekant(A, B, n)`,
  `GrafSkjæring(f, g, 1, -5, b)`, `Hjørne(p, n)`) tar et fast tall, også når punktet er skrevet inn
  i kallet (`Tangent((5, 5), c, n)`): et tall fra figuren der gir `geo.argumentFixed` i stedet for
  et ekko (`fixed_argument` i `cas/rows/figure_trial.rs`). Et tall skrevet i CAS og ikke vist
  (`a := 2`) settes inn i raden og virker på begge slags plasser som før.

## Rader, navn og likhetstegn

Orkestratorens valg:
- **Mangekanter:** `Mangekant` og `RegulærMangekant` lager selv sider og hjørner, både skrevet og
  med verktøy, og raden eier dem (R5).
- **`Nullpunkt`, `Toppunkt`, `Bunnpunkt`, `Vendepunkt`, `Terrassepunkt` og `Skjæring` i CAS:** raden viser punktene den
  tegner, én linje per punkt, og ikke løsningene i tillegg (D383). Svarlinja (`x = -1 ∨ x = 2`) står når ikke hver
  løsning har sitt eget synlige punkt i raden: en familie (`x = k·π`), eksakte løsninger fra et søk som kan
  ha oversett noen (da er punktene bare ≈, D380), et skjult punkt eller et
  uttrykk uten graf. `Ekstremalpunkt` beholder den, for den sier hvilken type hvert punkt er. Regelen eies av `cas/point_answer.rs`.
- **Navnet foran `Nullpunkt`, `Ekstremalpunkt`, `Toppunkt`, `Bunnpunkt`, `Vendepunkt` og `Terrassepunkt` er punktet (#174, #200, D382):** `N = Nullpunkt(f)` viser
  `N = (-1, 0)` først og de andre punktene med neste ledige navn under. `N` under gir punktet,
  som `D = Skjæring(f, g)` (#105), og et punkt funnet numerisk står med ≈ også i
  definisjonsraden (#175). Viser raden det eksakte punktet, regner radene under med det, også for
  punktene uten navn i raden (`x(E)` gir `π/2`, `rows/row_points.rs::give_exact_points`). Variabelen er funksjonens egen (`f(t)` gir `t = -2`), og
  `N = Nullpunkt(f, 1)` gir punktet raden viser, også når det er valgt i utsnittet (en periodisk
  funksjon), som `Skjæring` (#105). Er punktet skjult i Egenskaper, står det ikke i
  raden, og navnet får svaret slik raden viser det. En familie (`x = k·π`), ingen løsning, et uttrykk uten punkter
  (`Nullpunkt(x^2 - 9)`) og 3D gir navnet svaret slik raden viser det; uten nummer bindes navnet
  aldri til et punkt utsnittet har valgt (`rows/row_points.rs::root_point`). `Toppunkt`, `Bunnpunkt`,
  `Vendepunkt` og `Terrassepunkt` følger samme regel, også uten navn, med nummer
  (`Toppunkt(f, 2)`) og der de før skilte seg fra `Ekstremalpunkt` (Orkestratorens valg
  2026-12-27): et uttrykk eller en variabel som argument tegner ingenting, en familie gir punktene
  i utsnittet, og intervallformen gir `cas.intervalRemoved`. Et toppunkt er et annet punkt enn
  ekstremalpunktet på samme sted (`graph/curves.rs::graph_point` tar med `Turn`), og `Vendepunkt`
  med uendelig mange punkter (`sin`) gir feilen og ingen punkter. Skjøtene i en delt forskrift
  telles med i rekkefølgen og nummeret (regelen står i [inntasting.md](inntasting.md)). Et mål
  (`Avstand`, `Lengde`, `Vinkel`, `Areal` og de andre målene) med et navn som står for en familie,
  gir `cas.coordinateOfSolutions` som `x(T)` (`rows/measure.rs::measures_solutions`). Skrives raden
  om til en rad uten objekt, tar den med seg alle punktene den eide, med samme regel som for
  hovedpunktet (D366), og angre gir dem tilbake (Orkestratorens valg 2026-12-27).
- **Et navngitt objekt i regning (#176, D376 og D377):** navnet gir det
  definisjonsraden viste, eller en feil. `s = Linjestykke(A, B)` og en bue er lengden: `s + 1` gir
  6, eksakt der lengden er eksakt (D53), og i geometrikommandoer (`Midtpunkt(s)`) er `s`
  linjestykket. En lengde uten eksakt form er figurens tall med alle sifrene, og radene som
  bruker navnet, står med ≈. En vinkel fra `Vinkel` er vinkelen i vinkelmålet appen står i
  (antall grader i gradmodus, radianer ellers), eksakt når
  motoren regner den fra punktene (`exact_angle`), ellers figurens tall med ≈. Er to av punktene
  like, har vinkelen ingen verdi, og raden får merknaden `cas.undefined`. En sirkel,
  et kjeglesnitt eller en linje laget med en kommando eller et verktøy er likningen
  (`k + 1` gir `cas.notRelation`), i samme form i raden som lager den og i radene under, også for
  `$n` alene (#276). Et kjeglesnitt som bare står med desimaltall, regnes videre med alle sifrene i
  figuren, med ≈. Er
  punktene skrevet med desimaltall, regnes likningen eksakt og vises med desimaltall (D45); en
  linje uten eksakt form (`exact_line` i `measure.rs`) er figurens tall, og raden og radene under
  har ≈. Et punkt eller en vektor er koordinatene, med samme regel: eksakt når de har en eksakt
  form, ellers figurens tall med ≈, også når tallene er hele (`Roter(u, A, 90°)`). Svaret er det
  samme uten navn i raden. En mangekant og en sektor er arealet og et legeme volumet, som raden viser
  (D376). Tallet eies av `GeoValue::size`, så figuren (`f(x) := T*x`, `Sirkel(A, T)`) og regningen
  bruker det samme. En stråle eller annen figur uten ett tall gir `fn.unusable`, og en mangekant der
  sidene krysser hverandre, `geo.polygonCrosses`. En kommando som trenger figuren, får figuren
  (`Areal($1)`, `Prisme(T, 2)`); `v := T` er tallet, så `Areal(v)` er feil bruk. `x(N)` der `N` står for alle løsningene (en periodisk funksjon), gir
  `cas.coordinateOfSolutions`, aldri punktet utsnittet valgte. Verdien kommer fra
  `figure_answer.rs::name_value`, feilene fra `name_error`. `$n` til en rad med en figur er det
  verdien navnet på figuren har, uansett hva radens egne parametre, ukjente og løpevariabler heter
  (`f(a) := $1*a`, `Løs($1*a = 10; a)`, `Sum($1*n; n, 1, 3)`, #276): `figure_refs.rs` avgjør for
  svaret og grafen om `$n` er verdien eller selve figuren (`Midtpunkt($1)`). Grafen skriver navnet på
  figuren, så den følger når figuren dras, og gir radens eget navn et nytt når de er like (objektet
  står som `f(x) = a*x`, agentens forslag). Har figuren ingen verdi, eller flere punkter, står «$4» i `fn.unusable` (#275, agentens forslag).
  Feilet raden som definerer navnet, får kommandoen som bruker det (`Areal(m)`), `unknownName` med
  navnet, ikke `cas.usageHelp`: feilen står i raden over.
- **Sletting:** slettes raden til et punkt eller en funksjon (C5, orkestratorens valg 2026-12-09), går
  objektet og alt som bygger på det, og radene som viser noe av det. Slettes et tall (`a := 2`, også når det
  er vist som glider, D384), står radene som bruker det, og gir det de ville gitt i et dokument uten
  tallet: `f(x) := a*x^2` går fra `2*x^2` til `a*x^2`, og grafen går. Lages `a` på nytt, tegnes grafen
  igjen. Det samme gjelder andre rader som bruker tallet (`A = (a, 2)`, `y = a*x`,
  `Sirkel((0, 0), a)`), også rader laget med et verktøy, for raden er lik en eleven har skrevet.
  Glideren «Lag glidere» laget, hører til raden og går med den (D14).
  Meldingen sier hva som gikk med (`flow.deletedOne/Many`), ikke det som bare mistet grafen, og angre gir
  alt tilbake (`cas_delete` svarer med `DeleteReport`).
  Agentens forslag: meldingen nevner ikke det raden selv eier (sider, hjørner, nye punkter), og de
  nye punktene til en rad som går med, slettes når ingen annen rad bruker dem. En regnerad uten
  objekt (`Avstand(A, B)`) står igjen.
- **Ett navn har én definisjon (Q10, brukerens valg 2026-12-09):** Bekreftet
  2026-12-14 (visuell eval U13): en ny funksjon må ha nytt navn i samme oppgave, også når oppgaveteksten
  bruker samme navn.
  - R-a: en rad som definerer et navn som alt er definert i en rad over (`:=`, og `f(x) = …` når
    den leses som definisjon; ikke følger som `a(1) := …`), gir feilen «f er alt definert i rad n» (`cas.alreadyDefined`) med
    en knapp som går til rad n. Feilen og `CasRowDto::defined_in` utledes hver gang og lagres ikke;
    en fil med to definisjoner av samme navn åpnes, og den senere raden viser feilen. Får et objekt
    nytt navn i Egenskaper, og en annen rad, over eller under, alt definerer det (`w := 5`), avvises
    navnet med samme feil (`locals.rs::already_defined`). Objektet
    den senere raden viste, går mens raden over definerer navnet; skrives raden over om eller
    slettes, får den senere raden objektet igjen, som om radene var skrevet på nytt. En rad eleven
    har skjult, står skjult. En rad som skrives om uten navnet eleven skrev (`A := (3, 3)` til `1`
    eller `(3, 3)`), gir fra seg navnet: et tall går, og ellers er navnet motorens og viker (D363).
    En rad som teksten alene gjør til en feil (`m(x) := x = 3`), definerer ikke navnet (#48).
    D379: det samme gjelder en definisjon utregningen avviser
    (`M = (A + C)/2` gir `cas.notPoint`, `D := f(t)` med en definisjonsmengde på `f` gir
    `fn.domainNotCarried`): raden under kan definere navnet, og punktet både vises og tegnes. Utregningen setter merket `Row::refused`, og
    teksten, grafikken og radene under leser det (`locals.rs::fails_as_written`). Feilene som
    avviser, står i `memo.rs::REFUSING` (feilene om punkter og definisjonsmengden), og et mål med
    et navn for alle løsningene avvises også uten navn (`Vinkel(T, A, B)`, `memo.rs::SOLUTIONS`), så
    figuren ikke får en vinkel fra punktet utsnittet valgte. En rad med feil
    lar heller ikke et objekt stå som figuren kan ha tatt feil av (#275): en skjæring i rommet
    flyttallene ikke kan avgjøre (`figure_trial.rs::too_close`, også inne i et annet kall), og en
    `Hvis` uten navn, som må ha et navn for å tegnes. Et objekt figuren har riktig, står selv om CAS
    ikke kan skrive svaret (`y = f(x)` med en avgrenset `f`, `g(x) := Hvis(x > 0, 1, sqrt(-1))`).
    Merket følger også et drag, og det som bygde på objektet,
    kommer tilbake med det; en rad som
    venter på et navn eller en glider, og feilene om navnet selv, eier navnet som før. Merket
    endres bare når utregningen avviser en rad eller en avvist rad lykkes igjen, og da synkes
    figuren én gang til i samme angresteg (`Session::settle_refusals`); en vanlig rad koster ikke
    mer. Alle radene som avviker, får merket i samme gjennomgang, og raden under som får navnet,
    tegnes som ved Enter. Merket står ikke i fila, men settes igjen når fila åpnes.
    Navnet går bare til en rad som definerer det slik raden tolkes (`A = (5, 5)` under `A` er en
    påstand). Bygger andre objekter på objektet (`Linje(A, B)`), og står en rad som nå definerer
    navnet over dem, tar den raden over objektet, så det som bygger på det, følger den raden. (#11;
    implementerens forslag 2026-12-22, ikke eierens valg.) Det gjelder også når raden over en
    stund definerte navnet som noe annet (`A := 3`): raden under tar det skjulte objektet tilbake
    (#44). Fargen og resten av stilen hører til raden, ikke til navnet: raden over får stilen til et
    nytt objekt, og raden som mistet navnet, venter med sin egen og har den når navnet er ledig
    (`Construction::rest_copy`, `restyle`; agentens forslag, #275).
  - **D366: når en rad ikke lenger gir objektet sitt**, og ingen rad tar det over, går objektet og
    alt som bygger på det, slik det ville vært i et nytt dokument (`A := (1, 2)`,
    `Linje(A, (0, 0))`, og rad 1 skrevet om til `A := 3`: linjen står ikke igjen med `y = 2x`).
    Det samme gjelder en rad under som ikke lenger kan gi objektet sitt (`f(x) := c*x` når `c`
    blir et punkt), og en rad under en slettet rad (`g(x) := x + $1` eller `f(x) := a*x` når rad 1
    slettes, #148, `sync.rs::sync_removed`). Radene står, viser feilen og lager objektet på nytt når de virker igjen; stilen
    går tapt, og angre gir alt tilbake. En rad som alt ikke ga objektet sitt før slettingen, endres
    ikke av den, også når eleven har skjult objektet (#161, `sync.rs::waiting`). Den omskrevne
    raden får objektet sitt igjen fra venteplassen (over). En rad som manglet noe da den ble
    skrevet (`Linje(A, B)` uten `B`), tegnes når en rad over gir det. Et tall, som en ny rad ikke
    tegner (`A := 5`), går ut av figuren når ingenting bygger på det (`sync.rs::drop_undrawn`). Et
    kall uten løsning (`Skjæring(f, g)` uten skjæringspunkter) står med notisen
    (`sync.rs::drop_built_on`, `let_go`).
  - **En omskrevet rad tegnes som en ny rad med samme tekst** (#144): tegnet den gamle raden seg
    selv ved Enter (`y = 2x`, `f(x) := x^2`, `Tangent(2, x^2)`, `x = 5`), og blir den en likning
    eller et uttrykk en ny rad ikke tegner (`2x + 3`, `2x + 1 = 7`, D344 K1), går objektet med
    navnet og det som bygger på det. Har eleven vist raden med øyet (`x^2 - 4` for `Nullpunkt`),
    står grafen og følger raden (`may_draw` på den gamle raden i `sync.rs::sync_where`).
  - Når eleven skriver en rad, skriver motoren aldri om teksten i en annen rad. Et objekt som har
    fått en annen definisjon fordi en rad over er endret, følger raden sin, ikke omvendt. Unntaket
    er et automatisk navn som viker (D363): radene som viste til det, får det nye navnet. Bare
    endringer utenfor CAS (Python, regnearket, Egenskaper, vektorformen) skriver raden som viser
    objektet, på nytt (`follow_definitions`). (#44; orkestratorens regel 2026-12-22.) Flyttes celler
    i regnearket (rader og kolonner settes inn eller slettes, klipp og lim), får radene som viser
    til dem, de nye adressene i samme angresteg (`relocate_rows`).
  - R-b: en rad ser bare oppover. Det gjelder også en ny definisjon i Egenskaper, som
    avvises når den bruker noe fra en rad lenger ned (`cas.definedBelow`), og den deriverte `f'` av en
    funksjon under. Et navn som bare er definert lenger ned, er et fritt symbol
    (`Løs(f(1) = 3, f(2) = 9; a, b)` med frie a og b virker), og grafen følger samme regel som
    svaret (`Locals` i `cas/rows/locals.rs`, som både `compute` og `graphics_source` spør).
  - R-c: dras en glider eller et punkt, eller endres en rad, regnes radene under på nytt.
    Raden til det som dras, skrives med den nye verdien og beholder tegnet eleven skrev: `R = (5, 5)`
    blir `R = (6, 6)` og `k = 2` blir `k = 3`, mens `R := …` står med `:=` (E115; forslag fra
    sporet grader 2026-12-17, ikke eierens valg). Draingen endrer ikke hva raden betyr: tolkningen,
    om glideren er global (B33) og svarene under er de samme som om eleven skrev den nye verdien
    (`point_on_angle::a_dragged_slider_keeps_its_sign_and_its_meaning`). En vinkel på en sirkel
    skrives med `°` i begge vinkelenhetene, så et bytte av enhet aldri flytter et punkt eleven har
    plassert (E114; stedfortrederens forslag 2026-12-17, ikke eierens valg; se ARCHITECTURE.md
    under «Én vinkelenhet per dokument»).
    Bare det eleven endret, skrives i raden (#276): `A := (k, 2)` står med `k` når farge, størrelse,
    etikett eller synlighet endres, når et annet objekt dras, og når `k` får en ny verdi. Dras `A`
    selv, får den tallene, men en koordinat som ikke flyttet seg, beholder navnet (`(k, -1)`,
    agentens forslag). Egenskaper viser definisjonen med navnene fra raden (`written_definition` i
    `cas/rows/field.rs`), så det eleven ikke rører der, også følger raden (`Dragged` og
    `follow_points` i `cas/rows/point_rows.rs`).
  - R-d: følger (`a(1) := 1`, `a(n) := …`) er én definisjon. Python og regneark som kjøres på nytt,
    oppdaterer sine egne objekter og er ingen ny definisjon.
  - `a = 5` uten `:=`: er a definert over, er raden nektet og gir ingen påstand (Q13:
    `sann`/`usann` kommer bare fra `==`); ellers spør
    raden («Mente du: Definer a = 5 / Likning i a», se Q11 og Q12). Er a bare definert under, spør
    raden også, og regnes som definisjon til eleven velger; velges «Definer», får den senere
    definisjonen feilen. `f(x) = …` med f definert over spør fortsatt.
  - Q11 (brukerens valg 2026-12-09): `a = 5` med et nytt navn spør «Mente du: Definer a = 5 /
    Likning i a». `x = 5`, `y = 5` og `z = 5` spør ikke: x, y og z kan ikke defineres (D367), så
    raden er en likning, også når en fil har valget «Definisjon» lagret. Likningen tegnes når
    den er en linje: `y = 5` og `x = 5` er en vannrett og en loddrett linje med navn og øyet på
    (`x = c` der c ikke nevner x eller y; eierens valg 2026-12-24, #77, `is_vertical_line` i
    `cas/rows/sync.rs`). En annen likning i x (`2x + 1 = 7`) løses og tegnes ikke. Sjekken `==`
    tegnes aldri og får ikke navn, med eller uten y (`x == 3`, `y == 3`, `y == 2x + 1`; #143), og i en kommando (`Løs(x = 5)`, `Løs($1)`) er den en likning som før.
  - Q12 (brukerens valg 2026-12-09): en uklar rad tegnes og regnes etter reserve-tolkningen mens
    den venter på elevens valg. Et lagret valg vinner alltid.
  - Reserven og avgrensningen (orkestratorens valg 2026-12-09, `readable` og `is_scalar` i
    `cas/rows/reading.rs`): for et nytt navn er reserven definisjon; raden får bare
    «Mente du» i tillegg. For navn som finnes fra før, er reserven likning. Raden spør
    bare når verdien er et tall eller et uttrykk i tall (tall, konstanter, navn som ikke er
    funksjoner, regneoperasjoner og innebygde funksjoner som `sqrt(4)`). `A = (1, 2)`, vektorer,
    lister, tekst, kommandoer (`c = Sirkel(A, 2)`) og `f(x) = …` er definisjoner uten spørsmål.
    Et navn en rad definerer i tekst, regnes som tall; at det kan være en liste, ser ikke raden.
    Rader som programmet setter inn (`Lag glidere`, `give_rows`) skrives med `:=` og spør aldri.
  - H2 (orkestratorens valg 2026-12-09): `f(x) = 2` etter `f(x) := x` tilbyr ikke «Definer». Den
    leses med den definerte f (likning i x, `x = 2`), med merknaden «f er definert i rad n» og
    knappen dit (`statement_of` gjelder også funksjonsnavn). Q13 nekter den bare når svaret ville
    blitt sann/usann (f er en konstant).
  - Q13 (`=` og `==`; punkt 1 og 2 er brukerens valg 2026-12-09, punkt 3 og 4 er orkestratorens
    tolkning, sagt til brukeren uten innvending, og punkt 5 til 8 er agentens forslag):
    1. **Brukerens valg:** `==` er den boolske sjekken. Den står som ≟ (likhetstegn med
       spørsmålstegn over; skrevet som tegnet ≟ i LaTeX, fordi `\overset{?}{=}` gir ugyldig MathML i
       KaTeX og tegnes som «=?» i WKWebView) i den formaterte raden over svaret, slik `:=`
       står som ≔. Raden svarer `sann`/`usann`. `==` spør aldri «Mente du» og definerer ikke.
    2. **Brukerens valg:** `a = 3` på en rad etter `a = 5` (navnet er definert over) nektes:
       teksten blir stående, men raden gir ikke svar, definerer ingenting, tegnes ikke og har
       ikke lappen «Likning». Meldingen forklarer at et navn bare kan defineres ett sted, og at
       eleven må bruke et annet navn (`cas.nameTaken`). `a: 3` og `l: (1, 2) + t*[1, 1]` nektes på
       samme måte (agentens forslag). Raden har to knapper: «Gå til rad n» og
       «Sjekk i stedet om a = 3» (ordlyden er brukerens valg), som gjør raden om til `a == 3`.
    3. **Orkestratorens tolkning:** `=` svarer aldri sann/usann. Også rader som `2a = 10` med a
       definert over og `1/3 + 1/4 = 7/12` nektes, med meldingen
       «= definerer et navn eller løser en likning, og gir ikke sann eller usann. Vil du sjekke om
       det stemmer, bruk ==.» (`cas.equalsIsNotACheck`, agentens ordlyd) og knappen «Sjekk i
       stedet om …». Likninger med frie symboler (`x^2 = 4`) løses som vanlig.
    4. **Orkestratorens tolkning:** inne i kommandoer (`Løs(x = 2)`, `Hvis(a = 5, 1, 2)`) betyr
       `=` det samme som ellers i kommandoene; Q13 gjelder dem ikke. Parseren har `==` som synonym for `=` (`Tok::EqEq`), også
       inne i kommandoer; bare øverst i en CAS-rad betyr `==` sjekk
       (`setika_expr::top_level_equality`). Det finnes ikke to veier: samme `Expr::Equation`.
    5. **Agentens forslag:** `==` med frie symboler (`x^2 == 4`, `(x+1)^2 == x^2 + 2x + 1`) svarer
       som `=` (løsning eller likning, ikke sann/usann); det finnes ingen egen logikk for
       «identisk likhet». Sjekken er `sann`/`usann` når begge sider er tall etter innsetting.
    6. **Agentens forslag:** nekting er en feil på raden (`error`, `CasRowDto::can_check`), utledd
       hver gang og ikke lagret. Knappen er `cas_check` og er én vanlig redigering av raden (ett angresteg).
    7. **Agentens forslag:** `$2 = 6` (`=` med et svar fra en rad) er en likning, så den behandles
       som andre `=`-rader (nektet, med «Sjekk i stedet»).
    8. **Avgrensninger (agentens valg, ikke avklart med brukeren):**
       - `p = ErVinkelrett(u, v)` er en definisjon og svarer sann/usann; det er et unntak
         fra «`=` svarer aldri sann/usann» i punkt 3.
       - `==`-rader har formelen over svaret; uten den ville ≟ bare stått i utskriften, for
         CAS-raden viser ellers bare tekstfeltet (unntatt likningssett).
       - Lappen «Likning» fjernes på alle rader som er avgjort sann/usann, ikke bare nektede rader.
       - En `a = …` (ikke funksjonsform) nektes også der den ellers ville løst en likning, f.eks. `a = 3`
         når a er definert som `b + 1`.
       - Knappene som kjører en kommando (Løs, Faktoriser, Utvid, Deriver, Integral) er
         unntatt: `=` og `==` løses der. Ctrl/⌘+Enter (`Numeric`) og Behold er vanlig inntasting og
         følger reglene over.
       - Kalkulatoren og algebrafeltet bruker ikke CAS-radene og følger ikke reglene over.
  - H3 (agentens funn, ikke gjort): en rad som feilet fordi et navn manglet, vises ikke av seg selv
    når den senere blir gyldig. Raden har ikke noe lagret «ønsket vist»; uten det kan ikke en rad
    som bevisst står uvist (spør «Lag glidere») skilles fra en som feilet. Å lagre det endrer
    radformatet (filformatet), så det trenger et valg fra brukeren.
  - Agentens forslag: filer åpnes uten migrering.
- **≈ i selve svaret (D374, eierens valg 2026-12-25):** et svar som vises avrundet, har `≈`;
  `=` står bare når det som vises, er lik verdien (`same_value` avgjør, også med ukjente:
  `x + 0.5` har `=`). Et navn med en verdi får `≈` mellom navnet og verdien bak pilen
  (`→ a ≈ 1.235`, `→ A ≈ (1.414, 1.414)`, `→ x ≈ 1.414`); likninger, linjer og ulikheter har `≈`
  foran (`≈ l: y = 1*x`), fordi `=` der er en del av svaret. To steder setter tegnet: definisjoner
  og likninger når linjen lages (`result::exact`), og navnene på resten etter at radene er satt
  sammen (`session::rows::shown_rows`, `result::approximate_in_rows`, husket per rad så draingen
  gjenbruker JSON-en), og i kalkulatoren. Innsettingen (D342) har fortsatt `=`. Numerisk på et
  eksakt tall som vises som det er (`1/2`), har `=`. Et punkt eller en vinkel regnet med
  flyttall i figuren har `=` når flyttallene er tallene som vises (`A = (5, 3, 0)`, `α = 90°`), og
  `≈` når siffer faller bort (`β ≈ 63.435°`); tallene sammenlignes i `figure_answer`, der svaret
  regnes ut, ikke i etterpasset. Koordinater fra 10^6 og oppover får alltid `≈`, for der skiller
  ikke flyttallene tett liggende svar (agentens valg). En rad som regner videre med et numerisk
  funnet punkt, får fortsatt `≈` (`Avstand(A, B)`). Låst av `tests/it/approx_in_answer.rs`.
- **Definisjoner med glidere viser glidertallet (R2, D15, eierens valg 2026-12-23):**
  med `a := 1.23456` vist som glider gir `m(x) := a x + 1` og `m(x) = a x + 1` svaret
  `m(x) = 1.23456x + 1`, som for et tall fra en rad over (#71): tallet står uavrundet med `=`, mens
  et utregnet og avrundet tall får `≈`. Drar eleven glideren, følger svaret, grafen og radene som
  regner (`f(2)`, `Løs(…)`, `Nullpunkt(f)`), med. Glideren runder til steget sitt, så svaret viser
  tallet glideren viser. Det gjelder globale glidere (`a := 2` med glider, verktøyglidere), og
  glidere en rad eier (G1) i en funksjonsdefinisjon, et tall, et punkt eller en kommando med tall
  eller punkt som svar som bygger på radens funksjon (#124, #142, #149, se «Rader under ser ikke radens glidere»). Et negativt tall får fortegnet trukket sammen i visningen (#125,
  eierens valg 2026-12-24): `x + a` med a = −2 står som `x - 2`, `x - a` som `x + 2` og `3a` som
  `-3 · 2`; bare fortegnet endres, og et negativt tall eleven har skrevet selv (`x + (-2)`), står.
  Det samme gjelder et negativt svar fra en rad over (#141, eierens valg 2026-12-24): `x + $1` med
  −2 på rad 1 står som `x - 2`. Visningen regnes av raden med `$n` som plassholdere
  (`with_references`), for etter innsettingen kan ikke `$1` skilles fra et tall eleven skrev.
  Grafen får det samme når `$n` settes inn (`references.rs::substitute`), så objektlista og
  Egenskaper viser `x - 2` som raden (#147); verdien er den samme.
  Låst av `a_definition_shows_the_slider_value`,
  `a_negative_slider_value_takes_the_sign_in_the_definition` og
  `a_negative_row_reference_takes_the_sign_in_the_definition`.
- **`$n` til en slettet rad står som eleven skrev den (#163).** Radene etter den slettede får nye
  numre, men `$1` til den slettede raden binder seg aldri til raden som flytter opp: den lagres
  som `$01` (ledende null, `references.rs::renumber`), vises som `$1` (`written`) og gir
  `cas.rowDeleted`. Det overlever lagring, angre og nye slettinger uten eget felt i filen. Enter på
  raden uten endring holder den slettet; skriver eleven raden om, er `$1` det eleven skrev nå.
  Låst av `deleted_rows.rs`.
- **Figurer i rommet svarer med og uten navn (D399):** en kule og et plan svarer med likningen
  (`space::equation`), også når kula er skrevet som likning og når raden bare er navnet; en
  kulelikning uten løsninger er `∅`, som i planet. En linje svarer med
  `l = (1, 0, 0) + t·[-1, 2, 0]`, en sirkel med sentrum og radius, en mangekant med arealet og et
  legeme med volumet. Raden med navn (`T := Pyramide(…)`) viser det samme som raden uten, med
  elevens navn foran. `≈` når tallene er avrundet. Et skjæringspunkt (`P := Skjæring(l, p)`) er et punkt radene under regner med. Mangekanten
  og legemet er tallet i et regnestykke (D376). Agentens forslag: linjen og sirkelen kan ikke stå der
  (`fn.unusable`). Låst av
  `tests/it/space_answers.rs`.
- **«Fra figuren» (B1, agentens funn):** merket står for punkter et verktøy lager uten
  egen rad («Punkter»): `Avstand(A, B)` etter sirkelverktøyet. Testen bruker det tilfellet.
  At merket sjelden ses (E40 (2)), følger av at hvert objekt har en rad: et navn en rad viser, er
  ikke «fra figuren», og en rad ser ikke navn som defineres i en rad under. Merket står for objekter
  uten rad: frie punkter et verktøy lager og lister fra Python (`cas_from_figure.rs`).

### Hva en rad lager (agentens forslag; Å4 og mangekanter er avgjort over)
- **Å4 (avgjort over: glidere lages ikke ved Enter).** En glider radene regner med, gjør parametere til tall:
  `f(x) := a x^2 + b` og så `Løs(f(1) = 3, f(2) = 9; a, b)` feiler. En glider laget ved Enter kan
  ikke skilles fra en eleven laget uten et nytt felt i filen. En rad med udefinerte navn står
  uvist (`SLIDERS_ON_ENTER` i `cas/rows/sync.rs`), og raden spør med «Lag glidere»
  (`CasRowDto::undefined_names`, R7).
- **Raden lager det samme som teksten, ikke mer.** Skrevet `Mangekant(A, B, C)` lager sidene, og
  `RegulærMangekant` lager hjørnene, som verktøyet (orkestratorens valg, R5; geo
  `add_with_companions`). Raden eier sidene, hjørnene, skjæringspunkt nr. 2 og hjørnene til et
  bilde, og de går med raden. Skrives raden om til andre hjørner, går sidene ingen mangekant har
  lenger, og de nye lages. En side flere mangekanter deler, er tegnet én gang og hører til den øverste
  av dem; går den raden, eller mister den siden, står siden og hører til den neste, med farge og navn
  når en rad bruker det (`setika_geo::Sides`; agentens forslag, #276). En side er synlig når minst én
  av mangekantene som har den, er det: øyet på den ene lar den stå så lenge den andre vises, og den kommer og går
  med mangekantene som skjules, vises, slettes og skrives om (#279). En side eleven selv har skjult, står skjult,
  og en mangekant skjult alene i Egenskaper beholder sidene (agentens forslag; `sides.rs::follow_polygons`). Skjæringspunkt nr. 2 eies bare når raden er skrevet uten indeksen. To like
  rader (`Nullpunkt(f)` to ganger) lager hvert sitt sett punkter, også når punktene ligger oppå hverandre,
  så den ene kan skjules, slettes og skrives om uten den andre (#272).
- **Et objekt som slipper raden sin, får sin egen** (agentens forslag, #257): en ny definisjon i Egenskaper av
  løsning nr. 2 eller en side i en mangekant står i en ny rad rett under den som laget objektet
  (`give_own_row`), så radene under fortsatt ser det.
- **En omskrevet rad gir det samme som i et nytt dokument** (D366). Figuren den gamle teksten ga, går når den nye
  ikke tegner den, også når objektet var skjult. Venter raden på et navn, en retting eller et navn en rad over har
  tatt, ligger objektet utenfor figuren med id, farge og synlighet til raden virker igjen
  (`Construction::rest`). `tests/it/edited_as_fresh.rs` og `edited_at_random.rs` krever det.
- **Et eget verktøy i CAS beholder alle utdata** (agentens forslag, R1): hovedobjektet får
  raden fra verktøyet, og hvert annet utdata sin egen rad. Ingenting eleven har valgt som utdata,
  slettes. Innebygde verktøy følger «det samme som teksten».
- **CAS-kommandoer svarer og tegner** (orkestratorens valg, R6): `Nullpunkt(f)`,
  `Ekstremalpunkt(f)`, `Skjæring(f, g)` og `Tangent(1, f)` svarer og tegner punktene
  eller linja ved Enter; punktene er selve svaret når de viser alle løsningene (D383). Raden eier alle punktene.
- **Rader holder objektets id** i minnet; filen bruker navn (`CasRow.graphics`).

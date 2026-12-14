# Klager: skolecas-cas, skolecas-expr, skolecas-num

Gjennomgang 2026-12-14, skrivebeskyttet, på main 43efa3fa. Alt er [kode] (lest i koden) hvis ikke annet er merket. Linjetall er målt med `wc`/`grep`; gevinstanslag er skjønn.

Størrelser (bare `src/`): cas 21 670 linjer (pluss 9 520 i `tests/`), expr 11 414 (hele crate, inkl. tester), num 6 414. Koden er generelt lite kopiert: en søk etter like 7-linjers blokker over de tre cratene ga bare 19 treff, de fleste små. Gevinsten ligger i struktur og koblinger, ikke i masse copy-paste.

Ingen av funnene under er «kjent» som strukturfunn i `docs/gjenstar.md` eller `docs/review/`; det som står der om disse filene er funksjonsfeil (L2-C-1 osv.). Ett unntak er merket (kjent, delvis).

## Funn (rangert etter gevinst for vedlikehold)

### F1 [H] `skolecas-cas/src/lib.rs` (844 linjer) er fasade pluss kjernelogikk, og undermoduler kaller tilbake til den
- Filer: `crates/skolecas-cas/src/lib.rs:119-216` (`map_parts`, 98 linjer, med `never`, `excluded`, `false_unequal`, `is_when` 221-266), `:431-486` (`solve_assuming`, dispatch for likning/ulikhet/og/eller/system), `:640-770` (`domain_of`, `Ends`, `given_domain`, `given_ends`, `search_area`, `roots_found`), `:269-305` (`body`, `function_head`, `vector_parts`, `function_node`).
- Beskrivelse: lib.rs skal være det offentlige API-et, men rommer ca. 450 linjer privat logikk. Undermoduler importerer den tilbake med `crate::body`, `crate::domain_of`, `crate::as_equations`, `crate::map_parts` osv.: `graph.rs` (6 steder), `parts.rs` (3), `command/run.rs` (3), `interval.rs` (2), `command/mod.rs` (2), `vector.rs`, `taylor.rs`, `partial.rs`. Det er en sirkel: lib → modul → lib.
- Forslag: `map_parts` + betingelsesgrenene → `condition.rs` (eller ny `map.rs`); `solve_assuming`/`unknown`/`as_equations`/`is_inequality` → `solve/mod.rs`; `domain_of`/`Ends`/`given_*`/`search_area`/`roots_found` → `analysis.rs` (som allerede eier `roots`). lib.rs beholder bare `pub fn`-omslagene med `budget::run`.
- Gevinst: lib.rs 844 → ca. 300 linjer; ingen `crate::<privat fn>`-sirkler; `map_parts` kan testes uten å gå via lib.

### F2 [H] `command/mod.rs::eval_counting` (113 linjer) drar ett spesialtilfelle (L2-C-1, `Løs(Sum(..) = 110)`) gjennom hele dispatcheren
- Filer: `crates/skolecas-cas/src/command/mod.rs:359-470` (`eval_counting`), `command/counts.rs` (311 linjer), `eval_command_written` (`mod.rs:353`).
- Beskrivelse: én funksjon gjør normalisering av `Løs`-argumenter, serie-flating, telling av ledd, `NLøs`-kontroll, vektorforberedelse, `wrong`-closure og avrunding. `command(op)` regnes ut 8 ganger i funksjonen, `wrong`-closuren bygges to ganger identisk (`mod.rs:~375` og `~436`), og det finnes en egen offentlig variant `eval_command_written` bare for at «første argument slik det var skrevet» kan nå `counts`. Telling av ledd er en forbehandling som bare gjelder `Løs`/`NLøs`, men lever i den felles stien.
- Forslag: regn `command(op)` én gang (`let cmd = command(op)`), bygg `wrong` én gang, og trekk ut `fn prepare_solve(..) -> SolvePlan` (normalisering + `counted` + `conditions` + `assumed`) og `fn finish_counted(..)`. `eval_counting` blir en kort pipeline: flat → prepare → run → finish → mode.
- Gevinst: 113 → ca. 40 linjer i hovedfunksjonen, resten i to navngitte funksjoner; mye lettere å se hva som gjelder alle kommandoer og hva som bare gjelder `Løs`.

### F3 [M] `command::Command` er en 1:1-kopi av `CasOp` med 45 oversettelsesarmer
- Filer: `crates/skolecas-cas/src/command/mod.rs:34-110` (enum `Command` og `fn command(op: CasOp)`), `command/run.rs:8-75` (match på `Command`).
- Beskrivelse: `CasOp` (`skolecas-expr/src/commands.rs:62-107`, 45 varianter) oversettes til `Command` (29 varianter) bare for å gruppere varianter (`Parts(op)`, `Matrix(op)`, `School(helper)`). Hver ny kommando må inn i tre enumer/matcher (`CasOp`, `Command`, `command()`), selv om registeret sier at «en ny rad ikke kan glemmes».
- Forslag: match `CasOp` direkte i `run`, med gruppearmer (`CasOp::Determinant | CasOp::Inverse | .. => matrix::operation(..)`), og la `Operation`/`Helper` ha `from_op(CasOp) -> Option<Self>`. Fjern `Command` og `command()`.
- Gevinst: ca. 80 linjer og én enum mindre å holde i takt.

### F4 [M] `RelOp` har ingen egne metoder; speiling, sammenlikning og skrivemåte er kopiert ved ca. 21 `match`-steder
- Filer: speiling i `skolecas-cas/src/inequality.rs:867`, `condition.rs:121`, `command/counts.rs:127-131`, `skolecas-expr/src/domain.rs:36-44` (`flip`). Sammenlikning av to tall: `inequality.rs:128` (`compare`), `interval.rs:292` (`compare_values`), `skolecas-expr/src/eval.rs:150-170`. Skrivemåte: `text.rs:150-157`, `latex.rs:25-35` og `:250-262` (to ganger i samme fil), `latex_input/write.rs:130-140`. I alt 21 `RelOp::Lt =>` i 12 filer.
- Forslag: i `skolecas-expr/src/ast.rs` legg til `RelOp::mirrored()`, `RelOp::holds(self, l: f64, r: f64)` og `RelOp::negated()` om den trengs; de tre skrivemåtene kan bli `RelOp::text()`/`latex()` i hver sin printer (én funksjon per printer i stedet for to i latex.rs).
- Gevinst: ca. 80-100 linjer og én sannhet for hva `≠` og NaN gjør ved sammenlikning (i dag avviker `inequality::compare`, som returnerer false ved NaN, fra `compare_values`, som ikke sjekker det).

### F5 [M] Merker som magiske kallnavn i `Expr`: `"Når"`, `"Heltall"`, `"Grader"`, `"Alle"`, kopiert mellom crater
- Filer: `skolecas-cas/src/condition.rs:22` (`WHEN`), `angle.rs:23-25` (`INTEGER`, `DEGREES`), `condition.rs:25` (`ALL`); samme tre strenger gjentatt i `skolecas-api/src/a11y/speech.rs:799-801` (egne `const`-er og egen `marker()`), og `is_marker` finnes både i `skolecas-cas/src/angle.rs:58` og `skolecas-api/src/cas_rows.rs:59`. `map_parts` (`lib.rs:162-195`) har en egen sti for dem. Brukeren kan skrive `Heltall(x)` selv, og det blir tolket som merke.
- Beskrivelse: løsningsbetingelser og periodemerker er kodet som vanlige `Expr::Call`, så alle som leser en løsning (cas, api-tale, api-rader) må kjenne de tre strengene og skjøre formene (`Når(verdi, betingelser..)`, `Heltall(k)` som siste betingelse).
- Forslag: minst: flytt konstantene og aksessorene (`Expr::as_when() -> Option<(&Expr, &[Expr])>`, `as_integer_marker`, `as_degrees_marker`) til `skolecas-expr` og fjern kopiene i api. Bedre: egne `Expr`-varianter, men det er en kontraktsendring som trenger ditt valg.
- Gevinst: ca. 60 linjer og én kilde for formatet; fjerner en stille kollisjon hvis noen bytter navn i bare ett av stedene.

### F6 [M] Skjult tilstand i trådlokale variabler, også som kanal for resultatflagg
- Filer: `skolecas-cas/src/budget.rs:9-102` (5 trådlokale: `STATE`, `LIMIT`, `APPROXIMATED`, `INCOMPLETE`, `BEST_EFFORT`, pluss `CANCELLED`/`REQUEST`/`PROBE`), `order.rs:11` (`ORDER`), `constraint.rs:133-137` (`COMPUTED`, `RUNNING`), `skolecas-expr/src/message.rs:33` (`LANGUAGE`). 106 forekomster av `budget::` og 16 av `mark_approximated`/`take_incomplete`/`best_effort`/`was_approximated` i cas.
- Beskrivelse: resultatet av en utregning er delvis returverdien og delvis flagg som kalleren må huske å lese av etterpå (`was_approximated()` i `lib.rs:89`, `take_incomplete()`). Rekkefølgen, tidsgrensen og «best effort» er ambient. Det går (kommentarene viser at det er tenkt gjennom), men det betyr at to kall på samme tråd kan påvirke hverandre hvis et flagg ikke nullstilles, og at funksjoner ikke kan forstås ut fra signaturen.
- Forslag: la `budget::run` returnere `Outcome { value, approximation, incomplete }` (eller legg flaggene i en `RunInfo` som `budget::run` fyller), og behold bare selve teller/tidsgrense trådlokal. `order`-merket kan bli et felt i den samme konteksten.
- Gevinst: ikke linjer, men færre skjulte avhengigheter; flytter 16 flaggbruk til returverdi. Vær klar over at det rører mange kall (stor omskriving), så bruk det som en avtalt retning, ikke en hasteendring.

### F7 [M] Kontrollflyt på meldingskoder (strengsammenlikning) i stedet for feilvarianter
- Filer: `skolecas-cas/src/inequality.rs:339`, `:818` (to koder), `lib.rs:725`, `interval.rs:173`, `command/run.rs:185`, `:408`, `:425`. Syv steder: `m.code == msg!("cas.infinitelyManyPoints").code` osv.
- Beskrivelse: `CasError::Unsupported(Message)` brukes både som brukerfeil og som signal til en annen del av motoren («prøv et vindu i stedet»). `msg!(..)` bygger en hel `Message` bare for å sammenlikne koden. Skriver noen om en kode i feilkatalogen, endres oppførselen stille uten kompileringsfeil (det finnes en test som sjekker ubrukte/manglende koder, men ikke denne koblingen).
- Forslag: legg til `CasError::TooManySolutions { kind }` (eller `Unsupported(Message)` + `CasError::is(code: &'static str)`), og la `retry_between`, `opens_window` og `is_open_ended` bli ett sted (`error.rs`).
- Gevinst: ca. 30 linjer og tre «reserveløsningsregler» som i dag er spredt over fire filer samles.

### F8 [M] `inequality.rs` (1148 linjer) er to løsere i én fil, tett koblet til `interval.rs`
- Filer: `crates/skolecas-cas/src/inequality.rs:1-690` (fortegnsskjema: `End`, `Piece`, `Critical`, `collect`, `between`, `relation`, `set`), `:691-1148` (vindusfronten: `solve_inequality`, `periodic_inequality`, `inequality_with_bounds`, `Bound`, `bound_of`, `window`, `one_sided`, `equation_with_bounds`); `interval.rs` (510 linjer, `Range`, `bound`, `Tree`, `between`, `inequality_on`). `inequality.rs` kaller `interval::solve` på 4 steder (`:775`, `:850`, `:1080`, `:1096`); `interval` kaller `crate::is_inequality`/`crate::as_equations` fra lib.rs.
- Beskrivelse: to nesten parallelle representasjoner av «grense på x» (`inequality::Bound`/`Edge`/`window` og `interval::Range`/`bound`), to varianter av «avgjør ulikhet i et punkt» (`inequality::compare` mot `interval::compare_values`), og `between` finnes i begge filene (`inequality.rs:386`, `interval.rs:312`) med ulik betydning.
- Forslag: gjør `inequality/` til en mappe med `sign_chart.rs` (første halvdel), `window.rs` (andre halvdel) og la `interval.rs` bruke samme `Bound`-type; fjern en av de to `compare`-ene (se F4).
- Gevinst: strukturelt (to filer på ca. 550 linjer i stedet for én på 1148), pluss ca. 60 linjer duplisert grense-logikk. Test før og etter, siden dette er regnemotoren.

### F9 [M] `skolecas-expr/src/commands.rs` (1320 linjer) blander fem ting, og parametrene er strengtypet
- Filer: `crates/skolecas-expr/src/commands.rs`: operasjons-enumer (`:24-575`), `parameter()` (`:579-607`, 24 strengarmer), parserheuristikk (`series_arguments`, `series_with_commas`, `looks_like_function_form`, `:635-690`), `signature::*` (`:~665-695`), tabellen `COMMANDS` (`:765-1133`, ca. 370 linjer), oppslag (`:1133-1320`).
- Beskrivelse: (a) norske ord som `"Differensiallikning"`, `"Variabel = verdi"` brukes som nøkkel og oversettes til `msg!` i `parameter()`; samme ord står som egen nøkkel i `skolecas-api/src/commands_help/localize.rs:46`. (b) `signature::SOLVE`, `COMPLEX_SOLVE` og `NUMERIC_SOLVE` er identiske `["Likning","Variabel"]`. (c) Funksjoner som `looks_like_function_form` er parsing av argumenter, ikke registerdata.
- Forslag: del i `commands/{ops.rs, table.rs, lookup.rs, args.rs}`; la `signature` være `&[Word]` med `enum Word { Equation, Variable, .. }` og `Word::message()` (erstatter `parameter()` og strengnøklene). Slå sammen de tre like signaturene.
- Gevinst: ingen færre linjer til sammen (ca. -50), men hver fil får ett ansvar; fjerner en stille strengkobling mellom expr og api.

### F10 [M] `numeric.rs` (774 linjer) blander evaluering, feilgrenser, polynomrøtter, søk og visningsavrunding
- Filer: `skolecas-cas/src/numeric.rs`: verdi/pålitelighet (`:24-100`, `:443-570`, `error_bound` 83 linjer), flyttallspolynom (`:100-300`), søkeomslag mot `skolecas-num` (`:313-370`), avrunding og standardform (`:382-440`, `:571-770`: `decimal_expr`, `standard_form`, `approximate`, `decimalize`, `fold_numbers`).
- Beskrivelse: visning (hvor mange sifre, når tierpotens) ligger i den numeriske kjernen. `skolecas-expr/src/format.rs` har allerede regelen for tierpotens (`PLAIN = -7..15`, linje 11), men `numeric.rs::standard_form` har sin egen (`large_standard_form`, `:634`), og `lib.rs:630` har enda en `pub fn standard_form`. (kjent, delvis: B18 og E35 i `docs/gjenstar.md` nevner at tierpotens i `decimal_expr` brøt mellomregninger, men ikke at regelen finnes to steder.)
- Forslag: `numeric.rs` beholder verdi/pålitelighet; ny `decimal.rs` tar `decimal_expr`/`standard_form`/`approximate`/`decimalize`/`fold_numbers`, og bruker grensene fra `format.rs` i stedet for egne. `numeric::{roots_*, quadrature, polynomial_roots}`-omslagene (rene 1-linjers videresendinger til `search::`) kan flyttes til `analysis` eller en `search.rs`.
- Gevinst: ca. 450 av 774 linjer flytter ut til riktig modul; én regel for «når skrives tierpotens».

### F11 [M] Funksjonsnavn som strenger, og lister som finnes både i expr og cas
- Filer: `skolecas-cas/src/funcs.rs:5` (`TRIG`) = `skolecas-expr/src/builtins.rs:108` (`OF_ANGLE`); `cas/angle.rs:28` (`INVERSE`) = `builtins.rs:111` (`TO_ANGLE`); `cas/node/functions.rs:233-238` (lokal `match name { "sin" => "asin", .. }`) = `builtins.rs:122-134` (`inverse_trig`, uten `cot`/hyperbolske i cas-versjonen). 57 forekomster av `"sin"` og 44 `Node::Func(.., "...")` i cas. `node/functions.rs::func` (`:195-341`, 147 linjer) er én lang streng-`match` med en 35-linjers `abs`-gren.
- Forslag: kall `builtins::takes_angle/gives_angle/inverse_trig` fra cas i stedet for egne kopier (små, trygge endringer); trekk `abs`-grenen ut som `fn simplify_abs(a, c, rest, negative)`; på sikt `enum Fun` med `inverse()`, `is_trig()` og `latex()` (stor endring, ikke nå).
- Gevinst: ca. 40 linjer nå; `func` 147 → ca. 100 linjer; én liste over hvilke funksjoner som er trig.

### F12 [L] Fire like «flat ut og/liste»-funksjoner og 13 `simplify(&from_expr(..))`
- Filer: `skolecas-cas/src/lib.rs:238-259` (`parts` inne i `false_unequal`), `inequality.rs:856` (`conjuncts`), `command/mod.rs:523` (`leaves`), `skolecas-expr/src/domain.rs:46` (`leaves`). Idiomet `simplify(&convert::from_expr(x)?)?` står 13 ganger (`series.rs:72,591`, `matrix.rs:379`, `taylor.rs:82,91`, `interval.rs:34`, `school.rs:55`, `lib.rs:693,803`, `ode/names.rs:155,156`, `inequality.rs:894`), og `convert::from_expr`/`to_expr` totalt 135 kall.
- Forslag: `Expr::conjuncts(&self) -> Vec<&Expr>` i `ast.rs` (liste og `And`, med en variant uten liste for domene-bruken), og `convert::simplified(&Expr) -> Result<Node>`.
- Gevinst: ca. 50 linjer, og mindre risiko for at de fire variantene behandler lister ulikt (i dag tar bare `conjuncts` også `Expr::List`).

### F13 [L] Tre kopier av LaTeX-funksjonsnavn
- Filer: `skolecas-expr/src/latex.rs:333-370` (`trig_latex`, `function_name`), `latex_input/write.rs:143-165` (`function_command`), `latex_input/read.rs:40-43` (`FUNCTION_WORDS`, motsatt retning), pluss `builtins.rs` (`ELEMENTARY`).
- Beskrivelse: ikke helt like med vilje (visnings-LaTeX skriver `exp` som `e^x`, redigerbar LaTeX som `\exp`), men de delte navnene (sin…csc, asin/acos/atan, sinh/cosh/tanh, ln/lg/log) står tre ganger; `coth` leses av `read.rs` men skrives ikke av noen av printerne.
- Forslag: én `const LATEX_FUNCTIONS: &[(&str, &str)]` i `builtins.rs` som begge printerne og leseren slår opp i; forskjellene som er bevisste (`exp`) blir egne tilfeller.
- Gevinst: ca. 40 linjer og leser/skriver kan ikke komme ut av takt.

### F14 [L] `skolecas-expr` rommer ting som bare geometrikratene bruker, og AST-et mister informasjon som hentes tilbake ved å lese teksten på nytt
- Filer: `skolecas-expr/src/polynomial.rs` (190 linjer; brukes bare av `skolecas-geo/src/polynomial.rs` og `skolecas-space/src/input.rs`), `pieces.rs`, `sequence.rs`, `domain.rs`. `latex_input/write.rs:25-41` (`Top::of` lexer kildeteksten på nytt for å finne `:=`/`:`/`==`/`=` fordi «syntakstreet skiller ikke `a := 3` fra `a = 3`»); `text.rs:163-171` (`reads_as_symbol` lexer det som nettopp ble skrevet).
- Beskrivelse: crate-beskrivelsen er «Lexer, parser, AST og pretty-print», men crate-et er også meldingskatalog, kommandoregister for alle motorer, evaluator og geometrihjelpere. Skrivesiden avhenger av kildeteksten for å gjenskape riktig operator.
- Forslag: (a) flytt `polynomial.rs` til `skolecas-geo` (der eneste hovedbruker er); (b) la `Expr::Assign`/`Equation` bære hvilken operator som ble brukt, eller la kalleren sende `Top` inn fra parseren i stedet for å lexe på nytt. (b) er en kontraktsendring, så legg den fram før den gjøres.
- Gevinst: ca. 190 linjer ut av expr; én lexing-omvei mindre i hver utskrift.

### F15 [L] Små gjentakelser og testoppsett
- `horner` finnes i `skolecas-num/src/regression.rs:377`, `search/polynomial.rs:18` (pub), `skolecas-geo/src/conic/solve.rs:10`; la dem bruke den ene (ca. 10 linjer).
- Spesialfunksjoner er delt: `gamma` i `skolecas-expr/src/eval.rs:483` (Lanczos, 35 linjer), `ln_gamma` i `skolecas-num/src/special.rs:8` kaller den for `x < 10`. Det virker, men betyr at num ikke kan teste sin egen ln Γ uten expr. Flytt `gamma` til `skolecas-num::special` og la eval.rs bruke den hvis dependency-retningen tillater det (i dag avhenger num av expr, ikke omvendt, så dette krever en avgjørelse).
- `skolecas-cas/tests/`: `fn shown(input: &str) -> String` er skrevet på nytt i 11 testfiler (`arc_length.rs:13`, `abs_indefinite.rs:10`, `g1_bounds.rs:13`, `beta_r1.rs:14`, `g10_limits.rs:6`, `g7_series.rs:6` m.fl.), selv om `tests/common/mod.rs` (29 linjer) finnes og bare 3 filer bruker den. Flytt i alle fall de tre variantene (`run`+`FEIL:`, `eval_command` + `noLimit`, `Mode::Exact`) til `common`. Gevinst ca. 60 linjer.

## Ikke undersøkt / ikke verifisert

- Ikke bygd, ikke kjørt: ingen `cargo build/test/clippy`, så alle forslag er uprøvde, og at en flytting ikke bryter synligheten (`pub(crate)`) er ikke sjekket.
- Ikke lest i dybden: `series.rs`, `calculus.rs`, `integrate/*`, `ode/*`, `solve/*` (bare modulhoder, lengdene og stikkprøver), `graph.rs`, `growth.rs`, `taylor.rs`, `matrix.rs`; i expr lexer/parser (`pratt.rs`, `operands.rs`, `definition.rs` bare funksjonsoversikt); i num `sample.rs`, `implicit.rs`, `ode.rs`, `regression/*`, `inference.rs`, `quadrature/*` (bare overskrifter og noen funksjoner). Funn her kan mangle.
- `tests/oracle/mod.rs` (1529), `tests/corpus/mod.rs` (1107), `tests/adversarial.rs` (1130), `tests/school/mod.rs` (959): bare lengder sett, ikke gjennomgått for duplisering.
- Lange funksjoner ble funnet med et grovt skript (funksjonsstart til første `}` på samme innrykk); lengder over 100 linjer: `node/functions.rs::func` 147, `latex_input/write.rs::write` 141, `solve/systems.rs::substitution` 141, `solve/cases.rs::cases` 139, `integrate/table.rs::table` 137, `text.rs::write` 133, `solve/inversion.rs::invert` 128, `solve/edge.rs::recover` 121, `node/products.rs::mul_depth` 114, `inequality.rs::relation` 113, `command/mod.rs::eval_counting` 113, `interval.rs::inequality_on` 106, `series.rs::closed` 105, `calculus.rs::at_infinity` 104, `series.rs::known` 103, `integrate/definite.rs::definite` 102. Bare `eval_counting` og `func` er lest; de andre er ikke vurdert (flere er rene regeltabeller som er greie lange, f.eks. `integrate/table.rs::table`, `text.rs::write`).
- `skolecas-num` er i god stand etter det jeg leste (rene moduler, `Elimination`-trait i `linear.rs`, `Discrete`/`Continuous`-traits i `dist.rs`); jeg fant ingen store problemer der utover F15. Ikke sjekket at `skolecas-num/src/commands.rs` og `skolecas-expr::commands::Distribution` ikke dupliserer parameterantall (`Distribution::parameters()` finnes i expr; num leser trolig derfra).
- Egen Miller-Rabin og Pollard-rho i `arith.rs:179-316` er ikke tatt med som «bruk bibliotek»: de rapporterer forbruk til budsjettet, noe et eksternt crate ikke gjør. `nth_root` fra num-bigint brukes allerede.
- Alle linjenumre er fra main 43efa3fa; de flytter seg ved neste merge.

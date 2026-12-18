# Logg for langkjøringen 2026-12-16

Vesentlige valg med opphav (`eier`, `stedfortreder` eller `PL`) og begrunnelse. Nyeste nederst.

## 2026-12-16

- **22:10 PL:** `cargo clean` på `main` (47 GB, mest foreldede `skolecas`-artefakter fra før omdøpingen). Ga
  86 GB ledig, mot 46 før. Grunn: vakta nekter nye worktrees under 40 GB. Følge: første G3 bygger kaldt og tar
  lengre tid.
- **22:15 PL:** Q56 (E24 og E65 (3)) regnes som avgjort av mandatet: de rettes. Oppførselen velger sporet
  innenfor «aldri et galt svar som ser riktig ut».
- **22:15 PL:** Feilkodefilene er delte, og tre spor i bølge 1 trenger nye koder. Valg: `cas` eier dem i
  bølge 1 (endre og fjerne); de andre sporene kan bare legge til nye nøkler med eget prefiks, og PL tar begge
  sider ved flettekonflikt. Grunn: `cargo test` krever at koden og teksten kommer i samme commit, så å samle
  alle nye koder hos ett spor ville stoppe de andre. Tillegg av nye nøkler kan ikke ødelegge et annet spors
  arbeid. Avvik fra mandatets ordlyd («én eier per bølge»); meldt til stedfortrederen.
- **22:15 PL:** E37 (2) (`c:c` og `C2:C`): godtas uten at den lagrede formelteksten skrives om. Da trengs ikke
  brukerens valg som punktet nevner.
- **22:15 PL:** E44 (2): et intervall med desimalkomma som blir tekst, skal gi varsel. Brukerens valg om
  `[0,5, 1>` står.
- **22:15 PL:** E38 (4): Windows-pakken lages bare som NSIS per bruker, uten MSI som krever administrator,
  og NSIS-installasjonen får norsk språk. Grunn: elever har sjelden administratorrettigheter.
- **22:15 PL:** Bølge 1 starter med to spor (`cas`, `stat`). `geo` startes når `target` i de to er målt.
  Grunn: disken (rådet fra advisor).
- **22:15 PL → stedfortreder (ESKALERING):** E35 (5) nynorsk alias `Løys` (retningsvalg for brukeren i
  gjenstar), E48 (brukerens valg F11: «bare føres»; kan ikke fjernes fra E uten å bryte valget eller at
  stedfortrederen godtar det), E84 (5) Kalkulator-fanen (å fjerne en fane endrer produktet). Bølge 1 avhenger
  ikke av svaret.
- **22:25 stedfortreder:** Q1: `Løys` blir alias for `Løs`; andre kommandoer får nynorsk form bare der formen er
  en annen og vanlig, etter mønsteret for aliasene i `commands.rs`. Q2: E48 rettes (eierens føring 2026-12-16
  går foran F11): de løse `{`/`}`-tastene i Gresk-fanen erstattes av én tast «Liste» som setter inn `{▢}`, plassert
  der lister hører hjemme; README oppdateres. Q3: Kalkulator-fanen beholdes; E84 (5) er rettet når eleven ser hva
  fanen er til (rask utregning uten rader og navn) og hvordan svaret kommer over i CAS. Feilkoderegelen er godtatt.
- **22:25 PL:** E35 (5) flyttes til bølge 1 i `cas` (eier `commands.rs`). E48 blir i `ui` i bølge 2.
- **22:30 PL:** Bølge 1 startet. `cas`: worktree `~/.t3/worktrees/SkoleCAS/t3-7c53abed-6d101b0f4adadc45`, gren
  `t3/fix-cas-command-edge-cases`. `stat`: worktree `~/.t3/worktrees/SkoleCAS/t3-0bc23a0d-e781fffe3d2b6600`, gren
  `t3/fix-statistical-distribution-inputs`. Begge fra 283dca6b, Opus 5.5 medium.
- **23:00 PL:** `cas` får `crates/setika-geo/src/symbolic/` og `lists.rs` i bølge 1 (årsaken til E65 (3), E42 og
  E43 ligger i `symbolic/evaluator.rs`; `sum` i `lists.rs`). E62 (6) flyttet fra `geo` til `cas`. `cas` har
  rettet E35 (2) (`16792c9c`) og E43 del 1 (`d71acabc`) på grenen.
- **23:05 PL:** `target` målt (6,5 og 8,5 GB, 71 GB ledig). `geo` startet fra `main` (Opus 5.5 medium).
- **23:40 PL:** `cas` melder E65 (1)–(3), E35 (5) og E34 (6) (for `geo`, i `setika-cas/src/graph.rs`) committet på
  grenen (cb3a4dc5, 1f6c5bf6, a1d950f8, 3f481357), ikke flettet eller sjekket av PL. E35 (5): 18 nynorske former
  som skjulte alias (bl.a. `Løys`, `Botnpunkt`, `Skjering`, `Stiging`, `Følgje`, `Viss`, `Rekkje`); regelen er ført
  i `docs/inntasting.md` (A8) som sporets forslag. `cas` rørte `setika-api/src/commands_help/registry/` (tillegg
  av alias), som ingen andre spor eier; godtatt.
- **00:10 PL:** `cas` melder E43 (2), E62 (6), E42, E35 (1)/(6)/(7) på grenen (287111ce, fe19b285, 01bcd343,
  40b054ec), og har på forespørsel fra `geo` rettet E61 (9b), E34 (6) (`0^x`) og E34 (4) i egne filer
  (ff7a8602, f2114439). Ikke sjekket av PL før review. Gjenstår i `cas`: E85 (1), E38 (7), (16), (20), (27), (29).
- **00:50 PL:** `stat` meldte ferdig (970ab2ab). Astra-review i to deler (motor; api/UI): 6 funn. Rettes: motor F2
  (åpen kolonneslutt ved radsletting), F3 (klassebredder 1e15), F4 (E56 F3 ufullstendig), api F1 (p-verdi vist
  0.05 mot α = 0.05), api F2 (E80-unntaket for bredt). **Avvist** motor F1 (godta 0/1 som kumulativ): `Binomisk(10,
  0.3, 0, 1)` ville gitt P(X ≤ 0) når eleven trolig mente P(0 ≤ X ≤ 1), samme type galt svar som E24; meldingen
  skal i stedet si `sann`/`usann` (PL). Utelatt mot briefen: E38 (15) tilbake i rettingsrunden (valg i meldingen:
  «Les komma som desimaltegn»); E37 (3) `falsk` gitt til `cas` (parseren); `Histogram(rådata, grenser)` og
  `check.rs`/`flag_error` gitt til `geo`. Holdt igjen: E80 resten (Q50 O1, krever design), ikke-heltall k
  (P(X = 2,5) = 0 er riktig; PL foreslår godtatt), E38 (19) i grafikk og regneark (eksakt utregning tok 314 ms).
- **00:50 PL:** `stat` endret filer utenfor eierlista (`panels/calculator.rs`, `panels/stats.rs`,
  `session/owned.rs`, `panels/regression.rs`, `hypothesis.rs`, én linje i `cas/rows/compute.rs`, contract-test og
  `ui/src/generated/`). Ingen andre aktive spor eier dem bortsett fra `cas/rows/compute.rs` og `generated/`
  (`cas`); løses ved fletting, `generated/` lages på nytt.
- **01:00 PL:** `cas` melder E37 (3) (5deec983) og E38 (27) (3e496240). `Hvis(usann, 1, 2)` gir `cas.ifUndecided`
  (fantes på main): lagt til `cas` som nærliggende tilfelle av E42.
- **01:10 PL:** E61 (4) `Sentrum(kule)`: `geo` har gjort geodelen (3d4d360b); alias «Sentrum» på Space-raden i
  `commands.rs` og ruting i radlaget gitt til `cas`. Testes samlet etter at begge er flettet.
- **01:30 `cas` (godtatt av PL):** E85 (1) (316c7c15): en forenkling som tar bort et definisjonskrav (`sqrt(x)^2 → x`,
  `x/x → 1`) gir merknaden `cas.domainLost` med kravene, og `h(x) := x/x` gir `h(0)` udefinert. Endrer et
  tidligere agentvalg («Forenkle utvider … som i andre CAS»). Grunn: et svar uten kravet ser riktig ut der det
  ikke er det. `sqrt(-1)^2 = -1` (motorens komplekse valg) er uendret.
- **00:21 PL:** `cas` melder også E38 (7) (934f3835) og `Hvis` med avgjort sannhetsverdi (e84d7959).
- **01:45 PL:** E61 (4): `cas` committer aliaset «Sentrum»/«Center» på Space-raden nå (uten geos gren); `geo`
  begrenser «Sentrum» i romdelen til kule og sirkel i rommet, så `Sentrum(linje i rommet)` fortsatt gir
  `geo.arguments`. Samlet test (`space_shapes`, `center_asks_space_first`) kjøres av PL etter begge flettingene.
- **01:55 PL:** `cas` 7aa3aa28 (Sentrum-alias). NB: `space_shapes::a_one_argument_centre_is_an_error_for_lines_and_circles_in_space`
  er rød på `cas`-grenen alene. Flettereglen: `cas` flettes ikke til main før geos begrensning i `space/command.rs`
  er inne (flettes samme økt, `geo` først eller samtidig); main skal aldri ha en rød test.
- **00:39 PL:** `geo` cbcc05e0 (Sentrum bare for kule og sirkel i rommet), E57 (88e3c783, 070b77a3), E83 (fc062f8b,
  6485de8e). Ved fletting av `cas`+`geo` oppdaterer PL forventningen i `space_shapes::the_centre_and_radius_of_a_sphere_come_from_its_equation`
  (`Sentrum(Kule(...))` gir nå et punkt, målet for E61 (4)).
- **00:39 PL:** E61 (6) (punkter fra kurve- og flatefunksjoner: `P(1, 0)` leses som produkt, `Y = r(1)` blir et
  tall) bygges sammen med E88 i sporet `vektor` (bølge 3), så én eier tar hele evnen. E61 (3), (5), (7)–(11) ligger
  i cas-filer og går til `cas2` i bølge 2.
- **02:15 stedfortreder:** (1) ikke-heltall k: P(X = 2,5) = 0 godtas, men svaret får merknad om at k ikke er et
  heltall. (2) E80 resten, prinsipp: grafikken følger det som er synlig i deloppgaven; når figuren som satte
  aksenavn eller målestokk ikke er synlig, går aksene tilbake til x/y og automatisk utsnitt; sirkler og mangekanter
  låser 1:1 når de sendes til grafikk, med mindre eleven selv har låst opp. PL avgjør designet og sier fra hvis
  det ikke dekker Q50 O1. (3) E38 (19) i grafikk og regneark: rund av flyttallsstøy til 12 gjeldende sifre ved
  visning, del koden med CAS-radene.
- **02:15 PL:** (1) og (3) lagt i `stat`s rettingsrunde (R8, R9). E80 resten blir eget delpunkt i bølge 2 (eget spor
  eller `ui`), fordi det berører flyten for deling av grafikk og trenger e2e.
- **00:46 PL:** `Histogram(rådata, grenser)` kolliderer med `Histogram(grenser; frekvenser)` (to lister, tvetydig når
  lengdene passer). Valg: et tredje argument, ordet `rådata`, gjør lesningen eksplisitt; uten ordet leses formen
  bare når den er entydig, og det tvetydige tilfellet gir feilkode med begge skrivemåtene utfylt (aldri gjetning).
  `geo` får endre arity-linja for `Histogram` i `commands.rs` til (1, 3) og hjelpeteksten; PL løser konflikt med `cas`.
- **02:40 `cas` (godtatt av PL):** E38 (16), (29) (84cec9ec): numeriske løsninger viser ti siffer når ti er valgt
  (12 før); forventningene i `solve_numeric` og `g5_decimals` endret. E38 (20) (4ede8a74): `Bytt($n; a=0)` utenfor
  vilkårene løser likningen på nytt med verdien satt inn; endrer T4-C-1 (agentvalg): fire `Bytt`-rader som ga
  `cas.formulaNotValid`, gir nå riktig svar.
- **02:40 PL:** to funn fra `cas` som fantes på main og gir svar som ser riktige ut, rettes i samme runde:
  `KLøs(x/(x-a)=0; x)` uten vilkåret a ≠ 0, og Løs-raden som skjuler vilkåret motoren har (`x = b/a` uten a ≠ 0).
- **02:50 `cas`:** funn (2) var feil: Løs-raden viser vilkåret «når a ≠ 0» på egen linje (`ResultLine.condition`);
  gap_runner-skriptet skrev ikke ut feltet. Bare `KLøs` (1) rettes.
- **03:00 PL:** `cas` 82fc8ee7: `KLøs` med parametre har vilkårene ≠ 0. Rest til `docs/gjenstar.md` ved fletting:
  `KLøs` som gir alle tall viser `{x ∈ ℝ}`, ikke ℂ (også `KLøs(0x = 0)` på main).

## 2026-12-17

- **00:20 PL:** `stat` rettingsrunde R1–R9 ferdig (6cbebb1a). Kontroll (Astra): én regresjon fra grenen, vanlig
  bruk: R9 avrundet sannsynligheten som går videre, så `floor(1/Binomisk(2, 1/6, 2))` ga 35 (main: 36). Sendt
  tilbake: eksakt rasjonal utregning konvertert til nærmeste f64 innenfor `EXACT_WORK`, ellers som main; ingen ny
  kontroll. R7: teksten i `sheet.csvCommaColumns` foreslår fortsatt semikolon selv om knappen finnes; PL retter
  teksten ved fletting.
- **00:20 PL:** `cas` ferdig (661cf0a7) og `geo` ferdig (e79b5d37). Avvik godtatt: E35 (6) standardform fra 16
  sifre (ellers fikk eksakte svar som 21638510635 standardform); E38 (16) ti siffer for alle numeriske løsninger;
  `Histogram(a; b, rådata)` med komma (parseren tar ett semikolon) og ordet `frekvenser` (geos forslag); E21 (4)
  punktet flyttes til enden av definisjonsmengden (endrer agentvalg, alt bygget på punktet forsvant ellers).
  Utelatt fra `geo`: E21 (2) (ny lagring av posisjon på implisitte kurver) og E21 (3) (CAS-motoren) → bølge 2.
  Fra `cas` til gjenstar: `KLøs` alle tall viser ℝ; `Sentrum(A, B)` med to rompunkter gir midtpunktet.
  Fire Astra-reviewer kjører (cas motor, cas api, geo motor, geo api/ui).
- **00:35 PL:** Astra-review av `cas` (motor + api) og `geo` (motor + api/ui): 9 funn, alle rettes (gale svar eller
  regresjoner): `cas` C1 identitetsgren mister c ≠ 0, C2 `Grense` med parameter i ledende koeffisient, C3 E85 (1)
  ufullstendig (fast prøvenett i `lost_conditions`), C4 gradform lagret i radianmodus, C5 `Bytt` etter `Løs(f(x)=0)`
  med funksjon. `geo` G1 Histogram bytter tolkning ved omregning, G2 åpen ende i E21 (4), G3 `sphere_gap` gjør små
  avstander til 0, G4 3D-zoom med to hendelser per bilde. Ingen avvist.
- **00:10 PL:** utelatt mot briefen fra `geo`: E61 (2) rest, E34 (3), E22 L3-G-3 lagt inn i geos rettingsrunde (G5–G7);
  `geo` får `setika-num/src/sample.rs` for G7. Godtatt: Histogram-avvikene (komma, ordet `frekvenser`), endringer
  i `setika-num/src/lib.rs` (re-eksport), `panels/sheet/graphics.rs` (kopien skriver `frekvenser`),
  `error.histogram.forms` ny tekst, `commands_help`.
- **00:21 PL:** `stat` flettet (gren `t3/fix-statistical-distribution-inputs`, cf288694). R9-regresjonen rettet
  uten ny kontroll (eksakt brøkregning, `floor(1/Binomisk(2,1/6,2))` = 36). PL endret teksten i
  `sheet.csvCommaColumns` til å vise til knappen «Les komma som desimaltegn» (meldingen kommer bare ved
  innlesing fra fil, der knappen alltid vises). `gjenstar.md`: E44, E56, E81, E82 fjernet; E24 rest
  Histogram (geo), E37 rest (3) `falsk`, E38 (15), (19), (25) fjernet, E80 uten regresjonsvinduet; ny P16
  (tid for eksakt fordeling i grafikk ikke målt). Kontroll etter fletting: contract 10/10, nextest
  num/geo/sheet/api 1933/1933, e2e `sheet.test.mjs` 34/34.
- **00:37 PL:** main var rød etter stat-flettingen: `cell.rangeOutsideFunction` sendte `{range}` uten at teksten brukte
  den (`setika-expr` feilkodetest; PL kjørte ikke expr ved flettingen). Rettet ved at teksten nå viser området og et
  eksempel (`=SUMMER(B1:B3)`). Nytt funn fra `cas`: E90 `Løs(x^2/x = a x; x)` mangler a = 1, ført i gjenstar og lagt til `cas2`.
- **00:39 PL:** kontroll av `cas` (Astra): verre, én regresjon fra grenen i vanlig bruk: variabelgjettingen i
  `symbolic/evaluator.rs` legger `; t` til likningssett, så `Løs({y=f(t), y=t+2})` med `f(t) := t^2` gir `{}`
  (main: to punkter). Sendt til `cas` som eneste retting; flettes uten ny kontroll. Utelatt mot briefen: ingenting.
- **00:46 PL:** kontroll av `geo` (Astra): verre. Regresjoner fra grenen sendt til `geo` som eneste retting:
  P1 (vanlig bruk) Histogram velger lesning på nytt når en navngitt liste endrer lengde, så et gruppert histogram
  blir et annet, gyldig-utseende rådatahistogram (main: udefinert); P2 (kanttilfelle, liten) sirkel–sirkel-toleransen
  i `geom.rs` gir falsk berøring ved store koordinater. Rester fra geo til gjenstar ved fletting: G6 hyperbel mot
  asymptote med rot i brennpunkt (falske punkter, krever eksakte punktkoordinater), G7 topper under 0,5 px, `pan` i 3D.
- **01:08 PL:** `geo` (32d392d4) og `cas` (466ffc7e) flettet, `geo` først. Regresjonene fra kontrollene rettet uten ny
  kontroll (cas: likningssett i `Løs`; geo: histogramlesning står ved lengdeendring, sirkeltoleranse `64·ε·skala`).
  PL oppdaterte forventningen `Sentrum(Kule(...))` → `A = (1, -2, 3)` i `space_shapes`. Godtatt utenfor briefen:
  `cas/rows/source.rs` (3 linjer, geo). `gjenstar.md`: E65, E43, E35, E42, E22, E57, E83, E24, E37 fjernet; delpunkter
  fjernet i E38, E61, E62, E64, E21, E85; E34 erstattet av G6-resten (hyperbel mot asymptote, krever eksakte
  punktkoordinater); nye E91 (sampling under 0,5 px, `pan` i 3D) og E92 (`display_latex` viser ord som bokstaver).
  E92 til `cas2`, E34 rest og E91 til `vektor`. Kontroll etter fletting: nextest workspace 2575/2575, doc-tester,
  contract, clippy, ui build grønne.
- **01:21 PL:** full e2e (milepæl, `# godkjent-av-bruker`) på 957eb933: 674/682 ok, 0 feil, 8 hoppet over. G3 bestått
  (193 s), `main` pushet til origin (34eba951). Worktreene fra bølge 1 fjernet med `rydd-worktrees.sh --nå`; 73 GB ledig.
  Bølge 2 startet: `cas2`, `fil`, `ui` (Opus 5.5 medium, worktree). Eierskap i `plan.md`. PLs valg: E51 og B33 flyttet
  fra `ui` til `cas2` (koden ligger i `setika-api/src/cas/`); en radglider kan ikke være inngang i et eget verktøy
  (egne verktøy er av); `fil` får bruke hermes-skriptet for E73; `KLøs` med bare tall viser ℝ i stedet for ℂ lagt til `cas2`.
  Barnetråder: cas2 `…24ebb053…`, fil `…49262697…`, ui `…722c10e4…`.
- **01:21 PL:** tidsstemplene fra 00:10 til 01:21 17.12. var feil (ikke tatt fra klokka); rettet etter
  commit-tidene. Fra nå tas tidsstempler med `date` (tilsynet 01:10). Worktreene fra bølge 1 var fjernet før bølge 2 startet.
- **02:06 PL:** E80 (spørsmål fra `ui`): opphavet til aksenavn og målestokk lagres i fila, som et felt i
  `GraphicsView` (`setika-doc/src/model.rs`), ikke bare i minnet; grunn: ellers forsvinner oppførselen ved ny åpning
  (halv løsning), og bakoverkompatibilitet gjelder ikke. `ui` eier bare det feltet; `fil` har fått beskjed. Eleven som
  selv endrer aksenavn eller målestokk, overstyrer. Valget føres i `en-flate.md` av PL ved fletting (filen eies av `cas2`).
  CAS-punktene `ui` fant (E85 (3) med `setika-api/src/result.rs`, E40 (1), (2), (7), E38 (23)) flyttet til `cas2`.
- **02:16 PL:** `fil` levert (54ff6a06). Astra-review: F1 (rsync --delete gjennom symbolsk lenke på hermes),
  F2 (trim over 100 MiB kan slette ulagret arbeid i bortlagt fane), F3 (`latest` holder gammelt dokument etter Ny/Åpne)
  er blokkere (datatap/sikkerhet) og rettes; F4 (Ctrl+S uten endring i webappen gir ny `modified`, vanlig bruk) og F5
  (E60 F2 mangler test som feiler) rettes. Utelatt mot briefen: E26 (1), E36 (4), E60 F8 ligger i `ui`s filer og er
  gitt til `ui`; E26 (2) godtatt (trygg), E26 (3) foreldet (Q22), E26 (4), (5)-rest og E36 (5) føres i gjenstar.
  Godtatt utenfor eierlista: `ui/src/generated/licenses.json` (generert lisensliste).
- **02:40 PL:** stedfortrederen (tilsyn 02:40) om restene fra `fil`: E36 (5) (modal «Ble filen lagret?» i nettlesere
  uten File System Access) rettes som ikke-modalt varsel; filene er `ui`s (`CloseDialog.tsx`, `document/files.ts`), så gitt
  til `ui`. E26 (4): Windows-delen («endret på disk», sikkerhetskopier) prøves i Windows-VM-en under B5; OneDrive (krever
  ekte konto) går til P. E26 (5)-rest: `fil` retter det som er smalt; for resten føres én linje per delpunkt her når `fil`
  melder, til stedfortrederens avgjørelse. (d) hengende lenke som låsfil er allerede rettet av `fil` (2a632591).
- **02:44 PL:** `ui` (Q1, Q2): E36 (4) og E60 (nytt navn under `input()`) tas av `ui` etter at `fil` er flettet; da
  overtar `ui` `ui/src/web/engine.ts` og `ui/src/components/python/`. Uis forslag til Q2 (program-id i økten) godkjent.
  Godtatt utenfor eierlista for `ui`: `stats.rs`, `rpc.rs`, formattestene, `Host::recover` i `storage/host.rs` (E26 (1)).
  Formatet er 3.12 på ui-grenen (`axes_from`); `fil` orientert.
- **03:19 PL:** `fil` flettet (1618ad35 → a5d48251). Kontroll (Astra): ikke verre; ett kanttilfelle fra grenen
  (`made`/`replacedAt` med `performance.now()` kan bli like i nettlesere med grov tidsoppløsning, så kopien av det nye
  dokumentet merkes gammel og slettes ved omlasting). PL rettet det på main: en teller i stedet for klokka, test
  «… også når klokka ikke har gått» (feiler uten rettingen). E89 (a): `fil` fjernet størrelsesgrensen (`trim`), fordi hver
  skjult kopi kan være ulagret arbeid i en bortlagt fane; grensen er nettleserens kvote med varselet `web.keep.writeFailed`
  (`fil`s valg, godtatt av PL). E60 F2 fantes ikke på main (målt av `fil`); fjernet. Etter fletting: contract 10/10, nextest
  api/doc/app/expr 1558/1558, clippy, ui build, unit 122/122, e2e:web web+web-lagring 73/73, smoke:web 11/11.
  `gjenstar.md`: E73, E86, E87, E89 fjernet; E36 (1), (7), E60 F2/F7, E38 (4), (21), (22) fjernet; E26 skrevet om; ny P17 (OneDrive).
  **Til stedfortrederen, E26 (én linje per delpunkt, årsak plattformen?):**
  (2) uten fillåsing i filsystemet kan en kopi bare overtas når PID-en bevislig er borte på denne maskinen; å overta tidligere kan ta en kjørende økts kopi (datatap), så å la den ligge er det trygge valget plattformen tillater.
  (3) TOCTOU mellom sjekk og skriving: filsystemet har ingen atomisk «skriv hvis uendret»; vinduet er millisekunder, og Q22 (brukerens valg) sier at lagring skriver over.
  (5a) to maskiner mot samme mappe uten låsing: en annen maskins prosess kan ikke ses av noen PID-sjekk; trenger fillåsing som filsystemet ikke har.
  (5c) pause over 60 s mellom `create_new` og `try_lock`: filsystemet kan ikke opprette og låse i ett steg; en kopi uten låsfil tas uansett bare når PID-en er borte (2a632591), så ingen kopi går tapt.
- **03:19 PL:** stedfortrederen godtok E26 (2), (3), (5a) og (5c) etter Ferdig når 1 (årsaken er plattformen, og
  løsningen velger det trygge). Krav for (2) oppfylt: `docs/ARCHITECTURE.md` sier nå hvor en kopi som blir liggende, ligger
  (datamappen per plattform) og at den aldri slettes uten svar. E26 fjernes fra gjenstar når (1) (`ui`) og (4) (B5) er levert.
- **04:04 PL:** `cas2` levert (7f195de4). Astra-review: F1 falsk periodisk asymptote (`(x-3π)/sin(x)`), F2 `KLøs(1/sin(x)=1/sin(x))`
  gir `x ∈ ℂ`, F3 eksakt liten gradient tolkes som null i `Tangent` (gale svar), F4 like tangenter telles to ganger (viktig);
  alle rettes. Utelatt mot briefen, tilbake i rettingsrunden: E59 F6, E61 (7)/(8), E58 (4) (`cas2` får `commands_help/complete.rs`
  og `registry/algebra.rs`), ARCHITECTURE-setningen om tangent, `asymptotePeriodic` for blandede familier (E62 (2)).
  Godtatt: E40 (2) (ikke en feil; `en-flate.md` beskriver «Fra figuren»), E38 (23) (ikke reprodusert, låst med test).
  E21 (2) punkt på implisitt kurve: krever ny definisjon, filformat og draing i UI; flyttet til bølge 3 (PLs valg, samme spor
  som eier geo og UI for 3D/grafikk). Restene i `LIMITATIONS.md` (E63, E62, E64, E20a/b, E61 (5), (10), (11)) får én linje
  per delpunkt fra `cas2` til stedfortrederens avgjørelse.
- **05:11 PL:** `cas2` kontrollert (Astra: ikke verre enn main i vanlig bruk) og flettet (19964361). Ett kanttilfelle fra grenen
  godtatt av PL: `Løs(x+y=6,2x-y; x,y)` gir nå `decimalComma` med forslag i stedet for x = 2, y = 4, fordi komma mellom sifre
  i `Løs` er tvetydig (E46) og en feilmelding med forslag er tryggere enn en gjetning. Etter fletting (før commit): contract
  10/10 uten endring i `generated/`, nextest workspace 2629/2629, doc-tester, clippy, ui build. PL sjekket med `gap_runner`
  at E33 (L2-C-9 og L2-C-10, `abs`-intervallet), E55 (K5 og K6 ikke gjenskapt; K6 gir `parse.semicolonOnce`) og E58 (2) er
  rettet. `gjenstar.md`: B33, E33, E38, E45, E46, E51, E55, E59, E90, E92 fjernet; E20a, E20b, E21, E40, E58, E61, E62,
  E63, E64, E85 skrevet om til restene; nye E93 (tall fra figurrad kan ikke brukes videre, fantes på main) og E94
  (`Tangent` fra punkt inni sirkel som likning står som ekko). E20a, E61 (10), E63 (4) oppfyller ikke kravet (riktig
  svar, ≈ eller feilkode med råd) og går til bølge 3 sammen med E21, E93 og E94. Begrunnelsene for de andre restene
  (E20b, E62 (3), (4), (7), E63 (1), (2), (3), (5), (7), E64 (3), (5), (7)) er sendt stedfortrederen.
- **05:20 PL:** stedfortrederen godtok etter Ferdig når 1: E62 (3), (4), (7); E63 (1), (2), (3), (5), (7); E64 (3), (5), (7)
  (begrunnelsene i oppføringen 05:11 og i `kjoring/spor/cas2.md`). Vilkåret om råd i feilmeldingen (E62 (3), E63 (1), (3), (7)):
  `cas.stepSumExtrema` hadde råd fra før; `cas.cannotIntegrate` (bestemt integral med tallgrenser), `cas.improperUnknown` (stor
  endelig grense, for eksempel 1000) og `cas.noClosedForm` (tall som øvre grense) har fått råd i nb, nn og en. Rådene er prøvd
  med `gap_runner`; numerisk modus er ikke nevnt fordi den gir samme feil for uendelige grenser. E64 er fjernet fra gjenstar,
  E62 og E63 står med (1) og (4). E20b godtas bare med merknad når søket gir opp; det er ikke en liten retting (søket gir opp
  stille flere steder i `factor.rs`/`upoly.rs`), så E20b går til bølge 3 sammen med E20a.
- **05:21 PL:** etter stedfortrederens retting: rådet i `cas.improperUnknown` nevner ikke lenger 1000 (et endelig svar til 1000 kan få et
  divergent integral til å se konvergent ut). Skolemetoden (`Integral(f; x, a, t)` og `Grense(…; t, inf)`) er prøvd med `gap_runner`:
  den virker bare når antiderivert finnes (`1/(1 + x^2)` gir π/2), mens integralene som gir denne feilen (`1/(1 + x^4)`) gir
  `cas.cannotIntegrate` også med variabel grense. Rådet er derfor: sjekk om integralet konvergerer, for eksempel ved å sammenligne
  med et kjent integral. `cas.noClosedForm` beholder «tall som øvre grense» (endelig sum).
- **05:46 PL:** `ui` levert (6dd597c7). Astra-review i to deler (første del dekket bare lagring og gjenoppretting og sa selv at den
  ikke var fullstendig). Til retting: A1 «Bekreft at filen ble lagret» etter mislykket skriving (datatap), A2 avbrutt «Lagre som»
  åpner velgeren på nytt (PL sjekket i koden), A3 E26 (1) bare rettet via «Forkast», B1 `axes_from` følger ikke omdøping,
  B2 Python-konsollen tømmes ved omdøping under `input()`, B3 mellomnivået i verktøylinja uten Analyse-meny, B4 linjediagram med
  flere serier, B5 ensidig definisjonsmengde i lineær inntasting, B6/B7 `e2e:dev`-harnessen (lukking, faner). Utelatt mot briefen,
  tilbake i runden: S11 i 3D, innstillinger og åpne/lagre (U1) og E40 (9) (U2). Sporet kjørte bare et utvalg av de 52 berørte
  e2e-filene; rettingsrunden kjører alle. Ny E95: `sheet.test` i webmodus.
- **05:48 PL:** stedfortrederen sa ja til å pushe `main` midt i bølge 2, med G3 som sjekk og uten `--no-verify`. Begrunnelse: `main` har bare flettede og kontrollerte grener. Grunnen er at `rydd-worktrees.sh` bare frigjør worktrees der grenen ligger i `origin/main`. Etter push frigjøres `fil` og `cas2`, og bølge 3 starter med `ytelse` (E10) og `cas3`. `cas3` tar E20a, E20b, E61 (10), E63 (4), E93, E94, E58 (6) og E40 (9), og rører ingen filer `ui` retter (PLs valg). `vektor` venter til `ui` er flettet, fordi E91 er i `ui/src/space/`, som `ui` eier.
- **05:59 PL:** to smale unntak fra eierlistene (PLs valg). `ui` (B4) gjør `axes_from` om til `Vec<String>` og tar med de tre linjene dette endrer i `generated/dto.ts`, som `cas3` eier. Fila lages på nytt med `UPDATE_TS` ved fletting, og formatet er fortsatt 3.12. `cas3` (E20a/E20b) gjør til sammen ca. 9 linjer i to filer `ytelse` eier: `caveat` i `Remembered` i `cas/engine.rs`, og valg av merknad i `cas/rows/run.rs`. Endringene ligger i én egen commit, og `ytelse` er orientert. Den som fletter sist, løser konflikten.
- **06:09 PL:** `crates/setika-sheet/` er flyttet fra `ui` til `ytelse`. Grenen til `ui` har ikke rørt cratet. `ytelse` legger inn `set_parse_context_for`, som tolker bare cellene et nytt objektnavn kan påvirke (14–40 % av en ny CAS-rad i den store fila). Kravet er en test som sammenligner med full `rebuild`. `name_rows`/`is_stale_point` i `cas/names.rs` (12–17 %, eies av `cas3`) føres som rest med tall. `ytelse` får fila hvis `cas3` flettes først.
- **06:44 PL:** `ui`: rettingsrunden er ferdig (0769204f). Det andre modellfamilien sjekket om grenen er verre enn `main`, og svaret var ja, med én regresjon fra grenen i vanlig bruk. Et oppgavebytte ble tolket som omdøping av akseopphavet, fordi objekt-id-er overlapper mellom oppgaver. Da kunne et histogram miste aksene, og endringen havnet i angrehistorikken til den andre oppgaven. PL rettet bare denne regresjonen på grenen (32ae8a4f): opphavet følges bare når aktiv oppgave er den samme før og etter kommandoen. Testen `axes_origin::switching_task_does_not_move_the_axes_of_the_other_task` feilet uten rettingen. Grenen er flettet uten ny kontroll (1a96da56). B5 hadde feil premiss: CAS-raden er alltid MathLive, og «Lineær matematikk» gjelder bare hvordan lagrede rader vises. PL sjekket dette i `nb.json`. Etter flettingen: contract 10/10, nextest workspace 2641/2641, doc-tester, clippy, ui build og unit 135/135. De 51 berørte e2e-filene (`affected` pluss app og layout-ux) ga 646 ok og 0 feil. smoke 11/11, e2e:web web og web-lagring 74/74, smoke:web 11/11, e2e:app 44/44. Endringer i `gjenstar.md`: S11, E36, E47, E48, E60, E74, E80, E84 og E85 er fjernet. E26 står bare med (4) (B5), og E40 bare med (9) (`cas3`/`ytelse`). E67 står med to kanttilfeller i testoppsettet, og begrunnelsen er sendt til stedfortrederen. Nye punkter: E96 (verktøylinja kan veksle form ved 960 px, ikke undersøkt; bølge 3) og P18. E80-valget er skrevet inn i `en-flate.md`.
- **06:53 PL:** `cas3` levert (e2194847). Astra-review i to deler, begge BLOCKERS. Til rettingsrunden: R1 hjelpesymbolene i `series.rs` kolliderer med elevens grense (galt svar), R2 avrundede figurmål blir eksakte i `figure_answer.rs` (galt svar), R3 parameterlinje mister vilkåret om retningsvektor ulik null (regresjon fra grenen, galt svar), R4 `Faktoriser` over `MAX_EXPONENT` får ikke merknaden (kanttilfelle, liten retting). Utelatt mot briefen, tilbake i runden: U1 Skjæring på geo-veien uten merknad, U2 `Tangent` fra punkt inni `Sirkel(…)` (nærliggende til E94), U3 søkemerknad på bevist komplett eksakt løsning. Til gjenstar: E97 (Kalkulator) og E98 (visningen av parameterlinjen). E58 (6): grensen senkes ikke; lukking på målingen ligger hos stedfortrederen. `ytelse` er orientert om at `cas/rows/curve_points.rs` nå eies av `vektor`.
- **06:53 PL:** stedfortrederen godtok E58 (6) på målingen fra `cas3` (release: 0 av 368 vanlige rader brukte opp budsjettet, debug: 3), og grensen senkes ikke. Tiden i wasm er ført som P19. E67 (a) og (b) er også godtatt, fordi de gjelder bare testoppsettet og årsaken er plattformen. E58 og E67 er fjernet fra `gjenstar.md`.
- **07:05 PL:** `vektor` får `setika-geo/src/construction/drag.rs` og `construction/state.rs` fra `ytelse`, som ikke hadde rørt dem. Det gjelder E21 (2), punkt på implisitt kurve. `vektor` får også en smal endring i `own_call` i `cas/rows/run.rs` for et E88-kanttilfelle. `cas/rows/source.rs` (E88 (5) og `A + t*[1, 1, 1]` i rommet) venter til `ytelse` er flettet, fordi sporet endrer fila nå (PLs valg). Ny E99: rotsøket er tregt nær en asymptote. Funnet er fra `vektor`, og E99 er ikke tildelt fordi `cas3` er i rettingsrunden. `vektor` har committet E34-resten (d6f17e49).
- **07:21 PL:** `cas3` er flettet (2d2c486f) etter rettingsrunden: R1 e201ffb8, R2 287a0a1b, R3 7ce1a916, R4 de8eb5d8, U1 1f43dc34, U2 817e42ce og U3 acb9b49a. Kontrollen fra den andre modellfamilien sa nei, grenen er ikke verre enn `main` i vanlig bruk. Den kunne bare lese kode, fordi sandkassen stoppet byggingen. PL kjørte derfor stikkprøver med `gap_runner` på `main` etter flettingen:
  - `Sum(n*2^n; n,1,ρ)` gir riktig sum.
  - `d - 1` fra figurmålet beholder ≈.
  - En linje med ukjent retning får vilkåret `når a ≠ 0`, og `[1, a]` får ikke noe vilkår.
  - `x^2-1`, `x^4-16` og `x^6-1` faktoriseres uten merknad, mens `x^300-1` får merknaden.
  - `Tangent` fra punkter inni, utenfor og på sirkelen gir riktige svar.
  - `log(2,…)`-likningene gir riktige løsninger uten merknad.
  - `Løs(sin(x)=x/2)` får søkemerknaden, og `Løs(x^2=4)` får den ikke.

  Contract gir ingen diff i `generated/`. Koden på `main` er lik grenen, som har kjørt de 19 berørte e2e-filene (223 ok) og smoke (11) etter at `main` ble flettet inn. Det som ikke flettes inn, men føres i `gjenstar.md`: E97 og E98 fra reviewen, og E100, E101 og E102, som alle fantes på `main`. `Avstand((0,0),l) + 1` med `l` under vilkår gir `cas.notRelation`. Det er en feilkode og ikke et galt svar, og det føres som rest i E61. `affected.mjs` mangler regler for `setika-cas/tests/*` og `solve_note.rs`. E58 (6) er lukket på målingen.
- **07:28 PL:** første push etter `cas3` ble stoppet av G3. App-testen `gjennomgang.test.mjs` ventet på teksten for `solve.approximate` under `Løs(cos(x)=x; x)`, men raden viser nå søkemerknaden `cas.searchedSolutions` fra E20a. Det er riktig, fordi `solve.approximate` bare brukes når listen er bevist komplett. PL rettet forventningen i testen. Grenen kjørte ikke `e2e:app`, og `affected` peker ikke på `e2e-app/` ved endringer i CAS. G3 besto på 167 s (e2e:app 43 s), og `main` er pushet (01ed398d..5c134df8). Worktreen til `cas3` er frigjort.
- **07:29 PL:** `cas4` er startet i plassen `cas3` frigjorde. Sporet tar E62 (1), som er et punkt fra start, og de nye funnene E101, E100, E61 (12), E102, E99 og E97 (PLs valg: de er små, eller eleven treffer dem i vanlig bruk). `ui/src/components/cas/CalculatorPanel.tsx` er flyttet fra `vektor` til `cas4`, fordi `vektor` ikke har rørt fila. Briefen ber sporet søke i `e2e-app/` etter tekstene det endrer, fordi `affected` ikke viser app-testene. E62 (1) med `MODE` i regnearket venter på `setika-sheet`, som `ytelse` har til grenen er flettet.
- **07:35 PL:** eierskap og valg (PLs valg):
  - `setika-geo/src/conic/define.rs` (`tangent_count`) og `setika-geo/src/lists.rs` er flyttet fra `vektor` til `cas4` for E101 og E62 (1). `vektor` hadde ikke rørt filene.
  - E62 (1): frekvensformen `Kommando(verdier, frekvenser)` gjelder alle oppsummeringene i `lists.rs` som tar én liste med tall, ikke bare `Typetall`, fordi en frekvenstabell for bare én kommando er en halv løsning. «Ingen typetall» gjelder når alle verdiene forekommer like ofte.
  - E99: det gale svaret (to falske punkter langs asymptoten) og tiden er rettet av `vektor` i `intersect.rs` (88512c20). Et sikkert og fullstendig eksakt svar hopper nå over søket. `cas4` beholder en retting i `scan_points` bare med et eget tilfelle og en måling.
  - E91, delen om `sample.rs`, er godtatt på målingen til `vektor`. Punktet var ikke med ved start, så PL avgjør det. En gaussisk topp smalere enn omtrent 0,2 px kan ingen punktvis prøving se, og veiene som ble prøvd, dobler kostnaden eller hjelper lite. Begrensningen føres i docs for grafikken. Panoreringen i 3D er rettet av `vektor`.
  - B5 er startet: Windows-appen er bygget fra 5c134df8 (run 49992516700), og matrisen 1280×800 med 100 % og 125 % og 1920×1080 med 150 % kjører.
  - Rettelse: statusen til stedfortrederen sa 07:5x, men klokka var 07:2x.
- **07:56 PL:** B5 er kjørt på 5c134df8 (run 49992516700). App-testene ga 43 av 44 ved 1280×800 med 100 % og 125 % og ved 1920×1080 med 150 %. Den siste testen gjelder bare Mac. Filvelgerne (Lagre som, Åpne og bekreft erstatning), lagring uten endring, fil endret utenfra, krasj, gjenoppretting og åpning er prøvd for hånd i VM-en (`docs/windows-test.md`). E26 er fjernet, fordi (4) bare hadde Windows igjen og OneDrive står i P17. Nye punkter: P20 (fysisk Windows-maskin) og E103 (CAS-feltet har ikke fokus ved oppstart, ikke tildelt). B5 kjøres igjen i sluttserien.
- **08:02 PL:** `cas4` er levert (d6cf5366). Astra-review i to deler, begge BLOCKERS. Del 1 dekket bare E102. Til rettingsrunden:
  - C1–C3, E102: gale svar fra grenen, bekreftet av PL med `gap_runner` mot main. C1: `k·π` tar med x = 0 i `sin(x)/x`. C2: parameternavnet kolliderer med en ukjent som er eliminert. C3: `{}` der x = 2kπ er riktig.
  - C4: dobbel innsetting i `Bytt` med `Når`.
  - C5: krasj i `Når() + 1`.
  - C6: tangenter ved store koordinater kan treffe samme eksakte likning.
  - C7: frekvens som avrundes før heltallskravet sjekkes.

  `Typetall({1, 1, 2, 2}) = {}` står som PLs valg. Reviewen kunne ikke bekrefte konvensjonen, men heller ikke avkrefte den.
- **08:03 PL:** `vektor` (E21 (2)) har lagt registerraden `PointOnImplicit` i `commands.rs` (c9254e4d) og én linje i `protocol.rs`. Begge filene eies av `cas4`, og jeg godtok det som smale unntak. I tillegg gikk filformatet til 3.13 (a5fc22f4), fordi det kom en ny definisjon, og `roundtrip` dekker varianten. Ingen andre spor endrer formatet nå. Kommer en konflikt i `commands.rs`, løser den som fletter sist.
- **08:09 PL:** stedfortrederen godtar konvensjonen `Typetall({1, 1, 2, 2}) = {}`, men bare med en merknad på raden: «alle verdiene forekommer like ofte, så det er ikke noe typetall». Lagt til i rettingsrunden for `cas4` som C8.

## 2026-12-17 08:21 PL: cas4 flettet (cd0c6323)
- Kontrollen fra den andre modellfamilien svarte ja: C7 var en regresjon (frekvenser som `1.00000000000000001` ble godtatt, `0.29*100` ble avvist). PL rettet bare den på grenen (909cd5a7, `whole_count` i `setika-geo/src/lists.rs` avgjør frekvenser skrevet med tall eksakt), med testtilfeller i `lists_vectors.rs` som feilet uten rettingen. Flettet uten ny kontroll, etter regelen.
- Sjekket: nextest setika-geo + setika-api 1844 ok, clippy rent, contract uten diff, gap_runner-stikkprøver på grenen (E102 generell form, C1–C3, Typetall med `cas.noMode`, Snitt med frekvenser, `Avstand((0,0),l)+1` gir «2 når a ≠ 0»).
- gjenstar: E97, E100, E101, E102 fjernet; E61 (12) rettet; E62 står bare med regnearkets `MODE` (tas når `setika-sheet` er ledig etter ytelse); E99 lukkes når `vektor` flettes.
- vektor spurte om å endre `source.rs` (flate `P(s, t)`); nei, ytelse eier filen. Tas sammen med V1/V3 etter ytelse.

## 2026-12-17 08:32 PL: venter på at ytelse flettes
- Når `ytelse` er flettet, får `vektor` `cas/rows/source.rs` (V1, V3, flaten `P(s, t)`), linja i `sync.rs` og round_parameter, og `rest` får `cas/rows/parse.rs` og `compute.rs` for to koblinger til E98 (`parameter_line_answer` i `figure_answer.rs`). Begge fletter inn main først. PLs valg: ytelse har ucommittede endringer i `compute.rs`, så filen deles ikke nå.

## 2026-12-17 08:58 PL: triage av review for `rest` (6b68b54f)
Astra: BLOCKERS. Alle tre funnene rettes i rettingsrunden (PLs valg):
- R1 (kanttilfelle, men galt svar som ser riktig ut): regnearkets `Typetall` grupperer med en annen tallikhet enn CAS (`statistics.rs` mot `lists.rs` `same`), så regnearket kan gi et entydig tall der CAS sier at det ikke finnes noe typetall.
- R2 (kanttilfelle, liten retting): `claimFocus` med `always=true` kan ta fokus tilbake fra et felt eller grafikken eleven har valgt mens MathLive lastes.
- R3 (vanlig bruk): `affected` ber ikke om `e2e:app` ved endringer i CAS-svarveiene i `setika-geo` (`lists.rs`, `symbolic/`).

## 2026-12-17 08:58 PL: unntak for rest (R1)
- `rest` får `setika-num/src/stats.rs`, `setika-num/src/lib.rs` og i `setika-geo/src/lists.rs` bare `same` og kroppen i `mode`, for én felles grupperingsregel for typetall i CAS og regnearket (`same_value`, `mode_groups`). PLs valg; `vektor` har ingen endringer der.

## 2026-12-17 09:11 PL: rest flettet (595db9a0)
- Rettingsrunden (R1 6757f69d, R2 03c80b4e, R3 01158c53) og kontrollen fra den andre modellfamilien: CLEAN, ingen regresjon. Flettet; nextest setika-num, -sheet, -geo på main 651 ok.
- gjenstar: E62 fjernet (regnearkets `MODE` er koblet med samme regel som CAS; de andre delene var rettet eller godtatt), E103 fjernet (fokus ved oppstart, Ny og Åpne; testet i WKWebView, Chromium og webappen). E103 kjøres i Windows-VM-en i sluttserien. E98 står til koblingen etter `ytelse`.

## 2026-12-17 09:19 PL: triage av review for `ytelse` (24485f5c)
Astra kjørt i to runder, fordi første runde ikke rakk alle scenariene. Andre runde ble heller ikke ferdig, så rettingsrunden ber om tester i stedet. Alt under rettes (PLs valg):
- Y1 (kanttilfelle, men galt svar som ser riktig ut): `ax := 5` og `axy`, slett første rad, angre: `Reuse::clean` sjekker delstrenger bare mot `new_names`, så `axy` kan beholde tolkningen `a*x*y` (compute.rs ca. 635–640).
- Y2 (kanttilfelle, liten retting): `reads_before_paren` (above.rs ca. 185) er kubisk i lange ord.
- Y3 (verifisering): tester som viser at hukommelsen nullstilles ved Ny, Åpne, eksakt/tilnærmet, desimaler, vinkelenhet og språk, der de mangler.
- Y4 (valget om flytting til rommet, F3): godtas hvis flytting til rommet tas med i den tilfeldige differensialtesten mot full utregning.

## 2026-12-17 09:20 Stedfortrederen om Y4 (ytelse)
- Valget om flytting til rommet uten full utregning i release godtas bare hvis (1) en tilfeldig test sammenligner trinnvis utregning med full rebuild etter hvert steg, også med flytting, og (2) sjekken står i debug og e2e. Holder ikke (1), beholdes sjekken i release der den koster lite. Sendt til ytelse.

## 2026-12-17 09:36 PL: rest2 delvis levert
- E106 (fd0b7660): `Ekstremalpunkt`/`Nullpunkt` med nummer og intervall gir `cas.intervalRemoved`, ugyldig nummer `cas.pointNumber`. Formen med variabel og intervall står fortsatt som ekko til armen `GeoError::Symbolic` i `figure_refusal` (ytelses fil) er lagt inn etter flettingen.
- E40 (9) (5e808ace): sjekket i appen; `LIMITATIONS.md` beskriver nå at en generell løsning står med `noValues` uten graf.
- Nye avgjørelser (PLs valg): `Ekstremalpunkt(f, a)` med udefinert `a` gir `{}` (galt svar som ser riktig ut) og rettes nå av rest2. En rad med generell ODE-løsning får ikke et øye som ikke tegner noe, og merknaden skal be om startverdi; glidere for `C_1`, `C_2` bygges ikke nå.

## 2026-12-17 09:45 PL: rest2 punkt 1 (7dafe1ea)
- `cas.foreignVariable` for en variabel funksjonen ikke har. Avviket (en bokstav som står i uttrykket, er fortsatt lov, N2) godtas: `Ekstremalpunkt(x^3 - a x; a)` = `{}` er riktig, siden uttrykket er lineært i `a`. Nytt funn E107 (`Maks(f)` står uregnet) gitt til rest2.

## 2026-12-17 09:47 PL: E107 til rest2
- Årsaken ligger i `setika-geo` (`symbolic/evaluator.rs`, `symbolic/piecewise.rs`, `lists.rs`). PLs valg: rest2 får `piecewise.rs`, `lists.rs` og Maks/Min-delene av `evaluator.rs` nå (vektors to endringer i evaluator.rs ligger andre steder og står). Krav: Maks/Min på funksjoner med åpne ender gir eksakt verdi eller en feilkode, aldri uregnet `max(…)`. Avvik godtatt: `Maks(f, -1, 3)` gir feilkode som peker på definisjonsmengden.

## 2026-12-17 09:53 PL: ytelse flettet (79658f7b)
- Kontrollen etter rettingsrunden (Y1–Y4) svarte ja: indekserte navn (`ax_{1}` mot `ax_1`) i `Reuse::clean` ved angre. PL prøvde gjenskapingen med en test (824e0006): den består også uten retting, fordi raden `ax_{1} + 1` uten definisjonen er en parsefeil (`parse.product`) og feilrader alltid regnes ut på nytt. Påstanden holder ikke; testen står som vern, rettingen er ikke lagt inn (mer kode må kunne forsvares med en test som feiler uten den). Flettet uten ny kontroll.
- Main: contract uten diff, nextest setika-api, -geo, -sheet 1937 ok.
- Y4 med stedfortrederens to vilkår holder (Dice med flytting, frø 40–1040; `same_as_full` i debug, som e2e, smoke og e2e:app bygger).
- E10 skrevet om til resten; godkjenning bedt om hos stedfortrederen. `docs/ytelse.md:934` (`cas.usage` på `Ekstremalpunkt(f, 1, -20, 20)`) rettes når rest2 er flettet.

## 2026-12-17 10:00 PL: stedfortrederen om E10, måling av draing
- Stedfortrederen godtok den første raden etter en endring midt i (100–116 ms) og `is_stale_point`, men ikke øyeblikksbilder under draing før de er målt.
- PL målte (`bench_dokument`, release, last ca. 19): draing av punkt, motorsteg 8,5 ms median; `ui_snapshot` med merker 78 ms median, 113 p95; hel runde 88 / 129 ms. Glidertrekk: motorsteg 11 / 17 ms, hel runde 98 / 149 ms. Over målet (16–33 ms), så sporet `draing` er startet.

## 2026-12-17 10:18 PL: eierskap for draing
- Profilen til draing: `ui_snapshot` under draing er 76 % `Session::rows_of` (radgjennomgangen 37 %, `name_rows` 28 %, kloning rundt `Memo::get` ca. 10 %) og 18 % `object::dto_with`; JSON og sammenligning ca. 5 % (årsaken i docs stemte ikke). draing får gjenbruksgrenen i `pass` og oppsettet før løkka i `compute.rs` (resten er rest2s), `name_rows` og `is_stale_point` i `names.rs`, `object.rs` og `cas/engine.rs`. vektor får tilbake `curve_points.rs` og `round_parameter` i `object_rows.rs`. PLs valg.

## 2026-12-17 10:18 PL: E104 til vektor
- rest2 fant årsaken i `cas/rows/sync.rs` (vektors fil): objektet redigeres på plass med `edit_input`. PLs valg: E104 går til vektor, så rest2 kan gå til review nå.

## 2026-12-17 10:25 PL: triage av review for `rest2` (5d98945e)
Astra: BLOCKERS, tre funn i E107 (`piecewise.rs`), alle gjenskapt av PL med gap_runner på grenen og alle galt svar som ser riktig ut, så alle rettes (PLs valg):
- F1: `Min((x-1)^3/(x-1))` gir 1; riktig er at minimum ikke nås (hull ved x = 1 med grense 0).
- F2: `Min(sqrt(x^2-1))` gir `fn.minUnbounded`; riktig er 0 (naturlige endepunkter ±1). `Maks(-sqrt(1-x^2))` gir `fn.extremeUnknown`; riktig er 0.
- F3: `f(x) := 10^16 + x, x > 0`, `Min(f)` gir 10000000000000001; riktig er at minimum ikke nås (flyttallssammenfall).
PLs egne stikkprøver ellers riktige: `Min(x^2)`, `Maks(sin(x))`, `Maks(x^3-3x)`, `Maks(e^(-x^2))`, `Maks(x e^(-x))` = 1/e, `1/x` med `x > 0`, lukket og åpent intervall, `x/(x^2+1)`, `Maks(2, 3)`, lister, `cas.foreignVariable`, `Ekstremalpunkt(f, 2)`, `cas.intervalRemoved`.

## 2026-12-17 10:44 PL: kontroll av rest2 og fletting (02a67d95)
- Kontrollen (andre modellfamilie) av 47ba63ab svarte ja, regresjon fra grenen, vanlig bruk: `f(x) := tan(x), 0 <= x <= 1`, `Min(f)` ga `fn.extremeUnknown`, mens main gir 0, fordi `cas::domain_breaks` lette etter nullpunktene til `cos(x)` på hele tallinja. PL gjenskapte det med gap_runner og rettet bare den regresjonen (46ce28db). Med begge ender på definisjonsmengden brukes nå de eksakte medlemmene av familien i intervallet (`analysis::exact_zeros`). Først prøvde PL å sende intervallet til `roots_found`, men det ga numeriske røtter og nye feil for `sqrt(x^2 - 1)` og `1/(x - 1)`, så den veien ble forkastet. Testen i `extreme_points.rs` feiler uten rettingen. Grenen er flettet uten ny kontroll.
- Etter rettingen: `tan(x)` gir `Min` 0 og `Maks` tan(1) på [0, 1] og `fn.minUnbounded` på [1, 2]. `1/sin(x)` på [1, 2] gir 1, `sqrt(x^2-1)` på [-3, 3] gir 0 og 2√2, `1/(x-1)` på [0, 3] gir `fn.minUnbounded`, og F1 gir `fn.notAttained`. nextest for cas, geo og api: 2232 ok, og clippy er ren.
- Fjernet fra gjenstar: E40, E98, E105, E106 og E107. Ført inn som mindre funn: E108 (ingen rett-knapp for `cas.sliderOfPoint`) og E109 (`affected` mangler en regel for `dto.rs`). `docs/ytelse.md:934` står med sin merknad, fordi den er en historisk måling.

## 2026-12-17 10:44 PL: triage av review for `vektor` (ecd26b99)
Astra ga BLOCKERS med fire funn. PL kjørte F1, F2 og F4 med gap_runner på grenen og på main. F3 følger av koden, og sporet skrev det selv i rapporten. Alle fire rettes (PLs valg):
- F1 (kanttilfelle, under 20 linjer, galt svar): `PunktPå(k, 0, 0)` på `x^3 + 10^25 y^3 = 1` gir et punkt som ikke ligger på kurven. Restfeilen må kontrolleres.
- F2 (galt svar som ser riktig ut): `PunktPå(k, 1)` på `x^4 + (y - 1/3)^2 = 1` sier at det ikke finnes noe punkt, men `(1, 1/3)` finnes. Main ga `geo.arguments`.
- F3 (vanlig bruk): ved omdøping etter E104 blir henvisninger i CAS-rader under ikke oppdatert.
- F4 (vanlig bruk, regresjon): `Punkt(k)` på en forskjøvet implisitt kurve blir `PunktPå(k, 0)` og feiler. Main ga et punkt.
- V3 endrer et tidligere agentvalg (godtatt av PL): `B := Punkt((k, 1))` med én vist glider kan dras, og med to viste står det i ro. Det gir bedre UX, fordi punktet følger glideren eleven ser.

## 2026-12-17 10:49 PL: draing, mellomstatus
- Sporet målte ved høy last (9–23): `ui_snapshot` gikk fra 71–100 ms til ca. 31 ms median, og en hel runde er ca. 40 ms. Årsakene [kode]: alle objekt-DTO-er ble bygget hvert bilde, navngivingen gikk lineært gjennom radene over, oppsettet ble gjort hvert bilde, og rader ble kopiert. JSON-sammenligningen sto for ca. 5 %.
- rest2 er flettet, så hele `compute.rs` går til draing (PLs valg).
- PLs valg: indeksen fra navn til radene som leser det, kan startes uten nytt svar fra PL hvis en hel runde fortsatt er over 33 ms ved lav last. Vilkårene er Dice mot full `rebuild` og `same_as_full` i debug, indirekte lesing (funksjon, glider, deloppgavemerke) i den tilfeldige testen, og at de billige grepene committes først.

## 2026-12-17 11:02 PL: kontroll av vektor og fletting (f6b636f4)
- Kontrollen (andre modellfamilie) av 39168c64 svarte nei: grenen er ikke verre enn main i vanlig bruk. Den hadde to kanttilfeller:
  - F1b: `k: x^3 + 10^30 y^3 = 1`, `PunktPå(k, 0, 0)` ga (0, 10⁻¹⁸), men riktig er y = 10⁻¹⁰. På main var det en feilkode. PL gjenskapte det. Det er et galt svar, og rettingen er liten (under 20 linjer), så den er gjort (d6203ced). `settle` halverer fram til nullpunktet før et punkt med fortegnsskift godtas. Testen `implicit_points::a_point_near_a_sign_change_is_moved_onto_the_curve` feiler uten rettingen. nextest for geo, api og space ga 1929 ok, og clippy er ren.
  - F2b: et berøringspunkt nær 0 gir «Fant ikke». Det er en feilkode, ikke et galt svar, og main ga også en feilkode. Ført som E110.
- PLs stikkprøver på grenen ga riktig svar: F1, F2 og F4, sirkel, ellipse, hyperbel, linje, folium, `Tangentvektor(r, C)` (var `cas.pointOperation` på main) og glider.
- Fjernet fra gjenstar: E21, E34, E61, E88, E91, E95, E96, E99 og E104. Ført inn som mindre funn: E110 (søket etter punkter på implisitte kurver), E111 (radteksten følger ikke draing av `PunktPå`, fantes på main), E112 (kjeglesnitt i flyttall, fantes på main) og E113 (`Vinkel` i radianmodus).
- Feilkodeteksten for `geo.implicitNoPointAtX` ble endret av vektor. Fila var rest sin, men rest er flettet, og PL godtar endringen.

## 2026-12-17 11:07 PL: sporet smaa
- Etter råd fra stedfortrederen startet PL sporet `smaa` for de mindre funnene som treffer vanlig bruk: E111, E113 og E108 (det siste bare hvis det er lite). Sporet fletter før sluttserien hvis det er ferdig når draing er det. Trenger det mer enn omtrent én time etter at draing er ferdig, går sluttserien uten det, og resten står i gjenstar. E109, E110 og E112 er kanttilfeller eller gjelder verktøy, og står i gjenstar (PLs valg).

## 2026-12-17 11:09 PL: smaa får én linje i draings fil
- E111: `move_point` i `session.rs` kaller `drag_point_within(…, units_per_px / 2.0)`, så geo kan avrunde `PunktPå`-parameteren innenfor en halv piksel, samme regel som `round_parameter`. draings gren rører ikke `move_point`. PLs valg: endringen godtas som egen commit, og smaa kjører nextest for setika-api med de differensielle testene etter at main er flettet inn.

## 2026-12-17 11:14 PL: smaa får vinkelblokka i compute.rs
- E113 er gjenskapt av smaa [kode]. Årsaken er at `compute.rs` bare setter inn navngitte vektorer (`angles::with_written_vectors`) i gradmodus. PLs valg: smaa får endre den ene blokka (rundt linje 283), som egen commit. draings endringer i fila ligger ikke der. Vilkårene er en test for at hurtigveien regner på nytt når `u` endres, og de differensielle testene. At `Vinkel(u, v)` nå gir eksakt π/2 i radianmodus, godtas, siden det samsvarer med gradmodus.

## 2026-12-17 11:26 PL: smaa levert (da4ad934)
- E111, E113 og E108 er rettet på grenen. Hvert punkt har en test som feilet før rettingen (sporets rapport, [kode]). Avviket `figure_notes.rs` (E108) var ikke i eierlista, men ingen annen gren rører fila. PL godtar det. Review er startet.
- Sporet fant to forhold som fantes på main: `PunktPå(c, 30)` i gradmodus tolkes som 30 radianer, og `R = (5, 5)` skrives om til `R := (6, 6)` ved draing. Begge føres i gjenstar.

## 2026-12-17 11:27 PL: triage av review for `smaa` (da4ad934)
Astra ga BLOCKERS med to funn fra kodegjennomgang. Begge rettes (PLs valg):
- S1 (vanlig bruk, del av E111): `PunktPå(k, 2)` på en implisitt kurve får ikke ny radtekst ved draing. Det nye ankeret skal skrives som `PunktPå(k, x, y)`.
- S2 (kanttilfelle, liten retting): avrundingen skjer to ganger i `move_point` og `drag_point_within`, så punktet kan havne opptil cirka 0,9 piksel fra slippstedet. Punktet skal projiseres fra de uavrundede koordinatene.

## 2026-12-17 11:39 PL: kontroll av smaa og fletting (eda97975)
- Rettingsrunden (S1, S2) er ferdig (c848a5e7). Kontrollen (andre modellfamilie) svarte ja. Den fant to regresjoner fra grenen ved draing på grafer, begge påvist i koden:
  - F1 (vanlig bruk): en avrundet parameter utenfor definisjonsmengden ble godtatt fordi grafen klemmer den til enden, så raden sa `PunktPå(f, 2)` for et punkt ved 1,6.
  - F2 (kanttilfelle): ved en pol ble den gamle parameteren rundet av, selv om punktet ikke flyttet seg.
- PL rettet bare de to (3f5c47d2):
  - En kandidat der små endringer til begge sider gir samme sted (klemt), godtas ikke.
  - Det rundes bare av når draingen endret definisjonen.
- To tester i `graph_points.rs` feiler uten rettingen. Grenen er flettet uten ny kontroll.
- På main: contract uten diff, nextest workspace 2723 ok.
- Fjernet fra gjenstar: E108, E111 og E113. Nye: E114 (`PunktPå(c, 30)` i gradmodus) og E115 (`R = (5, 5)` blir `R := …` ved draing), begge fantes på main.
- draing må kjøre nextest for setika-api på nytt etter at main er flettet inn. `move_point` og vinkelblokka i `compute.rs` er endret av smaa.

## 2026-12-17 11:43 PL: E114 vurdert
- Stedfortrederen ba om at E114 tas før sluttserien hvis den er liten. PL har gjenskapt feilen med gap_runner i gradmodus. Rettingen er ikke liten:
  - Tolkningen i `command.rs`/`inline.rs` må kjenne bærerens parameter (sirkel og kjeglesnitt mot linje og graf) og `State::degrees`. Kommandoene har ingen vinkelargumenter i grader fra før.
  - To skrivere må skrive og avrunde i grader: draing (`point_rows.rs`) og verktøyet (`object_rows.rs`).
  - Det må avgjøres hva et modusbytte gjør med raden.
- E114 står derfor som prioritert punkt i gjenstar med denne beskrivelsen (PLs vurdering etter stedfortrederens regel).

## 2026-12-17 11:43 PL: E114, retning fra stedfortrederen
- Stedfortrederen er enig: E114 tas ikke før sluttserien. Stedfortrederens forslag for modusbytte, som ikke er eierens valg: et tall uten enhet følger gjeldende vinkelmodus, og draing og verktøyet skriver `PunktPå(c, 30°)` i gradmodus. Forslaget er ført i E114.

## 2026-12-17 11:52 PL: draing levert (e06fd4d2), E10 vurdert
- Sporet målte en hel runde i motoren med main og grenen annenhver gang, ved last 3,5–6,8:

  | Draing | main (median) | grenen (median / p95) |
  |---|---|---|
  | P_0 | 79–85 ms | 28,5–29,6 / 30,4 ms |
  | P_500 | 98–102 ms | 29,4–30,0 / 30,8 ms |
  | P_999 | 122–129 ms | 30,1–30,9 / 31,6 ms |
  | glider | 75–78 ms | 29,3–30,1 / 33,1 ms |
  | PunktPå-punkt | | 28,1 ms |

- Med det er stedfortrederens mål for E10 (16–33 ms) nådd. PLs valg: E10 fjernes når grenen er flettet.
- Synlig steg i den store fila i `e2e:ytelse` (Chromium) er 231 / 358 ms. Tegnelista sendes hel (672 kB), og UI bruker ca. 135 ms skripttid per steg. I vanlige filer er draing 18,5 ms og glider 16,7 ms. Tegnelista føres som et nytt punkt.
- `a11y_speech` tar 22–28 s etter åpning i den store fila og føres som et nytt punkt.
- Sporet rettet også en feil som fantes på main: etter panorering kunne en rad som søker i utsnittet (`x(A)`), vise et gammelt svar.
- Review er startet.

## 2026-12-17 11:53 PL: triage av review for `draing` (e06fd4d2)
Astra ga BLOCKERS med to funn fra kodegjennomgang. Begge gjelder bufferen i `session/object_dtos.rs` og kan gi en annen figur i release enn full utregning. Begge rettes (PLs valg):
- D1 (vanlig bruk): et objekt som leser en regnearkcelle indirekte (`g(x) = 1/f(x)` med `f(x) = A1*x`), bygges ikke på nytt når cellen endres.
- D2 (kanttilfelle, liten retting): ventemerket for en utsatt utregning blir stående når svaret blir det samme.

## 2026-12-17 11:54 PL: stedfortrederen om E10
- Stedfortrederen: målet gjaldt det eleven ser per bilde, og motortallet er en proxy. Det betyr tre ting:
  1. E10 står etter flettingen, med tegnelista som rest.
  2. Etter D1/D2 og flettingen tar draing tegnelista: bare endrede elementer sendes og oppdateres i UI. Målet er e2e:ytelse i den store fila under ca. 50 ms per steg. Vernet er en differensialtest der den trinnvise tegnelista er lik den fulle. Tidsrammen er ca. 2 timer, og holder den ikke, føres tallene her og stedfortrederen avgjør.
  3. `a11y_speech`: blokkerer den UI-tråden etter åpning, er det et heng som hører til samme spor. Hvis ikke, står den i gjenstar.
- PLs valg: sluttserien kjøres etter at tegnelista er flettet eller tidsrammen er ute, så den går på én commit.

## 2026-12-17 12:02 PL: kontroll av draing og fletting (c250c8d8)
- Rettingsrunden (D1, D2) ble gjort i 0b78d2da. Begge testene sammenligner med en full bygging og feilet før rettingen.
- Kontrollen (andre modellfamilie) svarte nei. Den kjørte ikke nextest på grunn av sandkassen, så den bygger på kodegjennomgang alene.
- Etter flettingen på main: contract uten diff, nextest workspace 2729 ok.
- E10 står videre med tegnelista som rest, etter stedfortrederens beslutning. E116 (`a11y_speech`) er ført i gjenstar.

## 2026-12-17 12:06 PL: draing del 2 startet
- Briefen: trinnvis tegneliste, med mål under ca. 50 ms per steg i `e2e:ytelse` i den store fila. Vernet er en differensialtest der trinnvis er lik full. I tillegg skal E116 sjekkes for blokkering av UI-tråden. Rammen er ca. 2 timer.
- Sluttserien kjøres på én commit, etter at del 2 er flettet eller rammen er ute (PLs valg).

## 2026-12-17 12:07 PL: sporet grader startet (E114, E115)
- Startet etter stedfortrederens krav, med to ledige plasser.
- Retningen er stedfortrederens forslag: et tall uten enhet følger modus, og draing og verktøyet skriver ° i gradmodus.
- Filene overlapper ikke med draing. Del 1 av draing rørte verken `point_rows.rs` eller `object_rows.rs`, og draing har fått beskjed om at de nå tilhører grader.
- Fristen er ca. 14:05.

## 2026-12-17 12:11 PL: draing del 2 endrer vei etter måling
- CPU-profilen viser at de ca. 135 ms skripttid per steg ligger i `rowObject` (`CasRowObject.ts`). For hver av de 5000 radene gjøres et lineært søk i `objects()` ved hver endring.
- Tegnelista og canvas tar ca. 9 ms per steg.
- PL godkjente at årsaken rettes først, med et oppslag fra id til objekt og et memo per rad. Den trinnvise tegnelista bygges bare hvis ny måling viser at den trengs (mandatet: mer kode krever en måling).
- Eierskapet er utvidet med `ui/src/components/cas/` og `ui/src/state/content.ts`.
- Stedfortrederen har fått beskjed.

## 2026-12-17 12:12 PL: grader får modes.rs
- Grunnen er at et modusbytte (`sync_mode`) ikke leser radteksten på nytt. Et punkt på 30° blir da stående på 30° etter bytte til radianer, selv om teksten nå betyr 30 rad. Det er samme feilklasse som E114.
- Draing rører ikke setika-geo.
- Funn fra grader: `PunktIAvstand(P, 2, 30)` har samme årsak og rettes i samme spor.

## 2026-12-17 12:21 PL: draing del 2, radrettingen er klar (20b935b2)
- Radrettingen har en unit-test, `ui/unit/row-object.test.ts`. Den feiler både uten memo og når memoet står igjen med gammelt objekt.
- Måling i `e2e:ytelse` med stor fil, «flytte punkt», tre runder (median / p95):

  | | Synlig steg | Skripttid per steg |
  |---|---|---|
  | Før | 203 / 348 ms | 129 ms |
  | Etter | 105 / 116 ms | 33 ms |

- Det som står igjen, er motoren med 35 ms og transporten med ca. 50 ms (tegnelista på 672 kB). Derfor bygges nå den trinnvise tegnelista, med `known` og `stamp` og svar av typen «changes». Uten `known` er svaret som før.
- PL godkjente at draing eier DTO-ene og `ui/src/generated/` i denne bølgen.
- Krav fra PL:
  - en test for svar med feil `base`
  - sletting, nye objekter og åpning av fil i differensialtesten
  - radrettingen flettes alene hvis tegnelista ikke holder til 14:05

## 2026-12-17 12:32 PL: avgjørelser for grader (01672f9d)
- Endringene i `motion.rs`, `locus.rs` (én linje hver, med test), `tests/it/main.rs` og `cas_rows_golden.json` er godkjent i ettertid. Draing kan få en konflikt i fasiten og løser den med `UPDATE_GOLDEN=1`.
- En rad uten navn (`PunktPå(c, 30)`) leses ikke på nytt ved modusbytte. Rettingen trenger koblingen rad → objekt i api-laget, som draing eier. PLs valg: den rettes ikke i grader og føres i gjenstar, med mindre den kan gjøres med under 20 linjer i grader sine filer.
- E115 gjelder alle frie punkter og glidere: draing beholder `=` eller `:=` slik eleven skrev det. PLs valg er å godta det, fordi draing før endret betydningen av raden (`=` → `:=` gjør glideren global etter B33). Kravene er en test av at betydningen ikke endres, og at regelen skrives i `en-flate.md`, som grader nå eier.

## 2026-12-17 12:40 PL: review av grader (c09d2aa2) og triage
- Sporet melder grønt:
  - nextest geo og api: 1924 ok
  - affected e2e: 98 ok
  - smoke: 11 ok
  - e2e:app: 45 ok
- PLs stikkprøver med gap_runner på grenen:
  - Sirkel, `PunktPå(c, 30)` i gradmodus: (1,732, 1).
  - `30°` i radianmodus: riktig.
  - Linje og graf: uendret mot main.
  - Ellipse, `PunktPå(el, 90)` i gradmodus: toppunktet, mot et feil punkt på main.
  - `PunktIAvstand(P, 2, 90)`: (1, 3).
  - `π/2` i gradmodus blir 1,57°, slik `sin(π/2)` gjør.
- Astra: BLOCKERS (statisk gjennomgang), tre funn. Alle gir galt svar som ser riktig ut, og alle er regresjoner fra grenen:
  - R1 (vanlig bruk): en kurve skrevet rett inn mister `°` ved modusbytte.
  - R2 (kanttilfelle): en nøstet `PunktPå` følger ikke modus.
  - R3 (kanttilfelle): en avvist redefinisjon flytter A ved modusbytte.
- PL: alle tre rettes. Kanttilfellene tas fordi de gir galt svar og rettingen trolig er liten. Rettingsrunden er sendt til grader.

## 2026-12-17 12:41 Stedfortrederen: draing og verktøyet skriver alltid med enhet (R4)
- Stedfortrederens avgjørelse: draing og verktøyet skriver alltid vinkelen med eksplisitt enhet. Det er radianenheten i radianmodus hvis parseren har en, ellers `°` i begge moduser. Ingen ny enhet innføres.
- Det tas i grader-rettingsrunden som R4 og skal stå i `en-flate.md` som stedfortrederens forslag.

## 2026-12-17 12:59 PL: kontroll av grader og fletting (7104e897)
- Rettingsrunden R1–R4 er i 4319eb25. Hvert funn har en test som feilet på c09d2aa2.
- Sporet godkjenner i ettertid endringen i `start.rs` (ca. 15 linjer, `same_call` med `°`). Draing har ikke rørt fila.
- Kontrollen (andre modellfamilie, statisk) svarte ja: grenen er verre enn main.
  - F1 (P1, vanlig bruk): en rad uten navn (`PunktPå(c, 30)`) blir ikke lest på nytt ved modusbytte. På main var den feil før byttet og riktig etter det. Grenen snudde det.
  - F2 (P2): lange gradtall i Egenskaper i radianmodus.
- PL rettet F1 (d71daeb2). `follow_angle_unit` lar en rad uten navn stå for punktene uten radnavn som har nøyaktig den definisjonen raden gir nå. Bare `PunktPå` og `PunktIAvstand` tolkes.
  - Testene `point_on_angle::a_switch_of_angle_unit_rereads_a_row_without_a_name` (geo) og `a_row_without_a_name_follows_a_switch` (api) feilet uten rettingen.
- F2 er ikke et galt svar: verdien er riktig, men skrevet lang. PL valgte å føre den i gjenstar som E118, fordi fristen er nær.
- Etter flettingen på main: contract uten diff, nextest workspace 2754 ok.
- E114 og E115 er fjernet fra gjenstar. E117 (dratt `PunktIAvstand`, fantes på main) og E118 er ført.

## 2026-12-17 13:06 PL: E118 blir stående
- Stedfortrederen ba om retting før sluttserien hvis den er liten.
- Vei 2 ble prøvd: 12 gjeldende siffer i `angle_literal`. `describe` er også formatet fila lagres i, så lagring og åpning ble unøyaktig, og `conics::tangents_points_on_curves_and_transformations` feilet. Endringen er rullet tilbake.
- En retting bare i visningen må ligge i Egenskaper, protokollen og opplesningen. I tillegg må sammenligningen i `props.rs` endres, ellers kan lagring i Egenskaper skrive om elevens rad. Det er større enn 20 linjer, så E118 står i gjenstar med denne analysen.

## 2026-12-17 13:11 PL: draing del 2 flettet (3241cc01)
- Grenen inneholder radrettingen (20b935b2) og E116 (47a547c0). Den trinnvise tegnelista ble tilbakeført på grenen (74da63a8), fordi den ikke ga synlig gevinst og gjorde små filer verre. Tallene står i sporfila.
- E116 var et heng. Motortråden svarte ikke i 22–28 s etter åpning. Nå er tiden til «ferdig» 650 ms, og skaleringstesten feiler uten rettingen.
- Astra svarte CLEAN, uten funn, så det ble ingen rettingsrunde og ingen kontroll.
- Etter flettingen: contract uten diff, nextest workspace 2755 ok.
- Skaleringstesten i `a11y.rs` er tidsbasert (`large < small * 4`, målt 1,04×). Marginen er stor, men den følges med i G3 i tilfelle den blir ustabil.
- E116 er fjernet fra gjenstar. E10 er oppdatert med 105 / 116 ms og de tre delene som står igjen. Stedfortrederen avgjør om resten godtas.

## 2026-12-17 13:15 PL: sluttserien startet på ed2583c9
- G3 besto ved pushen (177 s, e2e:app ok på 48 s).
- Full e2e (`# godkjent-av-bruker`) og Linux på hermes (`ui/e2e-app/linux/kjor.sh`) kjører.
- Windows-appen bygges på GitHub (run 50050519390). Deretter kjøres B5-matrisen med 100, 125 og 150 % og filvelgeren.

## 2026-12-17 13:48 PL: sluttserien på ed2583c9 er grønn
- G3 ved pushen: bestått på 177 s, med e2e:app ok.
- Full e2e (`# godkjent-av-bruker`): 700 tester, 692 ok, 0 feil, 8 hoppet over, på 530 s.
- Linux på hermes (`ui/e2e-app/linux/kjor.sh`): 48 tester, 47 ok, 0 feil, 1 hoppet over.
- Windows-VM (run 50050519390): 44 av 45 ved 1280×800 100 %, 1280×800 125 % og 1920×1080 150 %. Den som hoppes over, gjelder bare Mac.
  - Filvelgeren prøvd for hånd: Save As, lagring, Open og åpning av fila. Detaljene står i `docs/windows-test.md`.
  - PLs første forsøk feilet på grunn av ordsplitting i zsh og ble kjørt på nytt.
- B5 er fjernet fra gjenstar.
- Ingen e2e-kjøring feilet, så det trengs ingen rettingsrunde.

## 2026-12-17 13:52 Stedfortrederen godtar resten av E10, og kjøringen stopper
- Stedfortrederen godtok resten av E10 (ferdig når 1). Begrunnelsen er stedfortrederens: det opprinnelige målet i E10 var under 100 ms, vanlige filer ligger på ca. 19 ms, og resten er arkitekturarbeid. E10 står videre i gjenstar som ytelsesarbeid.
- Alle punktene i «ferdig når» er oppfylt. Sluttrapporten er oppdatert, og kjøringen er stoppet.
- Worktreen til draing er flettet og ligger i origin/main. Nattskriptet fjerner den.

## 2026-12-17 13:55 Stedfortrederens fulle begrunnelse for E10 (kom etter stoppen)
- Stedfortrederen sendte en utfyllende begrunnelse:
  - Det opprinnelige målet var under 100 ms.
  - Draing i fila med 5 000 objekter gikk fra 231–358 til 105–116 ms.
  - Omskriving midt i fila gikk fra 8–24 s til ca. 0,15 s.
  - Vanlige filer ligger på 17–19 ms.
  - Det som står igjen (canvas, Solid-radene og a11y-`marks`), er arkitekturarbeid uten en enkel retting.
  - Det var riktig å tilbakeføre tegnelista.
- Stedfortrederen ba også om «kjør sluttserien». Den var alt kjørt og grønn på ed2583c9, så den ble ikke kjørt på nytt.

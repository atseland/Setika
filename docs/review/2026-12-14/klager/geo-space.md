# Klager: skolecas-geo og skolecas-space

Omfang: `crates/skolecas-geo/src` (ca. 26 600 linjer, uten tests/) og `crates/skolecas-space/src` (ca. 3 500). Alt er lest i kode (merket [kode]) med grep, wc og Read. Ingenting er bygget eller kjørt. Gevinstanslag er mine overslag, ikke målt. Ingen av funnene står i `docs/gjenstar.md` eller `docs/review/` (søkt på refaktor, duplis, thread_local, Shaped, Inline); (kjent) brukes derfor ikke. `ARCHITECTURE.md` beskriver `Definition::Inline` som bevisst (linje 543), men ikke kostnaden i F1.

## Funn (rangert etter gevinst for vedlikehold)

### F1 [H] [kode] Hver konstruksjon er skrevet ut i åtte parallelle tabeller, og `Inline` dobler det
- `crates/skolecas-geo/src/definition.rs:160-300` (enum, ca. 40 varianter) + `object_parents` (ca. 305-360) + `expr` + `expr_mut` (ca. 360-455).
- `command.rs:149-216` (`parts`, ca. 70 linjer) og `command.rs:226-296` (`assemble`, ca. 70 linjer, strengtagger som `"PerpendicularBisector"`).
- `compute.rs:93-165` (`analyze_kind`), `tools/build.rs:18-170` (152 linjer), `tools/slots.rs:72-143`, pluss registeret i `skolecas-expr`.
- Varianttaggen er en `&'static str` som må stemme overens mellom `parts` og `assemble`. Feiler det, oppdages det ved kjøring (`_ => None`), ikke ved kompilering.
- `Definition::Inline` er en andre representasjon av samme konstruksjoner. Derfor må «er dette et punkt på objekt?» skrives to ganger: `matches!(.., FreePoint|PointOnObject|PointAtDistance) || Inline(d) if d.is_point_on_object()`. Se `construction.rs:88-93`, `construction.rs:275-276`, `construction/drag.rs:87,113,119`, `motion.rs:55-57,97-104`. Totalt 20 treff på `Inline(..)` i kode utenom tests, og `is_point_on_object` brukes 8 steder.
- Forslag: la en makro (`definitions! { Midpoint(a: Obj, b: Obj) ... }`) eller en tabell generere enum, `parts`, `assemble`, `object_parents` og `expr`/`expr_mut` fra én linje per variant. Gi `Inline` de samme spørremetodene som de typede variantene (`point_param()`, `moves_with()`), så `match` på begge forsvinner.
- Gevinst: ca. 300 linjer håndskrevne speilmatcher bort (`parts` + `assemble` + `object_parents` + `expr` + `expr_mut`). En ny konstruksjon går fra ca. 8 steder til 3 (tabellinje, `analyze_kind`, verktøy).
- Forbehold: lagringsformatet bruker taggene, så de må beholdes tegn for tegn. Stor endring.

### F2 [H] [kode] Skjult global tilstand i `thread_local!` styrer utregning og meldinger
- `graph.rs:214` (`NOTED`, tellere for ufullstendig/omtrentlig/grov) og `graph.rs:245` (`FOUND`, delt søkecache styrt av RAII-vaktene `SharedSearches` og `Unshared`, `graph.rs:257-290`).
- `memo.rs:29-31` (`ANSWERS`, `POINTS`, nøkkel er en `String` bygd av `format!("{expr:?}")` pluss alle navn uttrykket kan nå, `memo.rs:52-80`).
- `inline.rs:92` (teller for midlertidige id-er), `locus.rs:626` (`TIME_LIMIT`), pluss `Cell`/`RefCell` i `GeoEnv` (`expression.rs:660`).
- `watching()` (`graph.rs:230`) finner ut om et søk var ufullstendig ved å sammenligne tellere før og etter. Det virker bare hvis ingen annen kode på tråden teller imellom. Sendt gjennom et returverdi-felt hadde det vært eksplisitt.
- Konsekvenser: testene deler cache på en tråd, utregninger er avhengige av at vaktene lever riktig lenge, og `Unshared` må parres med `SharedSearches` for hånd. Webappen (WASM, én tråd) skjuler problemet.
- Forslag: en `ComputeCtx` (cache + flagg + tidsgrense) som eies av `State` eller `GeoEnv` og sendes eksplisitt. Flaggene returneres sammen med `Answer`.
- Gevinst: færre kilder til «merkelig» oppførsel, tryggere parallellisering (`locus.rs` har allerede parallelle midtpunkter). Linjemessig ca. -0/+50, så gevinsten er korrekthet og testbarhet.

### F3 [M] [kode] 3D-syntaksen gjenkjennes to ganger: `Kind3`/`classify` i space-cratet og `Shaped`/`shaped_syntax` i geo
- `skolecas-space/src/input.rs:39-270` (`classify`, `classify_function`, `classify_tuple`, `classify_command`, `triple`, symbol-closure).
- `skolecas-geo/src/space.rs:60-140` (`Shaped`, `triple`, `symbol`, `shaped_syntax`) og `space.rs:144-300` (`shaped`, `Shaped::Curve`/`Surface`-grener).
- Begge tolker samme former: `(x,y,z)`, `f(t) = (…)`, `Kurve(…, t, a, b)`, `Flate(…, u, a, b, v, c, d)`. De har samme to varianter av kurvekommandoen (4 og 6 argumenter) og `u != v`-regelen. I tillegg `space/gate.rs` (307 linjer) som skanner uttrykk på nytt.
- Forslag: space-cratet eksponerer én `Shape3<'a>` (lånt syntaksform) fra `classify_syntax`. `Kind3` bygges av den, og geo bruker den direkte i stedet for `Shaped`.
- Gevinst: ca. 100-130 linjer duplikat bort, og én plass å endre når en ny 3D-form kommer.

### F4 [M] [kode] Scope-bevisste uttrykksgjennomganger er skrevet om flere ganger, hver med egne bindereregler
- Binderreglene er: kurveparameteren i `Kurve(...)` med 5 argumenter, parametrene til `Assign`, `f'` følger `f`, og tekst med `%navn`.
- Dem finner man igjen i `expression.rs:372` (`walk`, 132 linjer), `expression.rs:579-640` (`rename_references`), `macros.rs:260-340` (`substitute`, 82 linjer), `space.rs:111` og `space::rename`, `space/gate.rs` (`scan_plane`), `symbolic/scan.rs:28` (`scan_into`, 149 linjer), `graph.rs:431` (`rename`) og `skolecas-space/src/input.rs:91` (`unknown_symbols`).
- Kurveregelen `is_curve(name) && args.len() == 5` med «legg til param i bound» står kopiert i `expression.rs:600` og `macros.rs:292`, og avviker lett fra `expression.rs:372`.
- Forslag: ett punkt i `skolecas-expr`, f.eks. `Expr::scoped_children(&self, bound) -> Vec<(&Expr, Bound)>` (eller `walk_scoped`), som kjenner binderne. `rename`, `substitute`, `free_names` og scan blir da korte.
- Gevinst: ca. 450 linjer gjennomgangskode kan bli ca. 200, og én binderregel i stedet for 3-4 som kan drive fra hverandre.

### F5 [M] [kode] `skolecas-geo` er hele dokumentmodellen, ikke «geometri»: 50 flate moduler, symbolsk motor og statistikk inni
- `lib.rs:19-80` har ca. 50 `mod` på rota uten gruppering. Ikke-geometri: `symbolic/` 3 127 linjer, `lists.rs` 927, `macros.rs` 973 (brukerverktøy), `sheet.rs` 587, `fit.rs` 391, `ode.rs` 293, `distributions.rs` 164, `text.rs` 284, `matrices.rs` 43, `memo.rs`/`defer.rs`.
- `symbolic/{evaluator,piecewise,sequence,families}.rs` (2 241 linjer) nevner verken `State`, `Construction` eller `GeoObject`; de snakker bare mot `Lookup`. Likevel bor de i geo, og ARCHITECTURE sier selv at geo har fått disse oppgavene.
- Navnekollisjoner som lurer en ny leser: `history.rs` og `construction/history.rs`, `input.rs` (1 016 linjer) og `inputs.rs` (82), `naming.rs` og `names.rs`, `style.rs`/`look.rs`/`modes.rs`, `space.rs` + `space/` i geo mot crate `skolecas-space`, `macros.rs` mot «brukerverktøy» (`CustomTool`) og `tools/`.
- Forslag: gruppér i undermapper (`model/`, `commands/`, `plane/`, `view/`). Vurder å flytte `symbolic` (uten `state.rs`/`kinds.rs`-koblingene) til et eget crate, så endringer i geometri ikke bygger om motoren og omvendt. Koblingene mot `fit`, `lists`, `vectors` må sjekkes først [ikke verifisert].
- Gevinst: ingen færre linjer, men raskere inkrementelle bygg og klarere eierskap. Mest verdifullt av de rene struktur-funnene.

### F6 [M] [kode] `State` har håndskrevet `PartialEq`, `draft()` og `scratch()`, og blander innhold med cache
- `construction.rs:106-160` (`State`, 11 felt), `construction.rs:134` (manuell `PartialEq` som bevisst hopper over `temporary_names`, `view`, `deferred`, `loci`, `dimension`), `construction.rs:154` (`draft`, kopierer felt for felt) og `construction.rs:454` (`scratch`).
- Legger man til et felt, må tre steder oppdateres for hånd, og glemmer man `PartialEq` blir det stille feil (angre/«endret»-sjekk). Dokumentinnhold (`objects`, `names`, `rows`, `sheet`, `panels`, `degrees`) ligger i samme struct som cache (`deferred`, `loci`, `view`).
- `Construction` har 69 `pub fn` i `construction.rs` og `impl`-blokker i 21 filer, så dette er i praksis et gudeobjekt.
- Forslag: del i `Content` (derive `PartialEq`/`Clone`) og `Cache` (ikke med i likhet). `draft` blir `Content::clone` + `Cache::default`.
- Gevinst: ca. 60 linjer bort og én kategori feil som ikke kan oppstå. Gjør også F2 enklere.

### F7 [M] [kode] Toleranser og grenser er spredt som bokstaver og navngitte konstanter som overlapper
- 115 tallbokstaver (`1e-…`/`1e…`) i kode utenom tests i begge crater: 41 × `1e-9`, 22 × `1e-12`, 10 × `1e-14`, 10 × `1e-6`, 7 × `1e-3`.
- Navngitte, men ikke delte: `geom::EPS = 1e-9` (`skolecas-geo/src/geom.rs:9`) og `skolecas-space/src/geom.rs:9` (samme verdi, egen konstant), `conic.rs:27 ZERO`, `conic.rs:29 ROUND`, `conic/solve.rs:8 TOUCH`, `tools/session.rs:13 SAME_POINT`, `solid.rs:226 TOL`.
- Mønsteret `<= 1e-9 * (1.0 + p.norm())` (relativ toleranse) står skrevet ut i `conic/solve.rs:80,113,246,253,281`, `polyline.rs:104,183`, `shapes.rs:102,112,183,196`. `conic/solve.rs` alene har 11 slike.
- Grenser: `MAX_CROSSINGS = 50` (`tools/resolve.rs:11`) og `MAX_INTERSECTIONS = 50` (`polyline.rs:12`) er samme tall to ganger, og `MAX_DEPTH` finnes seks steder med seks verdier (32, 64, 32, 18, 10, 10).
- Forslag: en liten `tol`-modul med navngitte hjelpere (`near(a, b)`, `rel(scale)`, `is_zero_rel(v, scale)`) og delt `EPS` fra ett sted. Behold ulike verdier der de er bevisste, men gi dem navn og begrunnelse.
- Gevinst: ca. 60-80 uleselige uttrykk blir kall, og bevisste forskjeller blir synlige. Ikke en enhetliggjøring av verdiene (atferdsrisiko, og E22 i `docs/gjenstar.md` viser at toleranser er følsomme).

### F8 [M] [kode] `graph.rs` (1 317 linjer) og tre andre filer blander flere ansvar
- `graph.rs`: søkecache (205-310), egenskaper (nullpunkt/ekstrem/knekk 492-680), skjæring med eksakt kjeglesnitt-algebra (771-1040, ca. 270 linjer: `radius_squared`, `circle_equation`, `written_equation`, `conic_equation`), sampling (1057-1135), ender og avstand (1140-1280). Tests er 22 linjer.
- `macros.rs` (973): modell + validering + `substitute` + `capture_tool` (98 linjer) + `apply_tool` + egen `Session`-impl + ca. 200 linjer tests i samme fil.
- `expression.rs` (987): predikater, `Hook`-målinger, sjekk (`check` 98 + `walk` 132 linjer), `rename_references` og hele `GeoEnv`-evaluatoren (660-860) pluss ca. 110 linjer tests.
- `input.rs` (1 016): inntasting, forslag, `graph_points`, fargerotasjon (`next_curve_style`, `takes_palette`).
- Forslag: `graph/{search,features,intersect,sample}.rs`, `macros/{model,capture,apply}.rs`, `expression/{check,env,rename}.rs`, og palett/stil ut av `input.rs`.
- Gevinst: ingen linjer bort, men filer under ca. 500 linjer med ett ansvar. Lang funksjonsliste: `tools/build.rs:18` (152), `symbolic/scan.rs:28` (149), `symbolic/evaluator.rs:360` og `:206` (129 og 119), `command.rs:450 resolve` (119).

### F9 [M] [kode] Tre adaptive kurvesamplere med hver sine magiske tall
- `skolecas-num/src/sample.rs:24-175` (2D-grafer, `FLATNESS_PX 0.25`, `MAX_SEGMENT_PX 8`, `BISECTIONS 52`), `skolecas-geo/src/conic/sample.rs:74-105` (`refine`/`trace`, 165 linjer, egne `START`, `MAX_DEPTH 18`, `MAX_POINTS 20 000`), `skolecas-space/src/sample.rs:19-132` (3D, `5e-4 * diagonal`, `0.05`, `0.02`, `MAX_DEPTH 10`, `BUDGET 100 000`).
- `is_jump` (`skolecas-space/src/sample.rs:19`) og `is_continuous` (num) er samme halveringstest med ulik trinnantall (12 mot 52). `graph.rs:1111 piece_curves` og `graph.rs:1070 sampled_curves` regner bredde i piksler på egen hånd i tillegg.
- Forslag: en generisk rekursiv forfiner over en trait `Sample { distance, midpoint, finite }` med flathets-kriteriet som parameter (piksel mot boks-diagonal). Samle konstantene.
- Gevinst: ca. 100-150 linjer. Begrenset, fordi metrikken er ulik i 2D og 3D. (`skolecas-num` er egentlig en annen agents område, så tallene bør dobbeltsjekkes der.)

### F10 [L] [kode] To kodeveier lager de samme `Definition`ene: verktøytabeller og kommandotabellen
- `tools/slots.rs:72-143` (en `match (Tool, antall)` med ca. 20 vakter av typen `if first == Some(K::Point)`) og `tools/build.rs:18-170` bygger samme `Definition::X { .. }` som `command.rs::assemble`. 3D har en tredje variant i `space/tools.rs:90-215` (`wants_more`, `build`, `click`).
- To `Pick`-typer (`tools/resolve.rs` og `space/tools.rs:33`) gjør samme jobb for 2D og 3D.
- Forslag: en `ToolSpec { slots: &[SlotRule], build: fn }` per verktøy, eller utled `build` fra kommandoregisteret slik 3D allerede gjør (`c.input(Expr::call(norwegian(command), args))`, `space/tools.rs:135`). Da faller `build.rs` til ca. 40 linjer.
- Gevinst: ca. 100 linjer og ett sted per verktøy.

### F11 [L] [kode] Typepredikater på `ObjectKind` er spredt og delvis duplisert
- `definition.rs:48-100` (8 predikater), `space.rs:41 is_space`, `space/measure.rs:17` og `space/tools.rs:77` (`is_point`, identisk), `space/measure.rs:21 is_straight` (skygger `ObjectKind::is_straight` med et annet innhold), `space/tools.rs:81 is_flat_or_line`, `space/gate.rs:56 is_plane_kind`, `tools/slots.rs:37-60` (6 stk), `input.rs:981 is_curve(object)` mot `expression.rs:30 is_curve(name)` (samme navn, ulik betydning), `input.rs:1009 takes_palette`.
- `ObjectKind` har 31 varianter, hvorav 11 for 3D, og planet/rommet skilles med `room()`-sjekken i `space/gate.rs:45`.
- Forslag: én tabell/`const fn` med flaggbits per `ObjectKind` (dimensjon, rett, bane, sampled …), og `description()` (35 `msg!`-armer i `definition.rs:105-140`) utledet av samme tabell.
- Gevinst: ca. 80 linjer og ingen identisk-men-annerledes `is_point`.

### F12 [L] [kode] `Expr::Assign` brukes som både verdi og funksjon, og kallerne indekserer `pieces[0]`
- 16 steder med `pieces[0]` eller `pieces.remove(0)`: `input.rs:94,141,173,481`, `construction.rs:284`, `modes.rs:57`, `matrices.rs:29`, `space.rs:169`, `text.rs:275`, `macros.rs:367`, `record.rs:209`, `symbolic/evaluator.rs:484`.
- `input.rs:137-143` (`shape_input`) og `input.rs:168-175` (`shape`) har samme åtte linjer i begynnelsen.
- `#![warn(clippy::unwrap_used)]` fanger ikke indeksering, så invariant «`params: None` ⇒ nøyaktig én bit» er bare en konvensjon.
- Forslag: en tilgangsmetode i `skolecas-expr` (`Expr::plain_assign() -> Option<(&str, &Expr)>`) eller en egen variant for verdi mot funksjon. Én hjelper for `shape`/`shape_input`-prefikset.
- Gevinst: ca. 30-40 linjer og færre mulige paniker.

### F13 [L] [kode] Svake typer i 2D-matten
- `geom.rs:19` har `type Vec2 = Point2`, så punkt og retning kan ikke skilles av kompilatoren, og `Point2::dot(self, other: Vec2)` tar to like typer.
- `value.rs:~10` `Line { a, b, c, origin, dir }` lagrer både implisitt og parametrisk form med `pub` felt, så invarianten at de beskriver samme linje er bare en konstruktør-konvensjon (`Line::new`).
- Egen vektormatte: `Point2` (ca. 100 linjer operatorer og hjelpere, `geom.rs:12-105`) og `Vec3` (174 linjer, `skolecas-space/src/vec.rs`). Et lite bibliotek (f.eks. `glam::DVec2/DVec3`) dekker dot/cross/lerp/length. Men `Vec3::normalized` er spesiallaget mot overflyt, og begge har egen `serde`-form (`[x, y, z]`), så gevinsten er liten.
- Forslag: gjør `Line`-feltene private, og vurder en `Vec2`-newtype. Å bytte ut Vec3 med et bibliotek anbefales ikke.
- Gevinst: forebygger feil, ca. 0 linjer. Lavt prioritert.

### F14 [L] [kode] Hjemmesnekret numerikk i `conic/solve.rs` ved siden av `skolecas-num`
- `conic/solve.rs:300-361 five_points` har egen Gauss-eliminasjon med full pivotering (nullrom), mens `skolecas-num/src/linear.rs:37,96` har `gauss_jordan` og `solve_dense`. `real_roots`/`isolate_roots` (`solve.rs:23-85`) finnes i tillegg til `skolecas-cas/src/verify.rs:87 real_roots`.
- Forslag: sjekk om `skolecas-num::gauss_jordan` kan gi nullrommet. Hvis ikke, flytt rotfinneren til `skolecas-num` så den kan deles.
- Gevinst: ca. 40-60 linjer; usikkert, fordi kravene (nullrom, nær-singulære) kan være ulike [ikke verifisert].

## Ikke undersøkt / ikke verifisert

- Ingenting er kompilert, kjørt eller profilert. Alle linjetall er fra `wc`/`grep` og lesing; gevinstanslagene er skjønn.
- `skolecas-geo/tests/` (ca. 5 300 linjer) og `skolecas-space/tests/` (ca. 1 000) er ikke lest, bortsett fra at de finnes. Duplisering der er ikke vurdert.
- Ikke gått gjennom i detalj: `symbolic/piecewise.rs` og `evaluator.rs` (indre logikk), `sheet.rs`, `record.rs`/`legacy.rs` (filimport), `compute/*`, `locus.rs`, `polyline.rs`, `skolecas-space/src/{mesh,solid,surface,implicit}.rs`. Bare toppnivået er lest.
- F1: jeg har ikke sjekket hvor mange eksisterende `.skcas`-filer eller tester som bruker taggene, så kompatibilitetskostnaden er ukjent. F5: jeg har ikke bekreftet at `symbolic` kan løftes ut uten sirkulær avhengighet (`symbolic/mod.rs` bruker `crate::{fit, lists, vectors}` og `State`). F2: ikke vurdert hvordan `locus.rs` sin parallellkjøring forholder seg til tråd-lokale verdier.
- Død kode: søkte `allow(dead_code)`/`expect(dead_code)` og fant ingen i de to cratene, men har ikke kjørt noe verktøy for ubrukte `pub`-elementer.
- Ikke vurdert: bruken av geo/space fra `skolecas-api` og ui/ (andre agenter), og ytelsen til `memo.rs`-nøklene (strengbygging med `{expr:?}` per oppslag).

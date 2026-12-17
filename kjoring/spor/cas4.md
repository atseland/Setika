# Spor `cas4` (bølge 3)

Gren `t3/fix-cas-search-results`, worktree `t3-d7a2d8bf-…`. Brief fra PL: E62 (1), E101, E100, E61 (12), E102, E99, E97.

## Avtaler med PL
- 07:3x melding til PL: E101 (`setika-geo/src/geom.rs`/`conic/define.rs::tangent_count`), E62 (1)
  (`setika-geo/src/lists.rs::mode`) og E99 (`setika-geo/src/graph/intersect.rs`) ligger i filer `vektor` eier. Svar 07:4x: får `conic/define.rs` (bare `tangent_count`) og `setika-geo/src/lists.rs`. PLs valg for E62 (1): frekvensformen
  `Kommando(verdier, frekvenser)` for alle oppsummeringene i `lists.rs` som tar én tallliste; frekvenser er ikke-negative heltall og
  listene like lange, ellers feilkode med råd; «ingen typetall» når alle verdiene forekommer like ofte. `MODE` når setika-sheet er ledig.
  E99: `vektor` har rettet galt svar og tid i `intersect.rs` (88512c20); jeg dropper E99 uten et tilfelle som fortsatt feiler.

## Gjenskapt (gap_runner på c571b9e9, før retting)
- E101: `Tangent((1, 0), Sirkel((0, 0), 1))` og `A := (1, 0)`, `c := Sirkel((0, 0), 1)`, `Tangent(A, c)` gir
  `f: x = 1` og `g: x = 1`. Skrevet likning (`x^2 + y^2 = 1`) gir én. Kjeglesnitt gir én.
- E100: `Tangent(A, c)` med `A := (2, 0)` gir eksakt liste og `f: y = -0.5773502692x + 1.154700538` med «gir».
- E61 (12): `l: (1, 2) + t*[0, a]`, `Avstand((0, 0), l) + 1` og `2*Avstand(…)` gir `cas.notRelation`.
- E102: `Løs({y = sin(x), y = 0}; x, y)` gir fem tilfeldige løsninger (−232,48 … 25,13) med søkemerknad.
- E99: `Skjæring(f, h)` (hyperbel) bruker 4,3 s og gir et GALT svar `A ≈ (-7,67e7, -4,43e7)`, B speilet.
  `h: x^2/3 - y^2 = 1` gir `row.noPoints` (0,5 s). Årsak [kode]: `graph/intersect.rs` søker i Q(x, f(x)) ≈ −1, der
  avrundingsstøyen x²·eps passerer 1 langt ute, og `numeric_beside_exact` legger til støyrøttene.
- E62 (1): `Typetall({1, 2, 3})` gir `{1, 2, 3}`; ingen frekvensform; `Gjennomsnitt`/`Median` tar heller ingen frekvenser.

## Ferdig
- E101: `setika-geo/src/conic/define.rs::tangent_count` sjekker også `GeoValue::Circle` (samme grense som `geom::tangent`).
  Test: `crates/setika-geo/tests/conics.rs::a_point_on_a_circle_gives_one_tangent` (feilet med 2). Kjeglesnitt hadde det riktig
  fra før; grafer og skrevne likninger går CAS-veien og ga én. gap_runner: `Tangent(A, c)` og `Tangent((1, 0), Sirkel(…))` gir
  nå bare `f: x = 1`. Utelatt: dras punktet etterpå inn på sirkelen, står to like linjer (`geom.rs`, ikke min fil).
  `cargo nextest run -p setika-geo` 454 ok.

- E100: `setika-api/src/cas/names.rs`. Årsak [kode]: følgeobjektene på raden (`f`, `g` fra `Tangent(A, c)`) får linjene fra
  `object::dto`, som er flyttall, og `result::decimal` gir alltid «gir» for likninger. Nå: (1) en linje som ligger på en av
  likningene i radens eksakte svar (én likning, liste eller `a ∨ b`; `answer_equations`/`exact_line`), står eksakt først
  (`exact_first`, samme mønster som punktene); (2) en desimallikning som ikke er vist eksakt, står med ≈ (`object_lines`).
  Test: `missing_commands::named_tangents_from_the_figure_are_exact` (feilet før). `cargo nextest run -p setika-api` 1385 ok.
- E61 (12): `setika-cas/src/map_parts.rs`: `Når(verdi, vilkår)` inne i et regneuttrykk (regneoperasjoner og funksjoner,
  ikke kommandoer) løftes ut (`has_inner_when`, `without_when`), verdien regnes og vilkårene står på svaret, hvert én gang;
  sanne tallvilkår faller bort som før. `Avstand((0, 0), l) + 1` gir `2 når a ≠ 0`, også via `d + 1` og `$2 + 1`.
  Test: `crates/setika-cas/tests/conditional_values.rs` (feilet med `cas.notRelation`). `cargo nextest run -p setika-cas` 361 ok.
  `LIMITATIONS.md` oppdatert.

## Pågår
- E102.

## Forkastet
- E99 i `scan_points` (støysjekk: et nullpunkt der begge ender er avrundingsstøy godtas bare med klart fortegn lenger ute;
  bunnen i `close_pair` må være klart forbi null). Fjernet støyrøttene i modellen Q(x, x/√3) (−1e9..1e9: 0 røtter, 150 ms mot
  1000 røtter/390 ms), men brøt fire tester i `setika-cas` (`numeric_leftovers::close_roots_are_not_printed_as_the_pole`,
  `beta_r1::nearly_equal_sides_are_not_equal`, `adversarial::{hostile_sizes, equations}`): ekte røtter tett ved poler går tapt.
  Droppet etter PLs svar, fordi `vektor` rettet årsaken i `intersect.rs`.

## Neste handling
- E99, så E100, E61 (12), E102, E97.

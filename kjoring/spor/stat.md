# Sporet `stat`

Gren: `t3/fix-statistical-distribution-inputs`. Utgangspunkt `main` 283dca6b.

## Ferdig

- **E24 Binomisk med tall som kumulativ: `d35772b8`.** `setika-num/src/commands.rs`: `kumulativ` er bare 0
  eller 1 i utregningen (backstop for alle flater), og `DistributionCommand::flag_error` gir
  `dist.flagInterval` (med P(a ≤ X ≤ b) skrevet ut med elevens tall) eller `dist.flagNumber`.
  `probability/cas.rs` kaller den for CAS-rader og kalkulator, også nøstet og etter innsetting.
  Tester: `setika-num commands::tests::a_flag_other_than_zero_or_one_is_undefined`,
  `a_number_as_the_flag_explains_the_interval`, `setika-api probability::tests::a_number_as_the_cumulative_flag_is_an_error`.
  Utenfor egne filer: én linje i `cas/rows/compute.rs` (kodene beholder desimalforslaget, ellers feilet
  `domain::normal_keeps_mean_and_standard_deviation_separate`).

## Pågår

- E38 (19): flyttallsstøy i fordelinger.

## Behov i filer andre eier

- `geo`: `setika-geo/src/expression/check.rs` bør kalle `DistributionCommand::flag_error` for
  fordelingskall, så grafikken og regnearket viser samme melding. Nå gir de bare udefinert/feil.
- `cas`: `falsk` (og `sant`?) som synonym (E37 (3)) krever parseren/`setika-expr`.
- `cas`: `cas/rows/compute.rs` fikk `dist.flagNumber`/`dist.flagInterval` i lista som beholder
  desimalforslaget (`d35772b8`).

## Avtaler med PL

- E37 (2): `c:c` og `C2:C` godtas uten at lagret formeltekst skrives om (PL).
- E44 (2): intervall med desimalkomma som blir tekst, gir varsel; brukerens valg om `[0,5, 1>` står (PL).

## Forkastede veier

## Neste handling

- E24: feilkode for tall der `kumulativ` skal stå.

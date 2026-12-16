# Sporet `stat`

Gren: `t3/fix-statistical-distribution-inputs`. Utgangspunkt `main` 283dca6b.

## Ferdig

(ingenting ennå)

## Pågår

- E24: gjenskapt med `gap_runner`: `Binomisk(10,0.3,3,4)` og `Binomisk(10,0.3,3,1)` gir 0,6496 uten varsel;
  `falsk` gir `parse.product` (E37 (3)).

## Avtaler med PL

- E37 (2): `c:c` og `C2:C` godtas uten at lagret formeltekst skrives om (PL).
- E44 (2): intervall med desimalkomma som blir tekst, gir varsel; brukerens valg om `[0,5, 1>` står (PL).

## Forkastede veier

## Neste handling

- E24: feilkode for tall der `kumulativ` skal stå.

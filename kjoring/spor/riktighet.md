# Spor `riktighet` (KR12, T6)

Gren `t3/math-bench-correctness`, fra `main` 45607101. Bare antall, fag, årganger og kommandonavn står her; saker, fasit og rapporter ligger i `~/ATSeland/Pensumbase/arbeid/` (utenfor git).

## Status

Fase 1 (telling) er ferdig 2026-12-19. Fase 2 (retting) venter på PL. Ingen kode i repoet er endret.

## Ferdig

### Riggene (utenfor git)

- `skolecas-ndla/kjor.py`, `skolecas-gap/kjor.py` og `skolecas-eksamen/kjor.py`:
  - Runneren tas fra `SKOLECAS_RUNNER`.
  - `sigfig` er 10. Appens standard er 3 desimaler, og den ga falske galt.
  - Den gamle modusen `nSolve` er gjort om til `numeric`.
  - `badInput` er en egen klasse. Den ble før talt som panic.
- `skolecas-ndla/rett_syntaks.py`: bruker forslaget i parse-feilen på saker som er skrevet etter eldre inntastingsregler. Det rettet 44 NDLA-saker og 14 gap-saker. Sikkerhetskopi ligger i `saker-backup-2026-12-19/`.
- `skolecas-eksamen/`, som er ny:
  - `trekk_ut.py` henter kandidattekst fra eksamens-PDF, matematikk.net og eksamenssett.no.
  - `BRIEF.md` og `SAKSFORMAT.md` beskriver saksformatet.
  - `oppsummer.py` teller per fag og årgang.
- Kommandoer:
  - Bygg runneren: `cargo build -p setika-api --example rad_runner`.
  - Kjør et sett: `SKOLECAS_RUNNER=<worktree>/target/debug/examples/rad_runner .pixi/envs/default/bin/python -I kjor.py saker/<sett>.jsonl > resultat/<sett>.jsonl`.
  - Tell opp: `python3 oppsummer.py resultat/*.jsonl`.

### Fasit (avvik fra briefen)

Udirs sensorveiledninger for MAT1019/1021/1023/1151 og REA R1/R2/S1/S2 har ingen svar, bare poengveiledning. MAT0015 har ingen sensorveiledning. Fasiten kommer derfor fra løsningsforslag skrevet av mennesker på matematikk.net. For 10 sett finnes bare KI-løsning fra eksamenssett.no, og den er merket `eksamenssett-ki`. 2P-Y høst 2026 har ingen kilde og er utelatt.

### Tall (siste kjøring 2026-12-19, runner bygd fra 45607101)

| Benk | Saker | lik | bare numerisk | galt | hull | feilkode | uavklart | fasit mistenkt |
|---|---|---|---|---|---|---|---|---|
| NDLA | 5636 | 5388 | 96 | 25 | 2 | 51 | 74 | 89 |
| Gap | 833 | 757 | 6 | 2 | 6 | 27 | 35 | – |
| Eksamen (67 sett) | 2220 | 1994 | 145 | 3 | 4 | 32 | 42 | 84 |

`galt` i NDLA og gap er riggens tall. Etter triage er 3 NDLA-saker ekte galt svar og 0 gap-saker. Resten av galt-sakene er riggsammenligning eller fasitfeil.

Eksamen per fag:

| Fag | Saker | galt | hull | feilkode |
|---|---|---|---|---|
| 10. trinn (MAT0015) | 181 | 0 | 0 | 0 |
| 1P | 259 | 0 | 0 | 1 |
| 1T | 246 | 0 | 0 | 1 |
| 2P | 292 | 0 | 0 | 0 |
| 2P-Y | 262 | 1 | 0 | 1 |
| R1 | 254 | 1 | 0 | 8 |
| R2 | 239 | 1 | 1 | 7 |
| S1 | 232 | 0 | 0 | 8 |
| S2 | 255 | 0 | 3 | 6 |

Tallene per årgang står i `skolecas-eksamen/oppsummer.py`.

### Feilklasser til fase 2 (lag)

Galt svar som ser riktig ut:

- **G1** `Løs` med en grense på bare én side finner for få røtter eller ingen. Lag: setika-cas/setika-num.
- **G2** Ulikhet med `lg` i `Løs(Deriver(...)>0)` tar med endepunktet. Med `ln` er svaret riktig. Lag: ulikhetsløseren.
- **G3** `Deriver` mister definisjonsmengden. `Løs(Deriver(f)=0)` gir da røtter utenfor definisjonsmengden eller utenfor intervallet. Lag: setika-cas.
- **G4** `navn(a)` blir stille til multiplikasjon når `navn` ikke er en funksjon. Det gjelder `uttrykk(a)` etter en parentes og `z(punkt)` på et listeverdi-punkt. Svaret er tall eller uttrykk uten feilmelding. Lag: setika-expr/setika-cas.

Hull og feilkode der svar burde komme:

- Trigonometri på arcus-verdier blir ikke forenklet, for eksempel `sin(atan(..))` og `cos(asin(..))`.
- Potenser slås ikke sammen (`4·4^k`), og `e^(k ln x)` blir stående.
- `Sum` med symbolsk øvre grense, og `Sum` med stor N, gir `tooLarge`.
- `Plan` og `Projeksjon` med avledede objekter blir stående uregnet.
- `Løs` med `Normalfordeling`, eller med ukjent inne i et funksjonskall, gir `cannotSolve`.
- `Løs(f(x)=y)` med definisjonsmengde gir `boundUndecided` eller `assumptionForm`.
- `Integral` gir `cannotIntegrate` med symbolsk parameter og på enkelte rotuttrykk.
- `Grense` på `Hvis` med tre deler gir `ifUndecided`, og med en parameter i delegrensen gir den `piecewiseUnsupported`.
- `Midtpunkt` med parameter gir `notPoint`.
- `RegEksp` på negative verdier gir `stats.notPositive`.
- `Kule` fra en likning gir `notRelation`.
- Variabel fra `Løs` kan ikke brukes som tall (`notRelation`).
- Mangler: `IntegralMellom`, `SumUnder`, `Invers(f)` og `erf`. Nye kommandoer krever eierens valg.
- Ytelse: annuitetslikning med `Løs` og `Binomisk`-filter går over 10 s i debug.

## Pågår

Ingenting. Venter på PL før fase 2.

## Forkastet

- Udirs sensorveiledning som fasit: den har ingen svar (se over).

## Neste handling

Når PL sier fra, rettes G1 til G4 først, så hull og feilkode, hver med en test på laveste lag. Så kjøres alle tre benkene på nytt, og `docs/riktighet.md` skrives.

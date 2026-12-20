# Riktighet: resultatene fra benkene

Denne siden er resultatsiden i KR12 (`docs/udir-krav.md`). Den viser bare tall per benk, fag og årgang. Oppgavetekstene, tallene i oppgavene og fasitene ligger utenfor repoet, fordi de tilhører NDLA, forlagene og Udir.

Kjørt på commit `5aef70ab` (2026-12-20, grenen `t3/require-explicit-implicit-products`). G4 (D357) krever `*` når et navn som ikke er en funksjon står foran en parentes. 70 saker fikk derfor `parse.notAFunction`: 55 i NDLA, 14 i gap og 1 i eksamen. Forslaget i feilen er satt inn i sakene med `rett_syntaks.py`, og da ga alle 70 samme svar som før. De andre sakene ga samme svar som på `0d5361c6`.

## Benkene

| Benk | Hva den er | Fasit |
|---|---|---|
| NDLA | Oppgaver fra NDLA for 1P, 1T, 2P, R1, R2, S1 og S2, skrevet som CAS-rader. | NDLAs fasit, kontrollert mot Giac og SymPy. |
| Gap | Oppgaver der Setika manglet en kommando eller et svar tidligere, fra lærebøker og eksamener for 1T, R1, R2, S1 og S2. | Fasit fra kilden, kontrollert mot Giac og SymPy. |
| Eksamen | Udirs eksamener 2023–2026 for 10. trinn (MAT0015), 1P, 1T, 2P, 2P-Y, R1, R2, S1 og S2, 67 sett. | Løsningsforslag skrevet av mennesker. Udirs sensorveiledninger har ingen svar, bare poengveiledning. For 10 sett finnes bare et maskinlaget løsningsforslag, og der er fasiten merket for seg. |

Hver sak er én eller flere CAS-rader som kjøres slik appen kjører dem, med `crates/setika-api/examples/rad_runner.rs`. Svaret sammenlignes med fasiten, med Giac og med SymPy.

## Klassene

| Klasse | Betydning |
|---|---|
| riktig | Svaret er lik fasiten. Med i tallet er også svar som er riktige som desimaltall der et eksakt svar finnes. |
| galt | Svaret er et annet enn fasiten, og gjennomgangen har ikke funnet at fasiten eller sammenligningen er feil. |
| fasit mistenkt | Gjennomgått for hånd: Setikas svar er riktig, og fasiten er feil eller for snever. Typisk er det en fasit som ser bort fra definisjonsmengden. SymPy ser også bort fra den, så i disse sakene er SymPy enig med fasiten. Derfor er hver sak gjennomgått for hånd. |
| rigg | Gjennomgått for hånd: svaret er riktig, men sammenligningen bommer. Den leser for eksempel bare det første av to punkter, eller sammenligner et punkt mot bare x-verdien. Hit hører også rader som mangler en begrensning fra oppgaven, for eksempel at tiden er positiv, og rader som gir kandidater uten å si hvilken som er svaret. Hit hører også endepunkter: de er ikke topp- eller bunnpunkter i Setika, etter brukerens valg D20 i `docs/beslutninger.md`. |
| hull | Setika lar uttrykket stå uregnet eller uforenklet, eller bruker for lang tid, der Giac eller SymPy gir et svar. |
| feilkode | Setika svarer med en feilmelding der Giac eller SymPy gir et svar. Det kan være riktig oppførsel, for eksempel en grense som ikke finnes, eller et punkt ganget med et tall. |
| uavgjort | Ingen motor ga svar, sammenligningen avgjorde ikke, eller siste rad hadde en skrivefeil i benken. |

En sak blir bare stående i «fasit mistenkt», «rigg» eller «hull» etter gjennomgangen så lenge Setika gir samme svar som da saken ble gjennomgått. Et nytt svar telles som galt til det er gjennomgått på nytt.

Før gjennomgangen kalte sammenligningen 34 NDLA-saker, 2 gap-saker og 1 eksamenssak galt. Alle er gjennomgått for hånd, og ingen av dem er et galt svar fra Setika. Fasit mistenkt og rigg er derfor en del av de riktige svarene, men de står for seg, så de kan kontrolleres.

Riggen merker i tillegg en fasit som mistenkt av seg selv når Giac og SymPy, eller Setika og SymPy, er enige mot den: 90 NDLA-saker og 84 eksamenssaker. Ingen av dem er galt. De står i klassen de ellers hører til, de fleste i riktig, fordi sammenligningen godtok Setikas svar.

Radene «Selvtest av riggen» er saker som prøver riggen selv, ikke oppgaver. De er med i summene.

## NDLA-benken

| Fag | Saker | riktig | galt | fasit mistenkt | rigg | hull | feilkode | uavgjort |
|---|---|---|---|---|---|---|---|---|
| 1P | 924 | 924 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1T | 1431 | 1422 | 0 | 0 | 1 | 0 | 1 | 7 |
| 2P | 382 | 381 | 0 | 0 | 1 | 0 | 0 | 0 |
| R1 | 836 | 805 | 0 | 6 | 2 | 0 | 14 | 9 |
| R2 | 855 | 795 | 0 | 1 | 4 | 1 | 24 | 30 |
| S1 | 821 | 803 | 0 | 6 | 4 | 0 | 4 | 4 |
| S2 | 387 | 355 | 0 | 1 | 0 | 0 | 7 | 24 |
| Selvtest av riggen | 10 | 9 | 0 | 0 | 0 | 0 | 1 | 0 |
| **Sum** | 5646 | 5494 | 0 | 14 | 12 | 1 | 51 | 74 |

## Gap-benken

| Fag | Saker | riktig | galt | fasit mistenkt | rigg | hull | feilkode | uavgjort |
|---|---|---|---|---|---|---|---|---|
| 1T | 133 | 122 | 0 | 0 | 0 | 0 | 0 | 11 |
| R1 | 134 | 117 | 0 | 0 | 1 | 0 | 6 | 10 |
| R2 | 190 | 183 | 0 | 0 | 0 | 0 | 2 | 5 |
| S1 | 142 | 134 | 0 | 0 | 1 | 0 | 1 | 6 |
| S2 | 160 | 157 | 0 | 0 | 0 | 0 | 0 | 3 |
| Selvtest av riggen | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 |
| **Sum** | 765 | 719 | 0 | 0 | 2 | 0 | 9 | 35 |

## Eksamensbenken per fag

| Fag | Saker | riktig | galt | fasit mistenkt | rigg | hull | feilkode | uavgjort |
|---|---|---|---|---|---|---|---|---|
| 10. trinn | 181 | 181 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1P | 259 | 247 | 0 | 0 | 0 | 0 | 1 | 11 |
| 1T | 246 | 242 | 0 | 0 | 0 | 0 | 1 | 3 |
| 2P | 292 | 290 | 0 | 0 | 0 | 0 | 0 | 2 |
| 2P-Y | 262 | 258 | 0 | 0 | 1 | 0 | 1 | 2 |
| R1 | 254 | 236 | 0 | 0 | 0 | 0 | 8 | 10 |
| R2 | 239 | 226 | 0 | 0 | 0 | 1 | 6 | 6 |
| S1 | 232 | 218 | 0 | 0 | 0 | 0 | 8 | 6 |
| S2 | 255 | 252 | 0 | 0 | 0 | 0 | 1 | 2 |
| **Sum** | 2220 | 2150 | 0 | 0 | 1 | 1 | 26 | 42 |

## Eksamensbenken per fag og årgang

| Fag | Årgang | Saker | riktig | galt | fasit mistenkt | rigg | hull | feilkode | uavgjort |
|---|---|---|---|---|---|---|---|---|---|
| 10. trinn | 2023 vår | 44 | 44 | 0 | 0 | 0 | 0 | 0 | 0 |
| 10. trinn | 2024 vår | 39 | 39 | 0 | 0 | 0 | 0 | 0 | 0 |
| 10. trinn | 2025 vår | 48 | 48 | 0 | 0 | 0 | 0 | 0 | 0 |
| 10. trinn | 2026 vår | 50 | 50 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1P | 2023 høst | 27 | 25 | 0 | 0 | 0 | 0 | 0 | 2 |
| 1P | 2023 vår | 34 | 32 | 0 | 0 | 0 | 0 | 0 | 2 |
| 1P | 2024 høst | 37 | 35 | 0 | 0 | 0 | 0 | 1 | 1 |
| 1P | 2024 vår | 26 | 26 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1P | 2025 høst | 31 | 31 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1P | 2025 vår | 36 | 36 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1P | 2026 høst | 31 | 29 | 0 | 0 | 0 | 0 | 0 | 2 |
| 1P | 2026 vår | 37 | 33 | 0 | 0 | 0 | 0 | 0 | 4 |
| 1T | 2023 høst | 30 | 29 | 0 | 0 | 0 | 0 | 0 | 1 |
| 1T | 2023 vår | 30 | 30 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1T | 2024 høst | 28 | 28 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1T | 2024 vår | 33 | 33 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1T | 2025 høst | 30 | 28 | 0 | 0 | 0 | 0 | 1 | 1 |
| 1T | 2025 vår | 31 | 30 | 0 | 0 | 0 | 0 | 0 | 1 |
| 1T | 2026 høst | 34 | 34 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1T | 2026 vår | 30 | 30 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P | 2023 høst | 36 | 36 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P | 2023 vår | 28 | 28 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P | 2024 høst | 37 | 37 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P | 2024 vår | 39 | 38 | 0 | 0 | 0 | 0 | 0 | 1 |
| 2P | 2025 høst | 42 | 41 | 0 | 0 | 0 | 0 | 0 | 1 |
| 2P | 2025 vår | 35 | 35 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P | 2026 høst | 39 | 39 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P | 2026 vår | 36 | 36 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P-Y | 2023 høst | 41 | 40 | 0 | 0 | 0 | 0 | 1 | 0 |
| 2P-Y | 2023 vår | 32 | 31 | 0 | 0 | 1 | 0 | 0 | 0 |
| 2P-Y | 2024 høst | 35 | 34 | 0 | 0 | 0 | 0 | 0 | 1 |
| 2P-Y | 2024 vår | 32 | 31 | 0 | 0 | 0 | 0 | 0 | 1 |
| 2P-Y | 2025 høst | 34 | 34 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P-Y | 2025 vår | 37 | 37 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2P-Y | 2026 vår | 51 | 51 | 0 | 0 | 0 | 0 | 0 | 0 |
| R1 | 2023 høst | 34 | 30 | 0 | 0 | 0 | 0 | 3 | 1 |
| R1 | 2023 vår | 27 | 24 | 0 | 0 | 0 | 0 | 1 | 2 |
| R1 | 2024 høst | 38 | 35 | 0 | 0 | 0 | 0 | 1 | 2 |
| R1 | 2024 vår | 38 | 33 | 0 | 0 | 0 | 0 | 1 | 4 |
| R1 | 2025 høst | 33 | 32 | 0 | 0 | 0 | 0 | 1 | 0 |
| R1 | 2025 vår | 39 | 38 | 0 | 0 | 0 | 0 | 1 | 0 |
| R1 | 2026 høst | 19 | 18 | 0 | 0 | 0 | 0 | 0 | 1 |
| R1 | 2026 vår | 26 | 26 | 0 | 0 | 0 | 0 | 0 | 0 |
| R2 | 2023 høst | 27 | 26 | 0 | 0 | 0 | 0 | 0 | 1 |
| R2 | 2023 vår | 32 | 28 | 0 | 0 | 0 | 1 | 2 | 1 |
| R2 | 2024 høst | 28 | 26 | 0 | 0 | 0 | 0 | 2 | 0 |
| R2 | 2024 vår | 25 | 24 | 0 | 0 | 0 | 0 | 0 | 1 |
| R2 | 2025 høst | 28 | 25 | 0 | 0 | 0 | 0 | 2 | 1 |
| R2 | 2025 vår | 32 | 32 | 0 | 0 | 0 | 0 | 0 | 0 |
| R2 | 2026 høst | 29 | 28 | 0 | 0 | 0 | 0 | 0 | 1 |
| R2 | 2026 vår | 38 | 37 | 0 | 0 | 0 | 0 | 0 | 1 |
| S1 | 2023 høst | 29 | 29 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1 | 2023 vår | 29 | 29 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1 | 2024 høst | 25 | 25 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1 | 2024 vår | 27 | 24 | 0 | 0 | 0 | 0 | 1 | 2 |
| S1 | 2025 høst | 32 | 27 | 0 | 0 | 0 | 0 | 4 | 1 |
| S1 | 2025 vår | 39 | 36 | 0 | 0 | 0 | 0 | 3 | 0 |
| S1 | 2026 høst | 26 | 24 | 0 | 0 | 0 | 0 | 0 | 2 |
| S1 | 2026 vår | 25 | 24 | 0 | 0 | 0 | 0 | 0 | 1 |
| S2 | 2023 høst | 27 | 25 | 0 | 0 | 0 | 0 | 1 | 1 |
| S2 | 2023 vår | 30 | 30 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 2024 høst | 23 | 23 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 2024 vår | 31 | 31 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 2025 høst | 33 | 33 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 2025 vår | 32 | 31 | 0 | 0 | 0 | 0 | 0 | 1 |
| S2 | 2026 høst | 39 | 39 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 2026 vår | 40 | 40 | 0 | 0 | 0 | 0 | 0 | 0 |
| **Sum** | | 2220 | 2150 | 0 | 0 | 1 | 1 | 26 | 42 |

## Slik kjøres benkene

Benkene ligger hos eieren, i `~/ATSeland/Pensumbase/arbeid/` (`skolecas-ndla/`, `skolecas-gap/` og `skolecas-eksamen/`), utenfor git. Fra roten av repoet:

```sh
cargo build -p setika-api --example rad_runner
R=$PWD/target/debug/examples/rad_runner
B=~/ATSeland/Pensumbase/arbeid
PY=$B/skolecas-ndla/.pixi/envs/default/bin/python

# NDLA og gap (gap bruker Python-miljøet til NDLA)
(cd $B/skolecas-ndla && SKOLECAS_RUNNER=$R $PY -I kjor.py saker/*.jsonl > resultat/<navn>/alle.jsonl)
(cd $B/skolecas-gap && SKOLECAS_RUNNER=$R $PY -I kjor.py saker/*.jsonl > resultat/<navn>/alle.jsonl)

# Eksamen, ett sett om gangen
(cd $B/skolecas-eksamen && for f in saker/*.jsonl; do
  SKOLECAS_RUNNER=$R .pixi/envs/default/bin/python -I kjor.py $f > resultat-<navn>/$(basename $f)
done)

# Telling per fag og årgang
python3 $B/skolecas-eksamen/oppsummer.py $B/skolecas-eksamen/resultat-<navn>/*.jsonl
python3 $B/skolecas-eksamen/oppsummer.py --fag $B/skolecas-ndla/resultat/<navn>/alle.jsonl
python3 $B/skolecas-eksamen/oppsummer.py --liste galt <resultatfiler>   # id-ene i én klasse
python3 $B/skolecas-eksamen/tabell.py [--aar] <resultatfiler>          # tabellene på denne siden
```

Gjennomgangen for hånd står i `skolecas-eksamen/triage.json`, med id, klasse, grunn og svaret som ble gjennomgått. `oppsummer.py` bruker den for alle tre benkene. Gap-benken har noen saker i to filer; tallene over teller hver sak én gang.

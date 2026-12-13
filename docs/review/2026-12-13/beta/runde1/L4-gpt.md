# L4, gjennomgang av betaversjonen

### L4-G-01: Histogrammet mister største observasjon
- Alvor: blokker
- Hvor: Regnearkets statistikkdialog og Histogram, bokmål
- Gjenskaping: Skriv 0.2 og 0.9 i A1 og A2. Marker A1:A2 og åpne statistikk for én variabel. Prøv også `Histogram({0.2,0.9},2)`.
- Observert: Motoren gir frekvensene 1 og 0. Beregnet siste grense er 0.8999999999999999. Dialogen bruker n = 2 og tegner bare én observasjon.
- Forventet: 1 og 1. Siste klasse inkluderer maksimum.
- Bevis: [kjørt] `cd /tmp/skolecas-beta-r1/L4-gpt && cargo run -q`, histogram_equal_width. [kode] crates/skolecas-num/src/lib.rs:61, stats.rs:215–233, crates/skolecas-geo/src/paths.rs:129, crates/skolecas-api/src/stats.rs:235–242, ui/src/components/SheetStatsDialog.tsx:55–69.
- Forslag: Sett yttergrensene direkte til minimum og maksimum. Test at summen av frekvensene alltid er n.
- Sikkerhet: høy

### L4-G-02: AntallHvis teller samme verdi som både lik og større
- Alvor: blokker
- Hvor: Regneark, bokmål
- Gjenskaping: Skriv `=0.1+0.2` i B1. Skriv `=AntallHvis(B1:B1;0.3)`, `=AntallHvis(B1:B1;">0.3")` og `=AntallHvis(B1:B1;"<=0.3")` i B2:B4.
- Observert: 1, 1 og 0. B1 lagres som 0.30000000000000004. Bare likhet og ulikhet bruker toleranse. Også `=1.2-1` telles både som lik 0.2 og mindre enn 0.2.
- Forventet: 1, 0 og 1. En observasjon på grensen skal bare telles i én av kategoriene mindre, lik og større.
- Bevis: [kjørt] `cd /tmp/skolecas-beta-r1/L4-gpt && cargo run -q`, Sheet::set. [kode] crates/skolecas-sheet/src/statistics.rs:23–31 og 47–59.
- Forslag: Bruk samme likhetsregel for alle sammenlikningene, både enkeltvis og i sorterte områder.
- Sikkerhet: høy

### L4-G-03: Observasjon på indre klassegrense havner i feil søyle
- Alvor: blokker
- Hvor: Histogram og regnearkets statistikkdialog, bokmål
- Gjenskaping: Kjør `Histogram({0.1,0.2,0.3,0.4},3)` eller åpne statistikk for disse fire cellene i én kolonne.
- Observert: Frekvensene blir 1, 2, 1. Den andre indre grensen beregnes til 0.30000000000000004. Dermed behandles 0.2 og 0.3 ulikt.
- Forventet: 1, 1, 2 for [0.1, 0.2), [0.2, 0.3) og [0.3, 0.4]. Dette avviket består selv om yttergrensene settes eksakt.
- Bevis: [kjørt] `cd /tmp/skolecas-beta-r1/L4-gpt && cargo run -q`, siste linje. [kode] crates/skolecas-num/src/stats.rs:212–233, crates/skolecas-api/src/stats.rs:235–242.
- Forslag: Håndter avrundingsfeil ved indre klassegrenser konsekvent i begge naboklassene. Test også observasjoner tydelig på hver side.
- Sikkerhet: høy

### L4-G-04: Kalkulatorens desimalvisning runder 9/8 til 1.12
- Alvor: viktig
- Hvor: Kalkulator, bokmål, to desimaler
- Gjenskaping: Velg to desimaler og be om desimalsvar på `9/8` og `107/40`.
- Observert: Tallformateringen gir 1.12 og 2.67. Det første er avrunding til nærmeste partall ved nøyaktig halvveis. Det andre skyldes flyttallsrepresentasjonen av 2.675.
- Forventet: 1.13 og 2.68 med [skoleregelen om å runde opp ved 5](https://www.ifingo.no/matematikkbank/tall/desimaltall-og-avrunding). Eksakt verdi er intakt.
- Bevis: [kjørt] `cd /tmp/skolecas-beta-r1/L4-gpt && cargo run -q`, number_text med 1.125 og 2.675. [kode] crates/skolecas-api/src/calculator.rs:45–48 og 223–230, crates/skolecas-api/src/format.rs:55–62 og 126–131, crates/skolecas-expr/src/format.rs:76–85.
- Forslag: Bruk desimalavrunding med skoleregelen, helst fra eksakt verdi når den finnes.
- Sikkerhet: høy for resultatet, middels for om skolenes regel er tilsiktet i appen.

**Dekket:** [kjørt] Regneark med blandede låste referanser, kopi og fyll ned, sirkel, divisjon på null, feil i Sum, Q1, Stdav og AntallHvis. Kumulative sannsynligheter for binomisk (20, 0.3 ved 5), hypergeometrisk (50, 15, 10 ved 3), Poisson (4 ved 2), standardnormal (1.5) og t (9 frihetsgrader ved 2) avvek under 5·10⁻¹⁵ fra SciPy 1.18.1. Tosidig t-test med snitt 12, s = 3, n = 10 og nullverdi 10 ga p = 0.06425885 og 95 % intervall [9.853929, 14.146071], som SciPy. RegLin, RegPoly, RegEksp, RegPot, RegLog, Histogram og Boksplott kjørt via gap_runner. Kvartilene 7 og 18 stemte med [Skolesagas eksempel med 11 observasjoner](https://www.skolesaga.no/statistikk/stat-1-3). Standardvisning av 2.5·10^-12 kontrollert. [kode] Begge diagramtypene i dialogen og grafikken. Pyodide bruker virtuelt filsystem (ui/src/python/worker.ts:215–236), sperrer varige nettleserlagre og begrenser fetch til eget opphav (sandbox.ts:10–38,79–84). Stopp sender SIGINT med delt minne og kan terminere workeren etter to sekunder (runner.ts:65,224–269).

**Ikke dekket:** Full parameterbredde, alle testtyper, samtlige regresjonsmodeller og store regneark.

**Ikke verifisert:** Visning på Windows og Mac, faktisk nett- og filtilgang i Pyodide og avbrudd av en kjørende uendelig løkke. Ingen e2e eller utviklingsserver i denne runden.

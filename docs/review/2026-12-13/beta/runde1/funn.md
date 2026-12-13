# Runde 1: felles funnliste

Grunnlaget er rapportene `L*-gpt.md` og `L*-claude.md`, krysskontrollene `kryss-*.md` og avgjørelsene i `../README.md` (loggen). Alvoret er det modellene ble enige om, eller det orkestratoren avgjorde. Funn med samme årsak står sammen. Detaljer og gjenskaping står i rapporten med samme ID.

Rettingsgrupper: hver gruppe rettes i én worktree. Den tar blokkerne først, deretter de viktige funnene. De mindre funnene tas med når de ligger i de samme filene.

## R-AVR: Avrunding (flettet 2026-12-13, Codex-review ren, NaN-funnet rettet)
| ID | Alvor | Funn |
|---|---|---|
| L4-C-1 = L4-G-04 | blokker | Halvveisverdier rundes ned ved valgt antall desimaler eller gjeldende siffer (`skolecas-expr/src/format.rs`) |

## R-STAT: Statistikk og regneark (flettet 2026-12-13 etter to GPT-runder; rest i gjenstar E24)
| ID | Alvor | Funn |
|---|---|---|
| L4-G-01 + L4-G-03 | blokker | Histogrammet mister største observasjon, og en observasjon på en indre klassegrense havner i feil søyle (`linspace` og eksakt sammenlikning) |
| L4-G-02 | blokker | `AntallHvis` teller samme verdi som både lik og større (`statistics.rs:23–31`) |
| L4-C-3 | viktig | `Histogram` kan ikke lage histogram fra klassegrenser med ulik bredde (pensum i 1P/2P/S1) |
| L4-C-2 | viktig | ≈ i CAS gjør desimalkoeffisienter om til store brøker |
| L4-C-4, L4-C-5 | mindre | Ugyldige parametre og `R2` med ett argument blir stående uregnet uten melding |
| L4-C-6 | mindre | `C:C` virker ikke i regnearket |
| L4-C-7 | mindre | Andelstesten har bare normaltilnærming, uten varsel |

## R-GEO: Grafikk og geometri (flettet 2026-12-13 etter to GPT-runder; L3-C-3 venter på brukeren (V4), L3-C-4 i E21, rest i E22)
| ID | Alvor | Funn |
|---|---|---|
| L3-C-1 | blokker | Falsk loddrett strek ved poler av like orden (`1/x²`) (`sample.rs`, `clip_segment`) |
| L3-G-1 | blokker | Avstand fra linjestykke til plan eller annet linjestykke blir 0 (forlengelsen brukes) |
| L3-G-2 | blokker | Skjæring utelater berøringspunktet mellom parabel og sirkel eller ellipse |
| L3-G-4 | viktig | Kryssende firkant får galt eller tomt areal uten forklaring |
| L3-C-2 | viktig | Flyttallsstøy vises som koordinater (`6.1·10^-17`) |
| L3-C-3 | viktig | `1e-8` leses som `1·e − 8` (også i CAS). **Åpen, venter på brukerens valg** (V1 i gjenstar.md): rettingen ble rullet tilbake fordi den endrer lagrede filer |
| L3-C-4 | viktig | Punkt på en funksjonsgraf, og tangent til en graf, mangler |
| L3-G-3, L3-G-5, L3-C-5, L3-C-6, L3-C-7 | mindre | Smal topp, toleranse ved tangering, villedende feilmeldinger, 3D-navn på blandet språk |

## R-CAS: CAS (rettet i grenen `t3/rett-r-cas-beta-runde1`, ikke flettet; rettingsrunde 1 og 2 etter review gjort (runde 2: knekkpunkter og fortegn i det stykkevise søket avgjøres eksakt): nullpunkter ved siden av abs-nullintervall, eksakt likhet i fortegnsskjemaet og mellom grensene, eksakte vilkår i `Bytt`; rest i gjenstar E33)
| ID | Alvor | Funn |
|---|---|---|
| L2-G-1 | blokker | `Løs(x/x=1)` og lignende gir hele intervallet, fordi definisjonsmengden blir borte (`candidates.rs:556`) |
| L2-G-2 (+ L2-G-3 viktig) | blokker | En tallfølge mot e faller til 1, og differansekvotienten for sinus får feil fortegn, fordi vakten mot upresise desimaltall bare måler summer (`numeric.rs`) |
| L2-C-1 | blokker | `Løs` på sumlikninger gir et negativt eller ikke-helt antall ledd |
| L2-C-12 | blokker | En logaritme med ugyldig grunntall gir falsk løsning (`log(-2, x) = 2` → `x = 4`) |
| L2-C-6 | viktig | `Bytt` viser en løsning selv når betingelsen blir usann |
| L2-C-13 | viktig | En ulikhet med sum av absoluttverdier sier «uendelig mange løsninger» når ingen x passer |
| L2-C-2 | viktig | `Numerisk` av store tall viser et annet heltall |
| L2-C-3 | viktig | I gradmodus gis ikke-standardvinkler som `asin(2/3)`, uten grader |
| L2-C-4 | viktig | `Løs` med intervall gir opp på standardlikninger med dobbel vinkel |
| L2-C-5 | viktig | Polynomdivisjon med parameter gir en feilmelding som ikke stemmer |
| L2-G-4, L2-C-7–11 | mindre | Gradtegn i lister, `abs` av komplekse tall, `Arg` i grader, grenser bare som ≈, «Hvis»-melding, `x 2^x` |

Status i grenen [kode]: alle blokkere og viktige funn er rettet, med tester i `crates/skolecas-cas/tests/beta_r1.rs` og `crates/skolecas-api/tests/beta_r1_cas.rs`. Av de mindre er L2-G-4 og L2-C-7 rettet. Utelatt: L2-C-8 (`Arg` må inn i gradgrensen i `skolecas-geo/src/angles.rs`), L2-C-9, L2-C-10 og L2-C-11 (andre filer), og `e^(iπ)` fra L2-C-7. Kjente rester etter rettingene står i E33 i `docs/gjenstar.md`.

## R-FIL: Filer og sikkerhetskopi (flettet 2026-12-13 etter review og én GPT-kontroll; L5-C-4 i E25, rest i E26)
| ID | Alvor | Funn |
|---|---|---|
| L5-G-1 | blokker | Lagring overskriver en nyere versjon av fila uten varsel (`files.rs:107–122`) |
| L5-C-1 = L5-G-2 | viktig | To vinduer eller økter deler én sikkerhetskopi og sletter hverandres |
| L5-C-5 | mindre | Etterlatte `.skcas-*.tmp`-filer ryddes aldri (synlige i OneDrive) |
| L5-C-6 | mindre | CSV fra norsk Excel leses som Latin-1 |
| L5-C-4 | mindre | Lange avhengighetskjeder gjør åpning kvadratisk treg (henger sammen med E10) |
| L5-G-3 | mindre | Et delvis skadet arkiv åpnes med tomt Python-program |

## R-UI: UI, Windows og PDF (flettet 2026-12-13 etter review og én GPT-kontroll; L1-C-07/09 er produktvalg, L1-C-08 delvis, L1-C-10–15 ikke rettet)
| ID | Alvor | Funn |
|---|---|---|
| L1-C-01 | viktig | Startvinduet (1200 × 780) er høyere enn skjermen på vanlige lærer-PC-er |
| L1-C-02, L1-C-03 (+ L1-G-1 mindre) | viktig | Kalkulatoren og CAS-loggen krymper til 0–2 rader ved 125–150 % skalering |
| L1-C-05 | viktig | PDF-forhåndsvisningen viser til «○»-merker som står i et lukket panel |
| L1-G-2 | viktig | PDF-hjelpen lover at utelatte rader blir borte, men vedlagt logg tar med alle |
| L1-C-06 | viktig | Grader/Radianer i kalkulatoren endrer hele dokumentet |
| L5-C-2 = L5-G-4 | mindre | PDF-feil er hardkodet på bokmål |
| L5-C-3 | mindre | En hengende utskrift blokkerer PDF til appen startes på nytt |
| L1-G-3, L1-G-4, L1-C-07–15 | mindre | Ikonknapper, ordbruk, PDF-skrift, tomme tilstander, «rate», meldingen etter eksport, linjebrudd i 3D |

## Til brukeren (produktvalg)
- **L1-C-04:** Skal lærere kunne skrive oppgavetekst i dokumentet? I dag går det bare som en rad i anførselstegn, og `a) Løs likningen` gir en villedende feil. Orkestratoren foreslår at feilmeldingen rettes i R-UI, og at selve funksjonen legges fram for brukeren. **Brukerens valg 2026-12-13: nei, ikke viktig.** Bare feilmeldingen rettes (R-UI).
- **L3-C-3 / V4:** **Brukerens valg 2026-12-13:** tierpotens skrives som 10^n, med støtte for e-notasjon. Bygges som B18 i `docs/gjenstar.md`.

## Telling
12 blokkere (avrundingen telt én gang), omtrent 25 viktige og omtrent 35 mindre funn.

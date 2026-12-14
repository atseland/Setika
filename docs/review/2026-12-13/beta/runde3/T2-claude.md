# T2-claude: lage en prøve eller et undervisningsopplegg (runde 3)

Commit a80c35b1 (HEAD 4892a842 er bare docs). Reviewer: T2-claude. Bare lest og kjørt motoren; ingen kodeendring.

Flyten jeg fulgte: en lærer lager en 1T/R1/S1-prøve med fire oppgaver (funksjonsdrøfting, trekant og vinkler, regneark med regresjon, sannsynlighet), skriver løsningsforslaget i CAS, tegner graf og konstruksjon, legger ved regneark og logg, setter topptekst, lagrer, åpner på nytt og ser på det `delivery_view` gir til PDF-sidene.

Verktøy:
- `gap_runner` (`cargo run -q -p skolecas-api --example gap_runner`) for CAS-radene. Den setter vinkelenheten til radianer eller grader, ikke til «Standard» som er standard i appen (`crates/skolecas-api/examples/gap_runner.rs`, `settings.rs:47`).
- For hele flyten (oppgaver, `answer_set`, `delivery_*`, lagre/åpne, Standard-modus) en kladdbinær «t2runner» som sender JSONL `{cmd, args}` til `skolecas_api::rpc::call_guarded` / `call_file`. Kilden ligger i `/tmp/skolecas-beta-r3/T2-claude/runner/`; binæren er slettet igjen fra repoets `target/`. Bygges med `CARGO_TARGET_DIR=/tmp/...` om den trengs.
- Alle inndata og utdata: `/tmp/skolecas-beta-r3/T2-claude/*.jsonl` og `*.out` (flow1 til flow8 er t2runner, resten gap_runner).

## Blokker

### T2-C-1: et navn definert uten `(x)` og brukt som funksjon ganges i stedet for å kalles, uten melding
- Alvor: blokker
- Utløses: vanlig bruk
- Flyt: løsningsforslag i CAS. Læreren definerer den deriverte eller en regresjonsmodell med et kort navn (`g := Deriver(f)`, `p := RegEksp(...)`, `f := x^2 + 1`) og bruker den videre som `g(x)` / `p(10)`, slik man gjør på papiret og i andre verktøy.
- Gjenskaping (gap_runner, radianer, `def.jsonl`, `def2.jsonl`, `reg.jsonl`):

  | Inndata | Svar fra SkoleCAS | Riktig |
  |---|---|---|
  | `f(x):=x^3`, `g:=Deriver(f)`, `Løs(g(x)=12)` | `x = cbrt(4)` | `x = -2 ∨ x = 2` |
  | samme, `g(2)` | en ny graf `h(x) = 6x²` | 12 |
  | `g:=f'(x)` eller `g:=Deriver(f(x))`, så `Løs(g(x)=12)` | `x = cbrt(4)` | ±2 |
  | `p:=RegEksp({(0,1200),(2,1450),(4,1760),(6,2110)})`, `p(10)` | `≈ 12013.48053·1.098936035^x` | ≈ 3085.98 |
  | samme, `Løs(p(x)=3000)` | `x ≈ 2.0567535142` | x = 9.700487733 (som med `p(x):=`) |
  | `f:=RegLin({(1,2),(2,4.1),(3,5.9)})`, `Løs(f(x)=20)` | `x = -3.228306746 ∨ x = 3.177024695` | x ≈ 10.2 |
  | samme, `f(10)` | `≈ 19.5x + 1` | 19.6 |
  | `f:=x^2+1` (eller `f=x^2+1`), `Løs(f(x)=10)` | `x = 2` | ±3 |
  | samme, `f(3)` | `= 3x²+3` | 10 |

- Observert: `g(x)` leses som `g·x`, og raden står med `=` eller `≈` og status ok, uten melding. Det eneste signalet er at inndata vises omskrevet (`inputViewLatex` `Løs(g x = 12)`, `g \cdot 2`), og det samme står i PDF-raden. Med `g(x) := Deriver(f)`, `p(x) := RegEksp(...)` eller `RegEksp(...)` uten navn (som da heter `f(x)`) blir alle svarene riktige.
- Forventet: enten et kall (verdien er et uttrykk i x), eller en feilmelding som sier at `g` ikke er en funksjon og viser `g(x) := …`.
- Bevis: [kjørt] `cargo run -q -p skolecas-api --example gap_runner < /tmp/skolecas-beta-r3/T2-claude/def2.jsonl` (og `def.jsonl`, `reg.jsonl`); [kode] `crates/skolecas-expr/src/lexer/context.rs:113-136` (`is_function`/`is_variable`: et navn registrert som variabel foran `(` blir et produkt); [kode] `crates/skolecas-geo/src/symbolic/evaluator.rs:295` har allerede `msg!("fn.notFunction", name)` («{name}» er ikke en funksjon). LIMITATIONS.md:202-206 omtaler bare en bokstav med tall foran en parentes (`K0 (1 + r/100)^n`) som ikke er en definert funksjon, ikke et navn som er definert som et uttrykk i x. Ikke funnet i gjenstar.md eller de to funn.md (grep `notFunction`, `ganges`, `implisitt`). Til sammenligning gir `t := Tangent(1, f)`, `t(3)` en feilmelding.
- Fantes før runde 2: `lexer/context.rs` er ikke endret i `e0e2b101..a80c35b1`; endringene i `lexer/mod.rs` og parseren gjelder e-notasjon (B18), ikke kall mot produkt.
- Forslag: når et navn er definert som en variabel hvis verdi inneholder den frie variabelen x og står rett foran `(`, gi `fn.notFunction` med hintet «skriv g(x) := …» (minste retting), eller les det som et kall.
- Sikkerhet: høy

## Viktig

### T2-C-2: i et nytt dokument står vinkler i CAS-raden og PDF-en i radianer uten enhet, mens figuren viser grader
- Alvor: viktig (grenser mot blokker: tallet ser ut som et svar, og eleven/læreren ser grader i figuren ved siden av)
- Utløses: vanlig bruk
- Flyt: oppgave 2, trekant. Nytt dokument, vinkelenhet «Standard» («radianer i uttrykk, vinkelobjekter vist i grader»).
- Gjenskaping (t2runner, `flow3.jsonl`): `A=(0,0)`, `B=(6,0)`, `C=(2,3)` i CAS, så `Vinkel(B,A,C)` og `Vinkel(C,A,B)`; også `Vinkel(u,v)` for to vektorer.
- Observert: CAS-raden gir `α ≈ 0.9827937232` og `β ≈ 5.300…`, uten enhet. Det samme objektet har `decimalValue` `56.30993247°` (og 303.69° for β), og figuren viser grader. I gradmodus gir de samme radene `α = 56.30993247°`. Den levende CAS-raden viser motorens resultatlinjer, ikke `decimalValue` (grep i `ui/src/components`: `decimalValue` brukes bare i `generated/dto.ts` og `selftest/run.ts`).
- Forventet: vinkelrader i grader også i Standard. [docs] `docs/ARCHITECTURE.md:853-854`: «`standard` regner i radianer og viser målte vinkler i grader». V5 i `docs/en-flate.md:43` («Vinkel vises i radianer (1.5708), ikke 90°») ble rettet bare for gradmodus: testen `an_angle_from_the_tool_reads_in_degrees` i `crates/skolecas-api/tests/cas_tool_rows.rs` setter `AngleUnit::Degrees` først. I standardinnstillingen står V5-problemet altså igjen, også for raden fra vinkelverktøyet (utledet fra koden, ikke kjørt). Ingen test eller notat i gjenstar.md eller funn.md sier at radianer i Standard er valgt.
- Bevis: [kjørt] t2runner `flow3.jsonl` / `flow3.out`; [kode] `crates/skolecas-api/src/cas_rows.rs:4329` (`in_degrees` slår bare til med `c.degrees()`), `crates/skolecas-api/src/settings.rs:122` (`set_degrees(self.angle_unit == AngleUnit::Degrees)`), `settings.rs:47` (Standard er standard).
- Fantes før runde 2 (`in_degrees` kom i a3364258, «vinkelrader står i grader i gradmodus (V5)»).
- Forslag: la `in_degrees` gjelde for vinkelrader også når enheten er Standard (vinkelobjekter vist i grader).
- Sikkerhet: høy for motoren; middels for hvordan raden ser ut i appen (ikke sett, se «Ikke verifisert»).

### T2-C-3: sannsynlighetspanelet kommer verken med i besvarelsen eller i PDF-en
- Alvor: viktig
- Utløses: vanlig bruk (S1)
- Flyt: oppgave 4. Læreren regner P(X ≥ 8) eller P(3 ≤ X ≤ 6) i sannsynlighetspanelet og vil ha det i løsningsforslaget.
- Gjenskaping: lag en oppgave, regn i sannsynlighetspanelet, åpne besvarelsen og se på vedleggene og PDF-en.
- Observert: vedleggene er bare «Regneark» og «Python-kode». `delivered` tar med CAS-rader, figur, regneark, Python og logg, ingenting fra panelet. Panelet viser «Kommando: …» som ren tekst, uten knapp for å sette den inn i CAS, og bare for venstre intervall; for høyre og tosidig intervall finnes ingen kommando å kopiere.
- Forventet: en vei fra panelet til PDF-en, enten som vedlegg eller som en CAS-rad.
- Bevis: [kode] `crates/skolecas-api/src/delivery.rs:113-180` (`delivered`; `computed_in_answer` fra runde 2, `probability.rs:987`, gjelder fordelingskall i CAS-svaret, ikke besvarelsen), `ui/src/components/AnswerPanel.tsx` (vedleggene), `ui/src/components/ProbabilityDistribution.tsx:528-534` (kommandoen som tekst); [docs] `docs/besvarelse.md` B9 nevner 3D, regneark og Python, ikke sannsynlighet. I CAS virker `Binomisk(n,p,k,sann)`, `Sum(Binomisk(…;k…))`, `Normal` og `Hypergeometrisk` riktig også med variabler ([kjørt] `prob.jsonl`, `prob2.jsonl`).
- Fantes før.
- Forslag: «Sett inn i CAS» for alle tre intervalltypene (minst), så resultatet havner i en rad som kan merkes for besvarelsen. Kan være et produktvalg; i så fall bør det stå i gjenstar.
- Sikkerhet: høy (kode); middels om det er bevisst.

### T2-C-4: `Vektor((a,b))` gir en vektor som ikke kan brukes i skalarprodukt eller lengde
- Alvor: viktig
- Utløses: vanlig bruk (R1)
- Flyt: R1-oppgave om vektorer. Læreren skriver `u := Vektor((3,4))`, `v := Vektor((4,-3))`, så `u*v` og `abs(u)`.
- Gjenskaping (gap_runner, rent dokument, `vek4.jsonl`): de fire radene over.
- Observert: raden `u := Vektor((3,4))` viser `(3, 4)` uten `u =`. `u*v` og `abs(u)` gir «Forventet et uttrykk, ikke et punkt.» Med `z := Vektor(O,P)` og `v := Vektor((2,-1))` feiler det samme ([kjørt] `vek3.jsonl`).
- Forventet: som `u := Vektor(A,B)` og `u := (3,4)`, som begge gir `u*v = 0` og `abs(u) = 5` ([kjørt] `vek3.jsonl`, `vek2.jsonl`).
- Bevis: [kjørt] `cargo run -q -p skolecas-api --example gap_runner < /tmp/skolecas-beta-r3/T2-claude/vek4.jsonl` (og `vek3.jsonl`). `a := Vektor((1,2))`, `2a` gir dessuten en ny vektor `w = (2, 4)` i stedet for `(2, 4)` på raden. Ikke funnet i gjenstar.md, runde1/funn.md eller runde2/funn.md (grep `Vektor(`).
- Regresjon eller ikke: ikke sjekket mot e0e2b101 (runde 2 endret `skolecas-geo`, blant annet `geom.rs` og `tests/lists_vectors.rs`).
- Forslag: la `Vektor(punkt)` gi samme objekt som `Vektor(O, punkt)`, med navnet på raden.
- Sikkerhet: høy for at det feiler; middels for årsaken (ikke sporet i koden).

### T2-C-5: feilstavet eller ukjent kommando skrives tilbake med `=` og status ok
- Alvor: viktig
- Utløses: vanlig bruk
- Flyt: løsningsforslag i CAS. Læreren skriver flertall eller et nærliggende navn: `Nullpunkter(f)`, `Toppunkter(f)`, `Vendepunkter(f)`, `Ekstrempunkt(f)`, eller `Funksjon(f, 0, 2)` for å begrense definisjonsmengden.
- Gjenskaping (gap_runner, `typo.jsonl`, `echo.jsonl`): `f(x):=x^3-3x`, så radene over, og `Tull(x, 2)` og `Areal(t1)` når `t1` ikke finnes.
- Observert: status ok og `= Nullpunkter(x^3 - 3*x)`, `= Funksjon(x^3 - 3*x, 0, 2)`, `= Tull(x, 2)`, `= Areal(t1)`, uten melding. I en PDF ser det ut som et svar som er regnet ut. (`Derivert(f)` virker som alias.)
- Forventet: «Ukjent kommando «Nullpunkter»» og helst et forslag (`Nullpunkt`). Koden finnes: `cas.unknownCommand` med teksten «Ukjent kommando «{name}».».
- Bevis: [kjørt] `cargo run -q -p skolecas-api --example gap_runner < /tmp/skolecas-beta-r3/T2-claude/typo.jsonl`; [kode] feilkoden finnes (`crates/skolecas-cas/src/command/mod.rs:359-360`, `ui/src/i18n/errors/nb.json:213`), men jeg har ikke sporet hvor CAS-raden lar et ukjent kall stå. Det kan følge av at udefinerte funksjoner står som symboler (jf. `g(a)` i LIMITATIONS.md:199). Liten forbokstav er ikke prøvd.
- Regresjon eller ikke: ikke sjekket mot e0e2b101.
- Forslag: et kall med stor forbokstav som verken er i `COMMANDS` eller definert av brukeren, bør gi `cas.unknownCommand` (med nærmeste kommando som forslag) i stedet for å stå uregnet med `=`.
- Sikkerhet: høy for oppførselen; lav for at ingen bevisst regel står bak.

## Mindre

- T2-C-6 (vanlig bruk, 1T/R1): `g(x) := (2x+1)/(x-3)`, `Asymptote(g)` gir «Asymptote» forventer et kjeglesnitt, fikk «g», som er en funksjon. Det stemmer med hjelpeteksten («Asymptotene til en hyperbel.», `crates/skolecas-api/src/commands_help/registry.rs:1815-1818`), men meldingen peker ikke til veien som virker (`Grense(g(x); ∞)` gir 2, nevneren lik null gir 3). [kjørt] `ggb.jsonl`
- T2-C-7 (vanlig bruk): tre tekster viser fortsatt til «Utforsk», som er borte: `error.tool.drawnInGraphics` «Skriv den i Utforsk.» (`ui/src/i18n/errors/nb.json:740`, også nn/en) og hjelpetekstene for Nullpunkt og Terrassepunkt (`crates/skolecas-api/src/commands_help/registry.rs:352-353, 408-409`). Samme slags som L2-C-10 (E33), men andre steder. [kode]
- T2-C-8 (vanlig bruk): `Løs(x^2=4, x)` (komma, slik mange er vant til) gir «De ukjente skrives etter semikolon: «Løs(a x + y = 2, x - y = 0; a, x, y)»», et eksempel om likningssystem, ikke lærerens egen rad slik `Integral`, `Grense` og `Bytt` gjør. [kjørt] `m.jsonl`
- T2-C-9 (vanlig bruk): `NLøs(f(x)=0, x=2)` (startverdi) gir «Numerisk løsning krever like mange likninger som ukjente (høyst tre).», som ikke sier hva som er galt. [kjørt] `m.jsonl`
- T2-C-10 (vanlig bruk): `RegEksp(A2:B5)` i CAS gir «Forventet «)», men fant «:».»; meldingen sier ikke at celleområder ikke går i CAS, eller at «Bruk» i regresjonspanelet er veien (den virker, `RegressionPanel.tsx`). [kjørt] `m.jsonl`
- T2-C-11 (vanlig bruk): PDF-figuren for en vekstmodell (`f(x):=2000*1.05^x`, `K(t):=12000*0.85^t`) er tomme akser [-10, 10] når læreren ikke har zoomet grafikken; «Tilpass» i Juster gir det samme. Med utsnittet satt til x −2..20, y −500..6000 vises grafen. [kjørt] t2runner `flow7.jsonl`, `flow8.jsonl`; [kode] `crates/skolecas-api/src/answers.rs` (`fitted()` faller tilbake til `views.graphics.viewport` uten særpunkter).
- T2-C-12 (vanlig bruk): i lærerens eget løsningsforslag står «(ikke besvart)» under hver deloppgave uten svar, og det kan ikke slås av. [kode] `ui/src/components/DeliveryPages.tsx:152`

## Kontroller som var i orden

- Hele flyten i t2runner `flow2.jsonl`: fire oppgaver med deloppgaver, svar per bokstav, topptekst, logg vedlagt, `delivery_view`, lagre til `prove.skcas`, omstart, åpne, `delivery_view`. Etter åpning var innholdet likt; bare objekt-id-ene var nye (ikke sammenlignet med normaliserte id-er, bare lest).
- Regnearkvedlegget viser beregnede verdier (1320, snitt 1630), ikke formler.
- Funksjonsdrøfting: `Løs(f'(x)=0)`, `Ekstremalpunkt`, `Vendepunkt`, `Tangent(0,f)`, `Integral(f(x);0,3) = 39/4`, `Grense(g(x);∞)`. Likninger: trig-likninger i grader, ulikheter, likningssett, `Faktoriser`, `Polynomdivisjon`, ln- og e-likninger. `nCr`, fakultet, `Binomisk`, `Normal`, `Hypergeometrisk` med og uten variabler.
- `Integral(f(x),0,3)` og `Grense(…,2)` med komma gir en god melding med lærerens egen rad.
- Rettingene fra runde 2 nær flyten (`delivery.ts` onUnsentEdits, `probability.rs` `computed_in_answer`/`parameter_error`): variantene jeg prøvde i motoren virket.

## Dekket

CAS-radene i en 1T/R1/S1-prøve (funksjonsdrøfting, likninger, regresjon, vektorer, vinkler, sannsynlighet) i radian-, grad- og Standard-modus; oppgaver og deloppgaver; svar per bokstav; `delivery_view` med figur, regneark og logg; lagre og åpne `.skcas`; utsnittet til PDF-figuren.

## Ikke dekket

Verktøyklikk i grafikken, Python-vedlegget, 3D, nn- og en-tekstene, selve PDF-utskriften (`src-tauri/src/pdf.rs`) og hvordan sidene brytes, webappen og Windows.

## Ikke verifisert (trinn for orkestratoren i den ekte appen)

1. T2-C-2: nytt dokument, Standard. Skriv `A=(0,0)`, `B=(6,0)`, `C=(2,3)`, `Vinkel(B,A,C)` i CAS. Se om raden viser 0.98 eller 56.31°, og hva som står i PDF-en for raden når den er merket for besvarelsen.
2. T2-C-1: `f(x):=x^3`, `g:=Deriver(f)`, `Løs(g(x)=12)`. Se om raden er grønn med `x = ∛4`, og om omskrivingen `g·x` er synlig nok til at en lærer stusser.
3. T2-C-3: regn P(X ≥ 8) i sannsynlighetspanelet, lag PDF av besvarelsen og se at det ikke er med; se om det finnes en vei til CAS for høyre og tosidig intervall.
4. T2-C-11: `f(x):=2000*1.05^x` uten å zoome, merk raden med figur, se PDF-figuren.
5. T2-C-5: `Nullpunkter(f)` i appen; se om autofullføring eller annet i UI varsler om ukjent kommando.
6. Windows: ikke prøvd. Ingen av funnene er plattformavhengige ut fra koden.

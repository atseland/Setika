# T4: regresjoner fra runde 2 (Claude Opus)

Main: `a80c35b1`. Diffen som er gjennomgått: `e0e2b101..a80c35b1`, det vil si B18 (tierpotens), R2-CAS, R2-GEO, R2-WEB, R2-STAT og R2-UI.

**Metode.** Jeg bygde `gap_runner` to ganger: én gang på `a80c35b1` (`target/debug`) og én gang på `e0e2b101`, fra `git archive` i `/tmp/skolecas-beta-r3/T4-claude/old` med egen `CARGO_TARGET_DIR`. Rundt 300 vanlige CAS-rader (1T, R1, R2, S1 og S2) ble kjørt gjennom begge, og hver rad ble sammenlignet (`/tmp/skolecas-beta-r3/T4-claude/scripts/cmp.py`, saker i `b1.txt`–`b13.txt`). «Gammel» betyr `e0e2b101` (før runde 2), «ny» betyr `a80c35b1`. UI-, web- og Tauri-endringene er bare lest.

## Blokkere

### T4-C-1: `Bytt` med parameterverdien der formelen ikke gjelder, gir «ingen løsning» (`{}`)
- Alvor: blokker
- Utløses: vanlig bruk
- Flyt: læreren drøfter en likning med parameter. Et typisk R1- eller 1T-eksempel er «for hvilke k har kx² + 4x + k = 0 nøyaktig én løsning?». Læreren løser generelt og setter inn verdier med `Bytt`, også k = 0, som er selve poenget i slike oppgaver.
- Gjenskaping (CAS, eksakt modus):
  - Rad 1: `Løs(k*x^2+4x+k=0; x)`. Rad 2: `Bytt($1; k=0)`.
  - Rad 1: `Løs(a*x^2+2x+1=0; x)`. Rad 2: `Bytt($1; a=0)`.
  - Rad 1: `Løs(k*x^2-2x+1=0; x)`. Rad 2: `Bytt($1; k=0)`.
  - Rad 1: `Løs(a*x=b; x)`. Rad 2: `Bytt($1; {a=0, b=0})`.
- Observert: alle gir `= {}` (LaTeX `\{\}`), altså ingen løsning.
- Forventet: henholdsvis `x = 0`, `x = -1/2`, `x = 1/2` og alle x. Raden `Løs(Bytt(f(x); k=0)=0; x)` gir riktig `x = 0`. Gammel gav `cas.undefined` («ikke definert»), som er en feil, men ikke et galt svar.
- Årsak [kode]: `Løs` gir bare den generelle formelen med vilkåret `k ≠ 0 og 16 − 4k² ≥ 0` på hver gren. Grenen k = 0 tas ikke med. Rettingen av L2-C-6 avgjør vilkårene før verdien regnes ut, i `excluded` og `Expr::List`-grenen i `map_parts`, `crates/skolecas-cas/src/lib.rs:132` og `:206`. Er vilkåret usant, faller grenen bort. Da behandles et vilkår for at formelen gjelder (`k ≠ 0`) likt med et vilkår for at det finnes løsninger (`16 − 4k² ≥ 0`). For k = 3 er `{}` riktig. For k = 0 er det galt. Rettingen virker når løseren selv gir grenen `{} når a = 0`, som i `Løs(a*x=1; x)`, `Løs((a-1)*x=a+1; x)` og `Løs(m*x+2=3x-1; x)`. Det er de tilfellene testen `beta_r2_cas.rs:132` dekker.
- Bevis: [kjørt] `python3 scripts/cmp.py b11.txt` og `b12.txt`, ny mot gammel. [kode] `crates/skolecas-cas/src/lib.rs:132–147` og `:206–213`.
- Regresjon fra runde 2 (R2-CAS, L2-C-6). Det beslektede punktet E35 (2) i `gjenstar.md` gjelder `a = b = 0` i `a x² + b x = 0`, som fantes på main. Dette punktet er nytt: k = 0 i en vanlig andregradslikning med parameter.
- Forslag (F2): når alle grenene faller bort på et `≠`-vilkår, og ingen gren har det motsatte `=`-vilkåret, gi en feilkode som før, helst en tydelig melding som «Løs likningen på nytt med k = 0». Ikke `{}`. Ny løserlogikk trengs ikke.
- Sikkerhet: høy

### T4-C-2: `Vinkel` mellom to linjestykker eller stråler gir supplementvinkelen
- Alvor: blokker (galt svar som ser riktig ut). Hvor ofte lærere bruker formen, er usikkert, se Sikkerhet.
- Utløses: vanlig bruk
- Flyt: læreren eller eleven vil ha vinkelen mellom to sider i en trekant og skriver `Vinkel` med de to linjestykkene (eller strålene) fra samme hjørne.
- Gjenskaping (gradmodus): `A:=(0,0)`, `B:=(4,0)`, `C:=(-2,3)`, `s:=Linjestykke(A,B)`, `t:=Linjestykke(A,C)`, `Vinkel(s,t)`. Det samme med `Stråle(A,B)` og `Stråle(A,C)`.
- Observert: `α ≈ 56.30993247°` for både linjestykkene og strålene. `Vinkel(B,A,C)` gir `123.6900675°`.
- Forventet: `123.69°`, vinkelen mellom sidene i hjørnet A. Alternativt en feilmelding, slik gammel gav (`geo.arguments`, «tre punkter»).
- Årsak [kode]: L3-C-7 skulle gi vinkelen mellom to *linjer* (0°–90°). `straight()` i `crates/skolecas-geo/src/expression.rs:79` gjelder alt med `as_linear()`, altså også linjestykker og stråler. For dem tar `angle.min(π − angle)` (`expression.rs:165–170`) den spisse vinkelen også når vinkelen mellom dem er stump. For to linjer er 56,3° riktig.
- Bevis: [kjørt] `python3 scripts/cmp.py b13.txt`, med saker i radian- og gradmodus. [kode] `crates/skolecas-geo/src/expression.rs:79`, `:131–137` og `:165–170`.
- Regresjon fra runde 2 (R2-GEO, L3-C-7). Før ga formen en feilmelding.
- Forslag (F2): bruk `min(θ, π − θ)` bare når begge er `Linje`, og avvis linjestykker og stråler som før (`expect.angle`). En stråle har retning, så for den kunne vinkelen også regnes uten `min`, men avvisningen er den minste endringen.
- Sikkerhet: høy på at svaret er galt. Middels på hvor ofte en lærer bruker `Vinkel(linjestykke, linjestykke)` i stedet for tre punkter eller vinkelverktøyet. Ved en spiss vinkel blir svaret riktig, så feilen synes bare i stumpe hjørner.

## Viktige

Ingen.

## Mindre

- T4-C-3 (vanlig bruk, B18): `2e-1` gir `1/5` og `2e+1` gir `20`, mens gammel ga `2e − 1` og `2e + 1`. `f(x):=x^2-2e+1` blir `x^2 − 20`. Dette følger brukerens valg B18 og `docs/inntasting.md`, og inndatafeltet viser `2·10^{-1}`. En elev som skriver «2e − 1» uten mellomrom (R2, svar med e), får likevel et annet tall uten varsel. [forslag] En merknad på raden når e-notasjon er lest. [kjørt] `b1.txt`.
- T4-C-4 (vanlig bruk): `sheet.csvCommaColumns` kommer også for en vanlig CSV med to kolonner med heltall og uten overskrift, også regnearkets egen eksport (`1,2` per linje). Meldingen vises i feilfeltet (`setSheetProblem`), selv om innlesingen er riktig. [kode] `crates/skolecas-api/src/sheet/edit.rs:258` og `ui/src/components/SheetPanel.tsx:120`.
- T4-C-5 (vanlig bruk): i numerisk modus viser `Løs(x^3-2x-5=0)` 12 sifre (`2.09455148154`), mens gammel viste 10 (`2.094551482`). Det kommer trolig av at nivået `Rounded` ikke rundes på nytt. Svaret er ikke galt. [kjørt] `b7.txt`.
- T4-C-6 (vanlig bruk): i numerisk modus gir `RegLin(punkter)` nå `g(x) = 1.9*x + 0`, mens gammel ga `19*x/10`. `+ 0` fantes fra før i eksakt modus. [kjørt] `b2.txt`.

## Sjekket uten funn (endret oppførsel som er tilsiktet eller riktig)

[kjørt] mot gammel, med samme saksfiler:
- **Summer:** `Løs(Sum(1000*1.05^k; k, 0, n-1)=20000; n)` gir nå `cas.countNotWhole`, med en melding som peker til ulikheten, mens gammel ga `n = 14.2`. Det er L2-G-1 som virker: n er antallet ledd. Ulikheten gir `n ≥ 14.21`.
- **Fordelinger:** `Binomial`, `Normal`, `Sum` og `Zip` med variabler og egne funksjoner regnes nå ut, med riktige verdier. Feil parametere gir `prob.p` og `prob.sigmaPositive`.
- **Gradmodus:** forskrifter med desimaltall (`1.5sin(30x)+2`, `2.5cos(2x)+1`, `0.5x+sin(x)`) står nå uten de lange brøkene. Deriverte, integraler og tangenter er regnet etter for hånd og stemmer (for eksempel `π·0.25·cos(30x)`, `−0.08726646262·sin(2x)` og tangenten i 30).
- **≈ mot =:** `≈` på avrundede svar (`Numerisk(1/3)`, `c:=1/3+0.6`, toppunkt med desimaltall) er riktig. Rader med eksakte desimaltall (`K(x):=0.02x^2+15x+3000`, `0.1*3`) har fortsatt `=`.
- **Null i numerisk modus:** typiske tilfeller (`sin(π)`, `cos(90)` i grader, `Integral(sin(x); 0, 2π)`, `f'(1)`) gir `≈ 0`, ikke `cas.unreliableDecimal`.
- **Skjæring:** like grafer (`(x+1)^2` mot `x^2+2x+1`, `0.5x+1` mot `x/2+1`) gir `geo.sameGraphs`. Vanlige skjæringer med linje, sirkel med desimalradius og funksjon med definisjonsmengde gir som før. `Areal(Mangekant(A,B,C,A))` gir 6.
- **Likningssystem, ulikheter og abs-likninger:** ingen endring i svarene. Systemet med brøken har nå `når y ≠ 2`.

## Dekket

- [kjørt] Omtrent 300 CAS-rader, ny mot gammel: eksponentialfunksjoner og e, renteregning, desimaltall og ≈, store og små tall, gradmodus (løsning, derivasjon, integral, tangent, ekstremalpunkt), summer og rekker, binomisk fordeling og normalfordeling med variabler, regresjon, sentral- og spredningsmål, likningssystemer, ulikheter, abs-likninger, `Bytt` med parametere, `NLøs`, skjæring med linje, sirkel og definisjonsmengde, like grafer, mangekant og areal, og `Vinkel` med punkter, vektorer, linjer, linjestykker og stråler.
- [kode] Lest i diffen: `cas_rows.rs` (≈-merking, fordelinger, gradmodus, `left_as_written`), `format.rs` (`small_in_powers`, `rounded_whole_in_powers`), `angles.rs`, `numeric.rs`, `lib.rs` (Bytt-grenene), `budget.rs` og `Approximation`, `geom.rs` (`sin_cos`, `crosses_itself`), `graph.rs` (`coincide`, `overlap`, `coarse`), `input.rs`, `paths.rs` (histogram), `stats.rs` (histogramtoleranse), CSV (`edit.rs`, `sheet/files.rs`), `legacy_exponents.rs`, lexeren for B18, kalkulatoren (`Ans`), `ui/src/files.ts`, `CloseDialog.tsx`, `RecoveryDialog.tsx`, `FileMenu.tsx`, `SheetPanel.tsx`, `ui/src/web/*.ts`, `src-tauri/src/launch.rs` og `lib.rs`.

## Ikke dekket

- Regnearkets formler og kalkulatoren er ikke kjørt, bare lest (`Ans`, `$C:$C`, `parse_legacy_with`).
- Draing i grafikken (det numeriske søket under bevegelse og det eksakte ved slipp, L3-C-4) er bare lest. Testen `crossings_with_a_circle_are_exact_again_after_a_drag` dekker det.
- Åpning av eldre filer med e-notasjon (B18) er ikke prøvd utover å lese koden. B18 hadde egne rettingsrunder.
- Webappens lagringsflyt med ekte nedlasting og skrivebordsappens oppstart med fil er ikke kjørt (briefen: ingen e2e og ingen servere).
- Avrundingsvalget i dokumentet (for eksempel 2 desimaler) sammen med `small_in_powers` og `rounded_whole_in_powers` er ikke kjørt, fordi `gap_runner` bare setter vinkelenheten.

## Ikke verifisert (for orkestratoren, i den ekte appen)

1. **T4-C-1 i appen:** skriv `Løs(k*x^2+4x+k=0; x)` i CAS, så `Bytt($1; k=0)` i neste rad. Se om svaret vises som `{ }` eller ∅, uten advarsel.
2. **T4-C-2 i appen:** lag trekanten A(0,0), B(4,0), C(−2,3) med `Mangekant(A,B,C)` i algebrafeltet. Skriv `Vinkel` med de to sidene som går ut fra A (navnene appen gir), i gradmodus. Se om svaret er 56,3° eller 123,7°. Prøv også `Vinkel(Linjestykke(A,B), Linjestykke(A,C))` i algebrafeltet, ikke bare i CAS.
3. **R2-UI på Windows:** dobbeltklikk en `.skcas` i Utforsker mens appen er lukket, og igjen mens den kjører med ulagrede endringer. Svar Avbryt, og dobbeltklikk så en annen fil. Kontroller at den riktige fila åpnes, og at det fortsatt bare kjører én kopi.
4. **R2-UI på macOS:** dobbeltklikk i Finder mens appen er lukket og en sikkerhetskopi venter. Fila skal åpnes først etter at spørsmålet om sikkerhetskopien er besvart.
5. **Webappen:** trykk Ctrl+S, avbryt nedlastingen og svar «Nei, ikke lagret». Velg så Ny, og kontroller at spørsmålet om å lagre kommer. Gjør det samme med Ja, og kontroller at «Lagret» vises.
6. **Avrunding i dokumentet satt til 2 desimaler:** `Numerisk(2^35)`, `1.6*10^(-19)*2` og `N := 8*10^9*1.01^100` med `N - 8*10^9`. Se at standardformen og avrundingen ikke kolliderer.

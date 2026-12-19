# Regresjon i CAS-flaten

Status: bestemt av brukeren 2026-12-10, bygget 2026-12-10 (se «Bygget»). Erstatter det åpne punktet V6 i gjenstar.md
(F5 i review/2026-12-08/laererinnspill-backlog.md). Drøftet i T3-tråden «Avklaring om regresjon» og
i orkestratortråden samme dag.

## Målet
Regresjon brukes i mange fag på vgs (P-matte, fysikk, R, S). Eleven skal kunne skrive inn måledata,
se punktene i grafikkfeltet som finnes, prøve modeller og få en funksjon å regne videre med, uten en
egen flate med egen graf og uten å måtte kunne kommandonavn. Lærere i P-matte og fysikk 1 har klaget
på at y = kx og y = k/x krever kommandoer eller en potensmodell med negativ eksponent.

## Bestemt av brukeren (2026-12-10)
- **CAS eier objektene.** Visningen der eleven skriver inn verdier, lager lister som CAS-objekter
  (rader). Modellen blir en vanlig rad som bygger på datalisten. Ingen egen lagring i visningen.
- **U1 Egen visning i CAS-panelet**, som Verditabell og Steg for steg (`drill` i `ui/src/state/layout.ts`):
  den tar plassen til loggen, grafikkfeltet blir stående og viser punkter og modeller.
- **Flyten (hovedveien, inngang A):** «Regresjon» i CAS-hodet åpner visningen med tom x/y-tabell.
  Første verdi lager raden `data := {(x, y)}`, nye punkter legges i samme rad og tegnes med en gang.
  To kolonner kan limes inn. Grafen zoomer til dataene. Markert rad i tabellen markerer punktet, og
  omvendt. Modellen eleven peker på, vises stiplet over punktene (forhåndsvisning, ikke et objekt).
  «Velg denne modellen» skriver `g(x) := …` som bygger på `data`, så modellen følger med når et tall rettes.
- **Q7** Måledata er låst i grafikken; de rettes i tabellen (ikke ved å dra punkter).
- **Q8** Innganger i første versjon: A (knapp i CAS-hodet) og B («Regresjon …» i «Neste steg» under
  en listerad). C er lagt til 2026-12-12. B er fjernet med D344 K2.
- **Q9** Navn: `data`, `data_2` … for data; modellen får neste ledige funksjonsnavn (`f`, `g`, `h`)
  slik CAS navngir i dag. Eleven kan gi nytt navn som vanlig.
- **Q10 og Q12** Alle modellene i én versjon, også harmonisk:
  proporsjonal y = kx, lineær ax + b, omvendt proporsjonal y = k/x, polynom grad 2–7 (velger for
  grad), potens a·x^b, eksponentiell a·b^x og a·e^(kx) (valg mellom formene), logaritmisk a + b·ln x,
  logistisk, harmonisk a·sin(bx + c) + d, og egen modell.
- **Q11** Egen modell er bare lineær tilpasning inntil videre: eleven skriver ledd med konstanter
  (f.eks. `a·x² + b·ln(x) + c`), og konstantene løses direkte med minste kvadrater. Ingen glidere og
  ingen iterativ tilpasning av egne modeller.
- **Q13** R² regnes likt for alle modeller (sentrert: 1 − SSE/Σ(y − ȳ)²), så modellene kan
  sammenlignes. Den kan bli lav eller negativ. Negativ eller udefinert R² vises som «–» (stedfortrederens valg R-R² 2026-12-18, under D338). Modeller uten konstantledd merkes
  (y = kx «gjennom origo»).
- **Q14** Brukerens valg 2026-12-12. Logaritmisk tilpasning er standard. Direkte minste kvadrater er et valg for potens og begge eksponentialformene. Metoden følger CAS-raden, for eksempel `RegPot(data; "L2")`.

## Agentens forslag (godtatt eller ikke motsagt 2026-12-10)
- «Velg denne modellen» legger til raden og lar visningen stå, så eleven kan prøve en modell til
  (`h(x) := RegLin(data)`). Tilbakepilen lukker.
- Avbrudd: dataraden blir stående uten modell; tom tabell lager ingen rad.
- «+ Nytt» gir et nytt datasett (`data_2`) med egen farge.
- Harmonisk får et automatisk startestimat (frekvens fra dataene, så et lineært steg, så iterasjon)
  og en tydelig melding når den ikke finner en løsning. Krever minst 4 punkter.

## Bygget (2026-12-10)
- **Kommandoene** (registeret `crates/setika-expr/src/commands.rs`): `RegProp`/`FitProp` (y = kx),
  `RegOmvProp`/`FitInvProp` (y = k/x), `RegEkspE`/`FitExpE` (a·e^(kx)), `RegSin`/`FitSin` (harmonisk)
  og `RegModell`/`FitModel` (egen modell, `RegModell(data; a x^2 + b ln(x) + c)`), i tillegg til de som
  fantes. Modellene regnes i `crates/setika-num/src/regression/` og kobles til CAS i
  `crates/setika-geo/src/fit.rs`. R² er sentrert for alle modeller (`Forklaringsgrad`/`R2`).
- **Egen modell:** alle navn utenom x er konstanter, også navn som finnes i dokumentet (konstanten
  skygger). Modellen må være lineær i konstantene; ellers feilen `fit.notLinear`.
- **Harmonisk:** frekvenser fra en halv periode over dataene til Nyquist ved median avstand, et lineært
  steg per frekvens, de fire beste videre til Levenberg–Marquardt. Minst 4 punkter; ellers, og når
  ingen sinus passer, en feilmelding.
- **Q6 og Q8** Brukerens valg 2026-12-12. «Regresjon …» i statistikkdialogen kopierer tallpar til den felles tabellen. Med minst to merkede punkter i grafikken kopierer «Regresjon» koordinatene. Tabellen er et øyeblikksbilde.
- **D348** Brukerens valg 2026-12-19: regresjon skjer ikke lenger fra regnearket. Statistikkdialogen har ingen egen regresjon (modellvalg, spredningsplott, formel, R² og «Kopier til grafikk» er borte). Med to kolonner merket viser den y-kolonnen for seg og har knappen «Regresjon …», som henter tallparene med `stats_pairs` (`crates/setika-api/src/panels/stats.rs`; rader uten tall i begge cellene hoppes over) og åpner regresjonsvisningen med dem. Koblingen til cellene forsvinner. Agentens valg: knappen vises bare når merkingen er nøyaktig to kolonner, og radmenyen heter fortsatt «Statistikk og regresjon».
- **Visningen:** `ui/src/components/sheet/RegressionPanel.tsx` og `ui/src/sheet/regression.ts`; motorsiden er
  `crates/setika-api/src/panels/regression.rs` (`regression_*`). Forsøkene med modellene regnes i en kopi av
  konstruksjonen, så R² og den stiplede grafen er de samme som etter «Velg denne modellen».
- **Desimaltegn (brukerens valg 2026-12-03 og 2026-12-10, O2b):** punktum som ellers i appen. Skrevet
  for hånd gir `2,5` feilen «Bruk punktum som desimaltegn: 2.5» (`number` i
  `crates/setika-api/src/panels/regression.rs`). Tall med komma som limes inn fra et regneark (`1,5`), gjøres
  om til punktum, og eleven får beskjed (`paste` i `components/sheet/RegressionPanel.tsx`).
- **Agentens valg (forslag, ikke vedtatt av brukeren):** punktene sendes mens eleven skriver når feltene er rene tall, ellers når feltet forlates; Enter
  etter Tab går til x-kolonnen på neste rad, som i et regneark; halvfylte rader sendes ikke, og blir
  borte ved oppgavebytte og lukking; tømmes tabellen, blir raden `data := {}` stående, så modellene som
  bygger på den, ikke slettes; «Velg denne modellen» gir en kort beskjed med raden, siden loggen er skjult
  mens visningen er åpen.
- **Etter review (rettingsrunde 1, agentens forslag, ikke vedtatt av brukeren):** flere enn 1000
  punkter avvises hele med en feilmelding, og utkastet står; konstanter i egen modell settes aldri inn
  fra radene over (`a := 100`); lineariteten sjekkes med spredte prøveverdier og i løsningen selv;
  `RegEkspE` bygges fra helningen; når alle y-verdiene er like, kan modellen brukes og R² vises som
  «ikke definert»; punktlister med talluttrykk (`1/2`) kan åpnes, og uttrykkene står som de er når en
  annen rad rettes; en liste et deloppgavemerke holder skjult, er ikke et datasett; tabellen er stengt
  fra sendingen til et datasettbytte eller en lukking er ferdig, og en avvist skriving stopper
  lagring, bytte og lukking (som besvarelsen); R² og «Velg denne modellen» gjelder bare svaret for data og
  valg slik de er nå; en linje i et utklipp som ikke kan deles sikkert i x og y (mellomrom som
  tusenskille), limes ikke inn.

Når motoren avviser punktene, står utkastet og feilen i tabellen. Eleven kan rette
eller velge «Forkast utkast» (brukerens valg 2026-12-10). Da vises de siste godkjente
punktene igjen. For et nytt datasett uten godkjente punkter blir tabellen tom.

## Åpent
- Agentens forslag som brukeren tar i polish-runden (2026-12-10): kommandonavnene (`RegProp`,
  `RegOmvProp`, `RegEkspE`, `RegSin`, `RegModell`), tekstene «gjennom origo» / «uten konstantledd» /
  «Lagt til i CAS: …», zoom ved hver lagring, og markering fra punkt i grafikken til rad i tabellen.
- Markering fra punktet i grafikken til raden i tabellen. Tabell → graf er bygget (ringen rundt punktet);
  den andre veien krever at punktene i en liste kan velges hver for seg, et nytt mønster.

## Tre steg (D338, bygget 2026-12-18)
Beslutningen D338 erstatter listen med alle modellene under hverandre. Visningen har tre steg:
1) datatabellen med x og y tett sammen, 2) modellvalget, 3) modellen med uttrykk, formvalg, R² og
«Velg denne modellen». Ingen tolkning av konstantene i ord og ingen «Regn ut» (brukerens valg).
- **Modellvalget** er en liste (`ModelPicker.tsx`) med alle modellene i fast rekkefølge, ikke
  sortert etter R²: Lineær, Polynom, Eksponentiell, Potens | Proporsjonal, Omvendt proporsjonal,
  Logaritmisk, Logistisk, Harmonisk, Egen modell (`MODEL_KINDS`, rekkefølgen fra utkastet
  a2-regresjon.html, agentens forslag). Modellen som er aktiv i lista, vises med en gang i
  grafikkfeltet; Esc viser den valgte igjen. Grå modeller kan nås med tastene, men ikke velges.
  Lineær er valgt når visningen åpnes (først i rekkefølgen, agentens forslag).
- **R² som «–»** (agentens forslag i D338; negativ R² stedfortrederens valg 2026-12-18): motoren
  gir ingen R² når R² er negativ, når alle y er like (0/0), eller når
  modellen har minst like mange konstanter som det er ulike punkter (`constants` og
  `distinct_points` i `panels/regression.rs`), for da går modellen gjennom alle punktene uansett.
  Modellen kan fortsatt velges. R² vises med tre desimaler (D331).
- **Uttrykket i steg 3** er svaret fra samme forsøk som R², avrundet som CAS-raden
  (`ModelFit.expression`), så det er det samme eleven får etter «Velg denne modellen».
- **Formvalgene** bruker designsystemets Segment (Form, Tilpasning) og nedtrekksliste (Grad).
- **T37** (første rad under kolonneoverskriftene): tabellen hadde eget rullefelt med klebende
  overskrift; når fokus gikk til nederste rad, rullet feltet, og rad 1 havnet under overskriften.
  Tabellen ruller nå med panelet.
- **Kjent rest:** `Forklaringsgrad(f)` skrevet i CAS gir fortsatt 1 for en modell som går gjennom
  alle punktene (`crates/setika-geo/src/fit.rs`, ikke en del av D338).

## Clean room
GeoGebras offentlige manual er lest for atferd (hvilke modeller, datakrav, R²), ikke kildekode.
Ingen tekst, kode eller ikoner er kopiert. Flyt, oppsett og tekster er våre egne. Metodene (minste
kvadrater gjennom origo, frekvensestimat for sinus, Levenberg–Marquardt) er fra vanlig
numerikklitteratur.

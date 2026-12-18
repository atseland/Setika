# Gjenstår: alt vi må gjøre eller ta stilling til

Én liste over åpne punkter, laget 2026-12-09 etter bestilling fra brukeren og skrevet på nytt 2026-12-16
(«rydd listen, skriv den på nytt»). Kildefilene beholdes og er sannhet for detaljene; denne filen peker dit
og kopierer ikke lange notater. Historikk om hva som er rettet når, står i git og i kildene.

## Slik holdes lista ved like
- Et punkt fjernes når det er **bygget og sjekket i koden**, i samme commit som bygger det. Git-historikken
  er arkivet; det er ingen «lukket»-seksjon. Rydd ellers lista ved behov (sist 2026-12-16).
- Nytt åpent punkt, ny feil eller nytt valg som venter på brukeren: legg det inn her i samme commit som
  det oppstår, med lenke til kilden.
- Oppdater kilden også (backlog-filen punktet kommer fra), men ikke kopier teksten hit.
- Kodene her (B1, V1, E1, S1, P1 …) gjelder bare denne filen. Kildens egen kode står i kolonnen «Kilde»
  (F4, A9, V5 …), fordi kildene bruker samme bokstaver om andre ting (V1 til V6 i `en-flate.md` er historiske).
  Flyttes et punkt til en annen seksjon, får det ny kode der og «(tidligere B27)».
- Merking: **[kode]** = sjekket i koden (fil der det går). **[kjørt]** = kjørt med `gap_runner` eller testen.
  **[docs]** = står i et dokument, ikke sjekket i koden. **[forslag]** = agentens forslag, ikke vedtatt av brukeren.
- Kun brukerens valg er «bestemt». Alt agentene har valgt eller foreslått, står som forslag eller under
  «Må tas stilling til».

## Neste byggerunde

Det som er avklart og skal bygges i neste runde (brukerens valg 2026-12-18), trolig som en langkjøring. Innholdet står i
`beslutninger.md` og i T-punktene under; her står bare hva runden omfatter og hvilke utkast som gjelder. Utkastene viser
det som ble godkjent, og der utkast og beslutning er uenige, gjelder beslutningen. Mandatet for kjøringen skrives når den
starter og peker hit.

| Punkt | Hva | Utkast |
|---|---|---|
| D338 (T20) | Regresjon i tre steg | [a2-regresjon.html](design/utkast/a2-regresjon.html) |
| D339 (T24, T25) | Regnearkets verktøylinje og diagramgalleri | [a3-regneark.html](design/utkast/a3-regneark.html) |
| D340 (T29) | Sannsynlighet: kontroller i panelet, utledet i grafikkfeltet | [a4-sannsynlighet.html](design/utkast/a4-sannsynlighet.html) |
| D341 (T18) | Besvarelsen som én redigerbar forhåndsvisning, tekstsvar med matte | [a5-besvarelse-1.png](design/utkast/a5-besvarelse-1.png), [a5-besvarelse-2.png](design/utkast/a5-besvarelse-2.png), [a5-tekstsvar-matte.png](design/utkast/a5-tekstsvar-matte.png) |
| D342 (T7) | Klikk på svar setter inn verdien eller hele svaret | Ingen (brukerens skisse i chatten) |
| D343 (T28) | Python-program og deloppgaver, kjøreknapper | [a8-python-deloppgaver.png](design/utkast/a8-python-deloppgaver.png), [a8-python-slett.png](design/utkast/a8-python-slett.png) |
| D344 | CAS-flaten: uttrykk uten navn, radmeny, vektorgruppe, kjeglesnittform i Innstillinger; verktøylinja (rekkefølge, Graf-gruppa, Regresjon ved grafknappen, kompakt form) | [d344-verktoylinje-full.png](design/utkast/d344-verktoylinje-full.png), [d344-verktoylinje-kompakt.png](design/utkast/d344-verktoylinje-kompakt.png) |
| D345 | Definisjon vist som skrevet, hull i grafen, «Ikke definert for x = …», merknaden om tapte krav fjernes | [d345-hull.png](design/utkast/d345-hull.png) (bare grafen og rad 1 gjelder) |
| D346 | Deloppgaver i Sannsynlighet, Hypotesetest uten «Utfør testen», med graf og innsetting | [d346-sannsynlighet.html](design/utkast/d346-sannsynlighet.html), [d346-sannsynlighet.png](design/utkast/d346-sannsynlighet.png) |
| D347 | «Start deloppgave ▾» med bokstavliste i CAS; besvarelsen viser bare deloppgaver med merke | Ingen (mocken viser flater som andre utkast endrer) |
| T34, T35, T36, T37, T38 | Feil fra testingen | Ingen |

Ikke avklart ennå, og må avklares før runden starter: navnet på «Vis standardform» (agentens forslag: «Vis med
sentrum og radius», D344).

## Fra brukerens testing (T)

Det brukeren reagerer på når hen tester appen selv (fra 2026-12-17). Agenten fører inn punktet med brukerens
ord så snart det er nevnt i chatten, og retter etter «Feil brukeren melder» i `CLAUDE.md`. Et punkt fjernes når
rettingen er sjekket der brukeren så feilen.

| Kode | Det brukeren reagerte på | Hvor (app, web, fil) | Status |
|---|---|---|---|
| T7 | Større funksjon: klikk på en løsning eller verdi i et svar for å sette den inn ved markøren i inntastingsfeltet. I `≈ x = 0.101 ∨ x = 0.728` skal en kunne ta hele `x = 0.101`, bare `0.101`, eller hele svaret med begge løsningene. Brukerens idé: flere overlappende (nøstede) klikkbokser. | Appen, CAS-rad (svarlinjen) og inntastingsfeltet | Avklart i D342, ikke bygget. |
| T18 | «Besvarelse» og «Forhåndsvis PDF» er i praksis duplikater og skal bli én visning som heter «Besvarelse». Den ser ut som PDF-en blir, men er ikke en PDF: eleven redigerer direkte i den, slik som i dagens besvarelsesvisning (brukerens ønske 2026-12-17). Større endring. | Appen, oppgavelinja (Besvarelse, Arbeid, Forhåndsvis PDF) | Avklart i D341, ikke bygget. |
| T20 | Hele regresjonsvisningen trenger ny UI/UX (brukerens vurdering 2026-12-17). Agentens observasjoner fra skjermbildet: datatabellen har x og y langt fra hverandre; alle sju modellene står under hverandre, og «For få ulike x-verdier til denne modellen» gjentas i de fleste; knappene «Logaritmisk/Direkte» og «a·bˣ/a·eᵏˣ» er store og har en annen stil enn resten; nedtrekkslista for grad har også egen stil. Mulig feil som ser riktig ut: med ett datapunkt viser Proporsjonal og Omvendt proporsjonal R² = 1.0000, som ikke sier noe. | Appen, Regresjon-panelet | Åpen. Redesign må avklares med brukeren. |
| T24 | Diagram-valget i regnearket er nå et skjema (type i nedtrekksliste, felt for tittel, akser og enheter, «Bruk»). Det skal være visuelt som i Excel: eleven ser forhåndsvisninger av diagrammet med de markerte dataene i menyen og velger derfra. | Appen, Regneark (Diagram) | Åpen. |
| T25 | Formatvelgeren i regnearket ser ikke bra ut og må redesignes (knapper i ulike stiler, to nedtrekkslister med «Automatisk», «Desimaler» som løs etikett, fargefelt). Brukerens forslag: redesign hele linja over regnearket (import/eksport, formler, format, diagram, statistikk) i Excel-stil, sammen med T24. | Appen, Regneark (verktøylinja over arket) | Åpen. |
| T26 | Feil: etter en vellykket kjøring i Python (matplotlib-figur og `input()`, «Ferdig på 14,5 s») kom varselet «Utskriften ble ikke lagret: programmet er borte.» Rotårsaken må finnes, ikke bare meldingen. Sett i dev-appen 2026-12-17. | Appen, Python | Rettet 2026-12-17 [kode]: et uendret eksempel ble ikke lagret før kjøringen; nå lagres det først. Sjekket i nettleser-e2e, ikke i den ekte appen. Fjernes når brukeren har sett det. |
| T27 | Bibliotekene kan ikke lastes først når eleven trykker «Kjør» (kjøringen over tok 14,5 s). Eneste unntak er SciPy, som kan lastes akkurat da (brukerens valg 2026-12-17). Hvordan biblioteker lastes (når, hvilke, forhåndslasting), skal diskuteres med brukeren før det bygges. | Appen og webappen, Python (Pyodide) | Delvis rettet 2026-12-17/18 (A7a, A7b, A7d, brukerens ja): «Ferdig på» regner ikke med svartiden; matplotlib varmes opp i bakgrunnen (første kjøring 822 → 110 ms i Chromium); Pyodide ligger under `/app/pyodide/<innholdsnøkkel>/` med `immutable` i Caddy, så filene lastes ikke ned på nytt etter hver utrulling. Webappen målt 2026-12-18: kaldt hurtiglager oppstart 8,4 s og Kjør til `input()` 6,2 s (nettet), varmt 63 ms. Åpent: A7c (starte Python når webappen åpnes, ikke godkjent); gamle nøkkelmapper på tjeneren og i hurtiglageret ryddes ikke (ca. 48 MB hver); ikke målt i den ekte appen. |
| T28 | I Python forsvant koden fra visningen da eleven byttet fra «Ingen deloppgave» til «a)». Ønsket oppførsel (brukerens valg 2026-12-17): kode skrevet uten deloppgave flyttes til deloppgaven eleven velger. Har eleven allerede deloppgaver med Python-innhold, skal det komme en advarsel før noe flyttes. Brukeren har sjekket: koden er ikke tapt, den ligger fortsatt under «Ingen deloppgave». Om det er fornuftig at kode uten deloppgave holdes adskilt (i stedet for å følge med til deloppgaven), skal diskuteres med brukeren før det bygges. | Appen, Python (deloppgavevelgeren) | Avklart i D343, ikke bygget. |
| T29 | Sannsynlighet-flaten (Fordelinger/Hypotesetest, fordelingsvelger, n og p med glidere, P(X ≤ b)-valg, resultatboks) kan redesignes til noe roligere: boksene og de andre elementene er for store. | Appen, Sannsynlighet | Avklart i D340, ikke bygget. |
| T31 | Kritisk feil i webappen: brukeren kom ikke ut av siden ved oppdatering. Hver omlasting ga appens dialog «Dokumentet er ikke lagret» (Fortsett å arbeide / Last ned dokumentet), og etter nedlasting kom den samme dialogen igjen. Årsak [kode]: «Last ned dokumentet» lot dokumentet være ulagret, så `beforeunload` spurte ved hver omlasting, selv om omlasting henter kopien fram igjen. Rettet (R1): etter nedlastingen spør siden ikke før neste endring. Brukeren brukte nettleseren i T3 Code. Antakelig (ikke sjekket): den innebygde nettleseren viser ikke nettleserens eget spørsmål, men avbryter omlastingen stille, så eleven bare får appens dialog og ikke kommer ut før nedlasting. Gjenstår: et valg i appens dialog som lar siden lastes på nytt likevel. | Webappen, oppdatering og lukking av fanen | R1 og «Last inn siden på nytt» rettet og testet i e2e:web (2026-12-17). Ikke sjekket i nettleseren i T3 Code. Fjernes når brukeren har sett det. |
| T33 | Rester fra rettingen av T2, T32 og verktøylinja 2026-12-17 [kode]: (1) (i) i forslagslisten er ikke en knapp (axe nekter nestet kontroll), så uten mus når eleven hjelpen bare med F1; (2) avvik fra D331 som står: R² i Regresjon med 4 desimaler (`RegressionPanel.tsx`, henger sammen med T20), musepekerteksten i regnearkdiagram med 5 gjeldende sifre (`SheetChart.tsx`), prosentteksten i Sannsynlighet med 4 gjeldende sifre; (3) «Flere» under en CAS-rad legger menyen over knappen når plassen under er for liten, så et nytt klikk på knappen lukker den ikke. | Appen, CAS-inntasting, Regresjon, Regneark, Sannsynlighet | Mindre funn, ikke rettet. |
| T34 | Feil melding: når rad 1 er deloppgavemerket `a)`, gir `Løs($1)` «Det finnes ingen tidligere rad». Raden finnes, men er et merke uten verdi; meldingen bør si det. Sett av agenten i webappen 2026-12-18 (F2). | Appen, CAS (radhenvisning til deloppgavemerke) | Åpen. |
| T35 | Feil: `t(x):=Tangent(4,f)` gir svaret «t(x) = y = 4x − 13» og «Fant ingen verdier for funksjonen, så det er ingen graf å vise.» Sett av agenten i webappen 2026-12-18 (F1). | Appen, CAS og grafikk (definisjon med `Tangent`) | Åpen. |
| T36 | Feil: likningsraden `c: (x-2)^2+(y+1)^2=9` svarer «c: x² + y² − 4x + 2y + 5 = 9», en halvt utvidet form som verken er standardform eller generell form. Svaret bør stå på standardform (sentrum og radius) til eleven velger generell form i Innstillinger. Sett av agenten med gap_runner 2026-12-18 (F3), brukeren vil ha det med i neste byggerunde. | Motoren, CAS (likningsrad for kjeglesnitt) | Åpen. |
| T37 | Feil: i regresjonsvisningen havner første rad i datatabellen under kolonneoverskriftene. Sett av agenten på skjermbildet 2026-12-18 (A2). | Appen, CAS (regresjonsvisningen) | Åpen. Med i neste byggerunde. |
| T38 | Feil: negativ teller eller nevner vises inne i brøken: `-3/4` gir (−3)/4, `Løs(2x=-1; x)` gir x = (−1)/2, `Grenseverdi` gir (−1)/2. Brukerens regel 2026-12-18: negativ teller eller nevner gir minustegn foran brøken. Kjørt med gap_runner 2026-12-18. | Motoren, alle svar med brøk | Åpen. Med i neste byggerunde. |

## Bestemt av brukeren, ikke bygget (B)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| B31 | Etter omdøpingen til Setika (brukerens valg 2026-12-16): (1) brukeren leser navnebyttet i `TRADEMARK.md` og `NOTICE` før notarisering. (4) Det gamle navnet står fortsatt i tekst i repoene `maskin` og `claude-code-harness`; `hooks/{push-lov,test-lov}.json` der peker med vilje på mappen `~/ATSeland/SkoleCAS` (beholdt etter brukerens valg, Q52). Identifikatoren `no.setika.desktop` og filtypen `no.setika.document` er godkjent av brukeren 2026-12-16 (tidligere V22). (1) og (4) gjøres senere (brukerens valg 2026-12-16). | Samtalen 2026-12-16 | [kode] Navn, crates, filendelsene `.setika` og `.setikaverktøy` (Q51) og repoet `atseland/Setika` er byttet. Kjøringer datert før 2026-12-16 (P5, `windows-test.md`, `linux-test.md`) gjaldt appen under det gamle navnet. |

## Må tas stilling til (V)

| Kode | Punkt | Kilde | Status |
|---|---|---|---|

## Kjente feil elever eller lærere kan treffe (E)

Alle er ikke rettet. «Ikke gjenskapt» betyr lest i koden eller beskrevet, ikke sett i appen. Galt svar som ser riktig ut er merket slik.

| Kode | Feil | Kilde | Status |
|---|---|---|---|
| E10 | Rest etter sporet `draing` (flettet 2026-12-17, del 1 c250c8d8 og del 2 3241cc01). Gjelder hvert bilde under draing i den store fila (5 000 objekter). Med motoren og CAS-radene rettet tar «flytte punkt» i `e2e:ytelse` 105 / 116 ms (median / p95), mot 203 / 348 ms før. Målet var under ca. 50 ms. I vanlige filer tar draing ca. 19 ms og glideren ca. 17 ms. Dette står igjen per steg: (1) motoren ca. 31 ms i serie, der `ui_snapshot` tar 24 ms; (2) canvas tegner alle 5 000 objekter på nytt, ca. 18 ms; (3) Solid oppdaterer radene, og `marks` i `ui/src/shared/a11y.ts` bygges for alle objekter hvert steg. Den trinnvise tegnelista ble bygd (ced446c7, cbe669dd) og tilbakeført. Den ga ingen synlig gevinst (104 → 103 ms, selv om lista krympet fra 659 til 3,3 kB per steg), og i små filer kom flere steg ett bilde for sent (18 mot 4 av 88). Forslag fra sporet: lagdelt eller trinnvis canvas, `marks` per objekt, `ui_snapshot` under 24 ms. Hva 672 kB per steg koster over Tauri-kanalen i den ekte appen, er ikke målt. | [Ytelse](ytelse.md) | [kjørt] sporet `draing`, tall i `docs/ytelse.md` og `kjoring/spor/draing.md`. Stedfortrederen godtok 2026-12-17 resten for langkjøringen. Begrunnelsen: det opprinnelige målet var under 100 ms, vanlige filer ligger på ca. 19 ms, og resten er arkitekturarbeid. |
| E109 | `pnpm -C ui affected` har ingen regel for `crates/setika-api/src/dto.rs`, så en DTO-endring peker ikke ut e2e-filene som bruker feltet. | Sporet `rest2` (kjøringen 2026-12-16), utelatt | [kode] sporets rapport. Mindre funn (verktøy). |
| E110 | Punkt på implisitte kurver (`graph/implicit.rs`): (1) et berøringspunkt nærmere x-aksen enn første søkesteg (0,025) finnes ikke av `PunktPå(k, x)` (`x^4 + (y - 0.01)^2 = 1`, `PunktPå(k, 1)` gir «Fant ikke»); (2) en kurvebit som ligger helt mellom to prøvepunkter, finnes ikke; (3) et punkt på en implisitt kurve kan ikke animeres. Meldingen sier «fant ikke», ikke at punktet mangler. | Sporet `vektor` og kontrollen av grenen (kjøringen 2026-12-16), kanttilfelle | [kjørt] (1) gap_runner (PL 2026-12-17); (2) og (3) [kode] sporets rapport. |
| E112 | Kjeglesnitt i flyttall: en ellipse med brennpunkt `Midtpunkt(…)` mot berøringslinja gir ingen punkter uten utsnitt, og nær asymptoten til en hyperbel er posisjonen dårlig betinget (67 579,73 mot eksakt 67 579,76). | Sporet `vektor` (kjøringen 2026-12-16), fantes på `main` | [kode] sporets rapport. |
| E117 | Et punkt dratt med `PunktIAvstand(P, r, v)` skriver ikke raden om, fordi `PointRow` ikke dekker definisjonen. Raden viser da den gamle vinkelen mens punktet står et annet sted. | Sporet `grader` (kjøringen 2026-12-16), fantes på `main` i begge vinkelenhetene | [kode] sporets rapport. |
| E118 | I radianmodus viser definisjonen av et punkt i Egenskaper og konstruksjonsprotokollen vinkelen som et langt gradtall. For eksempel blir `A := PunktPå(c, 0.5)` vist som `PunktPå(c, 28.64788975654116°)`. Verdien er riktig, men eleven kjenner ikke igjen det hen skrev. CAS-raden beholder elevens tekst. Kontrollen foreslår at visningen bruker raden når den fortsatt beskriver objektet (`object.rs` ved `definition_expr`, `props.rs`). | Kontrollen av sporet `grader` (kjøringen 2026-12-16), regresjon fra E114-rettingen | [kode] kontrollen ved kodelesing, ikke sett i appen. PL 2026-12-17 prøvde stedfortrederens vei 2 (12 gjeldende siffer i `angle_literal`) og forkastet den: samme tekst lagres i fila, så lagring og åpning ble ikke lenger eksakt (`conics::tangents_points_on_curves_and_transformations` feilet). Rettingen må derfor ligge i visningen alene, på tre steder: `object.rs` ved `definition_expr` (Egenskaper), protokollen (`flow.rs`) og opplesningen (`a11y.rs`). I tillegg må `props.rs` sammenligne mot den viste teksten, ellers kan lagring i Egenskaper definere punktet på nytt med avrundet vinkel og skrive om elevens rad. Det er mer enn en liten retting. |

## Senere (S)

| Kode | Punkt | Kilde | Hvem sa det |
|---|---|---|---|
| S1 | Prøv lineær matematikk og «Kopier som tekst» med fysisk leselist før lansering. Bryteren og kopieringen er testet i `cas-rows.test.mjs`. | F20a | brukerens valg |
| S2 | macOS App Store (sandkasse, sertifikater). | F23b | brukerens valg, senere release |
| S16 | Struktur- og vedlikeholdsklager fra seks agenter (K1 til K10). Gjenstår: K7, K9 og resten av K8 (`Command` mot `CasOp` er en oversettelse, ikke en kopi); K3: svartypen per kommando i `ui/src/generated/commands.ts` er skrevet for hånd og sjekkes ikke mot hva handleren svarer; K6: likningsskrivingen i `conic.rs` er visning og blir i api. 3D-syntaksen i space og geo er bare en delvis kopi med ulike regler; bare småhjelpere kan deles. | [klager](review/2026-12-14/klager/README.md) | Forslag fra agentene; brukeren ba om gjennomgangen. |
| S17 | Innstilling for å feste CAS-feltet til venstre eller høyre side (idé fra brukeren etter VoiceOver-kjøringen 2026-12-15). Q39: noteres, bygges ikke nå. | VoiceOver-kjøringen | brukerens valg |
| S18 | Histogram med grenser Excel ikke kan vise (negative eller desimaltall) eksporteres som et bilde fra en egen tegner (`render/raster.rs` `histogram`), ved siden av `SheetChart.tsx`. Endringer i diagrammet må gjøres begge steder, og bildet har enklere regler for tallene. Forslag: la grensesnittet lage bildet fra samme SVG, eller la motoren tegne SVG-en for skjerm, PDF og bilde. | W45 | agentens forslag |
| S19 | Webappen: nylige filer og sikkerhetskopi på disk (tidligere V23). Lagring per fane er bygget. | Samtalen 2026-12-16 | Brukerens valg 2026-12-16: bygges etter betaen. |

## Uprøvd (P)

Gjenstående kontroller og målinger.

| Kode | Punkt | Kilde | Status |
|---|---|---|---|
| P1 | VoiceOver er prøvd 2026-12-15 (8 av 8 i `pnpm -C ui a11y:voiceover`, [TESTING.md](TESTING.md)). Åpent: sjekklisten i `universell-utforming.md` («Sjekkliste for VoiceOver») er ikke krysset av (rotor, grafikk, regneark, sannsynlighet, dialoger, språk, kontrast krever manuell VoiceOver); navnet på en rad og hva VoiceOver leser først må sjekkes; NVDA i Windows-VM-en er neste steg; JAWS er ikke planlagt. | [universell-utforming.md](universell-utforming.md), [python-ui-forslag.md](python-ui-forslag.md) | [kode] Alle punktene i sjekklisten er `[ ]`. |
| P3 | Bildebudsjett ved tung tegning og gliderslipp. | [Ytelse](ytelse.md) | Første tegning 35 ms i median. Siste slipp i scenario g 161 ms i median med parallelle midtpunkter. Minne for 100 angresteg med 9 000 endrede celler gikk fra 143 til 104 MiB. |
| P4 | Webappen: Safari (ikke kjørt, se under), nettleserens egne dialoger i Firefox og Safari (lagringspanel, filvelger, nedlastingstillatelse), Chromiums ekte lagrings- og åpne-dialoger og spørsmålet om skrivetillatelse etter Åpne (B19 er prøvd med velgere i minnet), ny motor etter en ekte panic (omstarten er prøvd med en simulert `crashed`), Python-kode som var på vei da motoren stoppet (svarutkast flyttes og er prøvd; Python-koden er ikke fulgt opp; er kopien eldre enn siste fanebytte, kan et utkast erstatte et svar i feil oppgave, se `webapp.md`, kjent begrensning, orkestratorens valg), import av CSV, egne verktøy og Python-filer, GIF- og verktøyeksport, PDF-en nettleserens utskriftsdialog lager, og lastetid for 12 MB wasm over nett. | «Virker ikke» og «Målinger» i [webapp.md](webapp.md) | Chromium lokalt er kjørt (`smoke:web`, `e2e:web`). Ekte Firefox 162 er kjørt 2026-12-15 (W25): `e2e:ekte firefox` 15 av 15. Ekte Safari er **ikke** kjørt: brukerens egen Safari kjørte allerede, og safaridriver kan bare styre en Safari den selv starter. Avslutt Safari (Cmd-Q) og kjør `pnpm -C ui e2e:ekte safari`; Safari-spesifikke detaljer (Ctrl+S, Safaris spørsmål om nedlasting) er ikke prøvd. Kanttilfeller i `ui/e2e-ekte/harness.mjs`, ikke rettet (W25): (E1) `stop()` venter forgjeves på en driver som er drept med signal (`exitCode` er `null`, `signalCode` er satt), så serveren og arbeidsmappen ryddes ikke; (E2) SIGTERM rett til testprosessen avslutter ikke økten før driveren tvangsstoppes, så Firefox kan bli stående, og en driver som er startet men ikke klar, er ikke registrert for stopp; (E3) vakta fanger `node …/e2e-ekte/kjor.mjs`, men ikke `node kjor.mjs` kjørt fra `ui/e2e-ekte/` (`agent-guard.sh`). |
| P5 | `.setika` og installasjonen, det som ikke er prøvd: installasjon som bruker uten administratorrettigheter (VM-brukeren `elev` er administrator, i strid med trinn 4 i `windows-test.md`); SmartScreen og interaktiv installasjon og avinstallering; dobbeltklikk med musa i Utforsker og Finder; at appen som kjører, kommer foran Utforsker på Windows (én kopi, Q22); et installert og signert Mac-bygg i Programmer. Avinstallering etterlater WebView2-data i `AppData\Local\no.setika.desktop`. Ikke sett: koordinatfeltet sammen med den vannrette zoomstripen i et smalt grafikkort. | R2-UI i [beta runde 2](review/2026-12-13/beta/runde2/funn.md) | [kjørt] 2026-12-14 på main 9da75732: NSIS-pakken installert stille i VM-en med tilknytning i HKCU, `.setika` åpnet gjennom skallet, og stille avinstallering fjernet tilknytningen. På Mac åpnet en debug-`.app` fila med `open`, både kaldt og i appen som kjørte, og spurte «Lagre endringene?» først. |
| P13 | Diagrammene (B30 Q46, Q47 og Q49): ikke prøvd i Mac-appen (WKWebView), og XLSX-diagrammene er ikke åpnet i Excel. | [besvarelse.md](besvarelse.md) «Diagrammer og Excel» | [kode] Dekket av Rust-tester og `ui/e2e/sheet.test.mjs` i Chromium. |
| P14 | Webappen i Safe Exam Browser er ikke prøvd i SEB (macOS og iOS; Windows-SEB er en annen motor), heller ikke nedlasting og filvelger med de anbefalte innstillingene, hosting over https med COOP og COEP, eller hva SEB gjør når WebKit-prosessen krasjer. Krasjer eller avsluttes SEB, får eleven ikke tilbake arbeidet (følger av at andres kopier ikke tilbys, H8). PDF-en av sidebilder (Q54) er heller ikke prøvd i SEB, i den gamle WebView-en, med minnet lerretet får på iPad eller med 3D-figur i besvarelsen. | «Safe Exam Browser» i [webapp.md](webapp.md) | [kode] Lest i SEB-kilden og dekket av `e2e/web.test.mjs` og `web-lagring.test.mjs` med `window.SafeExamBrowser` satt. [kjørt] WKWebView-prøven `ui/e2e-ekte/wkwebview/seb.sh`. |
| P15 | Lagring per fane i webappen er ikke prøvd i (tidligere V1): Safari, Firefox, ekte nettleserstenging, Safaris 7-dagersregel og ekte full kvote; at en lukket fane som åpnes igjen ikke melder `reload`; at en fane nettleseren har lagt bort for å spare minne (Memory Saver, iPad) ikke får `pagehide` (får den det, og siden verken er omlasting eller `wasDiscarded`, slettes arbeidet). | «Lagring per fane» i [webapp.md](webapp.md) | [kode] Prøvd i Chromium og WebKit (`e2e/web-lagring.test.mjs`). |
| P16 | Tiden grafikken og regnearket bruker når binomisk og hypergeometrisk regnes eksakt per punkt (`DistributionCommand::evaluate`, innenfor `EXACT_WORK`), er ikke målt. | Kjøringen 2026-12-16, sporet `stat` (R9) | [kode] |
| P17 | «Endret på disk» og sikkerhetskopiene er ikke prøvd mot OneDrive (krever en ekte konto). | E26 (4), stedfortrederen 2026-12-17 | [kode] |
| P18 | Ikke sett i den ekte appen: gjenopprettingsdialogen med flere kopier og «Lagre og gjenopprett» (E26 (1), bare e2e), «Definisjonsmengde …», kommandotreffene i «Alle verktøy» og Kalkulatorens tomme tilstand (bare Chromium); et fullt regneark med over 2000 synlige celler er ikke målt mot `HUGE_FAN_OUT`. | Sporet `ui` | Uprøvd. |
| P19 | Tiden `Løs` bruker i webappen (wasm) når eksakt vei og søk hver har opptil 4 s: målt bare nativt (release: 0 av 368 vanlige rader brukte opp budsjettet; debug: 3). | E58 (6), godtatt på målingen av stedfortrederen 2026-12-17 | Uprøvd. |
| P20 | Windows på en fysisk maskin: berøring og penn, flere skjermer med ulik skalering, flytting av vinduet mellom skjermer, høy DPI på ekte skjermer og en ekte OneDrive-mappe (se også P17). VM-en har én virtuell skjerm og mus. | B5, kjøringen 2026-12-17 | Uprøvd. |

## Utsatt til SEB er på plass

**P2 og eksamensdelen av B9.** Brukerens beslutning 2026-12-12 gjelder både vindushåndtering og PDF-eksport i eksamensmodus. Når SEB er på plass, gjenstår testing i appen på hver plattform. Simulert eksport og avbrudd er testet i `crates/setika-api/tests/it/delivery.rs`. Se [eksamensmodus.md](eksamensmodus.md).

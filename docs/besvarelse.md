# Oppgaver og besvarelse

Status: bestemt, fase 1–4 flettet inn i main (2026-12-10). Skissen av hele grensesnittet (godtatt av
brukeren) er fjernet 2026-12-11, fordi toppfeltet i den fortsatt viste Graf og Geometri. Den ligger i
git-historien: `git show f060d70d:docs/design/besvarelse/hele-ui.html`. Appen og
[designsystemet](design/system/README.md) er nå fasit. Eldre skisse:
[design/besvarelse/skisse.html](design/besvarelse/skisse.html).

## Målet
På eksamen har eleven mange oppgaver. I dag tar eleven skjermbilder fra GeoGebra, limer dem inn i
Word og skriver svaret per deloppgave under bildet («i rad 3 ser vi at …»). Setika skal la eleven
regne som før, se besvarelsen underveis, skrive det som mangler, og levere alt som én PDF. Brukerens
ord: eleven skal få det de trenger for å svare, ikke et system de må vedlikeholde.

## Bestemt av brukeren (2026-12-10)
- **Oppgaver som faner (Q1, O1).** Hver oppgave har sitt eget innhold: 2D- og 3D-flate med CAS-logg og
  objekter, og navnene er egne per oppgave (`f` i oppgave 3 er ikke `f` i oppgave 5).
- **Regneark og Python hører til hver oppgave (Q2).**
- **PDF først (Q3).** docx kan komme senere.
- **Deloppgaver markeres i CAS, og besvarelsen lages av seg selv.** Eleven markerer a), b), c) i
  CAS-loggen. Besvarelsen viser radene per deloppgave pent formatert, og eleven skriver tekstsvaret
  under hver deloppgave i besvarelsen. Ingen dra og slipp, og ingen celler å holde ved like.
- **Figuren tilpasses objektene i deloppgaven (Q6).**
- **Ingen ferdig svarsetning foreslås (Q7).** Svarfeltet er tomt til eleven skriver.
- **CAS-loggen som vedlegg i PDF-en er et valg (Q8).**

## Bestemt av brukeren (2026-12-10, runde 2)
Agentens forslag K8–K13 og A3, godkjent samlet av brukeren.
- **Merket (K2, K13).** `b)` alene på en rad starter deloppgave b, og alt til neste merke hører
  til den. <kbd>Alt</kbd>+<kbd>D</kbd> åpner bokstavlista (D347; før: satte inn neste merke).
- **Figuren viser objektene radene i deloppgaven lager, og det de bygger på fra radene over.**
- **●/○ per rad (K8).** Tar en rad inn i eller ut av besvarelsen. Rader med feil er ute fra start.
- **«Mangler svar» (K9).** Oppgaven viser hvilke deloppgaver som mangler tekstsvar, og fanen får en
  prikk. I PDF-en står «(ikke besvart)»; læreren kan slå det av i leveringen (`Document::unanswered_hidden`, E38 (10); forslag fra implementereren, av som standard så elevens besvarelse er uendret).
- **To visninger (K10).** «Arbeid» viser CAS og besvarelsen side om side; «Forhåndsvis PDF» viser
  sidene slik de leveres. *Erstattet av D341: «Arbeid | Besvarelse», se «Én redigerbar besvarelse».*
- **Topptekst (K11).** Kandidatnummer, fag og dato på hver side.
- **Rader fra 3D (K12)** står under samme deloppgave, merket «3D».
- **Eleven justerer, automatikken foreslår (A3).** Eleven velger hvilke rader som er med (K8),
  utsnittet av figuren per deloppgave og om CAS-loggen er vedlegg (Q8). Automatikken lager
  utgangspunktet.

## Hvorfor dette er innenfor læreplanen (Udir, lest 2026-12-10)
- Digitale ferdigheter i matematikk er å bruke graftegner, regneark, CAS, dynamisk geometri og
  programmering «til å utforske og løse matematiske problemer»
  ([MAT09-02](https://www.udir.no/lk20/mat09-02/om-faget/grunnleggende-ferdigheter?lang=nob), gjelder
  fra 1.8.2026; R, MAT03-02, sier det samme). Oppsett av besvarelsen er ikke nevnt.
- Presentasjon hører til «Å kunne skrive»: «beskrive og forklare … ved hjelp av hensiktsmessige
  representasjoner», og kjerneelementet Representasjon og kommunikasjon. Elevens forklaring og valg
  av representasjon vurderes; derfor A3.
- I norsk er skriving selve faget, med oppbygging og rettskriving
  ([NOR01-08](https://www.udir.no/lk20/nor01-08/om-faget/grunnleggende-ferdigheter?lang=nob)). Likevel
  får elevene stavekontroll på eksamen; for grunnskolen gjelder det også i sikker nettleser fra
  våren 2027 (nyhet fra Statsforvalteren i Agder, oktober 2026, lenke ikke lagret).
  Grensen på eksamen går ved KI som lager innhold i svaret.
- Følger: automatisk oppsett er greit; svarteksten er elevens egen (ingen forslag, ingen KI, Q7);
  besvarelsen viser det CAS faktisk gjorde, og loggen kan legges ved (Q8).
- Ikke lest: vurderingskriteriene i eksamensveiledningen og hjelpemiddelmodellen for matematikk i
  2027. Den siste avgjør om Setika er tillatt på eksamen, og er den største risikoen.

## Agentens forslag P1–P6 (2026-12-10)
Bygger på en kartlegging av koden (lest, ikke kjørt). P1–P4 er godtatt av brukeren 2026-12-10
(P3 etter skissen `design/besvarelse/p3-merker.html`); P5 og P6 er ikke vedtatt.
- **Python-fanene fjernes (brukerens idé, agentens forslag godtatt 2026-12-10).** Hver oppgave har
  én Python-fil. Fanene var laget for en frittstående Python-app. Å importere en `.py`-fil
  erstatter innholdet i oppgavens fil. Flere egne moduler som importerer hverandre, og datafiler ved
  siden av programmet, forsvinner.
- **P1 Én `Session` per oppgave (godtatt).** `Host` får en liste med `Session` og hvilken som er aktiv. Hver
  oppgave er det et dokument er i dag: 2D og 3D med CAS-logg og angrehistorikk, regneark, Python,
  sannsynlighet og dynamikk, og egne navn. Angrehistorikken ligger i `Construction` per flate, så
  bytte med `load_document` ville mistet den; en liste beholder alt. Felles for alle oppgaver blir
  det `Host` har i dag (kalkulatorhistorikk, appvalg, verktøybibliotek, perspektiver) og toppteksten.
  `customTools` og `layout` følger oppgaven i første omgang, fordi de ligger i dokumentet i dag.
- **P2 Filformat 3.0 (godtatt).** `document.json` får topptekst og en liste med oppgaver. Ny major
  gjør at et eldre bygg avviser filen med beskjed (`NewerVersion`). Brukeren: ingen gamle filer
  finnes, og bakoverkompatibilitet er ikke viktig. Derfor ingen migrering: en 2.x-fil avvises som
  for gammel (`file.formatTooOld`).
- **P3 Merket er en rad med bare `b)`.** Den tolkes ikke som uttrykk (i dag gir den feilen
  `parse.unmatched`) og lagres som vanlig inndata, så merket trenger ikke noe nytt felt. Rader før
  første merke står øverst uten bokstav. Samme bokstav i 2D og 3D er samme deloppgave: 2D-radene
  først, så 3D-radene merket «3D» (K12). Samme bokstav to ganger i samme logg gir en melding på
  den andre raden, og radene samles under deloppgaven i rekkefølge.
- **P4 Svarteksten hører til bokstaven, ikke til en rad.** Lagres per oppgave som `answers` (bokstav
  til tekst). Den slettes aldri av seg selv: forsvinner merket, vises teksten som «Svar uten
  deloppgave (b)» til eleven sletter den. Å miste elevens tekst på eksamen er den verste feilen her.
  Godtatt av brukeren som vern mot feilklikk: angre hjelper bare rett etterpå, mens et slettet
  merke ofte oppdages etter mer arbeid, og da tar angre det arbeidet med seg.
- **P5 Lagring av elevens valg (A3; orkestratorens forslag, ikke vedtatt av brukeren; bygget i
  fase 3).** ●/○ blir et felt på CAS-raden: tomt betyr automatisk (feil
  er ute, resten inne), ellers elevens valg. Utsnittet per deloppgave lagres per oppgave (bokstav
  til utsnitt); tomt betyr tilpasset objektene.
- **P6 <kbd>Alt</kbd>+<kbd>D</kbd> (K13)** matches på `event.code` (`KeyD`), siden ⌥D gir `∂` som
  `event.key` på Mac. Ingen endring fra det du valgte.

## Grensesnittet (agentens forslag U1–U6, godtatt av brukeren 2026-12-10)
- **U1** Oppgavefanene ligger i en egen rad under toppfeltet. Arbeidsområdene (CAS, Python …) bytter
  innenfor oppgaven som er valgt. Dra en fane over en annen for å flytte den.
  Agentens valg av hurtigtast er Alt+Shift+venstre/høyre når fanen har fokus.
- **U2, U3** *Erstattet av D341 (se «Én redigerbar besvarelse»):* segmentet «Arbeid | Besvarelse» og
  «Eksporter PDF …» (hovedhandlingen i Besvarelse) ligger på faneraden.
- **U4** Kandidatnummer, fag og dato (K11) fylles inn i forhåndsvisningen.
- **U5** «Start deloppgave ▾» med hurtigtasten står over inntastingsfeltet i CAS og åpner bokstavlista a–h (D347, endrer U5).
- **U6** «Juster» på hver figur åpner flytting og zoom av utsnittet (A3).

## Faser (forslag)
Fase 1–4 rører de samme filene (`host.rs`, `session/`, `model.rs`, `file.rs`, `cas/rows/`, `dto.rs`)
og tas etter hverandre med én implementer. Bare fase 0 kan gå samtidig. Hver fase: kontrakten skrives
på nytt der DTO-ene endres, de berørte e2e-filene kjøres, Codex-review før fletting, og «ferdig» er
sjekket i den ekte appen.
- **Fase 0: PDF-sjekk.** Én side med en CAS-rad i matteskrift, én SVG-figur og æøå, lagret som PDF
  uten utskriftsdialogen, på macOS og Windows (hermes-VM-en). Hva Tauri 2.13 og webviewene tilbyr
  (eller PDF laget i Rust) slås opp i dokumentasjonen, ikke fra hukommelsen. Ferdig når filen ser
  riktig ut på begge. Avgjør hvordan fase 4 bygges.
- **Fase 1: Oppgavefaner (P1, P2, Python-fanene ut).** Ferdig når to oppgaver i appen har hver sin `f`, sitt regneark,
  sin Python og sin angrehistorikk; lagre og åpne gir det samme tilbake; sikkerhetskopien tar med
  alle oppgavene.
- **Fase 2: Merker (P3, P6).** `b)` vises som overskrift i CAS-loggen, <kbd>Alt</kbd>+<kbd>D</kbd> setter
  inn neste, og dobbelt merke gir melding. Bygget 2026-12-10 (grenen `t3/cas-subtask-markers`): regelen for merket,
  grupperingen og neste bokstav står i `setika-api/src/assignments/subtasks.rs`; `Session::subtasks` gir
  grupperingen til fase 3 (også i `ui_snapshot` som `subtasks`). Agentens valg: merket teller som
  rad i nummereringen (som i skissene, så `$n` er uendret); neste bokstav er den etter den høyeste
  som er brukt i 2D og 3D (som `p3-merker.html`; den fjernede helskissen teller bokstavene, som gir en bokstav
  to ganger etter `a), c)`), og etter `z)` vises ikke knappen; store bokstaver (`B)`) godtas og
  leses som små; en rad som skrives om til et merke, gir slipp på objektet sitt. Etter review
  (agentens forslag, ikke vedtatt av brukeren): bygger andre objekter på det, står det skjult, og
  merket holder på det, så raden tar det igjen når den skrives tilbake til samme navn; motoren
  velger raden for nytt merke (`cas_add_subtask`). Etter D347 velger eleven bokstaven i bokstavlista
  (a–h); merker etter h skrives som rad.
- **Fase 3: Besvarelsespanelet (K3–K5, K8–K10, K12, A3, P4, P5).** Nytt panel ved siden av CAS.
  Rader per deloppgave, ●/○, svarfelt, «Mangler svar» og prikk på fanen. Figuren per deloppgave
  bruker avhengighetene i geometrimotoren (`lineage`, i dag `pub(crate)`) og `export_svg` med
  utsnitt; eleven kan flytte og zoome utsnittet.
  Bygget 2026-12-10 på grenen `t3/besvarelsespanel-b9-fase3` (filformat 3.1: `answers`, `figures`
  per oppgave og `included` per CAS-rad; se ARCHITECTURE.md «Besvarelsen»). Agentens valg, ikke
  vedtatt av brukeren:
  - Svaret er nøklet på bokstaven (P4 bokstavelig). Flyttes merket, følger svaret med; får merket
    ny bokstav (b → c), blir b-svaret «Svar uten deloppgave (b)» og c står uten svar. Et svar med
    bare mellomrom regnes som manglende. «Slett» på et svar uten merke kan angres fra beskjeden.
  - Rader uten bokstav står først uten overskrift og uten svarfelt (oppdraget; skissen har
    overskriften «Før første deloppgave»). De får figur som de andre.
  - ●/○: et klikk som gir det regelen ville gitt, lagrer «ingen valg», så regelen gjelder igjen.
    Valget står når raden skrives om, og når raden flyttes til 3D. Det angres på radens flate: et
    valg på en 3D-rad angres i 3D, også når panelet står i 2D (orkestratorens valg etter review,
    som angre per flate ellers i appen).
  - Figuren tar bare med 2D-rader som er med (●), og objekter som vises i grafikken og kan tegnes
    (ikke tall og glidere). 3D-radene har egen figur, se B9 nedenfor.
  - Det tilpassede utsnittet rammer inn punktene, endene og hjørnene til objektene, ellipser og
    buer helt, med 15 % luft (minst 4 enheter. [forslag] Med ulåste akser gjelder minstemålet bare
    en utstrekning som er null, så lave søyler fyller figuren; agentens valg i W46). Et lagret utsnitt som ikke kan tegnes, gir det
    tilpassede. Riktig zoom skal ikke være en del av elevens kompetanse (brukerens valg
    2026-12-15, A3), så for funksjonsgrafer tas med nullpunkter, topp- og bunnpunkter,
    skjæringen med y-aksen, skjæringer mellom grafene og endene av definisjonsmengden
    (`Construction::graph_frame`, regelen i `setika-api/src/render/view_fit.rs`). Funksjoner uten
    definisjonsmengde letes det i fra −10 til 10, ikke i elevens utsnitt, så figuren er den samme
    uansett hvor eleven har panorert; en graf uten særpunkter (`1/x`, `e^x`) gir et utvalg av
    punktene innenfor samme område (er alle utenfor ±10, som `1000/x`, brukes de nærmeste).
    Rette linjer, også loddrette, har et punkt på linja og skjærer grafene. Hver graf har minst ett
    punkt, så en graf ved siden av et punkt vises selv om y-skjæringen er for langt unna. Nullpunkter tas alltid med. Skjæringen med y-aksen tas
    med så lenge den ikke drar rammen over fire ganger ut over resten (minst 30 enheter);
    `(x − 50)² + 7` har y-skjæring 2507 og får et utsnitt rundt toppunktet. [forslag] søkeområdet −10 til 10 og
    grensene 4 og 30 er agentens valg. Uten holdepunkter brukes utsnittet i grafikken.
    «Juster» overstyrer tilpasningen. Samme regel gir «Vis alt» i grafikkvinduet (`view_fit`).
    *For figuren i besvarelsen er regelen erstattet av D341, se «Én redigerbar besvarelse»; «Vis alt»
    følger fortsatt regelen her.*
  - **Målestokk på aksene (B25, brukerens valg 2026-12-15):** eleven kan strekke aksene i grafikken hver
    for seg (dra i en akse, eller Shift (x) eller Alt (y) med hjulet); «1:1» ved siden av «Vis alt»
    setter dem tilbake. Målestokken loddrett per vannrett lagres i dokumentet som `lockRatio` og `ratio`,
    og figuren i besvarelsen og PDF-en følger den (`graphics_ratio`). Er aksene ikke strukket, velger
    «Vis alt» og figuren selv ulik målestokk når innholdet med 1:1 bare fyller under en fjerdedel av
    vinduets bredde eller høyde (`STRIP` = 4 i `view_fit.rs`; orkestratorens valg etter at brukeren lot
    den velge), så `x² − 4` på 0 ≤ x ≤ 30 ikke blir en stripe. Sirkler, kjeglesnitt, buer, mangekanter
    og vinkler holder alltid 1:1, og en målestokk eleven har valgt overstyres aldri. Et utsnitt eleven
    har justert i figuren brukes som det er (dialogen sender tilbake utsnittet med bildets proporsjoner),
    og «Juster» har en egen «1:1»-knapp. Målestokken «Vis alt» velger selv, lagres ikke i dokumentet og regnes ikke som elevens valg:
    den forsvinner ved «1:1», ved elevens eget strekk, når en sirkel eller annen beskyttet form kommer til
    (eller innholdet ellers ikke lenger er en stripe), og ved bytte av dokument eller oppgave. Figuren
    velger da selv ut fra innholdet.
  - Agentens valg av ressursgrense er 32 MiB SVG-tekst totalt for figurene i én
    PDF-visning. Hvis grensen overskrides, får eleven beskjed og kan velge ut færre rader.
  - «Juster» er en dialog med figuren forstørret: dra, rull, piltaster, −/+, «Tilpass», «Avbryt»
    «1:1» (utvider utsnittet så enhetene er like lange) og «Ferdig». «Tilpass» lagrer «ingen valg».
  - Prikken på fanen har teksten «Mangler svar: …» som beskrivelse, så fanens navn er uendret.
  - Etter review: en fil med et svar under noe annet enn en bokstav a–z, eller et svar over
    grensen, avvises ved åpning med melding (teksten kuttes eller kastes ikke). Et utsnitt under
    en ugyldig nøkkel droppes. Svarfeltet tar ikke imot tekst mens et bytte av oppgave eller
    dokument pågår. «Angre» etter «Slett» trekkes når noe nytt er skrevet for bokstaven.
- **Fase 4: PDF (K6, K7, K11).** Forhåndsvisning, eksport, topptekst og CAS-loggen som valgfritt
  vedlegg. Eksporten ligger i skallet (`src-tauri`), ikke i `files.rs` (se fase 0).
  Bygget 2026-12-10 på grenen `t3/besvarelse-pdf-eksport` (filformat 3.2: `header` og
  `cas_log_attached` i dokumentet; se ARCHITECTURE.md «Besvarelsen»). Agentens valg, ikke vedtatt
  av brukeren:
  - Utskriften (`src-tauri/src/pdf.rs`) ligger i skallet, men `export_pdf` er en rad i tabellen i
    `setika-api/src/storage/files.rs` (skriver, som «Lagre»): dialogen, eksamensreglene
    (`FileCommand::begin`, dialogen logges gjennom `Watched`) og skrivingen
    (`appdata::write`) er de samme som for andre filer. I eksamensmodus er eksporten tillatt som
    lagring; utskriftspanelet vises aldri. Motoren sjekker at revisjonen er den grensesnittet la ut
    sidene for, før og etter utskriften (`delivery.outdated`).
  - Grensesnittet deler selv i A4-sider (`components/answers/DeliveryPages.tsx`), ikke `@page`-marger:
    toppteksten står i hver side, og forhåndsvisningen er de samme sidene som skrives ut. Rader
    deles mellom sider (figuren står på den første), lange svar deles på ord, en overskrift
    flyttes med det som følger, og det som ikke får plass, krympes (aldri klippes).
  - Toppteksten: «Kandidat 1234 · Fag» til venstre, «dato · side n» til høyre, på alle sider også
    vedlegget; tomme felt hoppes over. Maks 100 tegn per felt (`file.headerTooLong`).
  - Svar uten deloppgave tas med og merkes (oppdraget, ikke skissen). Rader før første merke står
    uten overskrift. Figuren er 264×208 px.
  - Forhåndsvisningen dekker arbeidsområdet (som skjules med `visibility`, så det beholder
    tilstanden); valget «Arbeid / Forhåndsvis PDF» står i oppgaveraden.
  - Kopien som skrives ut, legges inn mens eksporten pågår (`height: 0` på skjermen). Den første
    eksporten i en økt ga tomme sider i WKWebView og de neste innholdet; en enkel side som lå inne
    lenge før utskriften, ble riktig også første gang. Årsaken er ikke funnet (docs/gjenstar.md).
    Eksporten må ikke vente på `requestAnimationFrame`: den kommer ikke når webviewen er skjult.
  - «Skriv ut …» viser også merket som overskrift, med nummeret beholdt.
- Etter Codex-review (rettingsrunde 1, 2026-12-10; orkestratorens triage, agentens løsninger):
  - Motoren sjekker PDF-en før den skrives (`files.rs` `check_pdf`, med `lopdf`): like mange sider
    som grensesnittet la ut, og minst én skrift på hver side. Feiler sjekken, skrives den ut én
    gang til; feiler den igjen, skrives ingen fil (`export.pdfIncomplete`). Dette erstatter
    oppvarmingen i skallet, så den blanke første utskriften fanges av samme sjekk.
  - Eksporten skriver bare til `.pdf` (endelsen legges til når den mangler, andre avvises; finnes
    fila med endelsen fra før, avvises den, `export.pdfExists`) og aldri
    over det åpne dokumentet (stiene sammenlignes etter `canonicalize`).
  - Utskriftsjobben (`pdf.rs` `Job`) eier en egen midlertidig fil og svaret til den er ferdig eller
    feilet; går ventetiden (120 s) ut, svarer eksporten med feil, mens jobben rydder selv når
    webviewen svarer. En ny eksport avvises mens en jobb pågår. Avsluttes appen midt i, ryddes
    den midlertidige fila ved neste eksport. macOS før 11 får `export.pdfOldSystem`.
  - `delivery_*` og `export_pdf` godtar alle oppgavene i dokumentet (også en slettet som kan
    angres), men ikke id-er fra et dokument som er byttet ut (`rpc.rs`).
  - Grensesnittet: animasjoner stoppes før eksporten; hurtigtastene for angre og verktøy virker
    ikke i forhåndsvisningen, og arbeidsflaten bak er `inert`; toppteksten tar ikke imot tekst
    mens dokumentet byttes. En rad som er for bred, legges under figuren og krympes så langt det
    trengs. Vedlegget og svarradene viser feilmeldinger og merknader (nye punkter) som i CAS.
    Figuren har navnet «Figur til a)».

## Fase 0: resultat (2026-12-10, agentens anbefaling, godtatt av brukeren samme dag)
Webviewens egen utskrift lager PDF uten dialog: på macOS `WKWebView.printOperationWithPrintInfo:`
med egen `NSPrintInfo` (A4, lagres rett til fil); på Windows `ICoreWebView2_7::PrintToPdf`. Begge
bruker utskrifts-CSS og deler i sider selv. (Linux kom til 2026-12-15 med E71, se
[linux-test.md](linux-test.md).) Avgjørende: matten er MathML satt i STIX Two Math av
webviewen, og ingen Rust-vei (typst, krilla/svg2pdf) setter den likt med appen.
- Kjørt på macOS i den ekte appen: 2 A4-sider, sideskift med `break-before: page`, ingen bilder,
  alle skrifter innebygd, æøå og matte kan søkes i. I fase 4 ble A og x lest som ! og $ i CAS-loggen på Mac. Fra 2026-12-12 beholder
  enkle latinske variabler tegnkoden sin ved utskrift. Tekstuttrekk for A og x kontrolleres i
  `ui/e2e-app/pdf.test.mjs`. Brede rader skaleres samlet etter måling i full størrelse. Mac-testen sjekker at siste ledd i en sum med 90 ledd blir med i PDF-en.
- Kjørt på Windows 11 (WebView2, VM-en på hermes, GitHub-kjøring 48568200012): samme resultat, 2
  A4-sider, ingen bilder, alle skrifter innebygd, æøå kan søkes i. Figurteksten ble Segoe UI.
- For fase 4: alt må holde seg innenfor sidebredden (ellers krymper WebKit hele siden); besvarelsen
  trenger et eget utskriftsark (knapper og rullekanter må bort); figurteksten bruker `system-ui`
  (`svg.rs`) og blir ulik på macOS og Windows; macOS trenger en delegate for «ferdig/feilet»;
  Tauri bør låses til minor-versjon når `with_webview` brukes.
- Grenen `t3/investigate-vector-pdf-export` (c17fbd92) er en sjekk og flettes ikke.

## B9. Brukerens valg for 3D, regneark og Python

- 3D-figuren følger inkluderte rader og objektene de bygger på i hver deloppgave.
  Figuren bruker oppgavens kameravinkel og vises i både besvarelsespanelet og PDF-en.
- Eleven kan krysse av for hele regnearket og Python-koden hver for seg i hver oppgave.
  Valgene lagres i dokumentet. Python-utskriften er med fra B22 A5 (se «Python som deloppgave»).
- Agentens valg for lesbarhet er å vise regnearkets beregnede celleverdier med opprinnelige
  radnumre og kolonnebokstaver. Helt tomme rader og kolonner utelates. Brede ark deles
  i grupper på inntil seks kolonner. Python-koden beholder innrykk og linjeskift.

## Regnearket i besvarelsen (2026-12-14)
Regnearket står i oppgaven både i forhåndsvisningen og ved utskrift.

Bestemt av brukeren:
- **Besvarelsen er det eneste dokumentet.** Eleven leverer den, og sensor retter den. Regnearket
  vises der både slik eleven ser det og med alle formlene; det finnes ikke noe eget vedlegg.
- **Deloppgaveskille i regnearket.** Eleven gjør et skille mellom to rader til en deloppgave fra
  radmenyen. Skillet ligger mellom radene og har ikke eget radnummer, så ingen celler, formler
  eller områder flytter seg. Radene under skillet b) hører til deloppgave b til neste skille.
  Slettes alle radene til en deloppgave, forsvinner skillet, og neste deloppgave begynner der;
  tekstsvaret står som før (P4). Slettes bare noen av radene, står skillet (E44 (3), sporet
  `stat`s forslag; før ga dette feilkoden `sheet.markerCollision`).
- **Deloppgavene ordnes alfabetisk** i besvarelsen, uansett om de kommer fra CAS, regnearket eller
  begge. Bokstaven foreslås automatisk som før (neste ledige).
- **Deloppgaver kan få nytt navn etter at de er laget.** Agentens forslag, godtatt av brukeren:
  «Endre navn» på overskriften i besvarelsespanelet (og på skillet i regnearket) endrer alle
  merkene med bokstaven i CAS (2D og 3D) og regnearket, og flytter tekstsvaret og utsnittet, som
  ett angresteg. Finnes bokstaven fra før, slås radene sammen; har begge tekstsvar, nektes det med
  en melding. Å skrive om en merkerad i CAS for hånd flytter ikke svaret (P4).

Agentens forslag som er brukt i implementasjonen, fortsatt åpne for endring

- Regnearket før CAS-radene når én deloppgave har begge, så tekstsvaret.
- Radene over første skille kommer før første deloppgave.
- Et diagram over arket hører til deloppgaven der hjørnet øverst til venstre er festet.
- Avkrysningen styrer alle utsnittene og diagrammene for oppgaven. Deloppgavene og tekstsvarene blir stående hvis arket velges bort.

### Diagrammer og Excel (B24 og B25)

Brukeren har valgt stolpe, gruppert stolpe, stablet stolpe, linje, sektor og histogram.
Eleven markerer datakolonnene og velger type i galleriet under «Diagram ▾» (D339). Sortering er utelatt etter brukerens valg.

Brukerens valg 2026-12-16 (V20, B30 Q46 og Q47):
- Tittel og aksenavn er valgfrie. Histogrammets y-akse heter «Frekvenstetthet»; for det relative kan det også stå «Rel. frekvenstetthet» (brukerens valg 2026-12-17, M1 i `beslutninger.md`).
- Enheten skrives i aksenavnet, f.eks. «Høyde (cm)» (D339 erstatter de egne enhetsfeltene).
  Unntaket er histogrammets y-akse: i regnearket heter den alltid «Frekvenstetthet» og har ingen
  enhet (D330/M1). Navnet kan ikke endres, og motoren godtar ikke en fil med et annet navn.
  «Relativ frekvenstetthet» finnes når histogrammet sendes til grafikken.
  Aksenavnene foreslås fra kolonneoverskriftene når diagrammet settes inn, og eleven endrer
  tittel og aksenavn rett på diagrammet.
- «Vis verdier» er av som standard. På: tallet på hver søyle, i hvert segment av stablede
  stolper og ved punktene, og prosent i sektor. I histogrammet velger eleven frekvens eller
  frekvenstetthet, og diagrammet sier hvilket.

Agentens valg (forslag, ikke avklart med brukeren):
- Enheten skrives «Navn (enhet)», for eksempel «Frekvenstetthet (elever per år)»; uten navn
  bare «(enhet)». Sektor har ingen akser.
- Forslaget leser samme overskriftsrad som diagrammet (den andre cellen i første rad er tekst).
  y-aksen får bare forslag med én serie. Feltene nullstilles når diagrammet er laget.
- Tallene fra celler skrives som cellen viser dem. Frekvenstetthet og prosent regnes ut og følger
  dokumentets avrunding. Teksten lages i Rust (`ChartView::value_labels`), lik for alle tegnerne.
- Prosenten i sektor står i forklaringen ved siden av navnet, og bare når «Vis verdier» er på
  (før sto den alltid der).
- Orkestratorens valg (forslag): hver sektor viser sin egen andel avrundet, så summen kan bli
  99 % eller 101 %. Resten fordeles ikke, for da ville en sektor vist et tall som er feil.
- Histogrammet viser frekvens som standard. «Tall på søylene: …» står under diagrammet, lagret på
  språket diagrammet ble laget på, som navnet på y-aksen.
- Plasseringen (`ui/src/sheet/chartLabels.ts`): inni søylen ved enden når det er plass, ellers
  like utenfor; stående når søylen er for smal. Et tynt segment i en stablet søyle får tallet i
  luften til høyre, og søylene er da smalere. I linjediagram står tallet over punktet og flyttes
  høyere ved kollisjon. Tall med hvit bunn. Får et tall ikke plass med lesbar skrift, eller ville
  det gått opp i navnet på y-aksen, utelates det, og diagrammet sier «Ikke plass til alle tallene».
- Valgene settes når diagrammet lages (et diagram kan ikke redigeres; fjern det og lag nytt).
  De lagres med diagrammet (filformat 3.10).

**Send til grafikk (B30 Q49, brukerens valg 2026-12-16).** Histogram og linjediagram kan legges i
2D-grafikken som objekter med ekte akser, så eleven kan tegne en funksjon oppå. Linjediagrammet
krever tall på x-aksen. Histogrammet beholder klassegrensene, høyden er frekvenstetthet, og det kan
i stedet vises som relativ frekvenstetthet (samlet areal 1). Det står på kortet om objektet er
koblet til arket eller en kopi, og figuren kommer med i PDF-en.

Aksenavn, målestokk, rutenett og de andre visningsvalgene for grafikken hører til oppgaven, så en
sending i én oppgave ikke endrer figurene i en annen (brukerens valg 2026-12-16, Q50 O1).
Deloppgavene i en oppgave deler grafikken og valgene.

Agentens valg (forslag, ikke avklart med brukeren):
- Linjediagrammet er koblet («Send til grafikk»), som punktene fra regresjonen: en punktliste og en
  `Polylinje` per serie følger cellene. Radene er de som var med da det ble sendt. Rekkefølgen i
  arket beholdes, uten sortering etter x.
- Heter et objekt det samme som en av cellene (`B2 = 7` i grafikken), nekter sendingen, listen fra
  en merking og regresjonspunktene med `sheet.cellNameTaken`, for objektet går foran cellen når
  uttrykket regnes (E82, forslag fra sporet `stat`). Et objekt med et cellenavn kan ikke lages
  etter sendingen, og en CAS-rad som `B2 := 7` tar ikke over cellen.
- Histogrammet er en kopi med faste tall («Kopier til grafikk»): klassegrensene er intervalltekst
  som et objekt ikke kan vise til, og en kobling bare til frekvensene kunne tegnet galt histogram.
- Aksenavnene kommer fra diagrammet, med «Relativ frekvenstetthet» på y-aksen for det relative.
  Aksene blir ulåste med en målestokk som rammer inn figuren. Objekter, navn og målestokk er ett
  angresteg.
- Har oppgaven objekter i 2D-grafikken fra før (i noen deloppgave), endres verken navn eller
  målestokk (orkestratorens valg i W46, avgrenset til oppgaven med E80). Figuren rammes inn med
  målestokken oppgaven har, og eleven får vite at aksene ikke er tilpasset. Lave søyler kan da se
  flate ut, også i PDF-en. Regresjonens «Kopier til grafikk» følger samme regel, og målestokken
  den setter, er i samme angresteg som punktene og modellen (E81). Regresjonsvinduet i CAS rammer
  inn punktene mens de skrives, men lar målestokken stå når oppgaven har andre figurer (E80,
  forslag fra sporet `stat`).
- Histogrammet får en synlig bildetekst som sier hva søylene viser: «Relativ frekvenstetthet» eller
  «Frekvenstetthet», den siste med enheten (orkestratorens valg i W46; uten enhet for den relative,
  for diagrammets enhet gjelder antall). Teksten står ved den høyeste søylen, i 15 px.
- Med like klassebredder tegner `Histogram` tallene som høyder, så listen i kopien har da
  tettheten (`4/5`), ikke frekvensen.
- Figuren sendes alltid til Grafikk, ikke Grafikk 2.

Intervaller er egne celleverdier. Eleven kan skrive `[a, b>`, `<a, b]`, `[a, b]` og `<a, b>`,
også med vinkeltegnene `⟨ ⟩`, semikolon eller uten mellomrom. Komma skiller grensene.
Desimaltall skrives med punktum. `0-10` og `0–10` er tekst. XLSX beholder intervallteksten.
Et intervall med desimalkomma i en grense (`[0,5, 1>`, `[1, 2,5>`, `[0,5; 1>`) gir meldingen om å
bruke punktum, ikke stille tekst (E44 (2), PLs valg). `[1,2,3]` er fortsatt tekst.

Histogrammet viser frekvens delt på klassebredde og sentrerer intervallene under søylene.
For ikke-negative heltallsgrenser bruker Excel-eksporten en hjelpetabell med fem punkter
per klasse, et arealdiagram med datoakse og en usynlig linjeserie for etikettene i midten.
Andre grenser gir et bilde. De andre diagramtypene blir redigerbare Excel-diagrammer.
Aksenavn med enhet og tallene følger med: som dataetiketter knyttet til cellene (i sektor regner Excel
prosenten selv, med dokumentets antall desimaler, så den stemmer etter at dataene er endret der),
i histogrammet som faste etiketter over søylene med «Tall på søylene: …» som tittel under x-aksen,
og tegnet inn i bildet. Bildet har ingen tallskala, så søylene der har alltid frekvenstettheten,
eller frekvensen når den er valgt med «Vis verdier».

Agentens forslag for import er innholdet på første ark fra den aktive cellen. Formler som
ikke kan tolkes, beholdes som tekst med varsel. Diagrammer og formatering importeres ikke.

## Innlevering i EPS

[Udirs veiledning for eksamen](https://www.udir.no/eksamen-og-prover/eksamen/administrere-eksamen/)
oppgir blant annet PDF, DOCX og GGB som tillatte filtyper. Setika-formatet er ikke oppført.
Ved besvarelse utenfor systemet anbefaler Udir én samlet PDF. Besvarelsen skal være anonym.
Kontrollert 2026-12-12. Ingen fil ble levert til EPS.

## Kontroll av PDF

U3 og U4 dekkes av `besvarelse-pdf.test.mjs` og `e2e-app/pdf.test.mjs` for valg av forhåndsvisning,
topptekst og eksport. Rust-testene i `setika-api/tests/it/delivery.rs` prøver blank første utskrift, ny utskrift
og vern av eksisterende fil ved feil. Mac-testen teller faktiske utskriftsforsøk i testbygget. Direkte eksport fra Arbeid og eksport
etter forhåndsvisning starter hver sin app. Begge ga lesbar tekst på første forsøk, også før
endringen som lar WebKit tegne ferdig etter at utskriftsstilen er lagt inn. Den tidligere
blanke siden lot seg ikke gjenskape. Kontroll og nytt forsøk beholdes.
Dette dokumentet definerer ingen U7 eller U11.

## Python som deloppgave (2026-12-15, B22 A5)

Bestemt av brukeren:
- Python kan være en deloppgave. Hver deloppgave lagrer sin egen kode og utskriften fra siste kjøring.
- En kjøring som feiler viser feilmeldingen som utskrift.
- Kode og utskrift kommer med i besvarelsen og PDF-en. Over 20 linjer vises de 5 første,
  «⋮ (N linjer utelatt)» og de 5 siste. Det gjelder bare visningen; den lagrede utskriften er hel.

Bestemt av orkestratoren: koden og utskriften som vises, skal komme fra samme kjøring. Endrer
eleven koden etter kjøringen, beholdes utskriften, merket «Koden er endret etter siste kjøring»
står i Python-panelet, i besvarelsespanelet og i PDF-en til eleven kjører på nytt.

Agentens valg (forslag, ikke avklart med brukeren):
- Teksten lagres som utskrift (stdout, stderr, elevens svar til `input()` og feilteksten).
  Figurer og turtle-tegninger lagres som bilder, se «Figurer og turtle (B26)» under.
- Feilteksten er Pythons egen (`traceback`), ikke den oversatte kortoverskriften.
- En stoppet kjøring lagres ikke.
- Utskriften lagres bare under bokstaven kjøringen startet på. Er koden tømt eller deloppgaven gitt nytt navn mens programmet kjørte, lagres den ikke, og eleven får beskjed («Utskriften ble ikke lagret: programmet er borte eller flyttet.»).
- Utskrift over 1 MiB avvises med melding i stedet for å kuttes.
- Eleven lager en Python-deloppgave med velgeren i Python-panelet (neste ledige bokstav tilbys).
  Programmet uten deloppgave beholdes, og «Python-kode» er fortsatt en avkrysning per oppgave.
- Python ligger i deloppgaveseksjonen i PDF-en, etter regnearket, ikke på en egen vedleggsside.
- Tømmes editoren, fjernes programmet og utskriften.
- Den lagrede utskriften settes ikke tilbake i konsollen når dokumentet åpnes igjen; panelet
  viser bare om den er utdatert.

### Figurer og turtle (B26)

Bestemt av brukeren (2026-12-15, Q18): figurer (matplotlib m.fl.) og turtle-tegninger fra et
Python-program kommer med i besvarelsen og PDF-en, ikke bare tekstutskriften. Et bilde hører til
samme deloppgave og samme kjøring som koden, og «utdatert»-merket gjelder også bildet.

Agentens valg (forslag, ikke avklart med brukeren):
- Bildene fra siste kjøring (`PythonRun::images`) lagres som PNG i arkivet
  (`python/<nr>[/<bokstav>]/figur-<i>.png`), ikke som base64 i `document.json`. Filformat 3.8.
  Bredde og høyde leses fra PNG-hodet i Rust, aldri fra panelet.
- Rekkefølgen er den bildene ble laget i; de vises under utskriften i panelet og i PDF-en.
- Turtle lagrer sluttbildet av tegningen, ett bilde per `Screen`/tegnevindu.
- Grense per kjøring: 10 bilder og 8 MiB PNG til sammen; alternativteksten kortes til 1000 tegn.
  Over grensen avvises hele kjøringen med feilkode (`python.tooManyImages`,
  `python.imagesTooLarge`, `python.badImage`), ingenting kuttes stille. Det samme gjelder
  utskrift over 1 MiB.
- Kjøringen lagres samlet (`python_set_run` tar utskrift og bilder i ett kall), så teksten og
  bildene kan ikke komme fra hver sin kjøring. Avvises en ny kjøring, markeres den forrige som
  utdatert i stedet for å stå igjen som fersk (retter også E60 F5).
- En stoppet kjøring lagres ikke, hverken tekst eller bilder.
- Lagringen av en kjøring (også å lage turtle-bildet) er ventende fra kjøringen er ferdig, så et
  bytte av oppgave venter på den. Er byttet i gang eller gjort, ligger programmet ikke i oppgaven
  kjøringen startet i, og ingenting lagres.
- Et bilde Rust godtok (gyldig PNG-hode), men nettleseren ikke kan dekode, gir en plassholder
  med beskrivelsen og «Bildet kan ikke vises» i panelet og i PDF-en; de andre bildene og sidene
  står.
- En fil der et bilde mangler i arkivet eller ikke er PNG, avvises med feilkode
  (`file.pythonImageMissing`, `file.pythonImageNotPng`) i stedet for å miste bildet.
- Bildene hentes etter id (fingeravtrykk av PNG-en) med `answer_python_image`; er kjøringen
  byttet ut i mellomtiden, gir det `python.imageGone`, ikke feil bilde.

## Sannsynlighet i besvarelsen (B20, 2026-12-14)

Bestemt av brukeren (Q3, O3): «Sett inn i besvarelsen» i sannsynlighetspanelet lagrer utregningen
som en egen post under den aktive deloppgaven, med flere poster per oppgave. Grafen kommer ikke med.

Bygget slik (agentens valg, ikke avklart med brukeren): posten er en CAS-rad med feltet `probability`
(fordeling, parametre, hendelse; `probability/post.rs`, filformat 3.5) som legges nederst i 2D-loggen,
altså i siste deloppgave. Den er én rad som alle andre: ●/○ i besvarelsen, sletting og angring i CAS,
og `$n` regner videre med sannsynligheten. Det lagrede svaret er ikke fasit; svaret regnes ut på nytt
hver gang loggen vises, så posten kan ikke bli utdatert. Posten vises som `Binomisk(20, 0.3): P(X ≥ 8)`
med svaret skrevet som i CAS-radene (punktum og tre desimaler som standard, se ARCHITECTURE «Avrunding av svar»). Kanttilfeller: E38 (25). Test: `tests/it/probability_posts.rs`,
`e2e/besvarelse.test.mjs`.

## Én redigerbar besvarelse (D341, D343, D347, Q28; 2026-12-18)

Bygget av sporet `besvarelse` i langkjøringen 2026-12-18. D341 er specen; det som står under som
agentens valg eller PLs valg, er ikke brukerens.

- **Visningen.** Segmentet «Arbeid | Besvarelse» i oppgaveraden. «Besvarelse» legger én lang hvit
  flate over arbeidsområdet, uten sider: alle oppgavene etter hverandre, redigerbare der de står.
  Det gamle panelet og «Forhåndsvis PDF» er fjernet. Redigeringskommandoene tar `source` (oppgaven),
  så en oppgave som ikke er aktiv kan redigeres uten fanebytte. Kode: `ui/src/components/answers/AnswerSheet.tsx`.
- **Hva som vises (D347).** Bare deloppgaver med merke. En tom oppgave viser «Ingen deloppgaver ennå.».
  Et Python-program uten bokstav står under oppgaveoverskriften (D343). R² er ikke med (Q28).
- **Delen uten bokstav (PLs valg Q1).** Rader før første merke, eller hele oppgaven uten merker, har
  eget tekstsvar, lagret under nøkkelen `""` i `answers` (samme nøkkel som utsnittet). Delen står alltid
  i en oppgave uten bokstaver, ellers bare når den har rader eller tekst. Den regnes aldri som manglende
  svar, og i PDF-en får den «Tekstsvar:» bare når det står tekst der (agentens valg).
- **Deloppgaven.** Radene til venstre som inntasting → svar med nummer (inntastingen grå, 10.5 pt;
  svaret 12 pt; agentens forslag), figuren ved siden av, så bildeposter og «Tekstsvar:» (11 pt). Lange
  rader brytes. ●/○ står på hver rad i flaten; PDF-en viser bare radene som er med.
- **Utsnittet.** Figuren er 340 × 255 px. Uten valg fra eleven rammer den inn punktene radene finner
  (nullpunkter, ekstremalpunkter, skjæringer, punktene radene definerer) og y-skjæringen
  (`assignments/figure_points.rs`, `render/view_fit.rs`). Finner radene ingen punkter, brukes elevens
  utsnitt i grafikken. «Juster» overstyrer.
- **Regneark og Python.** Regnearket med verdier og formler, diagrammet ved siden av. Python i full
  bredde med linjenumre, utskriften til venstre og plottene til høyre.
- **Bildeposter.** `answer_add_image {source?, letter, base64, alt}` legger et PNG-bilde inn i
  besvarelsen under en deloppgave (eller oppgaven, `letter: null`); høyst 20 per oppgave
  (`MAX_ANSWER_IMAGES`). Bildene lagres i `Task::images` (filformat 3.14) og følger bokstaven ved
  navnebytte. «Slett» kan angres; bildet kommer da tilbake sist (agentens valg).
- **Tekstsvar med matte.** Feltet er redigerbart der det står (`TextAnswer.tsx`). Ctrl+M (⌘M på Mac)
  eller «Sett inn matte» lager en formel der markøren står; to mellomrom eller → på slutten går ut
  av den, og et hint sier det. Tre tilstander: ferdig, i tekst, i formel. Esc går ett nivå ut. Lim
  inn og slipp gir ren tekst; Enter gir linjeskift.
- **Formatet.** Formlene lagres som LaTeX inne i teksten, `\(…\)`; en skråstrek eleven skriver i
  teksten lagres som `\\`, så den aldri kan starte en formel (agentens valg). Linjeskift er `\n`.
  Motoren lagrer teksten som den er; bare grensesnittet leser formlene (`ui/src/answers/answerText.ts`)
  og setter dem med MathML og Lete Sans Math. En formel er et eget element (`span.ta-math[data-latex]`),
  og klikk på svar (D342) setter inn en ferdig formel der markøren står (`ui/src/cas/answerPick.ts`,
  `registerTextAnswerTarget` i `TextAnswer.tsx`).
- **Sideinndelingen i PDF-en.** Hver oppgave starter på ny side (som før). En oppgave holdes på én side
  når den får plass; ellers deles den mellom deloppgaver, aldri inne i en
  (`ui/src/answers/paginate.ts`). Er én deloppgave høyere enn en hel side, deles den mellom rader,
  tabellrader eller kodelinjer, med tabellhodet gjentatt (agentens valg). Formler deles aldri.

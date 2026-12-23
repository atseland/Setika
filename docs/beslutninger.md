# Beslutninger

Fila sier hva eieren har bestemt om hvordan Setika skal oppføre seg. Et valg som står her, er tatt, og bare eieren kan endre det. Søk her før du spør.
Endres et valg, skrives raden om i samme commit som endringen. Det legges ingen ny rad med «ERSTATTER», og historikken står i git.
Et nytt valg får neste ledige D-nummer, nå D369. Numrene brukes ikke på nytt, fordi kode og docs viser til dem.
Bare eierens valg står her; agentenes forslag gjør det ikke. En kilde som begynner med `e6019582:`, er en fil eller linje slik den var på den commiten (`git show e6019582:docs/…`); fila er slettet eller skrevet om siden. Sier kildene forskjellige ting om et valg, tas motstriden med eieren.

## Produkt og teknikk

### CAS og matematikk

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D3 | 2026-12-16 | `a := 2` er global. | e6019582:docs/en-flate.md:124-129 |  |
| D4 | 2026-12-15 | I en trekant heter sidene etter hjørnet overfor (a overfor A osv.), og navnene vises i figuren; mangekanter med flere hjørner beholder tegnerekkefølgen (B22 A6). | docs/ARCHITECTURE.md:155 |  |
| D5 | 2026-12-15 | E38 (16) og (26): standard avrunding av svar er tre desimaler; vises ikke tallet slik (blir 0 eller ≥ 100 000), brukes standardform med like mange gjeldende siffer. | docs/ARCHITECTURE.md:1003-1006; docs/design/system/matematikk.md:14 |  |
| D6 | 2026-12-15 | A9: `NLøs` er alias for `Løs`; uten eksakt løsning gis et tallsvar merket som tilnærmet, og området gis som betingelse. | docs/inntasting.md:28 | Se også D18 og D44. |
| D7 | 2026-12-15 | Q3: intervall skrives bare som ulikhet (`0 <= x < 5`); `x ∈ [a, b]`, `⟨a, b⟩` og `D_f = …` gir feil med riktig form, og svar viser intervaller som ulikheter. | docs/inntasting.md:36 |  |
| D8 | 2026-12-15 | Q3/Q4: vektor skrives `[3, 4]` og `[1, 2, 3]` i inndata, svar og PDF; `[[1, 2], [3, 4]]` er matrise; fra punkter `Vektor(A, B)` og `Vektor(A)`. | docs/inntasting.md:37 |  |
| D9 | 2026-12-15 | Parameterlinje i rommet uten navn (`(1, -2, 3) + t*[2, 0, 1]`) blir en linje med automatisk navn fra `l`, som andre linjer uten navn (D362). | docs/inntasting.md:38 | Brukerens valg var et automatisk navn; at rommet følger `l`-rekken i D362, er agentens følgevalg. Resten av linje-og-plan-raden i kilden er forslag. |
| D10 | 2026-12-15 | Q5/Q8: notasjonen avgjør punkt og vektor: `(a, b)` er punkt, `[a, b]` vektor; punkt + vektor gir punkt, tall · vektor gir vektor, `A + B` gir feil, `B − A` gir hint «Skriv Vektor(A, B)». | docs/inntasting.md:39 |  |
| D11 | 2026-12-15 | Q12: `A − u` og `u + A` gir et punkt, mens `A*B` og `2A` gir feil med forslaget `Vektor(A)`. | docs/inntasting.md:39 | `A/2`, `−A`, `A^2` og `(A + B)/2` er orkestratorens følgevalg, ikke brukerens. |
| D12 | 2026-12-15 | Q7/Q8: `AB` med to punkter er lengden av linjestykket, også med O (ingen origo-regel); vektoren skrives `AB := Vektor(A, B)`, og elevens egen definisjon av `AB` går foran. | docs/inntasting.md:40 |  |
| D13 | 2026-12-15 | A7 (B22): regnearket har `SummerProdukt`/`SumProduct`, og et ukjent funksjonsnavn i regnearket foreslår en hjelpekolonne. | e6019582:docs/review/2026-12-14/visuell-eval.md:160 |  |
| D14 | 2026-12-14 | G1: gliderne «Lag glidere» lager, eies av raden som lagde dem; bare den radens graf følger dem, og a og k forblir frie navn i andre rader. | e6019582:docs/en-flate.md:71-75; e6019582:docs/review/2026-12-14/visuell-eval.md:79 |  |
| D15 | 2026-12-23 | En funksjonsdefinisjon som bruker en vist glider (`a := 1.23456` vist i Grafikk), viser glidertallet uavrundet: `m(x) := a x + 1` gir `m(x) = 1.23456x + 1`. Svaret, grafen og radene som regner, følger glideren når den dras. Uendret fra 2026-12-14: en rad under som tegner noe bygget på en funksjon med glidere raden eier (D14), følger de gliderne i figuren, mens svaret står med `a`. | docs/en-flate.md (R2 og «Rader under ser ikke radens glidere») | Eierens valg 2026-12-23 (O1 på #71) for definisjoner. At O1 gjelder glidere eleven lager selv og verktøyglidere, og ikke glidere en rad eier (D14), er sporets lesning (S10), ikke eierens. Kilden og koden kalte 2026-12-14-delen «D1». |
| D16 | 2026-12-12 | Biter i delt forskrift kan ha parametre og symbolske grenser; når grensene har verdi, brukes den til å velge bit. | docs/inntasting.md:100 |  |
| D18 | 2026-12-12 | `Løs` og `NLøs` er samme kommando; søkeintervallet gis som betingelse (D112); tallsvar uten eksakt løsning har merknad og 12 siffer; søk uten treff er feil, `{}` bare når en eksakt metode har vist at løsning ikke finnes. | docs/inntasting.md:103 | Se også D6 og D44. |
| D19 | 2026-12-12 | V5: `Faktoriser` tar med reelle irrasjonale røtter; `CFaktoriser` tar med komplekse røtter. | e6019582:docs/review/2026-12-06/gap-giac.md:181 |  |
| D20 | 2026-12-12 | Lokale ekstremalpunkter (`Ekstremalpunkt`, `Toppunkt`, `Bunnpunkt`) utelater endene; `Maks(f)` og `Min(f)` gir globale verdier på avgrensede intervaller. | e6019582:docs/review/2026-12-06/gap-giac.md:190; e6019582:docs/review/2026-12-14/ndla-eval.md:177; e6019582:docs/review/2026-12-14/visuell-eval.md:180 |  |
| D21 | 2026-12-12 | Q5: sletter eleven en skrevet rad, går punktene som står under raden som «Punkter», med; ett angresteg tar alt tilbake (V10, O3). | e6019582:docs/review/2026-12-08/cas-flate-codex-backlog.md:34 |  |
| D22 | 2026-12-12 | V5 (H3): en rad vises ikke automatisk etter endring i en annen rad; Bytt løser det. | e6019582:docs/review/2026-12-09/en-flate-backlog.md:16 |  |
| D23 | 2026-12-12 | Et navn definert over kan ikke stå på venstresiden med `=`; en lagret Likning-rad `a = 3` under `a := b + 1` nektes. | e6019582:docs/review/2026-12-09/en-flate-backlog.md:47 |  |
| D24 | 2026-12-10 | Navnet et objekt har, står alltid i CAS-raden, uansett om navnelappen vises i grafikken; `style.label_visible` brukes ikke. | docs/ARCHITECTURE.md:149-151; e6019582:docs/review/2026-12-10/navn-i-cas-backlog.md:4,12 |  |
| D25 | 2026-12-10 | Sidene i en mangekant og selve mangekanten holdes utenfor CAS-raden (implementørens forslag, godtatt av brukeren). | docs/ARCHITECTURE.md:153-155 |  |
| D26 | 2026-12-10 | Skjæringspunkter, nullpunkter og ekstremalpunkter i 2D får eksakt svar i CAS-raden, løst fra definisjonene. | docs/ARCHITECTURE.md:157-158 |  |
| D27 | 2026-12-10 | Regresjon: CAS eier objektene; datalister blir CAS-rader, modellen en vanlig rad som bygger på datalisten, uten egen lagring i visningen. | e6019582:docs/regresjon.md:14-15 |  |
| D28 | 2026-12-10 | To flater, 2D og 3D, hver med egen CAS-logg og egne objekter; fanene heter 2D og 3D. | e6019582:docs/to-flater.md:13,15 |  |
| D29 | 2026-12-10 | Q7: kryssprodukt og romvektorer bare i 3D; en vektor med tre koordinater i 2D godtas ikke og får forslaget «Flytt til 3D». | e6019582:docs/to-flater.md:21-22 |  |
| D30 | 2026-12-10 | V12: en kjede av rader skrevet i 2D som bruker romuttrykk, kan ikke flyttes til 3D; eleven skriver radene i 3D. | e6019582:docs/to-flater.md:88-93 | Regelen `can_move` er agentens forslag; V12-valget gjelder konsekvensen. |
| D31 | 2026-12-09 | Glidere lages bare eksplisitt (knappen «Lag glidere a, b»); udefinerte navn avvises, og rader som bruker navn fra figuren, merkes «Fra figuren». | docs/ARCHITECTURE.md:481-490; e6019582:docs/en-flate.md:65-68 |  |
| D32 | 2026-12-09 | Loggen står i rekkefølgen eleven skrev, uten sortering eller gruppering etter type. | e6019582:docs/en-flate.md:12-13 |  |
| D33 | 2026-12-09 | Objekter fra Python, regneark, tastaturvalg og egne verktøy får en figurrad; en punktliste er én rad. | e6019582:docs/en-flate.md:14-15 |  |
| D34 | 2026-12-09 | Vis ved Enter: alt som kan tegnes, vises når raden lagres. | e6019582:docs/en-flate.md:16-17 |  |
| D35 | 2026-12-09 | Q10: ett navn har én definisjon; en rad som definerer et navn eleven alt har definert over, gir feilen «alt definert i rad n» med knapp til raden. Et automatisk navn viker for elevens (D363). En ny funksjon må ha nytt navn i samme oppgave. | e6019582:docs/en-flate.md:145-151 | Underpunktene R-a til R-e og H2 er orkestratorens utforming. |
| D36 | 2026-12-09 | Q11: `a = 5` med et nytt navn spør «Mente du: Definer a = 5 / Likning i a». x, y og z særbehandles: `x = 5`, `y = 2x + 1` og `z = …` er alltid likninger, uten spørsmål (D367; eierens valg 2026-12-22). | e6019582:docs/en-flate.md:173-175; samtalen 2026-12-22 |  |
| D37 | 2026-12-09 | Q12: en uklar rad tegnes og regnes etter reserve-tolkningen mens den venter på valget, og et lagret valg vinner alltid. | e6019582:docs/en-flate.md:176-177 |  |
| D38 | 2026-12-09 | Q13 punkt 1: `==` er den boolske sjekken, vises som ≟ i den formaterte raden, svarer sann/usann, spør aldri «Mente du» og definerer ikke. | e6019582:docs/en-flate.md:194,196-199 |  |
| D39 | 2026-12-09 | Q13 punkt 2: `a = 3` etter `a = 5` nektes (ingen svar, definerer ikke, tegnes ikke), med knappene «Gå til rad n» og «Sjekk i stedet om a = 3». | e6019582:docs/en-flate.md:200-204 | Ordlyden «Sjekk i stedet om a = 3» er brukerens. |
| D40 | 2026-12-08 | Kallhukommelse: verdien av hvert funksjonskall huskes, så a_n(x) = a_{n-1}(x) + a_{n-1}(x) koster n kall, ikke 2^n. | e6019582:docs/ytelse.md:1339-1341 |  |
| D41 | 2026-12-08 | A29: klikk på en kalkulatorrad setter inn svaret; uttrykket hentes tilbake med pil opp og Forrige, ikke ved klikk. | e6019582:docs/design/AVVIK.md:42 |  |
| D42 | 2026-12-08 | F1 del 2: tolkningen (definisjon/likning) lagres som eget felt i filen; `a = 3` er definisjon som standard; ved tvil spør appen (O4). | e6019582:docs/design/AVVIK.md:135 |  |
| D44 | 2026-12-08 | F24: `Løs` uten eksakt svar gir automatisk numerisk reserve med tydelig merke; eksakt løsning brukes videre også i desimalvisning. | e6019582:docs/review/2026-12-08/laererinnspill-backlog.md:20 | Se også D6 og D18. |
| D45 | 2026-12-07 | Et desimaltall i en CAS-rad gir desimalsvar (oppgaver med desimalkoeffisienter er praktiske oppgaver); motoren regner likevel eksakt inni. | docs/ARCHITECTURE.md:1034-1036; e6019582:docs/review/2026-12-06/gap-giac.md:175; e6019582:docs/review/2026-12-13/beta/runde2/L2-claude.md:116 | Om regelen også gjelder kalkulatoren, er ikke avgjort (gap-giac:193). |
| D46 | 2026-12-07 | A8: ett navn, én betydning i CAS og kalkulator; regnearket beholder Excel-navnene, men bruker den felles koden. | docs/inntasting.md:50-51; docs/inntasting.md:95 |  |
| D47 | 2026-12-07 | A1: `Sum`/`Produkt` med semikolon er rekke, uten semikolon summeres elementene. | docs/inntasting.md:52 |  |
| D48 | 2026-12-07 | A2: `Min`, `Maks`, `Snitt`, `Median`, `Standardavvik` og `Varians` tar tall eller liste; komma skiller alltid elementer, så desimaler skrives med punktum overalt. | docs/inntasting.md:53 |  |
| D49 | 2026-12-07 | A3: samme betydning uansett store og små bokstaver; `max`, `min`, `sum`, `product` er alias. | docs/inntasting.md:54 |  |
| D50 | 2026-12-07 | A4: trekantmedianen heter bare `Medianlinje`/`TriangleMedian`; `Median` er bare statistikk. | docs/inntasting.md:55 |  |
| D51 | 2026-12-07 | A5: `Lengde` er bare geometrisk lengde, antall elementer heter `Antall`; `Antall`, `Kvartil1`, `Kvartil3` finnes også for lister. | docs/inntasting.md:56 |  |
| D52 | 2026-12-07 | A6: en form som ikke finnes, gir feilmelding med riktig skrivemåte, aldri stille uregnet kall; `Maks` er ikke funksjonsmaksimum. | docs/inntasting.md:57 |  |
| D53 | 2026-12-07 | A7: én eier per regning: CAS eier eksakte svar, `setika-num` desimalsvar; regneark og geo kaller felles kode. | docs/inntasting.md:58 |  |
| D54 | 2026-12-07 | Delte navn som er samme begrep på ulike objekter (`Tangent`, `Nullpunkt`, `Vektor`, `Avstand`), beholdes. | docs/inntasting.md:59 |  |
| D55 | 2026-12-07 | Likningssett med parameter: `Løs` gir generelt svar og unntakstilfeller i `når`-form (`når a ≠ −1`, `{} når a = −1`), nullrader gir `{} når a ≠ 2` osv. («ja for nå»). | docs/inntasting.md:126-127 |  |
| D56 | 2026-12-07 | Fri ukjent vises uttrykt ved den andre ukjente (`x = 2 − y`), ikke med ny parameter t. | docs/inntasting.md:128 |  |
| D57 | 2026-12-07 | Ikke-lineære sett får casedrøfting bare der unntaksverdiene kan finnes eksakt, ellers en melding. | docs/inntasting.md:129 |  |
| D58 | 2026-12-07 | Svar med flere tilfeller vises som klamme med én rad per tilfelle; flere løsninger under samme betingelse og unioner vises på én linje. | docs/inntasting.md:133 |  |
| D59 | 2026-12-07 | Produkt og kvotient av røtter vises under én rot når det er en ekvivalens; bare visning. | docs/inntasting.md:134 |  |
| D60 | 2026-12-07 | Alle verdier er løsning vises som `x ∈ ℝ` (flere ukjente `x, y ∈ ℝ`), også med betingelse. | docs/inntasting.md:135 |  |
| D61 | 2026-12-07 | Én likning får full casedrøfting bare med nøyaktig én parameter, lineær i den ukjente og uten definisjonsbetingelser; likningssett drøftes alltid fullt. | docs/inntasting.md:136 | E35-unntaket er sporets forslag. |
| D62 | 2026-12-07 | Sum med to ledd der første er negativt og andre positivt, skrives med det positive først i svar (`2 − y`). | docs/inntasting.md:137 |  |
| D63 | 2026-12-07 | Definisjonsmengden hører til funksjonen (`f(x) := ..., 0 <= x < 5`); alle kommandoer regner innenfor den, og ingen søkevinduer lager endepunkter. | e6019582:docs/review/2026-12-06/gap-giac.md:199; e6019582:docs/review/2026-12-14/ndla-eval.md:81 |  |
| D64 | 2026-12-07 | A1 a: bare lukkede ender i definisjonsmengden kan være topp- eller bunnpunkt. | e6019582:docs/review/2026-12-06/gap-giac.md:200 |  |
| D65 | 2026-12-07 | CAS-motoren eier matematikken; analytisk der det går, ellers numerisk med svar merket som tilnærmet. | e6019582:docs/review/2026-12-06/gap-giac.md:203 |  |
| D66 | 2026-12-07 | `Ekstremalpunkt`, `Toppunkt`, `Bunnpunkt`, `Terrassepunkt`, `Vendepunkt` og `Nullpunkt` tar ikke formen `(f, a, b)`; feilmeldingen viser hvordan definisjonsmengde legges på funksjonen. | e6019582:docs/review/2026-12-06/gap-giac.md:204 |  |
| D67 | 2026-12-07 | F15: har CAS en generell løsning (`x = k·π`), viser grafen de eksakte punktene for k-verdiene i utsnittet; numerisk søk bare uten eksakt form. | e6019582:docs/review/2026-12-06/gap-giac.md:208 |  |
| D68 | 2026-12-07 | F16: `Ekstremalpunkt(sin(x))` i CAS gir generell form, som `Nullpunkt`. | e6019582:docs/review/2026-12-06/gap-giac.md:210 |  |
| D69 | 2026-12-07 | F17: periodiske løsninger med halvåpen definisjonsmengde løses analytisk, og løsningen oppgir begrensningen på k. | e6019582:docs/review/2026-12-06/gap-giac.md:211 |  |
| D70 | 2026-12-07 | F18: ett nullpunkt gir én formel med absoluttverdi; flere eksakte nullpunkter gir delt forskrift med skjøtede konstanter og én C; ellers melding som foreslår bestemt integral. | e6019582:docs/review/2026-12-06/gap-giac.md:212 |  |
| D72 | 2026-12-07 | Delt forskrift: motoren gjør ikke det faglige for eleven, og det finnes ingen `Kontinuerlig`-kommando; definisjonen har flere biter på definisjonsnivå (K2), og kommandoene deler opp per bit. | e6019582:docs/review/2026-12-06/gap-giac.md:217,218 | Se også D109. |
| D73 | 2026-12-07 | `×` er alltid vektorproduktet av to romvektorer (ikke definert i planet, aldri gange eller skalarprodukt); `·` er gange og skalarprodukt. | e6019582:docs/review/2026-12-06/gap-giac.md:173 |  |
| D75 | 2026-12-07 | V3: `Toppunkt`, `Bunnpunkt` og `Terrassepunkt` klassifiserer med fortegnet til f'; funksjonsdrøftingen heter `Toppunkt`, kjeglesnittet `KjeglesnittToppunkt`. | e6019582:docs/review/2026-12-06/gap-giac.md:178 |  |
| D76 | 2026-12-07 | V4: sammenligninger uten ukjente gir sann/usann. | e6019582:docs/review/2026-12-06/gap-giac.md:180 |  |
| D77 | 2026-12-07 | V7: `Grense(f, x, a, +/-)` gir ensidig grense; uten fjerde argument er grensen tosidig. | e6019582:docs/review/2026-12-06/gap-giac.md:183 |  |
| D78 | 2026-12-07 | O3: `Ekstremalpunkt` gir topp- og bunnpunkter, ikke terrassepunkter. | e6019582:docs/review/2026-12-06/gap-giac.md:184 |  |
| D79 | 2026-12-07 | O4: kan en buelengde eller et annet integral regnes eksakt, skal svaret være eksakt (uttrykk forenkles før integrasjon). | e6019582:docs/review/2026-12-06/gap-giac.md:186 | Bygget for rot av et fullstendig kvadrat (gap-giac:209) [docs]. |
| D80 | 2026-12-03 | Desimaltegnet er punktum overalt, i inndata og visning; komma er argumentskilletegn, og feilmeldingen sier «Bruk punktum som desimaltegn». | e6019582:docs/review/2026-12-03/README.md:120; docs/design/system/matematikk.md:13; AGENTS.md «Det som aldri forhandles»; docs/ARCHITECTURE.md:987 |  |
| D81 | 2026-12-03 | Standard resultatform er eksakt; uhåndterlige eksakte svar (store brøker) viser i tillegg ≈ desimalverdi. | e6019582:docs/review/2026-12-03/README.md:122 |  |
| D82 | ? | Appen regner bare i euklidsk rom, aldri affint. | docs/inntasting.md:39 |  |
| D84 | ? | K2: delt forskrift hører til funksjonsdefinisjonen som definisjonsmengden fra P1, og `Node` i setika-cas endres ikke. | docs/inntasting.md:66-67 | Resten av K2-seksjonen er forslag. |
| D85 | ? | Følger: egen kommando `Følge` (eksplisitt, rekursiv og endelig; uten valg n ≥ 1); uten `Følge` er `a(n) := …, n >= 1` en vanlig funksjon, og appen gjetter ikke følger ut fra formen. | docs/inntasting.md:96; docs/inntasting.md:102 |  |
| D335 | 2026-12-17 | T9 (O2): objektnavn kan inneholde `'`, så `f'(x)` i en CAS-rad gir grafen `f'`, som er den deriverte av `f`. Gjelder også `f''`. | samtalen 2026-12-17 (T9) |  |
| D337 | 2026-12-18 | A1 (T4, T6, T13, T21): knappen til høyre i CAS-raden er én firkant som går rundt = → ≈ → ✓ (eksakt, desimaltall, behold) per klikk og viser formen svaret står i nå; hintet sier hva neste klikk gir. Former raden ikke har, hoppes over; svar som bare finnes tilnærmet, gir ≈ → ✓ med rav knapp og forklaringen i hintet. ✓ betyr at raden ikke regnes ut. Kan formen ikke byttes, er knappen grå og viser formen. «Behold» står ikke i Algebra-menyen. Inntastingen er dempet og litt mindre enn svaret. | samtalen 2026-12-18 |  |
| D342 | 2026-12-18 | A6 (T7): klikk på svar. Hver løsning eller verdi i et CAS-svar er en klikkflate; klikk setter inn verdien som ren tekst ved markøren, uten kobling til raden (flaten rundt `x = −1` gir `-1`). Klikk ellers i svaret setter inn hele svaret. Ingen midtnivå: vil eleven ha `x = -1`, skriver hen `x =` selv. Det som vises, settes inn, også avrundet ved ≈; eksakt verdi får eleven med `$1`. Ingen automatiske parenteser: eleven skal selv forstå at `2·f(x)` må skrives slik. Rammen rundt flaten vises bare når pekeren er over den; dra markerer fortsatt tekst. Tastatur (agentens forslag, godkjent): Alt+↑ i et inndatafelt markerer svaret på raden over, ↑/↓ til andre rader, hele svaret først og →/← mellom løsningene, Enter setter inn, Esc avbryter; skjermleseren leser for eksempel «x = −1, løsning 1 av 2». Gjelder CAS-feltet og tekstsvar (som ferdig formel, D341); Python, regneark, sannsynlighetskalkulatoren og kalkulatoren er holdt utenfor. | samtalen 2026-12-18 ||  |
| D344 | 2026-12-18 | CAS-flaten og vektorverktøy. (K1) Et uttrykk i én variabel som ikke er definert som funksjon (`(x+2)^2`, `2x+3`, `sin(x)`), får ikke funksjonsnavn eller graf; det er et uttrykk eleven regner med. (K2) Det er ingen «Neste steg»-knapper under en valgt CAS-rad og ingen nye ikoner på radene. Radmenyen åpnes med høyreklikk, Shift+F10 og langt trykk på berøringsskjerm, og har bare «Definisjonsmengde …» (bare på funksjonsrader), «Gi nytt navn» og «Innstillinger» (bare når raden har et objekt). Verktøyet «Skjæring» gir skjæringen med y-aksen når eleven klikker på y-aksen og en funksjon, eller på skjæringspunktet. (K3) Hjelpeknappene over inntastingsfeltet (Løs, Faktoriser, Integral, Flere) står som de er. «Flere» har Forenkle, Utvid, Deriver og Substituer og er en annen meny enn radmenyen. (K4) Eksakt, Numerisk og Behold står ikke i noen meny, fordi veksleknappen fra D337 dekker dem. (Q57) Verktøygruppa «Vektor» står etter Linje og før Figur: Vektor mellom to punkter, Enhetsvektor (klikk på én vektor), Projeksjon (først vektoren som projiseres, så vektoren eller linjen den projiseres på), Kryssprodukt (to vektorer, i rommet) og Gjør om til punkt/vektor (klikk på objektet), i planet og i rommet, med egne ikoner. Vektorverktøy som ikke lager noe i grafikkfeltet, får ingen knapp: Lengde, Skalarprodukt og ErParallell/ErVinkelrett er bare kommandoer, og vinkel mellom vektorer tas med «Vinkel» under Mål. Regelen gjelder bare vektorgruppa. (Verktøylinja) Rekkefølgen er Flytt; Punkt, Linje, Vektor, Figur, Mål; Graf; Løs, Algebra, Kalkulus; så Alle verktøy, Regresjon og Vis grafikken. Graf har Nullpunkter, Ekstremalpunkt, Vendepunkt, Skjæring, Tangent og Verditabell. Vendepunkt fanger også terrassepunkter, og `Terrassepunkt` er bare en kommando. Tangent i Graf og Tangentlinje under Linje er samme verktøy med to navn; fra Graf holder ett klikk på grafen, og punkt pluss graf virker som før. Regresjon har fast plass ved Vis grafikken i alle bredder; Steg for steg står i menyen «Visning» og i «Alle verktøy». Fra 1024 px står ikonet over navnet og ▾ ved navnet. Under 1024 px samles Punkt, Linje, Vektor og Figur i «Konstruer» (Mål står for seg), ikon og navn står side om side med ▾ på egen linje under, og «Alle verktøy» vises bare som ikon (ca. 800 px). Linja brytes aldri over to linjer. Under ca. 800 px støttes ikke: iPad brukes i landskap. (Q60) Valget mellom standardform og generell form for kjeglesnitt ligger i Innstillinger; raden viser det eleven skrev og svaret på den valgte formen. | samtalen 2026-12-18; utkast docs/design/utkast/d344-verktoylinje-full.png, d344-verktoylinje-kompakt.png | Navnet «Vis med sentrum og radius» på bryteren for kjeglesnitt er agentens valg, fordi brukeren lot spørsmålet ligge. |
| D345 | 2026-12-18 | Definisjonsmengde og hull. (H1) En funksjonsdefinisjon vises slik den er skrevet, uten forkorting: `f(x) := (x+1)/(x^2-1)` svarer `f(x) = (x+1)/(x²−1)`, ikke `1/(x−1)`; minustegnet foran brøken følger T38 også her, så `f(x) := (-3)/4·x` vises som −¾·x. Grafen tegner et hull (åpen sirkel i funksjonens farge) der uttrykket ikke er definert, men grensen finnes, her (−1, −½). Asymptoter tegnes ikke; eleven skal kjenne dem igjen på formen. En verdi utenfor definisjonsmengden gir «Ikke definert for x = −1», uten forklaring; uten variabel (`5/0`) bare «Ikke definert». (B1) Det er ingen merknad om krav som forsvant ved forenkling; eleven skal selv forstå begrensningene, og appen sier fra når en ugyldig verdi regnes ut. (B2) Betingelser som er en del av svaret, som `Løs(a*x=b; x)` → `x = b/a når a ≠ 0`, står. Godtatt konsekvens: `g(x) := $2` der rad 2 er `Forenkle(f(x))`, gir `g(−1) = −1/2` mens `f(−1)` ikke er definert. | samtalen 2026-12-18; utkast docs/design/utkast/d345-hull.png (linja «x ≠ −1» og den gamle feilmeldingen i utkastet gjelder ikke) |  |
| D357 | 2026-12-20 | Gangetegn foran en parentes (G4): ganging uten tegn er lov der den er entydig, men `*` kreves der motoren ellers må gjette. Et navn (én bokstav, gresk, med indeks eller flere bokstaver) rett foran `(` som ikke er en funksjon i dokumentet, en innebygd funksjon eller en kommando, gir en feil med rett-knapp («Mente du p*(1-p)?»). Gjelder også navn i `Løs` og `LøsODE` og kall på en funksjon som ikke finnes. Lov uten tegn: tall foran bokstav eller parentes, `)(`, `sqrt(2)(x+1)`, π og e (men `i`, `e` eller `π` foran en parentes med nøyaktig én variabel og `=`, som `e(x) = …`, gir «navnet er opptatt», eierens valg 2026-12-23 (#76); `e(x+1) = 5` er en likning), én bokstav ganger x, y eller variabelen, `1/2x`, definisjoner og koordinatregelen for punkt og vektor; der koordinatregelen falt tilbake til ganging, gjelder feilen. | samtalen 2026-12-20 (Q-G4); docs/inntasting.md «Navn foran en parentes» |  |
| D358 | 2026-12-21 | (Q1, E142) Et funksjonsuttrykk utenfor definisjonsmengden gir en feilmelding i stedet for et komplekst svar, slik `Løs` holder seg til reelle tall. (Q2, E137) Kalkulatoren ser ikke dokumentets definisjoner, men gir en tydelig melding. (Q3, E134) Fargene i paletten består kontrastkravet; fritt valgte farger får ingen advarsel. | samtalen 2026-12-21 |  |
| D360 | 2026-12-21 | (Q2, E146) En vinkel i grader merkes alltid med gradtegn, også `asin(1/2)`, `30°` skrevet inn og `Vinkel(…)` i **Grader overalt**; motoren kan lese gradtegnet som π/180 og regne i radianer (hvordan er agentens valg). (Q3, E144b) `Deriver(a)` og tilsvarende for et navn motoren ikke vet noe om (verken tall, funksjon eller variabel), gir «Ukjent navn»; skal svaret være 1, skriver eleven hva det deriveres med hensyn på (`Deriver(a, a)`). | samtalen 2026-12-21 |  |
| D362 | 2026-12-21 | Linjer uten navn får ikke funksjonsbokstaven. (Q1, E144a) En linje som lages uten navn (`Tangent(2, x^2)`, `Linje(A, B)`, `y = 2x + 3`, `Parallell`, `Vinkelrett` o.l.), får automatisk navn fra `l` i stedet for `f`, så en senere `f(x) := …` virker. Følger D344 K1: det eleven ikke har definert som funksjon, får ikke funksjonsnavn. | samtalen 2026-12-21 |  |
| D363 | 2026-12-21 | Et navn eleven skriver, går foran et automatisk navn (Q2, E144, alternativ a): når eleven definerer et navn som et objekt uten navn har fått automatisk (`(1, 2)` gir `A`, så `A := (5, 5)`; tre linjer uten navn gir `l`, `m`, `n`, så `n := 5`), får eleven navnet, og det automatiske objektet får et nytt ledig navn i motoren; radene som viste til det, følger med. Et navn eleven selv har skrevet, nektes fortsatt med `cas.alreadyDefined`. | samtalen 2026-12-21 |  |
| D364 | 2026-12-22 | (Q2 og Q8, #8 f) Et udefinert tall i en konstruksjon tilbyr «Lag glider» (som D31) i stedet for en feilmelding: `Sirkel((0, 0), r)`, Ellipse, Hyperbel, Roter, Skaler, PunktIAvstand, LinjestykkeMedLengde, Kule og andre kommandoer som tar et tall. En graf eller utregning følger tallet når det endres, enten tallet er en glider eller et tall definert i CAS (`r := 3`). | samtalen 2026-12-22 |  |
| D367 | 2026-12-22 | (Q9 og Q10, Z1, #12 d) x, y og z kan ikke defineres som navn i CAS, verken i 2D eller 3D, fordi et definert navn ellers erstatter koordinaten i senere rader (`z(x, y) := x^2 + y^2` gjorde planet `x + y + z = 1` til en paraboloide). Feilen kommer når raden skrives og sier at navnet er en koordinat. I rommet gir `z(x, y) := uttrykk` en rett-knapp «Skriv som flate: z = uttrykk» (som D357). | samtalen 2026-12-22 |  |
| D366 | 2026-12-22 | (Q7, O1, #44) Når en rad ikke lenger gir objektet sitt (eleven skriver `A := (1, 2)` om til `A := 3`), slettes objektene som bygger på det, slik det ville vært i et nytt dokument. Angre gir dem tilbake. De skal aldri stå igjen med gammel verdi. | samtalen 2026-12-22 |  |
| D368 | 2026-12-22 | Eleven eier matematikken. Appen tilrettelegger for det som er appens eget: syntaks, navn, kommandoer og regler i appen. Der er fullføring, å lukke en parentes eleven har åpnet, rett-knapp og forslag lov. Parentesen rundt et uttrykk eleven henter inn (klikk på et svar, D342), setter eleven selv: forskjellen på å gange med et tall og med et uttrykk er matematikk. Den teoretiske kunnskapen eleven skal ha (begreper, egenskaper, begrensninger og tolkning), fyller appen aldri inn. Gjelder alle agenter og bidrag, og står derfor i AGENTS.md. | samtalen 2026-12-22 | Testen i AGENTS.md («ville eleven trengt å vite dette uten appen?») er agentens forslag. |

### Inntasting

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D86 | 2026-12-15 | Q2 = B: `2x` er lov, mellom to bokstaver kreves `*`; unntak er én bokstav ganger x, y eller funksjonens variabel, og andre ukjente navn gir feil med rett-knapp. | docs/inntasting.md:41 | Foran en parentes gjelder D357. |
| D87 | 2026-12-15 | Q14: mellomrom teller ikke som gange (god vane, som i Python). | docs/inntasting.md:41; e6019582:docs/review/2026-12-06/gap-giac.md:182 | Samme valg som D107. |
| D88 | 2026-12-15 | Q11: π og e trenger ikke gangetegn (`2πr`, `xe^x`), som B18. | docs/inntasting.md:41 |  |
| D89 | 2026-12-15 | Q16: unntaket om én bokstav ganger x/y/variabel gjelder også navn med indeks (`v_0 t`) og variabelen `Løs` og `LøsODE` løser for, men ikke rett foran en parentes (D357). | docs/inntasting.md:41 |  |
| D90 | 2026-12-15 | A1/Q1: `(12 + 0,5x)` gir et par og hintet «Mente du 0.5? Bruk punktum»; ingen hint for `(1, 2)`, `(1,2)` og `3*(1,2)`. | docs/inntasting.md:42 | Grensen er utvidet av implementereren (forslag). |
| D91 | 2026-12-15 | Q10: desimalkomma-hintet gjelder også i `Løs` og sannsynlighetskommandoer når `0,5` står rett foran en bokstav eller tett inntil et annet tall. | docs/inntasting.md:42 |  |
| D92 | 2026-12-23 | I mattefeltet går en `)` som lukker parentesen eksponenten startet med, ut av eksponenten, så `5^(11)+2` blir 5^11 + 2. Andre `)` i eksponenten blir der. Eierens valg 2026-12-23 (#60). | docs/ARCHITECTURE.md «LaTeX-inngangen»; `ui/src/cas/exponentExit.ts` |  |
| D93 | 2026-12-14 | Q1: lister er et eget matematisk objekt, og `{…}` er riktig for dem; svar og inndata kan vise lister som `{1, 2, 3}`. | docs/inntasting.md:13 |  |
| D94 | 2026-12-14 | Q2: i listekommandoer står indekser, vilkår, variabelvalg, antall og x/y-kolonner etter semikolon, som i regresjon; kommaformen gir feilmelding (U1). | docs/inntasting.md:14 | Se også D110. |
| D95 | 2026-12-13 | B18: tierpotens skrives `2*10^(-3)`, og e-notasjon (`1e-8`, `2E3`) leses som det samme; svar og visning skriver `10^n`, aldri `e`. | docs/inntasting.md:45; e6019582:docs/review/2026-12-13/beta/runde1/funn.md:76; e6019582:docs/review/2026-12-13/beta/runde3/T4-claude.md:45 | Detaljer om `2e`, store heltall m.m. er implementererens forslag. |
| D96 | 2026-12-13 | L1-C-04: lærere skriver ikke oppgavetekst i dokumentet; `a) tekst` gir en feilmelding. | e6019582:docs/review/2026-12-13/beta/runde1/funn.md:75; e6019582:docs/review/2026-12-13/beta/runde2/funn.md:105; e6019582:docs/review/2026-12-13/beta/runde3/T1-claude.md:99 |  |
| D97 | 2026-12-12 | O1 (E31): komma skiller argumenter; ved tett komma rundt to tall vises svaret og et klikkbart forslag (`Sum(2,5, 4)` gir 11 og forslaget `Sum(2.5, 4)`). | docs/inntasting.md:64; docs/design/system/components/Inntasting/README.md:5 |  |
| D98 | 2026-12-12 | Ctrl/Cmd+Skift+mellomrom merker raden; senere definisjon gir feil; «Integral …» settes inn ved markøren; Egenskaper er en dialog i begge visningene. | e6019582:docs/review/2026-12-09/en-flate-backlog.md:26 |  |
| D99 | 2026-12-12 | Fast lengde skrives `LinjestykkeMedLengde(A, 3)`; punkter får både form og farge. | e6019582:docs/review/2026-12-09/en-flate-backlog.md:27 |  |
| D100 | 2026-12-11 | B15: CAS-feltet bruker MathLive (LaTeX-inngang) med appens eget MathKeyboard. | docs/ARCHITECTURE.md:340 |  |
| D101 | 2026-12-23 | LaTeX-inngangen: eleven blir i eksponenten til hen går ut med pil eller mellomrom; bare et siffer i tom eksponent hopper ut av seg selv. Et siffer eller punktum rett etter det hoppet går inn igjen i eksponenten (og hopper ut på nytt), så `3^14` blir 3^14 og `2^1.5` blir 2^1.5, mens `x^2+1` hopper ut ved `+`. Har eleven flyttet markøren etter hoppet, står sifferet utenfor, og `3^1` fulgt av `4` gir feilen `latex.exponentDigit`. Eierens valg 2026-12-23 (#60). | e6019582:docs/review/2026-12-14/visuell-eval.md:15,21,53; `ui/src/cas/exponentExit.ts` |  |
| D102 | 2026-12-08 | A46: Enter beholder redigering (Enter gir ikke «gi nytt navn» som i Finder); F2/Søk+2 gir nytt navn. | e6019582:docs/design/AVVIK.md:59,115 |  |
| D103 | 2026-12-07 | R1: vanlige parenteser er de eneste klammene eleven må skrive; `{}` og `[]` er aldri påkrevd (unntak: `[a, b]` er vektor). | docs/inntasting.md:9; e6019582:docs/review/2026-12-06/gap-giac.md:219 | Delsetningen om `Vektor((3, 4))` er orkestratorens forslag. |
| D104 | 2026-12-07 | Skrivemåte for likningssett: `Løs(x + y = 2, x − y = 0)`; ukjente velges etter semikolon, og uten `;` velger motoren selv. | docs/inntasting.md:25-26; e6019582:docs/review/2026-12-06/gap-giac.md:220 |  |
| D105 | 2026-12-07 | Delt forskrift skrives `f(x) := …, betingelse; …`, og én bit med definisjonsmengde er én rad. | docs/inntasting.md:29-30; e6019582:docs/review/2026-12-06/gap-giac.md:218 |  |
| D107 | 2026-12-07 | V6: mellomrom er ikke skjult gange; bare `5x`, `2pi` og lignende. | e6019582:docs/review/2026-12-06/gap-giac.md:182 | Samme valg som D87. |
| D108 | ? | F3: et felt som sender inn på blur, sender ikke inn ved vindusbytte; teksten blir stående. | docs/ARCHITECTURE.md:431 |  |
| D109 | ? | Regnemotoren gjør ikke det faglige for eleven, men fjerner friksjon i inntastingen; det finnes ingen `Kontinuerlig`-kommando, og eleven setter ensidige grenser lik hverandre og løser. | docs/inntasting.md:7-8 | Se også D72. |
| D110 | ? | R2: komma skiller elementer, semikolon skiller grupper (rader, og «hva» fra «hvordan» i en kommando); valg står alltid etter semikolon, og komma foran valgene gir feilmelding med riktig skrivemåte. | docs/inntasting.md:10-11 | D117 sier det samme; D173 er samme regel for Integral, Grense og Sum. |
| D111 | ? | R3: `{…}` godtas, men kreves aldri; svar viser `{…}` der matematikken bruker det (løsningsmengde). | docs/inntasting.md:12 |  |
| D112 | ? | Søkeintervall for `Løs` skrives som betingelse i settet; formen `x, a, b` finnes ikke. | docs/inntasting.md:27 |  |
| D113 | ? | Rekke og sum: `Sum(k²; k, 1, 10)`, mens `Sum(1, 2, 3)` summerer tallene; det samme gjelder `Produkt` og `Følge`. | docs/inntasting.md:31 |  |
| D114 | ? | Regresjon skrives med punkter, kolonner (x-liste; y-liste) og grad etter semikolon. | docs/inntasting.md:32 |  |
| D115 | ? | Liste som verdi skrives `l := Liste(1, 2, 3)`; ingen nakne komma-lister, som også beskytter mot desimalkomma. | docs/inntasting.md:33 | Kan stå i spenn med D93 (lister som `{…}`). |
| D116 | ? | Regnearket følger Excel (`;` som argumentskille) og er en egen verden. | docs/inntasting.md:44 |  |
| D117 | ? | U1: valgene står alltid etter semikolon i alle kommandoer (`Deriver(f; x)`, `Integral(f; x, 0, 1)`); komma foran valgene gir feilmelding. | docs/inntasting.md:94; docs/inntasting.md:99 | Samme valg som D110. |
| D118 | ? | O1: hint «Komma skiller tall» ved statistikk og summering. | e6019582:docs/review/2026-12-14/visuell-eval.md:71 |  |

### Grafikk 2D/3D

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D119 | 2026-12-15 | A3: riktig zoom er ikke en del av elevens kompetanse, så figuren velger utsnitt ut fra særpunkter på funksjonsgrafer. | e6019582:docs/besvarelse.md:149-152 |  |
| D120 | 2026-12-15 | B25: eleven kan strekke aksene hver for seg, «1:1» setter dem tilbake, og målestokken lagres og følges av figuren i besvarelsen og PDF-en. | e6019582:docs/besvarelse.md:162-165 | Automatisk ulik målestokk i «Vis alt» (l.168-170) er orkestratorens valg etter at brukeren lot den velge. |
| D121 | 2026-12-10 | Omdreiningslegemer visualiseres ikke; de er en utregning i CAS (volum med integral). | e6019582:docs/to-flater.md:19 |  |
| D122 | 2026-12-09 | 3D har CAS-panelet, og romverktøyene gir rader. | e6019582:docs/en-flate.md:11 |  |
| D123 | 2026-12-08 | A42: 3D tegnes med trinnvis gjennomsiktighet, radialt kulefyll og stiplede skjulte kanter. | e6019582:docs/design/AVVIK.md:55,105 |  |
| D124 | 2026-12-08 | A40: verktøy i 3D er åpent for endring. | e6019582:docs/design/AVVIK.md:53,107 |  |
| D125 | 2026-12-08 | F4: aksene har standardnavn x og y i bokser; klikk på boksen endrer teksten. | e6019582:docs/review/2026-12-08/laererinnspill-backlog.md:19 |  |
| D128 | 2026-12-07 | Graf uten definisjonsmengde og uten analytisk svar søker i det synlige utsnittet, ikke ±20. | e6019582:docs/review/2026-12-06/gap-giac.md:205 |  |
| D129 | ? | S2: flater i 3D har jevn lyssetting mellom hjørnene (nett med ca. ti intervaller per retning, bestemte linjetykkelser og dekkevne). | docs/design/system/grafikk.md:18 | Tallene i kilden (0,85 px osv.) er implementasjon, ikke brukerens. |

### Regneark og statistikk

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D338 | 2026-12-18 | A2 (T20): regresjonsvisningen har tre steg under hverandre: 1) datatabellen med x og y tett sammen; 2) modellvalg i en nedtrekksliste med alle modellene i fast rekkefølge (ikke sortert etter R²), formel og R² per modell, grå med grunn når modellen ikke kan brukes på dataene; 3) modellen med uttrykk, formvalg, R² og knappen «Velg denne modellen», som låser valget som en funksjon i CAS. Å bla i modellvalget oppdaterer forslaget i grafikkfeltet med en gang. Ingen tolkning av konstantene i ord (det er pensum) og ingen «Regn ut» (eleven regner i CAS). | samtalen 2026-12-18; utkast docs/design/utkast/a2-regresjon.html | Bygger på D140–D149. |
| D339 | 2026-12-18 | A3 (T24, T25): linja over regnearket er én rad i Excel-stil med grupper og vanlige ikoner (Fil; fet og justering; prosent, færre/flere desimaler, tusenskille; kantlinjer og bakgrunnsfarge; vis formler; «Diagram ▾» som tekstknapp; Statistikk). Desimaler og tusenskille styres med knapper som i Excel; «Automatisk» er utgangspunktet til eleven trykker. «Diagram ▾» åpner et galleri med forhåndsvisninger av de markerte dataene; typer som ikke passer, er grå med grunnen. Tittel og akser redigeres rett på diagrammet, og enheten skrives i aksenavnet. | samtalen 2026-12-18; utkast docs/design/utkast/a3-regneark.html |  |
| D340 | 2026-12-18 | A4 (T29): på Sannsynlighet-flaten står alt eleven kan endre, i venstre panel, og alt som utledes, i grafikkfeltet; det er ikke noe toppfelt over grafen. Panelet ovenfra: Fordelinger/Hypotesetest; Graf/Tabell; fordelingsvelgeren; Kumulativ og Normaltilnærming rett under velgeren; parametrene med felt og glider; så utregningen: P(X ≤ b)/P(a ≤ X ≤ b)/P(X ≥ a), uttrykket med grensefelt og svarfelt (svarfeltet står i panelet) og «Sett inn i besvarelsen» rett under svaret. Plassen til parametrene har alltid høyden av tre parametre, så utregningen står på samme sted for alle fordelinger. Grafikkfeltet viser tittelen, E(X), Var(X) og σ i en boks øverst til høyre, og CAS-kommandoen med kopiknapp nederst til venstre. Svaret vises bare som desimaltall, ikke i prosent. Resultatboksen har ingen forklaringstekst, og det står ikke «Piltastene på grafen flytter grensen». | samtalen 2026-12-18; utkast docs/design/utkast/a4-sannsynlighet.html |  |
| D341 | 2026-12-18 | A5 (T18): besvarelsen er én redigerbar forhåndsvisning, én lang hvit flate uten sider, i stedet for et eget panel og «Forhåndsvis PDF»; PDF-en prøver å ikke dele en oppgave over flere sider. Hver deloppgave: radene til venstre, figuren ved siden av, tekstsvaret under med overskriften «Tekstsvar:». CAS-radene vises med inntasting → svar og nummer, inntastingen tydelig skilt fra svaret, og svarene i 12 pt. Figuren er stor og får automatisk utsnitt: alle punkt radene i deloppgaven finner (nullpunkt, ekstremalpunkt, skjæring, tangeringspunkt) og skjæringen med y-aksen, med luft rundt; finner radene ett punkt eller ingen, velger figuren utsnitt etter særpunktene på grafene (D119) og tar med punktet (eierens valg 2026-12-23 (#59)); eleven kan justere i forhåndsvisningen. En post fra «Sett inn i besvarelsen» i sannsynlighetskalkulatoren er et bilde av grafikkfeltet (D340), ett bilde per post. R² er ikke med ved regresjon. Regnearket vises med verdier og hele formeltabellen. Tekstsvar med matte: ⌘/Ctrl+M og knappen «Sett inn matte» lager en formel der markøren står; to mellomrom eller → på slutten av formelen går ut, og et hint sier det; tre tilstander: i tekst («Sett inn matte», «Ferdig»), i formel («Tilbake til tekst», brøk, rot, potens, indeks og tegn, «Ferdig» skjult) og ferdig (ser ut som PDF-en). | samtalen 2026-12-18; utkast docs/design/utkast/a5-besvarelse-1.png, a5-besvarelse-2.png, a5-tekstsvar-matte.png | Bygger på D154. |
| D343 | 2026-12-18 | A8 (T28): Python-program og deloppgaver, og kjøreknappene. ▶ Kjør og ■ Stopp er kvadratiske ikonknapper først i kodepanelets topplinje; resultatpanelet har status og «Tøm», men ingen kjøreknapp. Det er ingen velger «Ingen deloppgave/a)» eller «main.py», og ingen «Hele oppgaven». En bar over hele Python-flaten (kode og resultat): det første programmet har ingen bokstav, og baren viser knappen «Gjør til deloppgave» (lista a–h; en bokstav kan velges selv om den ikke finnes i CAS). Når et program har bokstav, viser baren «Deloppgaver:», én fane per program og «+» etter fanene. «+» lager et nytt program og krever at eleven velger bokstav først; bokstaver med program er grå. Klikk på en annen fane bytter program; den valgte fanen har ▾ og åpner bokstavlista, med «Ingen deloppgave» bare når programmet er det eneste. Ett program gir ingen velger, bare fanen. «Slett programmet» ligger nederst i ⋯-menyen, ikke i bokstavlista, og gir en melding med «Angre». Å lage a) i CAS flytter ikke Python-koden. | samtalen 2026-12-18; utkast docs/design/utkast/a8-python-deloppgaver.png, a8-python-slett.png |  |
| D346 | 2026-12-18 | Deloppgaver i Sannsynlighet og Hypotesetest. En bar over hele Sannsynlighet-flaten (Fordelinger og Hypotesetest) virker som i D343: «Gjør til deloppgave», så «Deloppgaver:» med én fane per deloppgave og «+»; den valgte fanen har ▾ og åpner bokstavlista, bokstaver i bruk er grå, og «Ingen deloppgave» vises bare når fanen er den eneste. Hver deloppgave husker sin egen tilstand i begge fanene, og «Sett inn i besvarelsen» setter inn i den valgte deloppgaven; flere innsettinger per deloppgave er lov. «Slett deloppgaven» ligger nederst i bokstavlista (panelet har ingen ⋯-meny) og gir en melding med «Angre»; det som alt er satt inn i besvarelsen, blir stående. Hypotesetest har ingen «Utfør testen»: resultatet regnes mens eleven skriver, og panelet har «Sett inn i besvarelsen». Grafikkfeltet viser fordelingen under H₀ med søylene som gir p-verdien farget og en klamme med sannsynligheten; boksen øverst til høyre viser H₀, H₁, α, p̂, p-verdien og konklusjonen; raden «I CAS:» viser kommandoen. Hypotesetest har ikke konfidensintervall; det kommer tilbake bare hvis noen etterspør det (appens eksakte intervall avviker fra formelen eleven bruker). | samtalen 2026-12-18; utkast docs/design/utkast/d346-sannsynlighet.html (.png) | Utvider D340. |
| D347 | 2026-12-18 | Deloppgaver i CAS når eleven starter midt i oppgaven (f.eks. a–c på papir, d i CAS). Knappen «Start deloppgave ▾» over CAS-feltet åpner bokstavlista a–h, som i D343 og D346; bokstaver i bruk er grå. Bokstaven etter den høyeste som er i bruk (a når ingen er brukt), er markert, så Enter velger den. Alt+D åpner den samme lista. Valgt bokstav legges som merke nederst i loggen; besvarelsen sorterer etter bokstav. `d)` alene på en rad starter også en deloppgave, også for bokstaver etter h. Lista har ikke «Ingen deloppgave» eller «Slett»: rader uten merke står øverst uten bokstav, og et merke slettes som en vanlig rad. (Q83) Besvarelsen og PDF-en viser bare deloppgavene som har et merke; bokstaver som mangler, nevnes ikke. Teksten i tom besvarelse er «Ingen deloppgaver ennå.». (C1) «I bruk» betyr brukt på denne flaten: i CAS 2D og 3D sammen, i Python et program, i Sannsynlighet en fane. Samme bokstav på flere flater er samme deloppgave (D201), også i bokstavlistene i D343 og D346. | samtalen 2026-12-18 |  |
| D348 | 2026-12-19 | Regresjon skjer ikke fra regnearket: statistikkdialogen har ingen egen regresjon (modellvalg, spredningsplott, formel og «Til grafikken»); markerte data flyttes til regresjonsflaten (D338) med «Regresjon …» som et øyeblikksbilde (D139). Regresjonen er ikke koblet til cellene. | samtalen 2026-12-19 (F7 i oppblåsthetssjekken) |  |
| D330 | 2026-12-17 | M1: histogrammets y-akse heter «Frekvenstetthet»; for det relative kan det også stå «Rel. frekvenstetthet». | e6019582:docs/besvarelse.md:294 |  |
| D131 | 2026-12-16 | Diagramtypene er stolpe, gruppert stolpe, stablet stolpe, linje, sektor og histogram; diagrammer sorteres ikke. | e6019582:docs/besvarelse.md:290-291 |  |
| D132 | 2026-12-16 | V20/B30 Q46/Q47: tittel og aksenavn er valgfrie. | e6019582:docs/besvarelse.md:294 | Navnet på histogrammets y-akse står i D330. |
| D133 | 2026-12-16 | V20/B30 Q46/Q47: aksenavn foreslås fra kolonneoverskriftene uten å overskrive elevens tekst, og enheten skrives i aksenavnet (D339). | e6019582:docs/besvarelse.md:295, 299-300 |  |
| D134 | 2026-12-16 | V20/B30 Q46/Q47: «Vis verdier» er av som standard; på viser tall på søyler, segmenter og punkter og prosent i sektor, og histogrammet velger frekvens eller frekvenstetthet. | e6019582:docs/besvarelse.md:301-303 |  |
| D135 | 2026-12-16 | B30 Q49: histogram og linjediagram kan sendes til 2D-grafikken som objekter med ekte akser, og kortet sier om objektet er koblet eller en kopi. | e6019582:docs/besvarelse.md:326-330 |  |
| D136 | 2026-12-14 | Besvarelsen er det eneste dokumentet; regnearket vises der både som eleven ser det og med alle formlene, uten eget vedlegg. | e6019582:docs/besvarelse.md:265-266; docs/design/system/components/Levering/README.md:12 |  |
| D137 | 2026-12-14 | Deloppgaveskille i regnearket settes fra radmenyen, ligger mellom radene uten eget radnummer, og gjelder til neste skille. | e6019582:docs/besvarelse.md:267-272 | Punkt (3) om skille som blir stående, er sporet `stat`s forslag. |
| D138 | 2026-12-12 | Q14: logaritmisk tilpasning er standard; direkte minste kvadrater er et valg for potens og begge eksponentialformene, og metoden følger CAS-raden (`RegPot(data; "L2")`). | e6019582:docs/regresjon.md:38 |  |
| D139 | 2026-12-12 | Q6/Q8: «Regresjon …» i statistikkdialogen kopierer tallpar til den felles tabellen; med minst to merkede punkter i grafikken kopierer «Regresjon» koordinatene; tabellen er et øyeblikksbilde. | e6019582:docs/regresjon.md:59 | Dialogen har ingen egen regresjon (D348). |
| D140 | 2026-12-10 | U1: regresjon er en egen visning i CAS-panelet (som Verditabell og Steg for steg); den tar plassen til loggen, og grafikkfeltet blir stående. | e6019582:docs/regresjon.md:16-17 |  |
| D141 | 2026-12-10 | Flyt: «Regresjon» åpner tom x/y-tabell; første verdi lager `data := {(x, y)}`; punkter tegnes med en gang; modellen vises stiplet som forhåndsvisning; valgt modell skrives som `g(x) := …` på `data` (D338). | e6019582:docs/regresjon.md:18-22 |  |
| D142 | 2026-12-10 | Q7: måledata er låst i grafikken og rettes i tabellen, ikke ved å dra punkter. | e6019582:docs/regresjon.md:23 |  |
| D143 | 2026-12-10 | Q8: regresjon åpnes med «Regresjon» i verktøylinja (D344) og fra statistikkdialogen og merkede punkter (D139). | e6019582:docs/regresjon.md:24-25 |  |
| D144 | 2026-12-10 | Q9: navn `data`, `data_2` …; modellen får neste ledige funksjonsnavn (`f`, `g`, `h`), og eleven kan gi nytt navn. | e6019582:docs/regresjon.md:26-27 |  |
| D145 | 2026-12-10 | Q10/Q12: alle regresjonsmodellene finnes (proporsjonal, lineær, omvendt proporsjonal, polynom grad 2-7, potens, eksponentiell, logaritmisk, logistisk, harmonisk, egen modell). | e6019582:docs/regresjon.md:28-31 |  |
| D146 | 2026-12-10 | Q11: egen modell er bare lineær tilpasning inntil videre (konstanter løses direkte med minste kvadrater), uten glidere og iterativ tilpasning. | e6019582:docs/regresjon.md:32-34 |  |
| D147 | 2026-12-10 | Q13: R² regnes likt og sentrert for alle modeller og kan bli lav eller negativ; modeller uten konstantledd merkes «gjennom origo». | e6019582:docs/regresjon.md:35-37 | At negativ eller udefinert R² vises som «–», er stedfortrederens valg (R-R², 2026-12-18). |
| D148 | 2026-12-10 | Desimaltegn i regresjon (O2b): punktum som ellers i appen; `2,5` gir feilen «Bruk punktum som desimaltegn: 2.5»; innlimt komma-tall gjøres om til punktum med beskjed. | e6019582:docs/regresjon.md:64-65; docs/design/system/components/Regresjonstabell/README.md:9 | D150 er samme valg. |
| D149 | 2026-12-10 | Når motoren avviser punktene, står utkastet og feilen i tabellen; eleven kan rette eller velge «Forkast utkast», som viser siste godkjente punkter igjen. | e6019582:docs/regresjon.md:83-85 |  |
| D150 | 2026-12-10 | Tall i regresjonstabellen skrives med punktum som desimaltegn. | docs/design/system/components/Regresjonstabell/README.md:9 | Samme valg som D148. |
| D151 | 2026-12-08 | A35: regnearkets valgramme er `blekk`-kant på `matte-flate`; Statistikk med SVG-histogram og -boksplott. | e6019582:docs/design/AVVIK.md:48 |  |
| D153 | ? | Redigerbare Excel-diagrammer, med bilde som reserve for histogram med negative eller ikke-heltallige grenser. | e6019582:docs/besvarelse.md:368-370 |  |
| D365 | 2026-12-22 | (Q3, #41) To diagrammer av samme område kan ligge oppå hverandre i arket. Det er et kanttilfelle som ikke rettes; eleven flytter diagrammet selv. Excel-eksporten stabler dem fortsatt. | samtalen 2026-12-22 |  |

### Sannsynlighet

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D331 | 2026-12-17 | M2: Sannsynlighet og Regneark viser tre desimaler som standard, som resten av appen. | e6019582:docs/design/AVVIK.md:103; docs/design/system/matematikk.md:14 |  |
| D154 | 2026-12-14 | B20 Q3/O3: «Sett inn i besvarelsen» lagrer en egen post under aktiv deloppgave, og en deloppgave kan ha flere poster; posten er et bilde av grafikkfeltet (D341). | e6019582:docs/besvarelse.md:456-457 |  |
| D155 | 2026-12-08 | A31: Kumulativ/Normaltilnærming er veksleknapper (aria-pressed), ikke avkrysning; fordelingsfanene er segment. | e6019582:docs/design/AVVIK.md:44 |  |

### Python

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D332 | 2026-12-17 | M3: Lettlest-figurer i Python har bare forklaringsboksen, ingen navn ved enden av kurvene. | docs/design/system/grafikk.md:45; e6019582:docs/design/AVVIK.md:132 | Se også D168 og D169. |
| D336 | 2026-12-18 | A7c (O2): Python-bibliotekene lastes ikke først når eleven trykker «Kjør», unntatt SciPy. Webappen laster ned Pyodide og pakkene i bakgrunnen når den er åpnet; filene lagres i ett år i nettleseren (A7d), så nedlastingen skjer én gang per Pyodide-versjon. | samtalen 2026-12-18; issue #2 |  |
| D159 | 2026-12-15 | B22 A5: Python kan være en deloppgave; hver deloppgave lagrer egen kode og utskrift fra siste kjøring. | e6019582:docs/besvarelse.md:400 |  |
| D160 | 2026-12-15 | B22 A5: en kjøring som feiler, viser feilmeldingen som utskrift. | e6019582:docs/besvarelse.md:401 |  |
| D161 | 2026-12-15 | B22 A5: kode og utskrift kommer med i besvarelsen og PDF-en; over 20 linjer vises 5 første, «⋮ (N linjer utelatt)» og 5 siste, men den lagrede utskriften er hel. | e6019582:docs/besvarelse.md:402-403 |  |
| D162 | 2026-12-15 | B26/Q18: figurer (matplotlib m.fl.) og turtle-tegninger kommer med i besvarelsen og PDF-en, samme deloppgave og kjøring som koden. | e6019582:docs/besvarelse.md:425-427 |  |
| D163 | 2026-12-08 | A26: ikonknapp «Valg for Python» med bare Python-spesifikke valg; resten i toppfeltets Visning; Kopier som bilde og Slett fil i ⋯-menyen. | e6019582:docs/design/AVVIK.md:39,93 |  |
| D164 | 2026-12-08 | A28: Python-skriftstørrelsen følger global tekststørrelse og Storskjerm. | e6019582:docs/design/AVVIK.md:41,93 |  |
| D165 | 2026-12-08 | A25: 50/50 er standard for Python-delelinjen. | e6019582:docs/design/AVVIK.md:38,93; docs/design/system/arbeidsomrader.md:70 |  |
| D166 | 2026-12-08 | A27/A52: Lettlest bytter aldri figurtype, beholder matplotlibs visning og tilpasser bare for universell utforming. | e6019582:docs/design/AVVIK.md:124 |  |
| D167 | 2026-12-08 | L4/L5: matplotlibs log-akse beholdes (10ⁿ-merker); punktsett med samme merker og tynn hvit kant. | e6019582:docs/design/AVVIK.md:128 |  |
| D168 | 2026-12-08 | L3: figurer med to y-akser i Lettlest får bare forklaringsboksen inne i plottet, ingen navn ved enden av linjene. | e6019582:docs/design/AVVIK.md:131 |  |
| D169 | 2026-12-08 | Q11: Lettlest-linjefigurer får ikke navn ved enden; bare forklaringsboksen, og bare når Python har `legend()`. | e6019582:docs/design/AVVIK.md:132; docs/design/system/grafikk.md:45 |  |
| D170 | 2026-12-08 | A10–A13: syntaksfarger følger palett P1 (teal, rav, blått for tall; nøkkelord fete; kursive kommentarer; feil med bølget understrek). | e6019582:docs/design/AVVIK.md:106,123 |  |
| D171 | 2026-12-08 | A36: innstilling for innrykk i Python, 4 som standard. | e6019582:docs/design/AVVIK.md:104 | Innstillingen vises ikke i appen (e6019582:docs/design/AVVIK.md:49) [docs]. |
| D173 | 2026-12-07 | Kommaform for Integral/Grense/Sum gir klare meldinger med riktig semikolonform (V18). | e6019582:docs/review/2026-12-13/beta/runde1/L2-claude.md:245 | Se også D110. |
| D175 | ? | Python-programmene lagres i .setika-dokumentet. | docs/python.md:7-9, docs/python.md:112 | Sti og format er ikke brukerens valg. |
| D176 | ? | «Send til grafikk» sender seriene som punktliste og Polylinje. | docs/python.md:7-9 | Detaljene (navn, tak, utsnitt) er agentens forslag. |

### Besvarelse og PDF

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D179 | 2026-12-16 | E80 (Q50 O1): visningsvalg for figurer (aksenavn, målestokk, akser, rutenett, bakgrunn, 3D-aksenavn) hører til oppgaven, ikke dokumentet. | docs/ARCHITECTURE.md:205; e6019582:docs/besvarelse.md:332-333 |  |
| D180 | 2026-12-14 | Deloppgavene ordnes alfabetisk i besvarelsen, uansett om de kommer fra CAS, regneark eller begge. | e6019582:docs/besvarelse.md:273-274; docs/design/system/components/Besvarelse/README.md:8 |  |
| D181 | 2026-12-14 | Deloppgaver kan få nytt navn («Endre navn»), som endrer merker i CAS og regneark og flytter svar og utsnitt i ett angresteg (agentens forslag, godtatt). | e6019582:docs/besvarelse.md:275-279 |  |
| D183 | 2026-12-10 | B9: figuren i besvarelsen følger inkluderte 3D-rader per deloppgave og oppgavens kamera. | docs/ARCHITECTURE.md:250; e6019582:docs/besvarelse.md:251,253-254 |  |
| D184 | 2026-12-10 | Q1/O1: hver oppgave er en fane med eget innhold (2D, 3D, CAS-logg, objekter), og navn er egne per oppgave. | e6019582:docs/besvarelse.md:16 |  |
| D185 | 2026-12-10 | Q2: regneark og Python hører til hver oppgave. | e6019582:docs/besvarelse.md:18 |  |
| D186 | 2026-12-10 | Q3: PDF er leveringsformatet; docx kan komme senere. | e6019582:docs/besvarelse.md:19 |  |
| D187 | 2026-12-10 | Deloppgaver markeres i CAS-loggen (a, b, c), og besvarelsen lages av seg selv; eleven skriver tekstsvar under hver deloppgave, uten dra og slipp. | e6019582:docs/besvarelse.md:20-22 |  |
| D188 | 2026-12-10 | Q6: figuren tilpasses objektene i deloppgaven. | e6019582:docs/besvarelse.md:23 |  |
| D189 | 2026-12-10 | Q7: ingen ferdig svarsetning foreslås, svarfeltet er tomt til eleven skriver. | e6019582:docs/besvarelse.md:24 |  |
| D190 | 2026-12-10 | Q8: CAS-loggen som vedlegg i PDF-en er et valg. | e6019582:docs/besvarelse.md:25 |  |
| D192 | 2026-12-10 | Figuren viser objektene radene i deloppgaven lager, og det de bygger på fra radene over. | e6019582:docs/besvarelse.md:31 |  |
| D193 | 2026-12-10 | K8: ●/○ per rad tar raden inn i eller ut av besvarelsen; rader med feil er ute fra start. | e6019582:docs/besvarelse.md:32 |  |
| D194 | 2026-12-10 | K9: «Mangler svar» viser deloppgaver uten tekstsvar, fanen får en prikk, og PDF-en viser «(ikke besvart)». | e6019582:docs/besvarelse.md:33-34 | Bryteren `unanswered_hidden` er implementererens forslag. |
| D196 | 2026-12-10 | K11: kandidatnummer, fag og dato står som topptekst på hver side. | e6019582:docs/besvarelse.md:37; e6019582:docs/review/2026-12-13/beta/runde1/L1-claude.md:69 | Kandidatnummeret i eksamensmodus: D352. |
| D197 | 2026-12-10 | K12: rader fra 3D står under samme deloppgave, merket «3D». | e6019582:docs/besvarelse.md:38 |  |
| D198 | 2026-12-10 | A3: eleven justerer, automatikken foreslår (valg av rader, figurutsnitt og om CAS-logg er vedlegg). | e6019582:docs/besvarelse.md:39-41 |  |
| D199 | 2026-12-10 | Python har ingen egne filfaner; programmene hører til oppgaven (deloppgavene i D343), og import av `.py` erstatter innholdet. | e6019582:docs/besvarelse.md:64-67 |  |
| D200 | 2026-12-10 | P1: én `Session` per oppgave. | e6019582:docs/besvarelse.md:68 |  |
| D201 | 2026-12-10 | P3: merket er en rad med bare `b)`, lagres som vanlig inndata; samme bokstav i 2D og 3D er samme deloppgave. | e6019582:docs/besvarelse.md:62-63,78 |  |
| D202 | 2026-12-10 | P4: svarteksten hører til bokstaven, slettes aldri av seg selv, og vises som «Svar uten deloppgave» hvis merket forsvinner. | e6019582:docs/besvarelse.md:83-87 |  |
| D203 | 2026-12-10 | PDF lages med webviewens egen utskrift uten dialog (macOS og Windows), fordi matten er MathML satt av webviewen. | e6019582:docs/besvarelse.md:233-236 |  |
| D204 | 2026-12-10 | B9: eleven kan krysse av for hele regnearket og Python-koden hver for seg per oppgave, lagret i dokumentet. | e6019582:docs/besvarelse.md:255-256 |  |

### Fil og lagring

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D205 | 2026-12-16 | Q43 O1: en fil åpnet utenfra (andre start) erstatter dokumentet med spørsmål om ulagret arbeid, ikke ny fane eller flere dokumenter. | docs/ARCHITECTURE.md:898-899 |  |
| D206 | 2026-12-15 | Q22: lagring skriver over uten å sjekke om fila er endret utenfra, i skrivebordsappen og webappen. | docs/ARCHITECTURE.md:881-882; e6019582:docs/webapp.md:95-96 |  |
| D207 | 2026-12-12 | E19: ingen eldre dokumenter finnes; rekkefølgen fra Q10 R-b beholdes. | e6019582:docs/review/2026-12-09/en-flate-backlog.md:20 |  |
| D208 | 2026-12-10 | P2: filformatet har topptekst og en liste av oppgaver; eldre formater migreres ikke, men avvises. | e6019582:docs/besvarelse.md:74-77 |  |
| D209 | 2026-12-10 | Begge flatene lagres i samme dokumentfil; filformatet kan endres uten hensyn til eldre filer. | e6019582:docs/to-flater.md:17-18 |  |
| D210 | 2026-12-09 | `SubApp` har ikke `graf` og `geometri`; standarddelapp og reserve er `cas`. | e6019582:docs/en-flate.md:19-20 |  |
| D211 | 2026-12-08 | A6: gamle filer er ikke relevante; perspektiver og «Grafikk 2» (`graphics2`, `perspective`) er ikke i filformatet. | e6019582:docs/design/AVVIK.md:23,92 | At `panels` beholdes, er agentens valg (e6019582:docs/design/AVVIK.md:23). |
| D212 | 2026-12-08 | F3: inntastet tekst lagres som tilstand i appen, så den står der etter vindusbytte (alt-tab). | e6019582:docs/review/2026-12-08/laererinnspill-backlog.md:18 | WebKitGTK gjenstår [docs]. |
| D213 | ? | Remote er det offentlige repoet; NDLA-oppgavetekster og tall fra NDLA-oppgaver skrives aldri inn, bare antall og kommandonavn, og ingen hemmeligheter. | AGENTS.md «Det som aldri forhandles» |  |

### Webapp og utrulling

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D214 | 2026-12-17 | Push av `main` til `origin` er tillatt uten å spørre når G3 består, og pushen ruller ut webappen (build:web, smoke:web, publish-setika.sh). | eierens lokale oppsett («Push og utrulling») |  |
| D215 | 2026-12-16 | Webappen ligger hos Hostinger på cas.lektorseland.no (app på /app/, landingsside på /). | eierens lokale oppsett («Push og utrulling») | Flytting bort fra Hostinger skal være mulig (D355). |
| D216 | 2026-12-16 | S19: webappens nylige filer og sikkerhetskopi på disk bygges etter betaen; lagring per fane er bygget. | issue #18 | Sikkerhetskopi og nylige filer er ikke bygget [docs]. |
| D217 | 2026-12-16 | Q54: «Eksporter PDF …» i webappen under Safe Exam Browser lager PDF-en selv (sidebilder) og laster den ned, uten window.print(). | e6019582:docs/webapp.md:321-322 | Mekanismen (modern-screenshot, oppløsning, grenser) er implementererens forslag. |
| D218 | 2026-12-15 | E39/W23: Åpne i webappen virker også med ulagrede endringer. | e6019582:docs/webapp.md:99-108 | Bare ønsket er brukerens; løsningen (velger først, så spørsmål) er orkestratorens forslag. |
| D219 | 2026-12-15 | Q41: krasjkopier i webappen slettes når de er 1 dag gamle («en kræsj følges gjerne opp raskt i etterkant»). | e6019582:docs/webapp.md:162, e6019582:docs/webapp.md:246-247 |  |
| D220 | 2026-12-14 | B19: Lagre og Åpne i Chromium bruker File System Access (nettleserens lagringsdialog, senere Ctrl+S skriver til samme fil); andre nettlesere bruker nedlasting og filfelt. | e6019582:docs/webapp.md:81; e6019582:docs/review/2026-12-13/beta/README.md:105,110 |  |
| D221 | 2026-12-14 | Q1: sikkerhetskopi i webappen (V1) tas når hosting bestemmes. | e6019582:docs/review/2026-12-13/beta/README.md:105 | Ikke bygget [docs]. |
| D223 | ? | `git push --no-verify`, landingssiden (steg 3) og utrulling utenom en push krever brukerens ja. | eierens lokale oppsett («Push og utrulling») |  |
| D224 | ? | Q21/E36 (1): webappen husker arbeidet per nettleserfane mens fanen lever; to faner deler ikke tilstand og er hver sin versjon av appen, også med samme fil åpnet. | e6019582:docs/webapp.md:157-159 |  |
| D225 | ? | Q21/E36 (5): lukkes fanen med bekreftelse, slettes dataene fra økten, med advarsel og tilbud om å laste ned dokumentet. | e6019582:docs/webapp.md:157-159 |  |
| D226 | ? | Q21/E36/E39: krasjer nettleseren, blir dataene liggende og tilbys gjenopprettet ved neste oppstart, rett i en dialog. | e6019582:docs/webapp.md:159-160 |  |

### Plattform og bygg

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D227 | 2026-12-16 | E38 (4): Windows-installasjonen er NSIS per bruker (ingen MSI), og installasjonsprogrammet er på norsk bokmål uten språkvalg. | docs/windows-test.md «Installasjonspakken (NSIS)» |  |
| D228 | 2026-12-15 | Q22: bare én kjørende kopi av appen; ny start gir argumentene til den som kjører. | docs/ARCHITECTURE.md:890-897; docs/windows-test.md «Installasjonspakken (NSIS)» |  |
| D229 | 2026-12-14 | Ingen bakoverkompatibilitet før brukeren ber om det, heller ikke for egne testfiler; spor av gammelt format fjernes. Ukjente felt fra nyere filer bevares. | AGENTS.md «Det som aldri forhandles»; docs/inntasting.md:20; e6019582:docs/review/2026-12-06/gap-giac.md:220 |  |
| D235 | 2026-12-10 | Q8: Windows-appen bygges i GitHub Actions og testes i Windows 11-VM-en på hermes (ui/e2e-app). | docs/TESTING.md «Valg og hvem som tok dem» (Q8) |  |
| D238 | 2026-12-08 | A9: designkildene ligger i det offentlige repoet. | e6019582:docs/design/AVVIK.md:90 |  |
| D239 | ? | Safe Exam Browser startes aldri på macen (kiosk-modus tar over maskinen). | AGENTS.md «Det som aldri forhandles» |  |
| D240 | ? | Endres CSP-en i `tauri.conf.json`, må Caddyfile i Math-RAG endres og rulles ut først. | eierens lokale oppsett («Push og utrulling») |  |
| D241 | ? | Q7: appen skal støtte Windows og macOS ved lansering. | docs/TESTING.md «Valg og hvem som tok dem» (Q7) |  |

### Design og UI

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D334 | 2026-12-17 | M5: dialoger som kan lukkes uten følger (Innstillinger, Eksporter), har lukkekryss; dialoger som krever et svar («Ble filen lagret?», «Dokumentet er ikke lagret»), har ikke, og Esc oppfører seg likt. | docs/design/system/arbeidsomrader.md:108; e6019582:docs/design/AVVIK.md:50 |  |
| D333 | 2026-12-17 | M4: det står ingen forklaringstekster under CAS-svaret. | e6019582:docs/design/AVVIK.md:125,127 |  |
| D242 | 2026-12-17 | T1: mørkt tema bruker paletten «Varm kull» (O3). | samtalen 2026-12-17 (T1) | Kurvefargene 3 til 6 dempet er agentens valg. Venter på brukerens dom i bruk. |
| D245 | 2026-12-17 | T22: verktøylinjens nedtrekksknapper er delte knapper (verktøy + pil), unntatt «Løs»; nytt valgt verktøy vises som aktivt. | samtalen 2026-12-17 (T22) |  |
| D246 | 2026-12-16 | Løs er en direkte knapp uten meny i alle bredder, og velger alltid `cas:solve`. | docs/design/system/components/Verktoykolonne/README.md:10 |  |
| D248 | 2026-12-14 | Sammenhengende arbeidsflate med petrolfarget toppfelt, ikoner i fire verktøyfamilier, valgfri matematikkskrift og 3D-visning S2. | docs/design/system/README.md:7 | Fargeverdier, mål og plassering er Codex' implementasjonsvalg, ikke brukerens. |
| D249 | 2026-12-13 | O3: én verktøylinje for både CAS og grafikk, ingen egne verktøylinjer for CAS og grafikk. | docs/design/system/components/Verktoykolonne/README.md:5 |  |
| D250 | 2026-12-12 | S4: paneler kan ikke flyttes eller lukkes (ingen dokking). | e6019582:docs/gap-analyse.md:52,163; e6019582:docs/gap-analyse.md:3; e6019582:docs/review/2026-12-08/laererinnspill-backlog.md:52 |  |
| D251 | 2026-12-12 | Feil ved ukjent Q, formel i Egenskaper, rullemerke og fokusramme; ingen merknad om CAS-definisjoner. | e6019582:docs/review/2026-12-09/en-flate-backlog.md:25 | Forklaringstekster under svaret: D333. |
| D252 | 2026-12-11 | Designsystemet gjenspeiler appen og er operasjonelt; de tegnede flatene fra Claude Design ligger ikke i repoet (de finnes i git-historien). | docs/design/system/README.md:3 og «Slik holdes systemet oppdatert» | «Slik holdes systemet oppdatert» er agentens forslag; brukerens ønske er selve målet. |
| D253 | 2026-12-11 | En beskjed med knapp («Angre») står til den lukkes, avløses eller trekkes tilbake. | docs/design/system/components/Varsel/README.md:11 |  |
| D254 | 2026-12-10 | U1 til U6: oppgavefaner i egen rad, «Eksporter PDF» på faneraden, topptekst i besvarelsen og «Juster» på figuren. | e6019582:docs/besvarelse.md:95-103 | Besvarelsen: D341; deloppgaveknappen: D347. Hurtigtasten Alt+Shift+piler (l.98) er agentens valg. |
| D255 | 2026-12-10 | Begge flatene starter med grafikkvinduet synlig og en dragbar skillelinje mellom CAS og grafikk. | e6019582:docs/to-flater.md:16 |  |
| D256 | 2026-12-10 | 3D-fanen vises for alle, ikke bare som innstilling for R2. | e6019582:docs/to-flater.md:20 |  |
| D257 | 2026-12-10 | O1: radene i CAS har radnummer. | e6019582:docs/review/2026-12-10/to-flater-backlog.md:4 |  |
| D258 | 2026-12-09 | Én flate: CAS-loggen eier objektene, og Utforsk, Graf og Geometri finnes ikke. | docs/ARCHITECTURE.md:479; e6019582:docs/en-flate.md:3-5; docs/design/system/README.md «Avviklet – skal ikke bygges»; docs/ARCHITECTURE.md:401 |  |
| D259 | 2026-12-09 | Glider-raden får være høyere enn 75 px (106 px), så glideren kan dras presist. | e6019582:docs/en-flate.md:69 |  |
| D260 | 2026-12-08 | A4: Visning har «Som systemet / Lyst / Mørkt»; THEMES beholdes uendret. | e6019582:docs/design/AVVIK.md:21 |  |
| D262 | 2026-12-08 | A14: alle brøker skrives med vannrett brøkstrek, aldri skrå kompakt visning. | e6019582:docs/design/AVVIK.md:31,95; docs/design/system/matematikk.md:19-21 |  |
| D263 | 2026-12-08 | A37: «Lagre …» vises bare for et dokument som aldri er lagret. | e6019582:docs/design/AVVIK.md:50 | Lukkekryss på dialoger: D334. |
| D264 | 2026-12-08 | A39: matematisk tastatur ligger over grafikken (fra x = 464, 324 høyt); i Kalkulator dokket i panelet. | e6019582:docs/design/AVVIK.md:52 | docs/design/system/arbeidsomrader.md:48 sier «aldri over panelet». |
| D265 | 2026-12-08 | A22: dragbar delelinje mellom første panel og grafikken (mus, finger, piltaster; dobbeltklikk/Enter gir standard); bredden lagres per panel; de faste verdiene er standard. | e6019582:docs/design/AVVIK.md:35,111 |  |
| D266 | 2026-12-08 | A44: «Lag nytt verktøy» og «Administrer verktøy» brukes lite og er koblet ut (`CUSTOM_TOOLS_ENABLED = false`). | e6019582:docs/design/AVVIK.md:57,114; e6019582:docs/review/2026-12-08/tester/B-geometri.md:36; docs/design/system/arbeidsomrader.md:22 |  |
| D268 | 2026-12-08 | A51: neste kurve får første ledige par av farge og strek; redefineres et objekt til ulikhet, settes streken til automatisk. | e6019582:docs/design/AVVIK.md:64,93 |  |
| D269 | 2026-12-08 | A17: skjuler eleven alle arbeidsområder, vises CAS igjen (minst ett må synes). | e6019582:docs/design/AVVIK.md:33,93 |  |
| D270 | 2026-12-08 | A53: Slett er synlig på alle lagrede CAS-rader. | e6019582:docs/design/AVVIK.md:66,93,118 |  |
| D271 | 2026-12-08 | A43: definisjoner med matte i Steg for steg avkortes ved 640 px. | e6019582:docs/design/AVVIK.md:56,93 |  |
| D272 | 2026-12-08 | A2/A3: Setika-tokenene er eneste kilde, forhåndsvisningsregler tas ikke med; designsystemet kan endres under iterasjon. | e6019582:docs/design/AVVIK.md:19,20,94 |  |
| D273 | 2026-12-08 | A33: Verditabell er et pedagogisk verktøy for alternativ representasjon av en funksjon; god nok som den er, og designets ekstra valg bygges ikke nå. | e6019582:docs/design/AVVIK.md:46,96,120 |  |
| D274 | 2026-12-08 | A24: Nylige filer kan høre hjemme på en startskjerm; startvalg S1 foretrekkes (modal ved oppstart, lukkes den, havner eleven i CAS), og S2 (nylige filer i tomt panel) foretrekkes også. | e6019582:docs/design/AVVIK.md:37,101,126,129 | Modal-formen er ikke avgjort; arbeidsomrader.md:18 har Nylige filer i Arkiv-menyen. |
| D275 | 2026-12-08 | A24: menyknapp (☰) helt til høyre i toppfeltet åpner samme meny som filnavnet. | e6019582:docs/design/AVVIK.md:130; docs/design/system/arbeidsomrader.md:13 |  |
| D276 | 2026-12-08 | A16: Regneark er et eget arbeidsområde (lagret som «regneark»). | e6019582:docs/design/AVVIK.md:110 |  |
| D277 | 2026-12-08 | A41: hjelpepillen sier hva som er valgt og neste steg («A er valgt. Velg ett punkt til.»). | e6019582:docs/design/AVVIK.md:54,112 |  |
| D279 | 2026-12-08 | F1: merkelapp (O1) høyrestilt i CAS-raden; byttet def/likning ligger i lappen. | e6019582:docs/design/AVVIK.md:125,127 | Forklaringstekster under svaret: D333. |
| D281 | 2026-12-08 | Filmenyen har to knapper (filknapp med status og åpning), brukerens oppsett. | e6019582:docs/review/2026-12-13/beta/runde1/kryss-claude-om-gpt.md:59 | Ordlyden i kilden er uklar. |
| D282 | ? | Lete Sans Math er standard matematikkskrift og STIX Two Math alternativ; valget i Innstillinger → Lesing og syn følger appen på tvers av dokumenter. | docs/design/system/matematikk.md:3; docs/design/system/components/CASrad/README.md:7; docs/design/system/README.md:7 |  |
| D283 | ? | Ikonfarger per verktøyfamilie: petrol for Flytt, blått for Algebra/Løs/Analyse, lilla for Graf, brent oransje for geometri. | docs/design/system/components/Verktoykolonne/README.md:19 |  |

### Universell utforming

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D284 | 2026-12-15 | S17/Q39: innstilling for å feste CAS-feltet til venstre eller høyre side bygges ikke nå. | issue #16 |  |
| D285 | 2026-12-08 | A7: mattefont og inndatafont velges med tanke på universell utforming. | e6019582:docs/design/AVVIK.md:99 |  |
| D286 | 2026-12-08 | A50: Python har ingen ekstra kodestørrelse under Storskjerm, og toppfeltet holdes på én linje. | e6019582:docs/design/AVVIK.md:63,117 |  |
| D287 | 2026-12-08 | A23: filknappen har tilgjengelig navn «Arkiv: navn status» bygget av synlig tekst. | e6019582:docs/design/AVVIK.md:36,93 |  |
| D288 | 2026-12-08 | A20: tekststørrelsen kan stilles inn i standardtrinn (14/18/22 px) som kan overstyres. | e6019582:docs/design/AVVIK.md:34,100,119 |  |
| D289 | 2026-12-08 | F20b: appen har ingen egen konvertering til matematikk-punktskrift; leselist-programvaren konverterer, og appen leverer lineær tekst. | e6019582:docs/review/2026-12-08/laererinnspill-backlog.md:66 |  |

### Navn og lisens

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D290 | 2026-12-16 | Identifikatoren `no.setika.*` er godkjent. | issue #3 |  |
| D291 | 2026-12-16 | B31: brukeren leser navnebyttet i `TRADEMARK.md` og `NOTICE` før notarisering; det gamle navnet i `maskin` og `claude-code-harness` tas senere; hook-stiene til `~/ATSeland/SkoleCAS` beholdes (Q52). | issue #3 | Delvis ikke gjort ((1) og (4) senere) [docs]. |
| D292 | ? | Clean room: ingen kode, tekst, ikoner eller ressurser kopieres fra GeoGebra. | AGENTS.md «Det som aldri forhandles»; docs/ARCHITECTURE.md:14 |  |

### Tester og kvalitet

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D349 | 2026-12-19 | SymPy og egenskapstester er fasit for matematisk riktighet; Setika sammenlignes ikke med Giac (GeoGebras motor). `rad_runner` kjører med appens standardvalg (agentens forslag A1–A3, godtatt av brukeren). | docs/TESTING.md «Valg og hvem som tok dem»; crates/setika-api/examples/rad_runner.rs |  |
| D293 | 2026-12-17 | Brukeren melder feil i chatten, og flyten «Feil brukeren melder» gjelder (gjenskap, test på laveste lag, sjekk i ekte app, kort svar). | AGENTS.md «Rette en feil» |  |
| D295 | 2026-12-16 | Små rettinger (under 20 linjer pluss en test) gjøres uansett kategori; agentens «utelatt»-liste sammenholdes med briefen før fletting. | eierens lokale oppsett («Review og rettingsrunder») |  |
| D296 | 2026-12-14 | T1, T2, T5: bare blokkere og viktige funn rettes, triage før retting, og én rettingsrunde per gren. | e6019582:docs/review/2026-12-13/beta/README.md:35,39,41,42; eierens lokale oppsett («Review og rettingsrunder») |  |
| D299 | 2026-12-13 | Alvorsregel: et funn er blokker bare hvis en lærer kan treffe det i vanlig bruk og det gir galt svar som ser riktig ut, eller datatap (Q3). | e6019582:docs/review/2026-12-13/beta/runde2/funn.md:5 | Reglene for review i eierens lokale oppsett har en videre definisjon (også krasj, sikkerhetshull og lærerflyt som ikke kan fullføres); motstriden er ikke tatt med eieren. |
| D300 | 2026-12-12 | V4a/Q4: matematisk fasit lagres i repoet som tabeller (første sett i integrals.tsv). | docs/TESTING.md «Valg og hvem som tok dem» og «L2 Fasit og egenskaper» | Hva som er fasit: D349. |
| D301 | 2026-12-12 | V4d/T1: en tabell fra endrede stier til e2e-filer (pnpm -C ui affected) avgjør hva «berørt» betyr. | docs/TESTING.md «Valg og hvem som tok dem» og «Hva «berørt» betyr (T1)» |  |
| D302 | 2026-12-12 | UI-logikk (LU) testes med Vitest i Node uten jsdom (pnpm -C ui unit). | docs/TESTING.md «Valg og hvem som tok dem» og «LU UI-logikk uten nettleser» |  |
| D303 | 2026-12-12 | V4g: røyktesten kjøres i både Chromium og WebKit lokalt. | docs/TESTING.md «Valg og hvem som tok dem» og «L4 e2e» |  |
| D304 | 2026-12-12 | Python uten UI (LP) kjøres før push av main og er med i G3. | docs/TESTING.md «LP Python uten UI» |  |
| D305 | 2026-12-12 | V3a: sletting og sammenslåing av dupliserte tester gjennomgås og godkjennes; tester med selvstendig dekning beholdes. | e6019582:docs/review/2026-12-08/tester/README.md:7 | Se også D324. |
| D306 | 2026-12-11 | Biome-formatering stopper `pnpm -C ui build`; oxlint med Solid 2-regler og typebevisste regler; lint-regler bare som `error`; designsjekk i build. | AGENTS.md «Før commit» |  |
| D307 | 2026-12-11 | Skjermbilder til UI-review tas fra den ekte appen, lyst tema først. | AGENTS.md «Tester» og eierens lokale oppsett; e6019582:docs/review/2026-12-14/klager/tester.md:46 |  |
| D308 | 2026-12-11 | Orkestratoren kan kjøre full e2e ved milepæler; agenter i worktrees kjører aldri hele suiten. | AGENTS.md «Tester» og eierens lokale oppsett; docs/TESTING.md «Når full e2e er på sin plass» | Se også D320. |
| D309 | 2026-12-11 | Lint: oxlint med `eslint-plugin-solid` v2 som JS-plugin og typebevisste regler (tsgolint); Biome er bare formatter; MSRV er 1.100. | e6019582:docs/review/2026-12-11/lint-kartlegging.md:13 |  |
| D311 | 2026-12-09 | e2e går gjennom kø (testkjor.py); samme kode og kommando gir det lagrede resultatet, og --på-nytt krever brukerens ja. | docs/TESTING.md (innledningen, «Valg og hvem som tok dem» og «Slik kjøres en test»); AGENTS.md «Tester» og eierens lokale oppsett |  |
| D312 | 2026-12-08 | Berørt crate testes med cargo nextest run -p <crate> pluss cargo test --doc -p <crate>. | docs/TESTING.md (innledningen og «9. Verktøy som er vurdert») |  |
| D313 | 2026-12-08 | T2: fem e2e-filer kjøres samtidig, testserveren bygges én gang per kjøring; én kjøring med parallelle filer teller som én e2e-kjøring. | docs/TESTING.md (innledningen, «Valg og hvem som tok dem» og «L4 e2e»); AGENTS.md «Tester» og eierens lokale oppsett | Forslaget var to filer, innført som fem; uklart hvem som valgte fem. |
| D314 | 2026-12-08 | Trace ved feil i e2e-harnessen (oppgaven godkjent av brukeren). | docs/TESTING.md «L4 e2e» | At den står på som standard, er agentens valg etter måling. |
| D315 | 2026-12-06 | CI er slått av til lansering. | AGENTS.md «Tester» og eierens lokale oppsett; docs/ARCHITECTURE.md:439 |  |
| D316 | ? | Den ekte appen testes med `e2e:app` ved endringer i src-tauri, 3D/WebGL eller WKWebView-forskjeller; featuren `e2e-webdriver` skal aldri med i utsendt bygg. | AGENTS.md «Tester» og eierens lokale oppsett; docs/ARCHITECTURE.md:476 |  |
| D317 | ? | Ytelse måles i det eleven ser (`e2e:ytelse` eller den ekte appen), ikke bare i motoren. | AGENTS.md «Rette en feil» |  |
| D318 | ? | Feilmeldinger er koder med tekster bare i i18n-filene; `cargo test` feiler på manglende og ubrukte koder. | AGENTS.md «Hvor koden ligger»; docs/ARCHITECTURE.md:369-377 |  |
| D319 | ? | G3 før push av main håndheves med en hook (.githooks/pre-push) med LU, to nettlesere og appen (e2e:app); nødutgang git push --no-verify bare når brukeren sier det. Lagret e2e-resultat gjelder også lagret feil. | docs/TESTING.md «Valg og hvem som tok dem» og «3. Gates»; AGENTS.md «Tester» og eierens lokale oppsett | Detaljer som ok-<sha> er agentens valg. |
| D320 | ? | Full e2e kjøres bare når brukeren ber om det, eller av orkestratoren ved milepæler (D308); ingen nattlig kjøring og ingen full e2e fra hook ved slutten av økt. | docs/TESTING.md «Valg og hvem som tok dem», «9. Verktøy som er vurdert» og «Når full e2e er på sin plass» |  |
| D321 | ? | Agentene kjører bare testene som er berørt av endringen. | docs/TESTING.md «Valg og hvem som tok dem» |  |
| D322 | ? | H4: manglende tester på Windows/WebView2 og den ekte Windows-appen er et kritisk hull (kritisk etter brukeren). | docs/TESTING.md «Valg og hvem som tok dem» og «7. Kjente hull» |  |
| D324 | ? | Testgjennomgang: SLETT og SLÅ SAMMEN for et område godkjennes av brukeren før de gjøres. | docs/TESTING.md «Regler som hindrer at testingen blir slapp» og «Rekkefølge» |  |
| D325 | ? | NDLA-eval: bare oppgavesider (ikke fagstoff) brukes; oppgavetekst, saker, rapporter og skjermbilder lagres lokalt utenfor repoet (Q1). | e6019582:docs/review/2026-12-14/ndla-eval.md:47,51; e6019582:docs/review/2026-12-14/visuell-eval.md:27 |  |

### Annet

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D326 | 2026-12-13 | Orkestratoren avgjør («Du styrer avgjørelsene herfra og ut»); ting som ikke kan angres, krever fortsatt brukerens ja. | e6019582:docs/review/2026-12-13/beta/README.md:77 |  |
| D350 | 2026-12-19 | Udirs krav er absolutte: skal Udir vurdere Setika, må kravene i `docs/udir-krav.md` oppfylles. Det som krever hosting på eierens egne domener, legges til rette for. At del 2 i matematikk på vgs blir uten datamaskin fra våren 2027, endrer ikke målet; Setika skal være en del av løsningen Udir arbeider med. | samtalen 2026-12-19; docs/udir-krav.md |  |
| D351 | 2026-12-19 | Eksamensmodus er slått på så langt det trengs for at både appen og webappen (WASM) oppfyller Udirs krav (KR1). | samtalen 2026-12-19 (Q1); docs/udir-krav.md KR1 |  |
| D352 | 2026-12-19 | Kandidatnummeret er en del av besvarelsen. I eksamensmodus kan en besvarelse uten kandidatnummer ikke leveres, og eleven blir bedt om å skrive det inn når eksamen starter (KR10). | samtalen 2026-12-19 (Q2); docs/udir-krav.md KR10 |  |
| D353 | 2026-12-19 | Låste versjoner heter etter eksamensperioden: V26, H26 osv. Både V og H holdes åpne; Udir kan bestemme noe annet senere (KR4). Når de hostes, står i D355. | samtalen 2026-12-19 (Q3); docs/udir-krav.md KR4 |  |
| D354 | 2026-12-19 | Utrulling på skolene (KR16) avklares hvis Udir går for løsningen; vår jobb er å legge til rette for den. Appen skal ut i alle appbutikker, så skolenes styringsløsninger for apper kan rulle den ut. | samtalen 2026-12-19 (Q4); docs/udir-krav.md KR16 |  |
| D355 | 2026-12-19 | Bare nyeste versjon hostes (`/app/`). Låste versjoner (KR4, V26/H26) venter til etter public beta; Math-RAG-grenen `setika-kr4-kr5` (cf50090) tas ikke i bruk og flettes ikke inn i Math-RAGs `main`, men står som forberedt infrastruktur. Infrastrukturen skal være klar for å flytte hostingen vekk fra Hostinger: KR5 er «tilrettelagt» når en ny vert kan settes opp fra repoet og driftssiden uten avhengighet til Hostinger. | stedfortrederen 2026-12-19 (eierens valg); docs/udir-krav.md KR4, KR5; docs/drift.md |  |
| D356 | 2026-12-20 | Brukerdokumentasjon: dokumentasjon er ikke ny funksjonalitet selv om den er ny UX (funksjoner er det eleven kan gjøre i appen); adressen på nettet er `cas.lektorseland.no/hjelp/` inntil videre; bare bokmål nå (nynorsk og engelsk senere, så hjelpen er et kjent unntak fra KR8 til da); én hjelp for både elever og lærere, uten egen lærerdel. Utrulling av `/hjelp/` krever brukerens ja. | samtalen 2026-12-20; docs/hjelp.md; docs/hjelp-stil.md |  |
| D359 | 2026-12-21 | App-ikonet: ChatGPTs forslag (N6-merket med fargeovergang, blank kule og normalfordelingskurve) tegnes som SVG og brukes, med favicon til webappen; avrundet firkant på macOS, og det som er standard på Windows og Linux. (Q4) Det fulle ikonet brukes på webben der det er stort nok; logoen på landingssiden og i hjelpen er `web.svg`, mens fanen har det flate faviconet. | samtalen 2026-12-21 | Utformingen per plattform (plate, GNOME-stil, flat variant for små størrelser) er agentens forslag og står i `src-tauri/ikon/lag-ikoner.py`. |
| D361 | 2026-12-21 | (Q4, T33 del 1) (i) i forslagslisten i CAS har ingen egen knapp; F1 er nok for å nå hjelpen uten mus, og forslagslisten har ingen egen tastaturflyt for den. | samtalen 2026-12-21 |  |

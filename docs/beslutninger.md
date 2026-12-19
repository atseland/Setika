# Beslutninger

Ett sted å slå opp hva brukeren har bestemt. Agenter søker her før de spør brukeren om et valg
(`CLAUDE.md`). Valg som står her, er tatt; de kan bare endres av brukeren.

- **Produkt og teknikk:** én linje per valg, med kilde. Detaljene står i kilden, som er sannheten;
  denne indeksen kopierer ikke mer enn én setning. Linjenumrene var riktige 2026-12-17 (pekerne inn i `ARCHITECTURE.md` 2026-12-19) og kan flytte seg.
- **Arbeidsmåte:** når og hvorfor reglene i `CLAUDE.md` kom.
- Indeksen ble samlet 2026-12-17 av en leseagent fra alle `.md`-filer i `docs/` og `CLAUDE.md`
  (søk på «brukerens valg», «(bruker 2026-…)», «godkjent av brukeren» m.fl.), med stikkprøver mot
  kildene. Alt er fra dokumentene ([docs]), ikke sjekket i koden. Valg merket som agentens,
  implementererens eller stedfortrederens forslag er ikke med.
- Nytt valg fra brukeren: legg en linje i riktig seksjon i samme commit som valget skrives inn i kilden,
  med neste ledige D-nummer. Opphever valget et eldre, skriv «ERSTATTER Dn» i merknaden og «ERSTATTET av Dm» ved det gamle.

## Motstrid som venter på brukeren

Kildene sier forskjellige ting her. Brukeren avgjør; til da gjelder den nyeste kilden. M1–M5 ble avgjort 2026-12-17 (D330–D334). Ingen motstrid venter nå.

| Kode | Tema | Det ene | Det andre |
|---|---|---|---|

Utdatert tekst, ikke et åpent valg (den nyeste eller mest autoritative kilden gjelder): «Å4 venter på et valg» i `en-flate.md:258` (Å4 er avgjort); hodeløse skjermbildeskript i `design/system/README.md:124` (`CLAUDE.md` sier den ekte appen); eksamensmodus som «Finnes» i `review/…/gap-analyse.md` (den er avskrudd til SEB).

Erstattet uten motstrid (til opplysning): flere Setika-vinduer på Windows (Q4) er erstattet av én kjørende kopi (Q22,
`windows-test.md:189`); MathML i STIX Two Math (A7) er erstattet av Lete Sans Math med STIX som alternativ
(`design/system/matematikk.md:3`); separate faner for CAS, Utforsk og geometri (F7) er erstattet av én flate.

## Produkt og teknikk

### CAS og matematikk

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D1 | 2026-12-17 | T7: ønske om å klikke på en løsning eller verdi i et svar og sette den inn i inntastingsfeltet, med nøstede klikkbokser. | docs/gjenstar.md:35 | IKKE BYGGET |
| D2 | 2026-12-17 | T8: ny kommando `Høyreside(<rad>, <n>)` som henter høyresiden av løsning n. | docs/gjenstar.md:36 | IKKE BYGGET (sjekket i koden av dokumentet: finnes ikke i `COMMANDS`) |
| D3 | 2026-12-16 | `a := 2` er global. | docs/beslutninger.md:9; docs/en-flate.md:124-129 | ERSTATTER H1 (l.124) for globale glidere. |
| D4 | 2026-12-15 | I en trekant heter sidene etter hjørnet overfor (a overfor A osv.) og navnene vises i figuren; mangekanter med flere hjørner beholder tegnerekkefølgen (B22 A6). | docs/ARCHITECTURE.md:208 |  |
| D5 | 2026-12-15 | E38 (16) og (26): standard avrunding av svar er tre desimaler; vises ikke tallet slik (blir 0 eller ≥ 100 000), brukes standardform med like mange gjeldende siffer. | docs/ARCHITECTURE.md:1072-1075; docs/design/system/matematikk.md:14 | Regelen i docs/ARCHITECTURE.md (ikke lest) |
| D6 | 2026-12-15 | A9: `NLøs` er alias for `Løs`; uten eksakt løsning gis tallsvar merket ≈ med merknaden «ingen eksakt løsning funnet»; området gis som betingelse. | docs/inntasting.md:28 |  |
| D7 | 2026-12-15 | Q3: intervall skrives bare som ulikhet (`0 <= x < 5`); `x ∈ [a, b]`, `⟨a, b⟩` og `D_f = …` gir feil med riktig form, og svar viser intervaller som ulikheter. | docs/inntasting.md:36 |  |
| D8 | 2026-12-15 | Q3/Q4: vektor skrives `[3, 4]` og `[1, 2, 3]` i inndata, svar og PDF; `[[1, 2], [3, 4]]` er matrise; fra punkter `Vektor(A, B)` og `Vektor(A)`. | docs/inntasting.md:37 |  |
| D9 | 2026-12-15 | Parameterlinje i rommet uten navn (`(1, -2, 3) + t*[2, 0, 1]`) blir en linje med automatisk navn (`g`), som andre rader uten navn som viser noe. | docs/inntasting.md:38 | Resten av linje-og-plan-raden er forslag fra implementer/sporene |
| D10 | 2026-12-15 | Q5/Q8: notasjonen avgjør punkt og vektor: `(a, b)` er punkt, `[a, b]` vektor; punkt + vektor gir punkt, tall · vektor gir vektor, `A + B` gir feil, `B − A` gir hint «Skriv Vektor(A, B)». | docs/inntasting.md:39 |  |
| D11 | 2026-12-15 | Q12: `A − u` og `u + A` gir et punkt, mens `A*B` og `2A` gir feil med forslaget `Vektor(A)`. | docs/inntasting.md:39 | `A/2`, `−A`, `A^2` og `(A + B)/2` er orkestratorens følgevalg, ikke brukerens |
| D12 | 2026-12-15 | Q7/Q8: `AB` med to punkter er lengden av linjestykket, også med O (ingen origo-regel); vektoren skrives `AB := Vektor(A, B)`, og elevens egen definisjon av `AB` går foran. | docs/inntasting.md:40 |  |
| D13 | 2026-12-15 | A7 (B22): `SummerProdukt`/`SumProduct`, og et ukjent funksjonsnavn i regnearket foreslår en hjelpekolonne. | docs/review/2026-12-14/visuell-eval.md:160 | Rettet |
| D14 | 2026-12-14 | G1: gliderne «Lag glidere» lager eies av raden som lagde dem; bare den radens graf følger dem, og a og k forblir frie navn i andre rader. | docs/en-flate.md:71-75; docs/review/2026-12-14/visuell-eval.md:79 | Erstatter H1 (orkestratorens valg) og «gliderrader over raden». |
| D15 | 2026-12-14 | D1: en rad under som tegner noe bygget på funksjonen følger radens glidere i figuren, mens svaret står symbolsk med `a`. | docs/en-flate.md:93-97 | Brukeren kaller det didaktisk usikkert; vurderes etter bruk. |
| D16 | 2026-12-12 | Biter i delt forskrift kan ha parametre og symbolske grenser; når grensene har verdi, brukes den til å velge bit. | docs/inntasting.md:99 |  |
| D17 | 2026-12-12 | `Grense(f'(x); x, -1, -)` og motsatt side skal testes i `piecewise_commands.rs`. | docs/inntasting.md:100 |  |
| D18 | 2026-12-12 | `Løs` og `NLøs` er samme kommando; en betingelse gir det samme som intervallformen; tallsvar uten eksakt løsning har merknad og 12 siffer; søk uten treff er feil, `{}` bare når en eksakt metode har vist at løsning ikke finnes. | docs/inntasting.md:102 |  |
| D19 | 2026-12-12 | V5 (brukerens endring): Faktoriser inkluderer reelle irrasjonale røtter; CFaktoriser inkluderer komplekse røtter. | docs/review/2026-12-06/gap-giac.md:181 |  |
| D20 | 2026-12-12 | Lokale ekstremalpunkter (Ekstremalpunkt, Toppunkt, Bunnpunkt) utelater endene; Maks(f) og Min(f) gir globale verdier på avgrensede intervaller. | docs/review/2026-12-06/gap-giac.md:190; docs/review/2026-12-14/ndla-eval.md:177; docs/review/2026-12-14/visuell-eval.md:180 |  |
| D21 | 2026-12-12 | Q5: sletter eleven en skrevet rad, går punktene som står under raden som «Punkter» med; ett angresteg tar alt tilbake (V10, O3). | docs/review/2026-12-08/cas-flate-codex-backlog.md:34 |  |
| D22 | 2026-12-12 | V5 (H3): automatisk visning etter endring i en annen rad utgår; Bytt løser det. | docs/review/2026-12-09/en-flate-backlog.md:16 |  |
| D23 | 2026-12-12 | Et navn definert over kan ikke stå på venstresiden med `=`; en lagret Likning-rad `a = 3` under `a := b + 1` nektes. | docs/review/2026-12-09/en-flate-backlog.md:47 |  |
| D24 | 2026-12-10 | Navnet et objekt har, står alltid i CAS-raden, uansett om navnelappen vises i grafikken; `style.label_visible` brukes ikke. | docs/ARCHITECTURE.md:202-204; docs/review/2026-12-10/navn-i-cas-backlog.md:4,12 |  |
| D25 | 2026-12-10 | Sidene i en mangekant og selve mangekanten holdes utenfor CAS-raden (implementørens forslag, godtatt av brukeren). | docs/ARCHITECTURE.md:206-208 |  |
| D26 | 2026-12-10 | Skjæringspunkter, nullpunkter og ekstremalpunkter i 2D får eksakt svar i CAS-raden, løst fra definisjonene. | docs/ARCHITECTURE.md:210-211 |  |
| D27 | 2026-12-10 | Regresjon: CAS eier objektene; datalister blir CAS-rader, modellen en vanlig rad som bygger på datalisten, uten egen lagring i visningen. | docs/regresjon.md:14-15 |  |
| D28 | 2026-12-10 | To flater, 2D og 3D, hver med egen CAS-logg og egne objekter; fanene heter 2D og 3D. | docs/to-flater.md:13,15 |  |
| D29 | 2026-12-10 | Q7: kryssprodukt og romvektorer bare i 3D; en vektor med tre koordinater i 2D godtas ikke og får forslaget «Flytt til 3D». | docs/to-flater.md:21-22 |  |
| D30 | 2026-12-10 | V12: en kjede av rader skrevet i 2D som bruker romuttrykk kan ikke flyttes til 3D; eleven skriver radene i 3D. | docs/to-flater.md:88-93 | Regelen `can_move` er agentens forslag; V12-valget gjelder konsekvensen. |
| D31 | 2026-12-09 | Glidere lages bare eksplisitt (knappen «Lag glidere a, b»); udefinerte navn avvises, og rader som bruker navn fra figuren merkes «Fra figuren». | docs/ARCHITECTURE.md:536-545; docs/en-flate.md:65-68 | MOTSTRID: l.258 «Å4 venter på et valg» er eldre tekst fra 0M; l.65 og l.258 selv sier at det er avgjort. |
| D32 | 2026-12-09 | Sortering og gruppering etter type droppes; loggen står i rekkefølgen eleven skrev. | docs/en-flate.md:12-13 |  |
| D33 | 2026-12-09 | Objekter fra Python, regneark, tastaturvalg og egne verktøy får en figurrad; en punktliste er én rad. | docs/en-flate.md:14-15 |  |
| D34 | 2026-12-09 | Vis ved Enter: alt som kan tegnes, vises når raden lagres. | docs/en-flate.md:16-17 | Glidere ved Enter er erstattet av Å4-valget (2026-12-09) under. |
| D35 | 2026-12-09 | Q10: ett navn har én definisjon; en rad som definerer et navn alt definert over gir feilen «alt definert i rad n» med knapp til raden. | docs/en-flate.md:145-151 | Erstatter C8b og R1. Bekreftet 2026-12-14 (visuell eval U13): ny funksjon må ha nytt navn i samme oppgave (l.145-147). Underpunktene R-a til R-e og H2 er orkestratorens utforming. |
| D36 | 2026-12-09 | Q11: `a = 5` med et nytt navn spør «Mente du: Definer a = 5 / Likning i a», som `x = 5` alltid har gjort. | docs/en-flate.md:173-175 |  |
| D37 | 2026-12-09 | Q12: en uklar rad tegnes og regnes etter reserve-tolkningen mens den venter på valget, og et lagret valg vinner alltid. | docs/en-flate.md:176-177 |  |
| D38 | 2026-12-09 | Q13 punkt 1: `==` er den boolske sjekken, vises som ≟ i den formaterte raden, svarer sann/usann, spør aldri «Mente du» og definerer ikke. | docs/en-flate.md:194,196-199 |  |
| D39 | 2026-12-09 | Q13 punkt 2: `a = 3` etter `a = 5` nektes (ingen svar, definerer ikke, tegnes ikke), med knappene «Gå til rad n» og «Sjekk i stedet om a = 3». | docs/en-flate.md:200-204 | Ordlyden «Sjekk i stedet om a = 3» er brukerens. |
| D40 | 2026-12-08 | Kallhukommelse: GeoEnv husker verdien av hvert funksjonskall så a_n(x) = a_{n-1}(x) + a_{n-1}(x) koster n kall, ikke 2^n. | docs/ytelse.md:1336 |  |
| D41 | 2026-12-08 | A29: klikk på en kalkulatorrad setter inn svaret; å hente tilbake uttrykket ved klikk er erstattet (pil opp og Forrige finnes). | docs/design/AVVIK.md:42 | Fra designet |
| D42 | 2026-12-08 | F1 del 2: tolkningen (definisjon/likning) lagres som eget felt i filen; `a = 3` er definisjon som standard; ved tvil spør appen (O4). | docs/design/AVVIK.md:135 |  |
| D43 | 2026-12-08 | F1: skille likning og definisjon i CAS skal godkjennes visuelt før implementering. | docs/review/2026-12-08/laererinnspill-backlog.md:35 | Ikke godkjent visuelt per :42 |
| D44 | 2026-12-08 | F24: Løs uten eksakt svar gir automatisk numerisk reserve med tydelig merke; eksakt løsning brukes videre også i desimalvisning. | docs/review/2026-12-08/laererinnspill-backlog.md:20 |  |
| D45 | 2026-12-07 | Et desimaltall i en CAS-rad gir desimalsvar (oppgaver med desimalkoeffisienter er praktiske oppgaver); motoren regner likevel eksakt inni. | docs/ARCHITECTURE.md:1103-1105; docs/review/2026-12-06/gap-giac.md:175; docs/review/2026-12-13/beta/runde2/L2-claude.md:116 | Gap-giac:193: om regelen også gjelder algebrafelt og kalkulator er åpent spørsmål |
| D46 | 2026-12-07 | A8: ett navn, én betydning i CAS og kalkulator; regnearket beholder Excel-navnene men bruker den felles koden. | docs/inntasting.md:50-51; docs/inntasting.md:94 |  |
| D47 | 2026-12-07 | A1: `Sum`/`Produkt` med semikolon er rekke, uten semikolon summeres elementene. | docs/inntasting.md:52 |  |
| D48 | 2026-12-07 | A2: `Min`, `Maks`, `Snitt`, `Median`, `Standardavvik` og `Varians` tar tall eller liste; komma skiller alltid elementer, så desimaler skrives med punktum overalt. | docs/inntasting.md:53 |  |
| D49 | 2026-12-07 | A3: samme betydning uansett store og små bokstaver; `max`, `min`, `sum`, `product` blir alias. | docs/inntasting.md:54 |  |
| D50 | 2026-12-07 | A4: trekantmedianen heter bare `Medianlinje`/`TriangleMedian`; `Median` er bare statistikk. | docs/inntasting.md:55 |  |
| D51 | 2026-12-07 | A5: `Lengde` er bare geometrisk lengde, antall elementer heter `Antall`; `Antall`, `Kvartil1`, `Kvartil3` finnes også for lister. | docs/inntasting.md:56 |  |
| D52 | 2026-12-07 | A6: en form som ikke finnes gir feilmelding med riktig skrivemåte, aldri stille uregnet kall; `Maks` er ikke funksjonsmaksimum. | docs/inntasting.md:57 |  |
| D53 | 2026-12-07 | A7: én eier per regning: CAS eier eksakte svar, `setika-num` desimalsvar; regneark og geo kaller felles kode. | docs/inntasting.md:58 |  |
| D54 | 2026-12-07 | Delte navn som er samme begrep på ulike objekter (`Tangent`, `Nullpunkt`, `Vektor`, `Avstand`) beholdes. | docs/inntasting.md:59 |  |
| D55 | 2026-12-07 | Likningssett med parameter: `Løs` gir generelt svar og unntakstilfeller i `når`-form (`når a ≠ −1`, `{} når a = −1`), nullrader gir `{} når a ≠ 2` osv. («ja for nå»). | docs/inntasting.md:125-126 |  |
| D56 | 2026-12-07 | Fri ukjent vises uttrykt ved den andre ukjente (`x = 2 − y`), ikke med ny parameter t. | docs/inntasting.md:127 |  |
| D57 | 2026-12-07 | Ikke-lineære sett får casedrøfting bare der unntaksverdiene kan finnes eksakt, ellers melding som før. | docs/inntasting.md:128 |  |
| D58 | 2026-12-07 | Svar med flere tilfeller vises som klamme med én rad per tilfelle; flere løsninger under samme betingelse og unioner vises som før. | docs/inntasting.md:131-132 | Utført |
| D59 | 2026-12-07 | Produkt og kvotient av røtter vises under én rot når det er en ekvivalens; bare visning. | docs/inntasting.md:133 | Utført |
| D60 | 2026-12-07 | Alle verdier er løsning vises som `x ∈ ℝ` (flere ukjente `x, y ∈ ℝ`), også med betingelse. | docs/inntasting.md:134 | Utført |
| D61 | 2026-12-07 | Én likning får full casedrøfting bare med nøyaktig én parameter, lineær i den ukjente og uten definisjonsbetingelser; likningssett drøftes alltid fullt. | docs/inntasting.md:135 | Merket «brukerens valg»; E35-unntaket er sporets forslag |
| D62 | 2026-12-07 | Sum med to ledd der første er negativt og andre positivt skrives med det positive først i svar (`2 − y`). | docs/inntasting.md:136 | Under «bruker; utført» |
| D63 | 2026-12-07 | Definisjonsmengden hører til funksjonen (`f(x) := ..., 0 <= x < 5`); alle kommandoer regner innenfor den, og søkevinduer som lager endepunkter skal ut. | docs/review/2026-12-06/gap-giac.md:199; docs/review/2026-12-14/ndla-eval.md:81 |  |
| D64 | 2026-12-07 | A1 a: bare lukkede ender i definisjonsmengden kan være topp- eller bunnpunkt. | docs/review/2026-12-06/gap-giac.md:200 |  |
| D65 | 2026-12-07 | CAS-motoren eier matematikken for algebrafelt, CAS og Utforsk; analytisk der det går, ellers numerisk med svar merket som tilnærmet. | docs/review/2026-12-06/gap-giac.md:203 |  |
| D66 | 2026-12-07 | Formen `(f, a, b)` fjernes fra Ekstremalpunkt, Toppunkt, Bunnpunkt, Terrassepunkt, Vendepunkt og Nullpunkt; feilmeldingen viser hvordan definisjonsmengde legges på funksjonen. | docs/review/2026-12-06/gap-giac.md:204 |  |
| D67 | 2026-12-07 | F15: har CAS en generell løsning (`x = k·π`), viser grafen de eksakte punktene for k-verdiene i utsnittet; numerisk søk bare uten eksakt form. | docs/review/2026-12-06/gap-giac.md:208 |  |
| D68 | 2026-12-07 | F16: `Ekstremalpunkt(sin(x))` i CAS gir generell form, som Nullpunkt. | docs/review/2026-12-06/gap-giac.md:210 |  |
| D69 | 2026-12-07 | F17: periodiske løsninger med halvåpen definisjonsmengde løses analytisk, og løsningen oppgir begrensningen på k. | docs/review/2026-12-06/gap-giac.md:211 |  |
| D70 | 2026-12-07 | F18: ett nullpunkt gir én formel med absoluttverdi; flere eksakte nullpunkter gir delt forskrift med skjøtede konstanter og én C; ellers melding som foreslår bestemt integral. | docs/review/2026-12-06/gap-giac.md:212 |  |
| D71 | 2026-12-07 | F21: grensene i `Løs(…, x, a, b)` teller som desimaldata (F20, m = 0, rettes). | docs/review/2026-12-06/gap-giac.md:215 |  |
| D72 | 2026-12-07 | Delt forskrift: motoren gjør ikke det faglige for eleven, ingen `Kontinuerlig`-kommando; definisjon med flere biter på definisjonsnivå (K2), kommandoene deler opp per bit. | docs/review/2026-12-06/gap-giac.md:217,218 |  |
| D73 | 2026-12-07 | `×` er alltid vektorproduktet av to romvektorer (ikke definert i planet, aldri gange eller skalarprodukt); `·` er gange og skalarprodukt. | docs/review/2026-12-06/gap-giac.md:173 |  |
| D74 | 2026-12-07 | V2: rekursive følger skrives i bokas form (`a(n) := …, a(1) = …, n >= k`) eller med én startverdi per rad; godkjent for lansering, kan revideres. | docs/review/2026-12-06/gap-giac.md:176,177 |  |
| D75 | 2026-12-07 | V3: Toppunkt, Bunnpunkt og Terrassepunkt klassifiserer med fortegnet til f'; funksjonsdrøftingen heter Toppunkt, kjeglesnittet KjeglesnittToppunkt. | docs/review/2026-12-06/gap-giac.md:178 |  |
| D76 | 2026-12-07 | V4: sammenligninger uten ukjente gir sann/usann. | docs/review/2026-12-06/gap-giac.md:180 |  |
| D77 | 2026-12-07 | V7: `Grense(f, x, a, +/-)` gir ensidig grense; uten fjerde argument er grensen tosidig. | docs/review/2026-12-06/gap-giac.md:183 |  |
| D78 | 2026-12-07 | O3: Ekstremalpunkt gir topp- og bunnpunkter, ikke terrassepunkter. | docs/review/2026-12-06/gap-giac.md:184 | Teksten sier «Ikke bygget ennå» (status 209 sier bygget) |
| D79 | 2026-12-07 | O4: kan en buelengde eller annet integral regnes eksakt, skal svaret være eksakt (uttrykk forenkles før integrasjon). | docs/review/2026-12-06/gap-giac.md:186 | Status 209: bygget for sqrt av fullstendig kvadrat |
| D80 | 2026-12-03 | Desimaltegnet er punktum overalt, i inndata og visning; komma er argumentskilletegn, og feilmeldingen sier «Bruk punktum som desimaltegn». | docs/review/2026-12-03/README.md:120; docs/design/system/matematikk.md:13; CLAUDE.md:9; docs/ARCHITECTURE.md:1056; docs/design/system/matematikk.md:13 | Ikke merket med bruker i denne filen; se regresjon.md:63 (O2b brukerens valg) |
| D81 | 2026-12-03 | Standard resultatform er eksakt; uhåndterlige eksakte svar (store brøker) viser i tillegg ≈ desimalverdi. | docs/review/2026-12-03/README.md:122 |  |
| D82 | ? | Appen regner bare i euklidsk rom, aldri affint. | docs/inntasting.md:39 | Merket (bruker), uten dato |
| D83 | ? | B23: de manglende kommandoene (Asymptote, Standardform, Typetall, trappesummer m.fl.) skal bygges. | docs/inntasting.md:46 | Navn og skrivemåter er forslag fra implementereren, ikke brukerens |
| D84 | ? | K2: delt forskrift hører til funksjonsdefinisjonen som definisjonsmengden fra P1, og `Node` i setika-cas endres ikke. | docs/inntasting.md:66-67 | Resten av K2-seksjonen er merket forslag |
| D85 | ? | Følger: egen kommando `Følge` (U1-form, eksplisitt, rekursiv, endelig; uten valg n ≥ 1); uten `Følge` er `a(n) := …, n >= 1` en vanlig funksjon, og gjetting av følger fra formen (F9) er fjernet. | docs/inntasting.md:95; docs/inntasting.md:101 | Bygd |
| D335 | 2026-12-17 | T9 (O2): objektnavn kan inneholde `'`, så `f'(x)` i en CAS-rad gir grafen `f'` og ikke `g`. Gjelder også `f''`. [kode] `f'` var alt et gyldig navn i navneregelen og filformatet; endringen ligger i navnevalget og vernet av navnet. | samtalen 2026-12-17; docs/gjenstar.md T9 | ERSTATTER omdøping til `g(x)` |
| D337 | 2026-12-18 | A1 (T4, T6, T13, T21): knappen til høyre i CAS-raden er én firkant som går rundt = → ≈ → ✓ (eksakt, desimaltall, behold) per klikk og viser formen svaret står i nå; hintet sier hva neste klikk gir (K1). Former raden ikke har, hoppes over; svar som bare finnes tilnærmet, gir ≈ → ✓ med rav knapp og forklaringen i hintet (K2, T4, T6). ✓ betyr at raden ikke regnes ut (K3). Kan formen ikke byttes, vises knappen grå med formen som vises. «Behold» går ut av Algebra-menyen (T13). Inntastingen dempes og blir litt mindre enn svaret (T21). Agentens forslag: ingen «≈» eller «✓» foran svaret, og merknaden under numeriske svar fjernes (står i hintet). | samtalen 2026-12-18; docs/gjenstar.md T4, T6, T13, T21 | ERSTATTER «≈»-knappen som viste handlingen |

### Inntasting

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D86 | 2026-12-15 | Q2 = B: `2x` er lov, mellom to bokstaver kreves `*`; unntak er én bokstav ganger x, y eller funksjonens variabel, og andre ukjente navn gir feil med rett-knapp. | docs/inntasting.md:41 |  |
| D87 | 2026-12-15 | Q14: mellomrom teller ikke som gange (god vane, som i Python). | docs/inntasting.md:41 |  |
| D88 | 2026-12-15 | Q11: π og e trenger ikke gangetegn (`2πr`, `xe^x`), som B18. | docs/inntasting.md:41 |  |
| D89 | 2026-12-15 | Q16: unntaket om én bokstav ganger x/y/variabel gjelder også navn med indeks (`v_0 t`) og variabelen `Løs` og `LøsODE` løser for. | docs/inntasting.md:41 | Bygget |
| D90 | 2026-12-15 | A1/Q1: `(1200 + 0,45x)` gir et par og hintet «Mente du 0.45? Bruk punktum»; ingen hint for `(1, 2)`, `(1,2)` og `3*(1,2)`. | docs/inntasting.md:42 | Grensen er utvidet av implementereren (forslag) |
| D91 | 2026-12-15 | Q10: desimalkomma-hintet gjelder også i `Løs` og sannsynlighetskommandoer når `0,5` står rett foran en bokstav eller tett inntil et annet tall (ga stille feil svar). | docs/inntasting.md:42 |  |
| D92 | 2026-12-14 | I mattefeltet går `)` ikke ut av eksponenten (etter visuell eval U1). | docs/ARCHITECTURE.md:396 |  |
| D93 | 2026-12-14 | Q1: lister er et eget matematisk objekt, og `{…}` er riktig for dem; svar og inndata kan vise lister som `{1, 2, 3}`. | docs/inntasting.md:13; docs/beslutninger.md:11 |  |
| D94 | 2026-12-14 | Q2: i listekommandoer står indekser, vilkår, variabelvalg, antall og x/y-kolonner etter semikolon, som i regresjon; kommaformen gir feilmelding (U1). | docs/inntasting.md:14 | Bygd |
| D95 | 2026-12-13 | B18: tierpotens skrives `2*10^(-3)` og e-notasjon (`1e-8`, `2E3`) leses som det samme; svar og visning skriver `10^n`, aldri `e`. | docs/inntasting.md:45; docs/review/2026-12-13/beta/runde1/funn.md:76; docs/review/2026-12-13/beta/runde3/T4-claude.md:45 | Detaljer om `2e`, store heltall m.m. er implementererens forslag |
| D96 | 2026-12-13 | L1-C-04: lærere skal ikke kunne skrive oppgavetekst i dokumentet (ikke viktig); bare feilmeldingen for `a) tekst` rettes. | docs/review/2026-12-13/beta/runde1/funn.md:75; docs/review/2026-12-13/beta/runde2/funn.md:105; docs/review/2026-12-13/beta/runde3/T1-claude.md:99 | Ved Storskjerm/150 % stables CAS og grafikk; utelatt etter dette valget |
| D97 | 2026-12-12 | O1 (E31): komma skiller fortsatt argumenter; ved tett komma rundt to tall vises svaret og et klikkbart forslag (`Sum(2,5, 4)` gir 11 og forslaget `Sum(2.5, 4)`). | docs/inntasting.md:64; docs/design/system/components/Inntasting/README.md:5 |  |
| D98 | 2026-12-12 | Ctrl/Cmd+Skift+mellomrom merker raden; senere definisjon gir feil; «Integral …» settes inn ved markøren; Egenskaper er en dialog i begge visningene. | docs/review/2026-12-09/en-flate-backlog.md:26 |  |
| D99 | 2026-12-12 | Fast lengde skrives `LinjestykkeMedLengde(A, 3)`; punkter får både form og farge. | docs/review/2026-12-09/en-flate-backlog.md:27 |  |
| D100 | 2026-12-11 | B15: CAS-feltet bruker MathLive (LaTeX-inngang) som første steg, med appens eget MathKeyboard. | docs/ARCHITECTURE.md:393 |  |
| D101 | 2026-12-11 | LaTeX-inngangen: eleven blir i eksponenten til hen går ut med pil eller mellomrom; bare et siffer i tom eksponent hopper ut av seg selv. | docs/review/2026-12-14/visuell-eval.md:15,21,53 | Fra ARCHITECTURE.md (ikke lest) |
| D102 | 2026-12-08 | A46: Enter beholder redigering (Enter gir ikke «gi nytt navn» som i Finder); F2/Søk+2 gir nytt navn. | docs/design/AVVIK.md:59,115 |  |
| D103 | 2026-12-07 | R1: vanlige parenteser er de eneste klammene eleven må skrive; `{}` og `[]` er aldri påkrevd (unntak: `[a, b]` er vektor). | docs/inntasting.md:9; docs/review/2026-12-06/gap-giac.md:219 | Delsetningen om `Vektor((3, 4))` er orkestratorens forslag |
| D104 | 2026-12-07 | Skrivemåte for likningssett: `Løs(x + y = 2, x − y = 0)`; ukjente velges etter semikolon, og uten `;` gjetter motoren stille. | docs/inntasting.md:25-26; docs/review/2026-12-06/gap-giac.md:220 | Tabell under «Skrivemåter (bruker)»; Design i docs/inntasting.md (ikke lest). NLøs-knappen er senere fjernet (Verktoykolonne/README.md:10, ikke brukerens) |
| D105 | 2026-12-07 | Delt forskrift skrives `f(x) := …, betingelse; …`, og én bit med definisjonsmengde er uendret en rad. | docs/inntasting.md:29-30; docs/review/2026-12-06/gap-giac.md:218 |  |
| D106 | 2026-12-07 | Definisjonsmengde kan skrives på tre måter (`f(x) = ..., 0 ≤ x < 5`, `x ∈ [0, 5⟩`, `D_f = [0, 5⟩`), også ubegrensede (`x < a` o.l.). | docs/review/2026-12-06/gap-giac.md:202 |  |
| D107 | 2026-12-07 | V6: mellomrom er ikke skjult gange; bare `5x`, `2pi` og lignende. | docs/review/2026-12-06/gap-giac.md:182 |  |
| D108 | ? | F3: et felt som sender inn på blur skal ikke sende inn ved vindusbytte; teksten blir stående. | docs/ARCHITECTURE.md:485 |  |
| D109 | ? | Regnemotoren skal ikke gjøre det faglige for eleven, bare fjerne friksjon i inntastingen; det finnes ingen `Kontinuerlig`-kommando, eleven setter ensidige grenser lik hverandre og løser. | docs/inntasting.md:7-8 | Under «Prinsipper (bruker)» |
| D110 | ? | R2: komma skiller elementer, semikolon skiller grupper (rader, og «hva» fra «hvordan» i en kommando); valg står alltid etter semikolon, og komma foran valgene gir feilmelding med riktig skrivemåte. | docs/inntasting.md:10-11 |  |
| D111 | ? | R3: `{…}` godtas men kreves aldri; svar viser `{…}` der matematikken bruker det (løsningsmengde). | docs/inntasting.md:12 |  |
| D112 | ? | Søkeintervall for `Løs` skrives som betingelse i settet, og formen `x, a, b` fjernes. | docs/inntasting.md:27 |  |
| D113 | ? | Rekke og sum: `Sum(k²; k, 1, 10)`, mens `Sum(1, 2, 3)` summerer tallene; det samme gjelder `Produkt` og `Følge`. | docs/inntasting.md:31 |  |
| D114 | ? | Regresjon skrives med punkter, kolonner (x-liste; y-liste) og grad etter semikolon. | docs/inntasting.md:32 |  |
| D115 | ? | Liste som verdi skrives `l := Liste(1, 2, 3)`; ingen nakne komma-lister, som også beskytter mot desimalkomma. | docs/inntasting.md:33 | Kan stå i spenn med Q1 (visning av `{…}`) |
| D116 | ? | Regnearket følger Excel (`;` som argumentskille) og er en egen verden. | docs/inntasting.md:44 |  |
| D117 | ? | U1: valgene står alltid etter semikolon i alle kommandoer (`Deriver(f; x)`, `Integral(f; x, 0, 1)`); komma foran valgene gir feilmelding. | docs/inntasting.md:93; docs/inntasting.md:98 | Gjentatt 2026-12-12 |
| D118 | ? | O1: hint «Komma skiller tall» ved statistikk og summering. | docs/review/2026-12-14/visuell-eval.md:71 | Hintet kom ikke i den evaluerte versjonen |

### Grafikk 2D/3D

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D119 | 2026-12-15 | A3: riktig zoom skal ikke være en del av elevens kompetanse, så figuren velger utsnitt ut fra særpunkter på funksjonsgrafer. | docs/besvarelse.md:149-152 |  |
| D120 | 2026-12-15 | B25: eleven kan strekke aksene hver for seg, «1:1» setter dem tilbake, og målestokken lagres og følges av figuren i besvarelsen og PDF-en. | docs/besvarelse.md:162-165 | Automatisk ulik målestokk i «Vis alt» (l.165-168) er orkestratorens valg etter at brukeren lot den velge. |
| D121 | 2026-12-10 | Omdreiningslegemer visualiseres ikke; de er en utregning i CAS (volum med integral). | docs/to-flater.md:19 |  |
| D122 | 2026-12-09 | 3D får CAS-panelet i stedet for Utforsk, og romverktøyene gir rader. | docs/en-flate.md:11 |  |
| D123 | 2026-12-08 | A42: 3D-tegningen etter designet implementeres (trinnvis gjennomsiktighet, radialt kulefyll, stiplede skjulte kanter). | docs/design/AVVIK.md:55,105 | Bygget (AVVIK:55) |
| D124 | 2026-12-08 | A40: verktøy i 3D er åpent for endring. | docs/design/AVVIK.md:53,107 |  |
| D125 | 2026-12-08 | F4: aksene har standardnavn x og y i bokser; klikk på boksen endrer teksten. | docs/review/2026-12-08/laererinnspill-backlog.md:19 |  |
| D126 | 2026-12-08 | F19: CAS-definisjoner i grafikken hører til diskusjonen i F7. | docs/review/2026-12-08/laererinnspill-backlog.md:37 |  |
| D127 | 2026-12-08 | F25a: skjæring kurve–plan i 3D trenger bedre forklaring før avgjørelse. | docs/review/2026-12-08/laererinnspill-backlog.md:39 | Åpen (:46) |
| D128 | 2026-12-07 | Graf uten definisjonsmengde og uten analytisk svar søker i det synlige utsnittet, ikke ±20. | docs/review/2026-12-06/gap-giac.md:205 |  |
| D129 | ? | S2: flater i 3D har jevn lyssetting mellom hjørnene (nett med ca. ti intervaller per retning, bestemte linjetykkelser og dekkevne). | docs/design/system/grafikk.md:18 | Selve tallene i teksten er ikke merket som brukerens; Konkrete mål (0,85 px osv.) er implementasjon |

### Regneark og statistikk

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D338 | 2026-12-18 | A2 (T20): regresjonsvisningen har tre steg under hverandre: 1) datatabellen med x og y tett sammen; 2) modellvalg i en nedtrekksliste med alle modellene i fast rekkefølge (ikke sortert etter R²), formel og R² per modell, grå med grunn når modellen ikke kan brukes på dataene; 3) modellen med uttrykk, formvalg, R² og knappen «Velg denne modellen», som låser valget som en funksjon i CAS. Å bla i modellvalget oppdaterer forslaget i grafikkfeltet med en gang. Ingen tolkning av konstantene i ord (det er pensum) og ingen «Regn ut» (eleven regner i CAS). Agentens forslag: R² vises som «–» når den ikke sier noe; kurveikon per modell; utkast i docs/design/utkast/a2-regresjon.html. | samtalen 2026-12-18; utkast docs/design/utkast/a2-regresjon.html | ERSTATTER listen med alle modellene under hverandre; bygger på D140–D150 |
| D339 | 2026-12-18 | A3 (T24, T25): linja over regnearket blir én rad i Excel-stil med grupper og vanlige ikoner (Fil; fet og justering; prosent, færre/flere desimaler, tusenskille; kantlinjer og bakgrunnsfarge; vis formler; «Diagram ▾» som tekstknapp; Statistikk) (Q11). Desimaler og tusenskille styres med knapper som i Excel; «Automatisk» er utgangspunktet til eleven trykker (Q12). «Diagram ▾» åpner et galleri med forhåndsvisninger av de markerte dataene; typer som ikke passer, er grå med grunnen (Q13). Tittel og akser redigeres rett på diagrammet, og enheten skrives i aksenavnet (Q14). | samtalen 2026-12-18; utkast docs/design/utkast/a3-regneark.html | ERSTATTER formatlinja med nedtrekkslister og diagramskjemaet |
| D340 | 2026-12-18 | A4 (T29): Sannsynlighet-flaten følger prinsippet at alt eleven kan endre står i venstre panel, og alt som utledes står i grafikkfeltet. Toppfeltet over grafen fjernes. Panelet ovenfra: Fordelinger/Hypotesetest; Graf/Tabell; fordelingsvelgeren; Kumulativ og Normaltilnærming rett under velgeren; parametrene med felt og glider; så utregningen: P(X ≤ b)/P(a ≤ X ≤ b)/P(X ≥ a), uttrykket med grensefelt og svarfelt (svarfeltet blir i panelet) og «Sett inn i besvarelsen» rett under svaret. Plassen til parametrene har alltid høyden av tre parametre (maks, hypergeometrisk), så utregningen står på samme sted for alle fordelinger (Q20). Grafikkfeltet viser tittelen, E(X), Var(X) og σ i en boks øverst til høyre, og CAS-kommandoen med kopiknapp nederst til venstre. Svaret vises bare som desimaltall, ikke i prosent (Q16). Forklaringsteksten i resultatboksen og «Piltastene på grafen flytter grensen» fjernes. Agentens forslag: panelet 320 px; færre skillestreker. | samtalen 2026-12-18; utkast docs/design/utkast/a4-sannsynlighet.html | ERSTATTER resultatboksen, den sammenleggbare «Forventning og spredning» og toppfeltet med visningsvalgene |
| D341 | 2026-12-18 | A5 (T18): besvarelsen. Brukerens valg: én redigerbar forhåndsvisning erstatter besvarelsespanelet og «Forhåndsvis PDF», som én lang hvit flate uten sider; PDF-en prøver å ikke dele en oppgave over flere sider (Q7). Hver deloppgave som nå: radene til venstre, figuren ved siden av, tekstsvaret under (Q21, Q23). CAS-radene vises som nå med inntasting → svar og nummer, men inntastingen skilles tydeligere fra svaret (Q22); svarene settes i 12 pt (Q25). Figuren blir større og får automatisk utsnitt: alle punkt radene i deloppgaven finner (nullpunkt, ekstremalpunkt, skjæring, tangeringspunkt) og skjæringen med y-aksen, med luft rundt; finner radene ingen punkt, brukes elevens utsnitt; eleven kan justere i forhåndsvisningen (Q24). Tekstsvaret får overskriften «Tekstsvar:». Bildet fra sannsynlighetskalkulatoren (grafikkfeltet i D340) erstatter posten fra «Sett inn i besvarelsen», ett bilde per post (Q26, Q27). R² er ikke med ved regresjon (Q28). Regnearket vises med verdier og hele formeltabellen som i dag (Q29). Tekstsvar med matte: ⌘/Ctrl+M og knappen «Sett inn matte» lager en formel der markøren står; to mellomrom eller → på slutten av formelen går ut, og et hint sier det; tre tilstander etter utkastet: i tekst («Sett inn matte», «Ferdig»), i formel («Tilbake til tekst», brøk, rot, potens, indeks og tegn, «Ferdig» skjult) og ferdig (ser ut som PDF-en). Bygges sammen med de andre avklaringene, uten prototype først. Agentens forslag: inntastingen grå og 10.5 pt; tekst 11 pt; figuren 340 px; en oppgave som ikke får plass på én side deles mellom deloppgaver, aldri inne i en; diagrammet ved siden av regnearket; Python-koden i full bredde med linjenumre, utskrift til venstre og plott til høyre; lange CAS-rader brytes i venstre kolonne; formlene lagres som LaTeX inne i teksten og settes med MathML og Lete Sans Math; Esc går ett nivå ut. | samtalen 2026-12-18; utkast docs/design/utkast/a5-besvarelse-1.png, a5-besvarelse-2.png, a5-tekstsvar-matte.png | ERSTATTER besvarelsespanelet ved siden av arbeidet og «Forhåndsvis PDF»; bygger på D154 (posten fra sannsynlighet) |
| D342 | 2026-12-18 | A6 (T7): klikk på svar. Brukerens valg: hver løsning eller verdi i et CAS-svar er en klikkflate; klikk setter inn verdien som ren tekst ved markøren, uten kobling til raden (flaten rundt `x = −1` gir `-1`). Klikk ellers i svaret setter inn hele svaret. Ingen midtnivå: vil eleven ha `x = -1`, skriver hen `x =` selv (Q38). Det som vises settes inn, også avrundet ved ≈; eksakt verdi får eleven med `$1` (Q9). Ingen automatiske parenteser: eleven skal selv forstå at `2·f(x)` må skrives slik (Q39). Rammen rundt flaten vises bare når pekeren er over den; dra markerer fortsatt tekst (Q40). Tastatur (Q40, agentens forslag godkjent): Alt+↑ i et inndatafelt markerer svaret på raden over, ↑/↓ til andre rader, hele svaret først og →/← mellom løsningene, Enter setter inn, Esc avbryter; skjermleseren leser for eksempel «x = −1, løsning 1 av 2». Gjelder CAS-feltet og tekstsvar (i tekstsvar som ferdig formel, D341); Python, regneark, sannsynlighetskalkulatoren og kalkulatoren er bevisst holdt utenfor (Q41). Agentens forslag: motoren sender delene av svaret (Rust eier hva en verdi er); flater per svartype: løsninger og verdier hver for seg, høyresiden av funksjoner og linjer, hvert listeelement, punkt og matrise som helhet, betingelsen «gjelder når …» er ikke klikkbar. Om MathLive bruker Alt+↑ er ikke sjekket. | samtalen 2026-12-18 | bygger på D341 (formler i tekstsvar) |
| D343 | 2026-12-18 | A8 (T28): Python-program og deloppgaver, og kjøreknappene. Brukerens valg: ▶ Kjør og ■ Stopp er kvadratiske ikonknapper først i kodepanelets topplinje (O1); «Kjør main.py» i resultatpanelet fjernes, status og «Tøm» blir der. Velgeren «Ingen deloppgave/a)» og «main.py» fjernes; ingen «Hele oppgaven». En bar over hele Python-flaten (kode og resultat): det første programmet har ingen bokstav, og baren viser knappen «Gjør til deloppgave» (lista a–h; d) kan velges selv om d) ikke finnes i CAS). Når et program har bokstav, viser baren «Deloppgaver:», én fane per program og «+» etter fanene. «+» lager et nytt program og krever at eleven velger bokstav først; bokstaver med program er grå. Klikk på en annen fane bytter program; den valgte fanen har ▾ og åpner bokstavlista, med «Ingen deloppgave» bare når programmet er det eneste (Q50). Ett program gir ingen velger, bare fanen (Q51). «Slett programmet» ligger nederst i ⋯-menyen, ikke i bokstavlista, og gir en melding med «Angre». Å lage a) i CAS flytter ikke Python-koden. Agentens forslag: ■ grå når ingenting kjører; Stopp får ingen snarvei (Esc er editorens); musepekerteksten «Kjør (⌘↩)»; hjelpeteksten i tomt resultatpanel blir «Trykk ▶ eller ⌘↩ for å kjøre programmet»; baren over begge panelene (Q52); eksportert fil får navn etter oppgaven (`oppgave1-d.py`); et program uten bokstav står under oppgaveoverskriften i besvarelsen (ikke sjekket at det gjør det i dag). | samtalen 2026-12-18; utkast docs/design/utkast/a8-python-deloppgaver.png, a8-python-slett.png | ERSTATTER D158 |
| D344 | 2026-12-18 | CAS-flaten og vektorverktøy. Brukerens valg: (K1) et uttrykk i én variabel som ikke er definert som funksjon (`(x+2)^2`, `2x+3`, `sin(x)`), får ikke funksjonsnavn eller graf; det er et uttrykk eleven regner med (Q53). (K2) Knappene «Neste steg» under en valgt CAS-rad (Løs, Faktoriser, Flere o.l.) fjernes helt, uten nye ikoner på radene. Radmenyen åpnes med høyreklikk og Shift+F10 og har bare «Definisjonsmengde …», «Gi nytt navn» og «Innstillinger». «Kopier som tekst» (Q59), «Dupliser» og «Skjæring med y-aksen» fjernes; verktøyet «Skjæring» skal gi skjæringen når eleven klikker på y-aksen og en funksjon, eller på skjæringspunktet. (K3) Hjelpeknappene over inntastingsfeltet (Løs, Faktoriser, Integral, Flere) blir som de er inntil videre. (K4) Eksakt, Numerisk og Behold står ikke i noen meny, fordi veksleknappen fra D337 dekker dem: de fjernes fra «Flere» og fra verktøygruppa Algebra. (Q57) Ny verktøygruppe «Vektor» etter Linje og før Figur: Vektor mellom to punkter (flyttes fra Linje), Enhetsvektor og Projeksjon (planet), Kryssprodukt (rommet) og Gjør om til punkt/vektor. Hvert verktøy brukes med klikk i grafikkfeltet. Vektorverktøy som ikke lager noe i grafikkfeltet, får ingen knapp: Lengde, Skalarprodukt og ErParallell/ErVinkelrett er bare kommandoer; vinkel mellom vektorer tas med «Vinkel» under Mål. Regelen gjelder bare vektorgruppa. (Verktøylinja, brukerens valg; erstatter Q66) Rekkefølgen er Flytt | Punkt, Linje, Vektor, Figur, Mål | Graf | Løs, Algebra, Kalkulus, så Alle verktøy, Regresjon og Vis grafikken (Q71). Graf har Nullpunkter, Ekstremalpunkt, Vendepunkt, Skjæring, Tangent og Verditabell. Vendepunkt fanger også terrassepunkter (motoren gjør det alt); `Terrassepunkt` blir bare en kommando. Tangent i Graf og Tangentlinje under Linje er samme verktøy med to navn, så elevene tenker ulikt om dem; fra Graf holder ett klikk på grafen (punktet lages der), og punkt pluss graf virker som før. Regresjon har fast plass ved Vis grafikken i alle bredder; Steg for steg flyttes til menyen «Visning» og finnes i «Alle verktøy» (Q69). Fra 1024 px: ikonet over navnet og ▾ ved navnet under ikonet (linja trenger 1023 px). Under 1024 px: Punkt, Linje, Vektor og Figur samles i «Konstruer» (Mål står for seg), ikon og navn står side om side med ▾ på egen linje under, og «Alle verktøy» vises bare som ikon (ca. 800 px). Linja brytes aldri over to linjer. Under ca. 800 px støttes ikke: iPad brukes i landskap, ikke på høykant (Q75). Agentens forslag: avhenger av at T35 er rettet for Tangent fra Graf. Utkast: docs/design/utkast/d344-verktoylinje-full.png, d344-verktoylinje-kompakt.png. (Q60) Valget mellom standardform og generell form for kjeglesnitt ligger i Innstillinger. Raden viser det eleven skrev og svaret på den valgte formen, slik koden gjør i dag (`conic_answer`). Svaret på standardform rettes i T36 (F3). Radmenyen (brukerens valg): langt trykk på raden åpner den på berøringsskjerm (F2); «Definisjonsmengde …» vises bare på funksjonsrader og «Innstillinger» bare når raden har et objekt (F3). Vektorverktøyene (brukerens valg, F1): Enhetsvektor klikk på én vektor, Projeksjon først vektoren som projiseres og så vektoren eller linjen den projiseres på, Kryssprodukt to vektorer, Gjør om til punkt/vektor klikk på objektet, i planet og i rommet; ikonene tegnes selv. (C2, brukerens valg 2026-12-18) «Flere» under inntastingen (K3) og radmenyen (K2) blir to menyer: «Flere» beholder Forenkle, Utvid, Deriver og Substituer (uten Eksakt, Numerisk og Behold, K4), radmenyen har bare de tre punktene i K2. I dag åpner begge den samme menyen (`moreItems`). Agentens forslag: K1 gjelder ikke punkter, linjer, figurer og glidere (D9), som beholder automatiske navn; «Vis standardform» får et annet navn, f.eks. «Vis med sentrum og radius», fordi kommandoen `Standardform` betyr tallets standardform. Navnet: brukeren har latt spørsmålet ligge, så agenten avgjorde 2026-12-18 at bryteren heter «Vis med sentrum og radius»; kan endres. Ikke sjekket: at «Skjæring» og «Vinkel» i dag tar y-aksen og to vektorer, og hvilke verktøygrupper rommet viser. | samtalen 2026-12-18 | Inngang B i D143 («Regresjon …» under en listerad) forsvinner med K2; «Regresjon» i verktøylinja blir. |
| D345 | 2026-12-18 | Definisjonsmengde og hull. Brukerens valg: (H1) en funksjonsdefinisjon vises slik den er skrevet, uten forkorting: `f(x) := (x+1)/(x^2-1)` svarer `f(x) = (x+1)/(x²−1)`, ikke `1/(x−1)`. Grafen tegner et hull (åpen sirkel i funksjonens farge) der uttrykket ikke er definert, men grensen finnes, her (−1, −½). Asymptoter tegnes ikke; eleven skal kjenne dem igjen på formen. Feilmeldingen ved en verdi utenfor definisjonsmengden blir «Ikke definert for x = −1», uten forklaring; uten variabel (`5/0`) bare «Ikke definert». (B1) Merknaden om krav som forsvant ved forenkling (`cas.domainLost`, «Svaret gjelder bare når …») fjernes helt; eleven skal selv forstå begrensningene, og appen sier fra når en ugyldig verdi regnes ut. (B2) Betingelser som er en del av svaret, som `Løs(a*x=b; x)` → `x = b/a når a ≠ 0`, blir. Konsekvens godtatt av brukeren: `g(x) := $2` der rad 2 er `Forenkle(f(x))` gir `g(−1) = −1/2` mens `f(−1)` ikke er definert; forkortingen fjerner hullet, og kravet følger ikke med henvisningen. (C3, brukerens valg 2026-12-18) «Slik den er skrevet» betyr uten forkorting; T38 (minustegnet foran brøken) gjelder også definisjoner, så `f(x) := (-3)/4·x` vises som −¾·x. Agentens forslag: et hull tegnes bare når grensen finnes og er endelig. | samtalen 2026-12-18; utkast docs/design/utkast/d345-hull.png (linja «x ≠ −1» og den gamle feilmeldingen i utkastet gjelder ikke) | ERSTATTER domainLost-merknaden |
| D346 | 2026-12-18 | Deloppgaver i Sannsynlighet og ny Hypotesetest. Brukerens valg: en bar over hele Sannsynlighet-flaten (Fordelinger og Hypotesetest) virker som i D343: «Gjør til deloppgave», så «Deloppgaver:» med én fane per deloppgave og «+»; den valgte fanen har ▾ og åpner bokstavlista, bokstaver i bruk er grå, «Ingen deloppgave» bare når fanen er den eneste. Hver deloppgave husker sin egen tilstand i begge fanene, og «Sett inn i besvarelsen» setter inn i den valgte deloppgaven; flere innsettinger per deloppgave er lov. «Slett deloppgaven» ligger nederst i bokstavlista (avvik fra D343, der den ligger i ⋯-menyen, fordi panelet ikke har en slik meny) og gir en melding med «Angre»; det som alt er satt inn i besvarelsen, blir stående. Hypotesetest: knappen «Utfør testen» fjernes, resultatet regnes mens eleven skriver; panelet får «Sett inn i besvarelsen»; grafikkfeltet viser fordelingen under H₀ med søylene som gir p-verdien farget og en klamme med sannsynligheten; boksen øverst til høyre viser H₀, H₁, α, p̂, p-verdien og konklusjonen; raden «I CAS:» viser kommandoen. Konfidensintervallet fjernes fra Hypotesetest og kommer tilbake bare hvis noen etterspør det (appens eksakte intervall avviker fra formelen eleven bruker). Agentens forslag: grafen for de andre testene (z, t, kjikvadrat) følger samme mønster med fordelingen under H₀ og p-verdiområdet farget (ikke mocket). | samtalen 2026-12-18; utkast docs/design/utkast/d346-sannsynlighet.html (.png) | UTVIDER D340; ERSTATTER D182 for hypotesetestene (posten blir et bilde av grafikkfeltet etter D341) |
| D347 | 2026-12-18 | Deloppgaver i CAS når eleven starter midt i oppgaven (f.eks. a–c på papir, d i CAS). Brukerens valg: knappen «Ny deloppgave a)» over CAS-feltet blir «Start deloppgave ▾» og åpner bokstavlista a–h, som i D343 og D346; bokstaver i bruk er grå. Bokstaven etter den høyeste som er i bruk (a når ingen er brukt) er markert, så Enter velger den. Alt+D åpner den samme lista. Valgt bokstav legges som merke nederst i loggen, som i dag; besvarelsen sorterer etter bokstav. Å skrive `d)` alene på en rad virker fortsatt, også for bokstaver etter h. Lista har ikke «Ingen deloppgave» eller «Slett»: rader uten merke står øverst uten bokstav, og et merke slettes som en vanlig rad. (Q83) Besvarelsen og PDF-en viser bare deloppgavene som har et merke; bokstaver som mangler, nevnes ikke (sjekket i webappen 2026-12-18). Teksten i tom besvarelse blir «Ingen deloppgaver ennå.». (C1, brukerens valg 2026-12-18) «I bruk» betyr brukt på denne flaten: i CAS 2D og 3D sammen, i Python et program, i Sannsynlighet en fane. Samme bokstav på flere flater er samme deloppgave, som D201 sier for 2D og 3D; det gjelder også bokstavlistene i D343 og D346. Agentens forslag: lista åpner oppover fordi knappen står nederst, og brukte bokstaver merkes «i bruk». | samtalen 2026-12-18; mocken i chatten lagres ikke som utkast (brukerens valg: den viser flater som andre utkast endrer) | ENDRER D191 (Alt+D) og D254 (U5) |
| D348 | 2026-12-19 | Regresjon skjer ikke lenger fra regnearket. Brukerens valg: statistikkdialogen i regnearket mister sin egen regresjon (modellvalg, spredningsplott, formel og «Til grafikken» for regresjonen); markerte data flyttes til den nye regresjonsflaten (D338) med «Regresjon …», som et øyeblikksbilde (D139). Koblingen fra regresjonen til cellene forsvinner, og det er godtatt. | samtalen 2026-12-19 (F7 i oppblåsthetssjekken) | ENDRER D139 (dialogens egen regresjon fjernes) |
| D330 | 2026-12-17 | M1: histogrammets y-akse heter «Frekvenstetthet»; for det relative kan det også stå «Rel. frekvenstetthet». | docs/besvarelse.md:292 | ERSTATTER «alltid Frekvenstetthet» (V20) |
| D130 | 2026-12-17 | T20: hele regresjonsvisningen trenger ny UI/UX (brukerens vurdering). | docs/gjenstar.md:48 | IKKE BYGGET |
| D131 | 2026-12-16 | B24/B25: diagramtypene er stolpe, gruppert stolpe, stablet stolpe, linje, sektor og histogram; sortering er utelatt. | docs/besvarelse.md:288-289 | Kodene B24/B25 her er ikke samme som B25 om akser over. |
| D132 | 2026-12-16 | V20/B30 Q46/Q47: tittel og aksenavn er valgfrie, og histogrammets y-akse heter alltid «Frekvenstetthet». | docs/besvarelse.md:291-292 | MOTSTRID: l.340 og l.350 sier at relativ frekvenstetthet også kan stå som y-aksenavn (agentens valg, Q49). |
| D133 | 2026-12-16 | V20/B30 Q46/Q47: eleven kan skrive enhet til hver akse, og aksenavn foreslås fra kolonneoverskriftene uten å overskrive elevens tekst. | docs/besvarelse.md:293-294 |  |
| D134 | 2026-12-16 | V20/B30 Q46/Q47: «Vis verdier» er av som standard; på viser tall på søyler, segmenter og punkter og prosent i sektor, og histogrammet velger frekvens eller frekvenstetthet. | docs/besvarelse.md:295-297 |  |
| D135 | 2026-12-16 | B30 Q49: histogram og linjediagram kan sendes til 2D-grafikken som objekter med ekte akser, og kortet sier om objektet er koblet eller en kopi. | docs/besvarelse.md:320-324 |  |
| D136 | 2026-12-14 | Besvarelsen er det eneste dokumentet; regnearket vises der både som eleven ser det og med alle formlene, uten eget vedlegg. | docs/besvarelse.md:263-264; docs/design/system/components/Levering/README.md:14 | Agentens forslag om diagram (`.d-chart`) i samme linje er ikke brukerens |
| D137 | 2026-12-14 | Deloppgaveskille i regnearket settes fra radmenyen, ligger mellom radene uten eget radnummer, og gjelder til neste skille. | docs/besvarelse.md:265-270 | Punkt (3) om skille som blir stående er sporet `stat`s forslag. |
| D138 | 2026-12-12 | Q14: logaritmisk tilpasning er standard; direkte minste kvadrater er et valg for potens og begge eksponentialformene, og metoden følger CAS-raden (`RegPot(data; "L2")`). | docs/regresjon.md:38 |  |
| D139 | 2026-12-12 | Q6/Q8: «Regresjon …» i statistikkdialogen kopierer tallpar til den felles tabellen; med minst to merkede punkter i grafikken kopierer «Regresjon» koordinatene; tabellen er et øyeblikksbilde. | docs/regresjon.md:59 | Q8 brukes også om innganger (linje 24). Dialogens egen regresjon er fjernet av D348; «Regresjon …» står. |
| D140 | 2026-12-10 | U1: regresjon er en egen visning i CAS-panelet (som Verditabell og Steg for steg); den tar plassen til loggen og grafikkfeltet blir stående. | docs/regresjon.md:16-17 |  |
| D141 | 2026-12-10 | Flyt (inngang A): «Regresjon» i CAS-hodet åpner tom x/y-tabell; første verdi lager `data := {(x, y)}`; punkter tegnes med en gang; modellen vises stiplet som forhåndsvisning; «Bruk modellen» skriver `g(x) := …` på `data`. | docs/regresjon.md:18-22 |  |
| D142 | 2026-12-10 | Q7: måledata er låst i grafikken og rettes i tabellen, ikke ved å dra punkter. | docs/regresjon.md:23 |  |
| D143 | 2026-12-10 | Q8: innganger til regresjon i første versjon er A (knapp i CAS-hodet) og B («Regresjon …» i «Neste steg» under en listerad). | docs/regresjon.md:24-25 | C lagt til 2026-12-12. Inngang B fjernet av D344. |
| D144 | 2026-12-10 | Q9: navn `data`, `data_2` …; modellen får neste ledige funksjonsnavn (`f`, `g`, `h`), og eleven kan gi nytt navn. | docs/regresjon.md:26-27 |  |
| D145 | 2026-12-10 | Q10/Q12: alle regresjonsmodellene i én versjon (proporsjonal, lineær, omvendt proporsjonal, polynom grad 2-7, potens, eksponentiell, logaritmisk, logistisk, harmonisk, egen modell). | docs/regresjon.md:28-31 | Bygd 2026-12-10 |
| D146 | 2026-12-10 | Q11: egen modell er bare lineær tilpasning inntil videre (konstanter løses direkte med minste kvadrater), uten glidere og iterativ tilpasning. | docs/regresjon.md:32-34 |  |
| D147 | 2026-12-10 | Q13: R² regnes likt og sentrert for alle modeller, kan bli lav eller negativ og vises som tall; modeller uten konstantledd merkes («gjennom origo»). | docs/regresjon.md:35-37 | Visningen er endret av D338: negativ eller udefinert R² vises som «–» (stedfortrederens valg R-R² 2026-12-18). |
| D148 | 2026-12-10 | Desimaltegn i regresjon (O2b): punktum som ellers i appen; `2,5` gir feilen «Bruk punktum som desimaltegn: 2.5»; innlimt komma-tall gjøres om til punktum med beskjed. | docs/regresjon.md:63-65; docs/design/system/components/Regresjonstabell/README.md:8 | Linje 63 nevner også 2026-12-03 |
| D149 | 2026-12-10 | Når motoren avviser punktene, står utkastet og feilen i tabellen; eleven kan rette eller velge «Forkast utkast», som viser siste godkjente punkter igjen. | docs/regresjon.md:83-85 |  |
| D150 | 2026-12-10 | Tall i regresjonstabellen skrives med punktum som desimaltegn (samme valg som over, gjentatt i komponentdok). | docs/design/system/components/Regresjonstabell/README.md:8 | Slått sammen med desimaltegn-raden for regresjon |
| D151 | 2026-12-08 | A35: regnearkets valgramme er `blekk`-kant på `matte-flate`; Statistikk med SVG-histogram og -boksplott. | docs/design/AVVIK.md:48 | Fra designet |
| D152 | 2026-12-08 | F5: regresjon for P-fag er viktig, men ikke nødvendigvis som lag over hele appen; formen må diskuteres. | docs/review/2026-12-08/laererinnspill-backlog.md:38 | Åpen (:45) |
| D153 | ? | Redigerbare Excel-diagrammer, med bilde som reserve for histogram med negative eller ikke-heltallige grenser. | docs/design/system/components/Deloppgavemerke/README.md:22 |  |

### Sannsynlighet

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D331 | 2026-12-17 | M2: Sannsynlighet og Regneark viser tre desimaler som standard, som resten av appen. | docs/design/AVVIK.md:103; docs/design/system/matematikk.md:14 | ERSTATTER A30 (5 siffer / 2 desimaler). Koden er ikke sjekket, se T32 i `gjenstar.md` |
| D154 | 2026-12-14 | B20 Q3/O3: «Sett inn i besvarelsen» lagrer utregningen som egen post under aktiv deloppgave, flere poster per oppgave, uten graf. | docs/besvarelse.md:450,452-453 |  |
| D155 | 2026-12-08 | A31: Kumulativ/Normaltilnærming er veksleknapper (aria-pressed) i stedet for avkrysning; fordelingsfanene er segment. | docs/design/AVVIK.md:44 | Fra designet |
| D156 | 2026-12-08 | A30: Sannsynlighet viser 5 gjeldende siffer; Regneark 2 desimaler som standard; begge kan settes i Innstillinger. | docs/design/AVVIK.md:43,103 | Mulig MOTSTRID: matematikk.md:14 (tre desimaler standard 2026-12-15) og beta/runde3/funn.md:94 (ti sifre i sannsynlighetsposten) |

### Python

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D332 | 2026-12-17 | M3: Lettlest-figurer i Python har bare forklaringsboksen, ingen navn ved enden av kurvene. | docs/design/system/grafikk.md:44; docs/design/AVVIK.md:132 | Koden er ikke sjekket, se T32 i `gjenstar.md` |
| D336 | 2026-12-18 | A7c (O2): webappen laster ned Pyodide og pakkene i bakgrunnen når den er åpnet, ikke først når eleven bruker Python. Filene lagres i ett år i nettleseren (A7d), så nedlastingen skjer én gang per Pyodide-versjon. Agentens forslag: bare filene hentes (Python startes ikke), med en kort forsinkelse etter oppstart; skrivebordsappen har filene innebygd og endres ikke. | samtalen 2026-12-18 | Bygger på D157 |
| D157 | 2026-12-17 | T27: Python-bibliotek kan ikke lastes først når eleven trykker «Kjør», unntatt SciPy; hvordan de lastes skal diskuteres før bygging. | docs/gjenstar.md:55 | IKKE BYGGET (åpen) |
| D158 | 2026-12-17 | T28: kode skrevet uten deloppgave flyttes til deloppgaven eleven velger, med advarsel først hvis eleven alt har Python-innhold i deloppgaver. | docs/gjenstar.md:56 | ERSTATTET av D343. |
| D159 | 2026-12-15 | B22 A5: Python kan være en deloppgave; hver deloppgave lagrer egen kode og utskrift fra siste kjøring. | docs/besvarelse.md:393,396 |  |
| D160 | 2026-12-15 | B22 A5: en kjøring som feiler viser feilmeldingen som utskrift. | docs/besvarelse.md:397 |  |
| D161 | 2026-12-15 | B22 A5: kode og utskrift kommer med i besvarelsen og PDF-en; over 20 linjer vises 5 første, «⋮ (N linjer utelatt)» og 5 siste, men den lagrede utskriften er hel. | docs/besvarelse.md:398-399 |  |
| D162 | 2026-12-15 | B26/Q18: figurer (matplotlib m.fl.) og turtle-tegninger kommer med i besvarelsen og PDF-en, samme deloppgave og kjøring som koden. | docs/besvarelse.md:421-423 |  |
| D163 | 2026-12-08 | A26: ikonknapp «Valg for Python» med bare Python-spesifikke valg; resten i toppfeltets Visning; Kopier som bilde og Slett fil i ⋯-menyen. | docs/design/AVVIK.md:39,93 |  |
| D164 | 2026-12-08 | A28: Python-skriftstørrelsen følger global tekststørrelse og Storskjerm. | docs/design/AVVIK.md:41,93 |  |
| D165 | 2026-12-08 | A25: 50/50 er ok som standard for Python-delelinjen. | docs/design/AVVIK.md:38,93; docs/design/system/arbeidsomrader.md:70 |  |
| D166 | 2026-12-08 | A27/A52: Lettlest bytter aldri figurtype, beholder matplotlibs visning og tilpasser bare for universell utforming. | docs/design/AVVIK.md:124 |  |
| D167 | 2026-12-08 | L4/L5: matplotlibs log-akse beholdes (10ⁿ-merker); punktsett med samme merker og tynn hvit kant. | docs/design/AVVIK.md:128 |  |
| D168 | 2026-12-08 | L3: figurer med to y-akser i Lettlest får bare forklaringsboksen inne i plottet, ingen navn ved enden av linjene. | docs/design/AVVIK.md:131 |  |
| D169 | 2026-12-08 | Q11: Lettlest-linjefigurer får heller ikke navn ved enden; bare forklaringsboksen, og bare når Python har `legend()`. | docs/design/AVVIK.md:132 | MOTSTRID: docs/design/system/grafikk.md:44 sier navn ved enden av hver kurve i tillegg til forklaringsboksen |
| D170 | 2026-12-08 | A10–A13: syntaksfarger følger palett P1 (teal, rav, blått for tall; nøkkelord fete; kursive kommentarer; feil med bølget understrek). | docs/design/AVVIK.md:106,123 |  |
| D171 | 2026-12-08 | A36: innstilling for innrykk i Python, 4 som standard. | docs/design/AVVIK.md:104 | AVVIK:49 sier ikke vist, finnes ikke i kontrakten |
| D172 | 2026-12-07 | Funn fra review av Python-delapp-grenen (nettsperre, lagring, polylinjer) rettes ikke nå; brukeren avgjorde etter runde 2. | docs/review/2026-12-07/skolepy-delapp-graf-eksport.md:4 |  |
| D173 | 2026-12-07 | Kommaform for Integral/Grense/Sum gir klare meldinger med riktig semikolonform (V18). | docs/review/2026-12-13/beta/runde1/L2-claude.md:245 |  |
| D174 | ? | Python-delappen heter `python` (SubApp::Python, app-id python); delappen er SkolePy flyttet inn i Setika. | docs/python.md:7-9 | Bestemt i oppdraget til integreringen (2026-12-07), ikke datert i linja |
| D175 | ? | Python-programmer lagres i .setika-dokumentet (ett program per oppgave, python/<n>/main.py). | docs/python.md:7-9, docs/python.md:91-95 | Bare «lagring i .setika» er oppgitt som brukerens valg; sti og format 3.0 er ikke merket |
| D176 | ? | «Send til grafikk» sender seriene som punktliste og Polylinje. | docs/python.md:7-9 | Detaljene (navn, tak, utsnitt) er agentens forslag |
| D177 | ? | «Send til grafikk» er en ny Rust-kommando med typet DTO (python_to_graphics, PythonSeries/PythonSent). | docs/python.md:7-9, docs/python.md:112 |  |

### Besvarelse og PDF

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D178 | 2026-12-17 | T18: «Besvarelse» og «Forhåndsvis PDF» blir én redigerbar visning som heter «Besvarelse». | docs/gjenstar.md:46 | IKKE BYGGET. ERSTATTER delvis K10 (to visninger). |
| D179 | 2026-12-16 | E80 (Q50 O1): visningsvalg for figurer (aksenavn, målestokk, akser, rutenett, bakgrunn, 3D-aksenavn) hører til oppgaven, ikke dokumentet (filformat 3.11). | docs/ARCHITECTURE.md:258; docs/besvarelse.md:326-328 |  |
| D180 | 2026-12-14 | Deloppgavene ordnes alfabetisk i besvarelsen, uansett om de kommer fra CAS, regneark eller begge. | docs/besvarelse.md:271-272; docs/design/system/components/Besvarelse/README.md:8 |  |
| D181 | 2026-12-14 | Deloppgaver kan få nytt navn («Endre navn»), som endrer merker i CAS og regneark og flytter svar og utsnitt i ett angresteg (agentens forslag, godtatt). | docs/besvarelse.md:273-277 |  |
| D182 | 2026-12-14 | Q3/O3: svar fra sannsynlighetspanelet kommer med i besvarelsen og PDF som post i deloppgaven (filformat 3.5); grafen og hypotesetestene er ikke med. | docs/review/2026-12-13/beta/README.md:105,109; docs/review/2026-12-13/beta/runde3/funn.md:91 | Flettet |
| D183 | 2026-12-10 | B9: figuren i besvarelsen følger inkluderte 3D-rader per deloppgave og oppgavens kamera. | docs/ARCHITECTURE.md:303; docs/besvarelse.md:249,251-252 | Overskriften sier brukerens valg; uklart om hver linje er valgt, se Grensetilfeller. |
| D184 | 2026-12-10 | Q1/O1: hver oppgave er en fane med eget innhold (2D, 3D, CAS-logg, objekter), og navn er egne per oppgave. | docs/besvarelse.md:16 |  |
| D185 | 2026-12-10 | Q2: regneark og Python hører til hver oppgave. | docs/besvarelse.md:18 |  |
| D186 | 2026-12-10 | Q3: PDF først som leveringsformat, docx kan komme senere. | docs/besvarelse.md:19 |  |
| D187 | 2026-12-10 | Deloppgaver markeres i CAS-loggen (a, b, c), og besvarelsen lages av seg selv; eleven skriver tekstsvar under hver deloppgave, uten dra og slipp. | docs/besvarelse.md:20-22 |  |
| D188 | 2026-12-10 | Q6: figuren tilpasses objektene i deloppgaven. | docs/besvarelse.md:23 |  |
| D189 | 2026-12-10 | Q7: ingen ferdig svarsetning foreslås, svarfeltet er tomt til eleven skriver. | docs/besvarelse.md:24 |  |
| D190 | 2026-12-10 | Q8: CAS-loggen som vedlegg i PDF-en er et valg. | docs/besvarelse.md:25 |  |
| D191 | 2026-12-10 | K2/K13: `b)` alene på en rad starter deloppgave b, og Alt+D setter inn neste merke. | docs/besvarelse.md:29-30 |  |
| D192 | 2026-12-10 | Figuren viser objektene radene i deloppgaven lager, og det de bygger på fra radene over. | docs/besvarelse.md:31 |  |
| D193 | 2026-12-10 | K8: ●/○ per rad tar raden inn i eller ut av besvarelsen; rader med feil er ute fra start. | docs/besvarelse.md:32 |  |
| D194 | 2026-12-10 | K9: «Mangler svar» viser deloppgaver uten tekstsvar, fanen får en prikk, og PDF-en viser «(ikke besvart)». | docs/besvarelse.md:33-34 | Bryteren `unanswered_hidden` er implementererens forslag, se Grensetilfeller. |
| D195 | 2026-12-10 | K10: to visninger, «Arbeid» (CAS og besvarelse side om side) og «Forhåndsvis PDF». | docs/besvarelse.md:35 | Delvis i endring, se T18 (2026-12-17). |
| D196 | 2026-12-10 | K11: kandidatnummer, fag og dato som topptekst på hver side. | docs/besvarelse.md:37; docs/review/2026-12-13/beta/runde1/L1-claude.md:69 | Beta-README:105 (Q3) legger til sannsynlighetssvar i besvarelsen |
| D197 | 2026-12-10 | K12: rader fra 3D står under samme deloppgave, merket «3D». | docs/besvarelse.md:38 |  |
| D198 | 2026-12-10 | A3: eleven justerer, automatikken foreslår (valg av rader, figurutsnitt og om CAS-logg er vedlegg). | docs/besvarelse.md:39-41 |  |
| D199 | 2026-12-10 | Python-fanene fjernes; hver oppgave har én Python-fil, og import av `.py` erstatter innholdet (brukerens idé, godtatt). | docs/besvarelse.md:64-67 |  |
| D200 | 2026-12-10 | P1: én `Session` per oppgave. | docs/besvarelse.md:68 |  |
| D201 | 2026-12-10 | P3: merket er en rad med bare `b)`, lagres som vanlig inndata; samme bokstav i 2D og 3D er samme deloppgave. | docs/besvarelse.md:62-63,78 | Godtatt etter skissen p3-merker.html. |
| D202 | 2026-12-10 | P4: svarteksten hører til bokstaven, slettes aldri av seg selv, og vises som «Svar uten deloppgave» hvis merket forsvinner. | docs/besvarelse.md:83-87 |  |
| D203 | 2026-12-10 | Fase 0: PDF lages med webviewens egen utskrift uten dialog (macOS og Windows), fordi matten er MathML satt av webviewen. | docs/besvarelse.md:231-236 |  |
| D204 | 2026-12-10 | B9: eleven kan krysse av for hele regnearket og Python-koden hver for seg per oppgave, lagret i dokumentet. | docs/besvarelse.md:253-254 |  |

### Fil og lagring

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D205 | 2026-12-16 | Q43 O1: en fil åpnet utenfra (andre start) erstatter dokumentet med spørsmål om ulagret arbeid, ikke ny fane eller flere dokumenter. | docs/ARCHITECTURE.md:962-963 |  |
| D206 | 2026-12-15 | Q22: lagring skriver over uten å sjekke om fila er endret utenfra, i skrivebordsappen og webappen. | docs/ARCHITECTURE.md:945-946; docs/webapp.md:85-86, docs/windows-test.md:37 |  |
| D207 | 2026-12-12 | E19: ingen eldre dokumenter finnes; rekkefølgen fra Q10 R-b beholdes. | docs/review/2026-12-09/en-flate-backlog.md:20 |  |
| D208 | 2026-12-10 | P2: filformat 3.0 med topptekst og liste av oppgaver; ingen migrering, eldre 2.x-filer avvises. | docs/besvarelse.md:74-77 |  |
| D209 | 2026-12-10 | Begge flatene lagres i samme dokumentfil; filformatet kan endres uten hensyn til eldre filer. | docs/to-flater.md:17-18 |  |
| D210 | 2026-12-09 | Ingen gamle filer finnes: `graf` og `geometri` fjernes fra `SubApp`, standarddelapp og reserve blir `cas`. | docs/en-flate.md:19-20 |  |
| D211 | 2026-12-08 | A6: gamle filer er ikke relevante; feltene `graphics2`/`perspective`/`panels` kan fjernes. | docs/design/AVVIK.md:92 |  |
| D212 | 2026-12-08 | F3: det viktige er at inntastet tekst lagres som tilstand i appen, så den står der etter vindusbytte (alt-tab). | docs/review/2026-12-08/laererinnspill-backlog.md:18 | WebKitGTK gjenstår |
| D213 | ? | Remote er det offentlige repoet; NDLA-oppgavetekster og tall fra NDLA-oppgaver skrives aldri inn, bare antall og kommandonavn, og ingen hemmeligheter. | CLAUDE.md:12 |  |

### Webapp og utrulling

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D214 | 2026-12-17 | Push av `main` til `origin` er tillatt uten å spørre når G3 består, og pushen ruller ut webappen (build:web, smoke:web, publish-setika.sh). | CLAUDE.md:13,23; docs/beslutninger.md:7-8 |  |
| D215 | 2026-12-16 | Hostinger for webappen; webappen ligger på cas.lektorseland.no (app på /app/, landingsside på /). | docs/beslutninger.md:9; CLAUDE.md:23 |  |
| D216 | 2026-12-16 | S19: webappens nylige filer og sikkerhetskopi på disk (tidligere V23) bygges etter betaen; lagring per fane er bygget. | docs/gjenstar.md:93; docs/beslutninger.md:9 | IKKE BYGGET (sikkerhetskopi og nylige filer) |
| D217 | 2026-12-16 | Q54: «Eksporter PDF …» i webappen under Safe Exam Browser lager PDF-en selv (sidebilder) og laster den ned, uten window.print(). | docs/webapp.md:301-302 | Mekanismen (modern-screenshot, oppløsning, grenser) er implementererens forslag |
| D218 | 2026-12-15 | E39/W23: Åpne i webappen skal virke også med ulagrede endringer (brukerens ønske); selve løsningen (velger først, så spørsmål) er orkestratorens forslag. | docs/webapp.md:89-97 | Bare ønsket er brukerens; mekanismen er forslag, se Grensetilfeller |
| D219 | 2026-12-15 | Q41: Krasjkopier i webappen slettes når de er 1 dag gamle («en kræsj følges gjerne opp raskt i etterkant»). | docs/webapp.md:150-152, docs/webapp.md:236-238 |  |
| D220 | 2026-12-14 | B19: Lagre og Åpne i Chromium bruker File System Access (nettleserens lagringsdialog, senere Ctrl+S skriver til samme fil); andre nettlesere bruker nedlasting og filfelt. | docs/webapp.md:71; docs/review/2026-12-13/beta/README.md:105,110 | Bygget (B19 flettet) |
| D221 | 2026-12-14 | Q1: sikkerhetskopi i webappen (V1) tas når hosting bestemmes. | docs/review/2026-12-13/beta/README.md:105 | IKKE BYGGET |
| D222 | 2026-12-13 | Det skal komme en webapp for å gjøre testingen enklere; W1 (WebAssembly i nettleseren) er godkjent. | docs/review/2026-12-13/beta/README.md:8,64,76 |  |
| D223 | ? | `git push --no-verify`, landingssiden (steg 3) og utrulling utenom en push krever brukerens ja. | CLAUDE.md:13,23 |  |
| D224 | ? | Q21/E36 (1): Webappen husker arbeidet per nettleserfane mens fanen lever; to faner deler ikke tilstand og er hver sin versjon av appen, også med samme fil åpnet. | docs/webapp.md:147-149 | Datoen står ikke ved valget |
| D225 | ? | Q21/E36 (5): Lukkes fanen med bekreftelse, slettes dataene fra økten, med advarsel og tilbud om å laste ned dokumentet. | docs/webapp.md:147-149 |  |
| D226 | ? | Q21/E36/E39: Krasjer nettleseren, blir dataene liggende og tilbys gjenopprettet ved neste oppstart, rett i en dialog. | docs/webapp.md:149-150 |  |

### Plattform og bygg

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D227 | 2026-12-16 | E38 (4): Windows-installasjonen er NSIS per bruker (ingen MSI), installasjonsprogrammet er på norsk bokmål uten språkvalg. | docs/windows-test.md:169-171 |  |
| D228 | 2026-12-15 | Q22: bare én kjørende kopi av appen; ny start gir argumentene til den som kjører. | docs/ARCHITECTURE.md:954-961; docs/windows-test.md:188-192 |  |
| D229 | 2026-12-14 | Ingen bakoverkompatibilitet før brukeren ber om det, heller ikke for egne testfiler; spor av gammelt format fjernes. Ukjente felt fra nyere filer bevares. | CLAUDE.md:10; docs/beslutninger.md:12; docs/inntasting.md:20; docs/review/2026-12-06/gap-giac.md:220 | Står under «Prinsipper (bruker)» |
| D230 | 2026-12-14 | Q4: flere Setika-vinduer kan kjøre samtidig på Windows (single-instance fjernes). | docs/review/2026-12-13/beta/README.md:105,107; docs/review/2026-12-13/beta/runde3/funn.md:80 | ERSTATTET av Q22 (én kjørende kopi, 2026-12-15; docs/windows-test.md:189) – ERSTATTET tidligere antakelse om én instans (README:103); flettet |
| D231 | 2026-12-13 | Mål for beta: kvalitet (UI/UX, matematiske algoritmer, kanttilfeller); signering, oppdatering og kanal for tilbakemeldinger er ikke med. | docs/review/2026-12-13/beta/README.md:7; docs/review/2026-12-13/beta/runde3/T1-claude.md:100 |  |
| D232 | 2026-12-13 | Målgruppe for betaen er lærere; Windows først, Mac også. | docs/review/2026-12-13/beta/README.md:8 |  |
| D233 | 2026-12-11 | K1 (objects og casRows som endringer i ui_snapshot) og K2 (merke på subtasks) bygges; K3 (stilene som tabell i draw_list) er ikke bygget. | docs/ytelse.md:634-636 | K3: IKKE BYGGET |
| D234 | 2026-12-11 | Hele stacken oppdateres til siste versjoner, Solid 2 inkludert, og deretter jobbes det med ytelse. | docs/review/2026-12-11/solid2-grunnlag/README.md:3 |  |
| D235 | 2026-12-10 | Q8: Windows-appen bygges i GitHub Actions og testes i Windows 11-VM-en på hermes (ui/e2e-app). | docs/TESTING.md:36, docs/TESTING.md:273 | Besvart 2026-12-10 |
| D236 | 2026-12-08 | S1: prøv lineær matematikk og «Kopier som tekst» med fysisk leselist før lansering. | docs/gjenstar.md:88; docs/review/2026-12-08/laererinnspill-backlog.md:59 | IKKE BYGGET (senere) |
| D237 | 2026-12-08 | S2: macOS App Store (sandkasse, sertifikater) som senere release. | docs/gjenstar.md:89; docs/review/2026-12-08/laererinnspill-backlog.md:60 | IKKE BYGGET (senere) |
| D238 | 2026-12-08 | A9: designkildene pushes til det offentlige repoet. | docs/design/AVVIK.md:90 |  |
| D239 | ? | Safe Exam Browser startes aldri på macen (kiosk-modus tar over maskinen). | CLAUDE.md:14 |  |
| D240 | ? | Endres CSP-en i `tauri.conf.json`, må Caddyfile i Math-RAG endres og rulles ut først. | CLAUDE.md:29 |  |
| D241 | ? | Q7: Appen skal støtte Windows og macOS ved lansering. | docs/TESTING.md:34 |  |

### Design og UI

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D334 | 2026-12-17 | M5: dialoger som kan lukkes uten følger (Innstillinger, Eksporter), har lukkekryss; dialoger som krever et svar («Ble filen lagret?», «Dokumentet er ikke lagret»), har ikke, og Esc oppfører seg likt. | docs/design/system/arbeidsomrader.md:101; docs/design/AVVIK.md:50 | Koden er ikke sjekket, se T32 i `gjenstar.md` |
| D333 | 2026-12-17 | M4: forklaringstekstene under CAS-svaret fjernes. | docs/design/AVVIK.md:125,127 | ERSTATTER «behold forklaringer under raden» (2026-12-12). Påvirker T4 og T6 i `gjenstar.md` |
| D242 | 2026-12-17 | T1: mørkt tema bruker paletten «Varm kull» (O3) i stedet for den forrige. | docs/gjenstar.md:29 | Kurvefargene 3 til 6 dempet er agentens valg. Venter på brukerens dom i bruk. |
| D243 | 2026-12-17 | T13: «Behold» flyttes fra Algebra-menyen til eksakt/numerisk-knappen i CAS-raden som tredje valg med «✓». | docs/gjenstar.md:41 | IKKE BYGGET |
| D244 | 2026-12-17 | T14: verktøylinja får «Algebra», «Løs» og «Kalkulus» (Grense, Derivert, Integral), og kategorien «Analyse» i Algebra-menyen forsvinner. | docs/gjenstar.md:42 | IKKE BYGGET |
| D245 | 2026-12-17 | T22: alle verktøylinjens nedtrekksknapper blir delte knapper (verktøy + pil), unntatt «Løs»; nytt valgt verktøy vises som aktivt. | docs/gjenstar.md:50 | IKKE BYGGET |
| D246 | 2026-12-16 | Løs er en direkte knapp uten meny i alle bredder, og velger alltid `cas:solve`. | docs/design/system/components/Verktoykolonne/README.md:10 | Fjerning av nSolve/NLøs-knappen er ikke brukerens |
| D247 | 2026-12-14 | `Field::Algebra` er borte; kommandohjelpen har feltene CAS, Kalkulator og Regneark. | docs/ARCHITECTURE.md:471 |  |
| D248 | 2026-12-14 | Sammenhengende arbeidsflate med petrolfarget toppfelt, ikoner i fire verktøyfamilier, valgfri matematikkskrift og 3D-visning S2. | docs/design/system/README.md:7 | Fargeverdier, mål og plassering er Codex' implementasjonsvalg, ikke brukerens |
| D249 | 2026-12-13 | O3: én verktøylinje for både CAS og grafikk, ingen egne verktøylinjer for CAS og grafikk. | docs/design/system/components/Verktoykolonne/README.md:5 |  |
| D250 | 2026-12-12 | S4: flytting og lukking av paneler (dokking) er forkastet. | docs/gap-analyse.md:52,163; docs/gap-analyse.md:3; docs/review/2026-12-08/laererinnspill-backlog.md:52 |  |
| D251 | 2026-12-12 | Behold forklaringer under raden, feil ved ukjent Q, formel i Egenskaper, rullemerke og fokusramme; merknaden om CAS-definisjoner utgår. | docs/review/2026-12-09/en-flate-backlog.md:25 | MOTSTRID: AVVIK.md:127 (2026-12-08) sier tekstlinjene fjernes |
| D252 | 2026-12-11 | De tegnede flatene fra Claude Design fjernes fra repoet (ligger i git-historien); designsystemet skal gjenspeile appen og være operasjonelt. | docs/design/system/README.md:3,119 | :119 er agentens forslag til vedlikehold, brukerens ønske er selve målet |
| D253 | 2026-12-11 | En beskjed med knapp («Angre») står til den lukkes, avløses eller trekkes tilbake. | docs/design/system/components/Varsel/README.md:11 |  |
| D254 | 2026-12-10 | U1 til U6: oppgavefaner i egen rad, «Besvarelse» som høyre panel, «Arbeid/Forhåndsvis PDF» og «Eksporter PDF» på faneraden, topptekst i forhåndsvisning, «Ny deloppgave» over CAS-feltet, «Juster» på figur. | docs/besvarelse.md:95-103 | Hurtigtasten Alt+Shift+piler (l.98) er agentens valg. |
| D255 | 2026-12-10 | Begge flatene starter med grafikkvinduet synlig og en dragbar skillelinje mellom CAS og grafikk. | docs/to-flater.md:16 |  |
| D256 | 2026-12-10 | 3D-fanen vises for alle, ikke bare som innstilling for R2. | docs/to-flater.md:20 |  |
| D257 | 2026-12-10 | O1: radene i CAS har fortsatt radnummer. | docs/review/2026-12-10/to-flater-backlog.md:4 |  |
| D258 | 2026-12-09 | Én flate: CAS-loggen eier objektene, og Utforsk, Graf og Geometri finnes ikke. | docs/ARCHITECTURE.md:534; docs/en-flate.md:3-5; docs/design/system/README.md:103; docs/ARCHITECTURE.md:455 |  |
| D259 | 2026-12-09 | Glider-raden får være høyere enn 75 px (106 px), så glideren kan dras presist. | docs/en-flate.md:69 |  |
| D260 | 2026-12-08 | A4: Visning har «Som systemet / Lyst / Mørkt»; THEMES beholdes uendret. | docs/design/AVVIK.md:21 | Fra designet |
| D261 | 2026-12-08 | A7: vist matte settes som MathML (KaTeX output mathml) i STIX Two Math som standard og uten innstilling; KaTeX-CSS og -skrifter fjernes. | docs/design/AVVIK.md:24,134 | ERSTATTET av Lete Sans Math som standard og STIX Two Math som alternativ (docs/design/system/matematikk.md:3) |
| D262 | 2026-12-08 | A14: alle brøker skrives med vannrett brøkstrek, aldri skrå kompakt visning. | docs/design/AVVIK.md:31,95; docs/design/system/matematikk.md:19-21 |  |
| D263 | 2026-12-08 | A37: små dialoger har ingen lukkekryss; «Lagre …» bare for dokument som aldri er lagret. | docs/design/AVVIK.md:50 | MOTSTRID: docs/design/system/arbeidsomrader.md:101 sier tittel med lukkeknapp til høyre for modale dialoger |
| D264 | 2026-12-08 | A39: matematisk tastatur ligger over grafikken (fra x = 464, 324 høyt); i Kalkulator dokket i panelet. | docs/design/AVVIK.md:52 | Fra designet; arbeidsomrader.md:48 sier «aldri over panelet» |
| D265 | 2026-12-08 | A22 (rettet): dragbar delelinje mellom første panel og grafikken (mus, finger, piltaster; dobbeltklikk/Enter gir standard); bredden lagres per panel; de faste verdiene er standard. | docs/design/AVVIK.md:35,111 |  |
| D266 | 2026-12-08 | A44: «Lag nytt verktøy» og «Administrer verktøy» brukes lite og kobles ut (`CUSTOM_TOOLS_ENABLED = false`); koden blir liggende død som eksamensmodus. | docs/design/AVVIK.md:57,114; docs/review/2026-12-08/tester/B-geometri.md:36; docs/design/system/arbeidsomrader.md:22 |  |
| D267 | 2026-12-08 | A48: ≈ på en CAS-rad legger desimalformen i en ny rad i stedet for å regne raden om; en handling, ikke bryter. | docs/design/AVVIK.md:61,93 |  |
| D268 | 2026-12-08 | A51: neste kurve får første ledige par av farge og strek; redefineres et objekt til ulikhet, settes streken til automatisk. | docs/design/AVVIK.md:64,93 |  |
| D269 | 2026-12-08 | A17: skjuler eleven alle arbeidsområder, vises CAS igjen (minst ett må synes). | docs/design/AVVIK.md:33,93 |  |
| D270 | 2026-12-08 | A53: Slett er synlig på alle lagrede CAS-rader (i tillegg til under Flere), som lærerne fikk svar om. | docs/design/AVVIK.md:66,93,118 |  |
| D271 | 2026-12-08 | A43: avkorting av definisjoner med matte i Steg for steg ved 640 px gir mening. | docs/design/AVVIK.md:56,93 |  |
| D272 | 2026-12-08 | A2/A3: Setika-tokenene er eneste kilde, forhåndsvisningsregler tas ikke med; designsystemet kan endres under iterasjon. | docs/design/AVVIK.md:19,20,94 |  |
| D273 | 2026-12-08 | A33: Verditabell er et pedagogisk verktøy for alternativ representasjon av en funksjon; god nok som den er, designets ekstra valg bygges ikke nå. | docs/design/AVVIK.md:46,96,120 | IKKE BYGGET (ekstra valg) |
| D274 | 2026-12-08 | A24: Nylige filer kan høre hjemme på en startskjerm; startvalg S1 foretrekkes (modal ved oppstart, lukkes den havner eleven i CAS), og S2 (nylige filer i tomt panel) foretrekkes også. | docs/design/AVVIK.md:37,101,126,129 | Modal-form «diskuteres»; arbeidsomrader.md:18 har Nylige filer i Arkiv-menyen |
| D275 | 2026-12-08 | A24: menyknapp (☰) helt til høyre i toppfeltet som åpner samme meny som filnavnet. | docs/design/AVVIK.md:130; docs/design/system/arbeidsomrader.md:13 | Bygget |
| D276 | 2026-12-08 | A16: Regneark som eget arbeidsområde (lagret som «regneark») er riktig. | docs/design/AVVIK.md:110 |  |
| D277 | 2026-12-08 | A41: hjelpepillen sier hva som er valgt og neste steg («A er valgt. Velg ett punkt til.»). | docs/design/AVVIK.md:54,112 |  |
| D278 | 2026-12-08 | A49: Analyser-menyen står som nå (Verditabell alltid tilgjengelig); tas i større diskusjon om siste UI/UX. | docs/design/AVVIK.md:62,116 |  |
| D279 | 2026-12-08 | F1: merkelapp (O1) høyrestilt i CAS-raden; de forklarende tekstlinjene under svaret fjernes; byttet def/likning ligger i lappen. | docs/design/AVVIK.md:125,127 | MOTSTRID/ERSTATTET: docs/review/2026-12-09/en-flate-backlog.md:25 (2026-12-12) sier behold forklaringer under raden |
| D280 | 2026-12-08 | F7: avklares på overordnet nivå om CAS, Utforsk og geometri skal være separate faner. | docs/review/2026-12-08/laererinnspill-backlog.md:36,43 | ERSTATTET: besvart ved at én flate ble valgt (:43) |
| D281 | 2026-12-08 | Filmenyen har to knapper (filknapp med status og åpning), brukerens oppsett. | docs/review/2026-12-13/beta/runde1/kryss-claude-om-gpt.md:59 | Uklar ordlyd, se grensetilfeller |
| D282 | ? | Lete Sans Math er standard matematikkskrift og STIX Two Math alternativ; valget i Innstillinger → Lesing og syn følger appen på tvers av dokumenter. | docs/design/system/matematikk.md:3; docs/design/system/components/CASrad/README.md:7; docs/design/system/matematikk.md:3; docs/design/system/README.md:7 | Dato ukjent (arbeidsflate fra 14. desember) |
| D283 | ? | Ikonfarger per verktøyfamilie: petrol for Flytt, blått for Algebra/Løs/Analyse, lilla for Graf, brent oransje for geometri. | docs/design/system/components/Verktoykolonne/README.md:20 |  |

### Universell utforming

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D284 | 2026-12-15 | S17/Q39: innstilling for å feste CAS-feltet til venstre eller høyre side noteres, men bygges ikke nå. | docs/gjenstar.md:91 | IKKE BYGGET |
| D285 | 2026-12-08 | A7: rund på mattefont og inndatafont med tanke på universell utforming. | docs/design/AVVIK.md:99 |  |
| D286 | 2026-12-08 | A50: Pythons ekstra kodestørrelse under Storskjerm fjernes, og toppfeltet holdes på én linje. | docs/design/AVVIK.md:63,117 | A50 sier «ikke verifisert i Tauri-appen» |
| D287 | 2026-12-08 | A23: filknappen har tilgjengelig navn «Arkiv: navn status» bygget av synlig tekst. | docs/design/AVVIK.md:36,93 |  |
| D288 | 2026-12-08 | A20: tekststørrelsen skal kunne stilles inn, finere: standardtrinn (14/18/22 px) som kan overstyres. | docs/design/AVVIK.md:34,100,119 |  |
| D289 | 2026-12-08 | F20b: egen konvertering til matematikk-punktskrift bygges ikke; leselist-programvaren konverterer, appen leverer lineær tekst. | docs/review/2026-12-08/laererinnspill-backlog.md:66 |  |

### Navn og lisens

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D290 | 2026-12-16 | Identifikatoren `no.setika.*` er godkjent. | docs/beslutninger.md:9; docs/gjenstar.md:64 |  |
| D291 | 2026-12-16 | B31: etter omdøpingen til Setika leser brukeren navnebyttet i `TRADEMARK.md` og `NOTICE` før notarisering; det gamle navnet i `maskin` og `claude-code-harness` tas senere; hook-stiene til `~/ATSeland/SkoleCAS` beholdes (Q52). | docs/gjenstar.md:64 | Delvis IKKE BYGGET ((1) og (4) senere). |
| D292 | ? | Clean room: ingen kode, tekst, ikoner eller ressurser kopieres fra GeoGebra. | CLAUDE.md:8; docs/ARCHITECTURE.md:14 |  |

### Tester og kvalitet

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D293 | 2026-12-17 | Fasen er testing og bruk; brukeren melder feil i chatten og flyten «Feil brukeren melder» gjelder (gjenskap, test på laveste lag, sjekk i ekte app, kort svar). | docs/beslutninger.md:8; CLAUDE.md:5,16-20 |  |
| D294 | 2026-12-16 | Mandat: alle kjente feil (E) rettes, S11, B33 og B5 i Windows-VM-en; valgene skal dra mot bedre UI/UX og fullstendige implementeringer. | docs/beslutninger.md:9 |  |
| D295 | 2026-12-16 | Små rettinger (under 20 linjer pluss en test) gjøres uansett kategori; agentens «utelatt»-liste sammenholdes med briefen før fletting. | docs/beslutninger.md:10; CLAUDE.md:54-55 |  |
| D296 | 2026-12-14 | T1, T2, T5 (hva som rettes, triage, én rettingsrunde) og T3 (ferdig når: lærerflytene prøvd i ekte app på Windows-VM og Mac, full e2e og e2e:app grønt; runde 3 siste). | docs/review/2026-12-13/beta/README.md:35,39,41,42 | T1/T2/T5 står nå i CLAUDE.md |
| D297 | 2026-12-14 | F6: runde 3 rettes mot lærerflyter i den ekte appen (installere, åpne `.skcas`, lagre, PDF), ikke flere matematiske kanttilfeller. | docs/review/2026-12-13/beta/runde3/BRIEF.md:7; docs/review/2026-12-13/beta/README.md:33 |  |
| D298 | 2026-12-13 | Beta-gjennomgangen er gjort etter planen i review/2026-12-13/beta/README.md (første offentlige beta). | docs/beslutninger.md:16 |  |
| D299 | 2026-12-13 | Alvorsregel: et funn er blokker bare hvis en lærer kan treffe det i vanlig bruk og det gir galt svar som ser riktig ut, eller datatap (Q3). | docs/review/2026-12-13/beta/runde2/funn.md:5 |  |
| D300 | 2026-12-12 | V4a/Q4: Matematisk fasit lagres i repoet som tabeller (første sett i integrals.tsv); GIAC eller SymPy kan brukes som fasit. | docs/TESTING.md:18, docs/TESTING.md:31, docs/TESTING.md:38, docs/TESTING.md:272 | SymPy som kilde er agentens valg |
| D301 | 2026-12-12 | V4d/T1: En tabell fra endrede stier til e2e-filer (pnpm -C ui affected) avgjør hva «berørt» betyr. | docs/TESTING.md:18, docs/TESTING.md:40 |  |
| D302 | 2026-12-12 | UI-logikk (LU) testes med Vitest i Node uten jsdom (pnpm -C ui unit). | docs/TESTING.md:18, docs/TESTING.md:43 | V4f er ikke navngitt i teksten; koblingen til Vitest er tolket |
| D303 | 2026-12-12 | V4g: Røyktesten kjøres i både Chromium og WebKit lokalt. | docs/TESTING.md:18, docs/TESTING.md:37, docs/TESTING.md:110 |  |
| D304 | 2026-12-12 | Python uten UI (LP) kjøres før push av main og er med i G3. | docs/TESTING.md:18, docs/TESTING.md:84 |  |
| D305 | 2026-12-12 | Gjennomgang og godkjenning av sletting og sammenslåing av dupliserte tester (V3a); behold tester med selvstendig dekning. | docs/review/2026-12-08/tester/README.md:7 |  |
| D306 | 2026-12-11 | Biome-formatering stopper `pnpm -C ui build`; oxlint med Solid 2-regler og typebevisste regler; lint-regler bare som `error`; designsjekk i build. | docs/beslutninger.md:17; CLAUDE.md:32,35 |  |
| D307 | 2026-12-11 | Skjermbilder til UI-review tas fra den ekte appen, lyst tema først. | docs/beslutninger.md:18; CLAUDE.md:41; docs/review/2026-12-14/klager/tester.md:46 | MOTSTRID: docs/design/system/README.md:124 peker på hodeløse skjermbildeskript |
| D308 | 2026-12-11 | Orkestratoren kan kjøre full e2e ved milepæler; agenter i worktrees kjører aldri hele suiten. | docs/beslutninger.md:18; CLAUDE.md:47; docs/TESTING.md:147 | Utvider valget i docs/TESTING.md:28 |
| D309 | 2026-12-11 | Lint: oxlint med `eslint-plugin-solid` v2 som JS-plugin og typebevisste regler (tsgolint); Biome er bare formatter; MSRV heves til 1.100; trinn 1 nå, trinn 2 (opprydding) etter ytelsesbølgen. | docs/review/2026-12-11/lint-kartlegging.md:13 |  |
| D310 | 2026-12-09 | Full e2e kjøres én gang før Codex-reviewen. | docs/en-flate.md:18 |  |
| D311 | 2026-12-09 | e2e går gjennom kø (testkjor.py); samme kode og kommando gir det lagrede resultatet, og --på-nytt krever brukerens ja. | docs/TESTING.md:9, docs/TESTING.md:30, docs/TESTING.md:138, docs/TESTING.md:142; docs/beslutninger.md:19; CLAUDE.md:48 | Første sperre (samme fil på samme kode) var 2026-12-08, endret 2026-12-09; teksten sier ikke selv at sperren ble erstattet av valget ved dato i linje 30 |
| D312 | 2026-12-08 | Berørt crate testes med cargo nextest run -p <crate> pluss cargo test --doc -p <crate>. | docs/TESTING.md:7, docs/TESTING.md:286 |  |
| D313 | 2026-12-08 | T2: fem e2e-filer kjøres samtidig, testserveren bygges én gang per kjøring; én kjøring med parallelle filer teller som én e2e-kjøring. | docs/TESTING.md:8, docs/TESTING.md:41, docs/TESTING.md:106; docs/beslutninger.md:20; CLAUDE.md:34,48; docs/TESTING.md:274 | Forslaget var to filer, innført som fem; Uklar avsender, se Grensetilfeller |
| D314 | 2026-12-08 | Trace ved feil i e2e-harnessen (oppgaven godkjent av brukeren); at den står på som standard er agentens valg etter måling. | docs/TESTING.md:107 |  |
| D315 | 2026-12-06 | CI er slått av til lansering. | docs/beslutninger.md:21; CLAUDE.md:39; docs/ARCHITECTURE.md:493 |  |
| D316 | ? | Den ekte appen testes med `e2e:app` ved endringer i src-tauri, 3D/WebGL eller WKWebView-forskjeller; featuren `e2e-webdriver` skal aldri med i utsendt bygg. | CLAUDE.md:41; docs/ARCHITECTURE.md:531 |  |
| D317 | ? | Ytelse måles i det eleven ser (`e2e:ytelse` eller den ekte appen), ikke bare i motoren. | CLAUDE.md:19 |  |
| D318 | ? | Feilmeldinger er koder med tekster bare i i18n-filene; `cargo test` feiler på manglende og ubrukte koder. | CLAUDE.md:77; docs/ARCHITECTURE.md:423-431 |  |
| D319 | ? | G3 før push av main håndheves med en hook (.githooks/pre-push) med LU, to nettlesere og appen (e2e:app); nødutgang git push --no-verify bare når brukeren sier det. | docs/TESTING.md:32, docs/TESTING.md:33, docs/TESTING.md:120, docs/TESTING.md:123; CLAUDE.md:45 | Lagret e2e-resultat gjelder også lagret feil («brukerens ord»); detaljer som ok-<sha> er agentens valg |
| D320 | ? | Full e2e kjøres bare når brukeren ber om det; ingen nattlig kjøring og ingen full e2e fra hook ved slutten av økt. | docs/TESTING.md:28, docs/TESTING.md:291 | MOTSTRID: docs/TESTING.md:147 sier at orkestratoren også kan kjøre full e2e ved milepæler (2026-12-11), så linje 28 er delvis utvidet |
| D321 | ? | Agentene kjører bare testene som er berørt av endringen (CLAUDE.md). | docs/TESTING.md:29 |  |
| D322 | ? | H4: Manglende tester på Windows/WebView2 og den ekte Windows-appen er et kritisk hull (kritisk etter brukeren). | docs/TESTING.md:35, docs/TESTING.md:263 |  |
| D323 | ? | Måling av faktiske tider før testregimet innføres er utsatt («ikke nå»). | docs/TESTING.md:39, docs/TESTING.md:197 |  |
| D324 | ? | Testgjennomgang: SLETT og SLÅ SAMMEN for et område godkjennes av brukeren før de gjøres. | docs/TESTING.md:171, docs/TESTING.md:199 |  |
| D325 | ? | NDLA-eval: bare oppgavesider (ikke fagstoff) brukes; oppgavetekst, saker, rapporter og skjermbilder lagres lokalt utenfor repoet (Q1). | docs/review/2026-12-14/ndla-eval.md:47,51; docs/review/2026-12-14/visuell-eval.md:27 |  |

### Annet

| Kode | Dato | Beslutning | Kilde | Merknad |
|---|---|---|---|---|
| D326 | 2026-12-13 | Orkestratoren avgjør fra nå av («Du styrer avgjørelsene herfra og ut»); ting som ikke kan angres krever fortsatt brukerens ja. | docs/review/2026-12-13/beta/README.md:77 |  |
| D327 | 2026-12-12 | Videre arbeid og testing av eksamensmodus, inkludert PDF-eksport i eksamensmodus, utsettes til SEB er på plass. | docs/eksamensmodus.md:3; docs/gjenstar.md:114-116 |  |
| D328 | 2026-12-08 | Sammenslåingen til én flate (CAS og grafikk) flettes inn; herding og større testing defineres etterpå på main. | docs/review/2026-12-08/cas-flate-codex-backlog.md:4 |  |
| D329 | 2026-12-07 | Eksamensmodus er bevisst avskrudd (`EXAM_MODE_ENABLED`); koden beholdes for et senere spor med SEB, ikke slett og ikke slå på uten brukerens beslutning. | docs/ARCHITECTURE.md:599; docs/eksamensmodus.md:5-7; docs/TESTING.md:103, docs/TESTING.md:261; docs/design/AVVIK.md:22,91; docs/review/2026-12-07/skolepy-delapp-graf-eksport.md:14; docs/review/2026-12-08/tester/D-python.md:39; docs/review/2026-12-08/tester/E-skall.md:37 | MOTSTRID: docs/gap-analyse.md:33,84 og :143 fører eksamensmodus som «Finnes» uten å nevne at den er avskrudd; Beta-README:15: eksamensmodus lovet ikke i betaen, venter på SEB |

## Arbeidsmåte (bak CLAUDE.md)

`CLAUDE.md` sier hva som gjelder nå. Her står når og hvorfor reglene kom, og hvem som valgte dem. Nyeste først.

| Dato | Hvem | Regel | Hvorfor |
|---|---|---|---|
| 2026-12-19 | Brukeren («herfra og ut er det ikke større features planlagt … siste innspurten for å fikse kodebasen, UI/UX og krav») | «Fasen nå» i `CLAUDE.md`: appen er ferdig bygget; arbeidet er opprydding i kodebasen, retting av UI/UX og kravene i `docs/udir-krav.md`. Ingen nye funksjoner foreslås. | Appen er i siste innspurt før bruk i skolen. |
| 2026-12-19 | Brukeren («rydd opp etter langkjøringen slik at agenter ikke tror en langkjøring kjører nå») | Mandatet for langkjøringen 2026-12-18 er tatt ut av `CLAUDE.md`; formålsavsnittet er beholdt. Kjøringens filer ligger i `kjoring/2026-12-18/`. | Kjøringen er ferdig; et mandat øverst i `CLAUDE.md` får agenter til å tro at den pågår. |
| 2026-12-17 | Brukeren («det skal være automatikk i at push også deployer til cas.lektorseland.no») | Push av `main` til `origin` ruller ut webappen: `.githooks/pre-push` kjører `build:web`, `smoke:web` og `publish-setika.sh` når G3 består og pushen er en fast-forward. At en feilet utrulling ikke stopper pushen, og at landingssiden ikke er med, er agentens forslag. | Brukeren tester i webappen og vil ha hver push ut der. |
| 2026-12-17 | Brukeren (Q1–Q4 etter langkjøringen) | Fasen er testing og bruk: brukeren melder feil i chatten, og `CLAUDE.md` har fått flyten «Feil brukeren melder». Bakoverkompatibilitet er støy til brukeren eksplisitt ber om den, også for brukerens egne testfiler. `implementer` er Opus 5.5 medium. Push av `main` er tillatt uten å spørre når G3 består. Fra mandatet for 2026-12-16 er NDLA-regelen, SEB-regelen, utrulling som krever ja og pekeren til `gap_runner` flyttet inn i `CLAUDE.md` (agentens forslag); bølgereglene er tatt ut (agentens forslag). | Appen er nesten ferdig, og arbeidet går fra bølger til feil brukeren finner. |
| 2026-12-16 | Brukeren («Sett opp en langkjøring», mandatet skrevet av orkestratoren som stedfortreder) | Mandat for langkjøringen øverst i `CLAUDE.md`: alle kjente feil (E) rettes, S11, B33 og B5 i Windows-VM-en; sporene bruker Opus 5.5 medium i stedet for Sonnet high; valgene skal dra mot bedre UI/UX og fullstendige implementeringer. Brukerens valg samme dag: Hostinger for webappen (utrulling krever ja), `a := 2` er global, identifikatoren `no.setika.*` er godkjent, nylige filer i webappen etter betaen. | Lista over kjente feil skal tømmes før betaen, uten nye feil. |
| 2026-12-16 | Brukeren («Begge», O1 og O2) | Små rettinger (under 20 linjer pluss en test) gjøres uansett kategori. Før fletting sammenholdes agentens «utelatt»-liste med briefen, og det som stod i oppdraget, går tilbake i rettingsrunden. | `docs/gjenstar.md` vokste med funn som var billige å rette (f.eks. F3 i W52) og med punkter agentene selv avgrenset bort. |
| 2026-12-14 | Brukeren | Semikolonregelen for lister (Q1, Q2 i `docs/inntasting.md`): lister er et eget matematisk objekt, så `{1, 2, 3}` er riktig i svar og inndata. I listekommandoene står indekser, vilkår, variabelvalg, antall og y-kolonnen etter semikolon (`Element(l; 2)`, `Del(l; 2, 3)`, `Filtrer(l; x > 3)`, `Histogram(l; 4)`, `Punkter(xs; ys)`, `Forklaringsgrad(data; f)`); kommaformen gir en feilmelding med riktig skrivemåte (U1). | Samme regel som `Deriver(f; x)` og `RegPoly(l; 2)`, så eleven lærer én regel. |
| 2026-12-14 | Brukeren | Ingen bakoverkompatibilitet før appen er signert for Mac (public beta). Spor av bakoverkompatibilitet i kodebasen fjernes. | Det finnes ingen gamle filer som må kunne åpnes, og rester fra før sammenslåingen til én flate (2026-12-09) lå igjen og villedet agentene. |
| 2026-12-14 | Brukeren («Enig med alle, kjør», R1–R4) | `CLAUDE.md` ryddet for historikk (denne fila tok den over). Redigeringsvakta i `agent-guard.sh` er fjernet: Bash-redigering i `crates/`, `ui/` og `src-tauri/` nektes ikke lenger. Rundereglene står bare i `CLAUDE.md` («Review og rettingsrunder»). | På 8 dager nektet redigeringsvakta 211 kall i 83 økter. Mange var falske treff (omdirigering til `/tmp`, skrapemappa), og resten var agenter som prøvde den naturlige veien igjen og igjen. `git diff` og testene fanger feil i en redigering uansett. |
| 2026-12-14 | Agentens valg, ut fra brukerens beta-regler T1, T2, T5 | Beta-reglene (bare blokkere og viktige rettes, triage før retting, én rettingsrunde, regresjon rettes uten ny kontroll) gjelder nå generelt og erstatter «maks to rettingsrunder per gren». | Runde 1 og 2 i betaen brukte ca. 4,5 timer på retting og nye kontroller av mindre funn og kanttilfeller. Runde 3 under de nye reglene flettet alle grenene på ca. 2,5 timer uten blokkere i vanlig bruk. Brukeren kan snu dette. |
| 2026-12-14 | Brukeren | `rydd-worktrees.sh --nå <worktree>` rett etter fletting og push. | Disken. |
| 2026-12-13 | Brukeren | Beta-gjennomgangen, se `docs/review/2026-12-13/beta/README.md`. | Første offentlige beta. |
| 2026-12-11 | Brukeren | Biome-formatering stopper `pnpm -C ui build`; oxlint med Solid 2-regler og typebevisste regler; lint-regler bare som `error` (vurdering i `docs/review/2026-12-11/lint-kartlegging.md`). Designsjekken i build. | Felles format og færre stille feil. |
| 2026-12-11 | Brukeren | Orkestratoren kan kjøre full e2e ved milepæler; agenter i worktrees aldri. Skjermbilder til UI-review fra den ekte appen, lyst tema først. | Full e2e ble kjørt for ofte; skjermbilder fra hodeløs nettleser var misvisende. |
| 2026-12-09 | Brukeren | `e2e:app` regnes ikke som hele suiten. Samme kode og kommando gir det lagrede resultatet fra køen. (Q8 om redigering med Edit ble fjernet 2026-12-14.) | Unngå å kjøre det samme på nytt. |
| 2026-12-08 | Brukeren | Doc-tester kjøres med `cargo test --doc` ved siden av nextest. E2e kjører fem filer samtidig med testserveren bygget én gang. Maks to e2e-kjøringer samtidig på maskinen; én kjøring er én løype gjennom filene. | Full e2e tok ca. 15 min og ble kjørt for ofte. |
| 2026-12-06 | Brukeren | CI er slått av til lansering. | Kjøretid og kostnad før lansering. |
| 2026-12-04 | Brukeren, etter review av agentenes arbeid | Reglene under «Arbeidsmåte»: felles kontrakter før parallelle bølger, ustabil test stopper flettingen, flettekø, status, sluttrapport, commit før ventinger, drep på PID. | Agentene kolliderte i delte filer og lot ustabile tester gå. |

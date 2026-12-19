# Universell utforming

Mål: WCAG 2.1 nivå A og AA, som norsk lov krever for programvare i skolen. Dokumentet sier hva som
støttes, hvordan det brukes, hva som mangler, og hvordan det prøves for hånd.

**Status for etterprøving:** det automatiske settet (`ui/e2e/a11y-axe.test.mjs` og `ui/e2e/a11y.test.mjs`) kjører i hodeløs
Chromium. Appen bruker WKWebView på macOS. Den automatiske VoiceOver-testen (`pnpm -C ui a11y:voiceover`) ga 8 av 8
2026-12-15, men sjekklisten nederst er ikke gjennomført, og den må gjøres av et menneske før appen kan sies å virke med skjermleser. Automatisk testing finner
bare en del av WCAG-kravene og er ingen samsvarserklæring.

## Bruddliste (KR7, sporet `uu` 2026-12-19)

Kartlagt med axe (`a11y-axe`, også i webmodus), tastatur- og visningstestene (`a11y`), den nye
`a11y-web.test.mjs` (eksamensprofilen og gjenopprettingen i webappen), en gjennomgang av koden og NVDA
i Windows-VM-en mot den utrullede webappen. Kriteriet står først. Agentens vurdering, ikke brukerens.

| # | Kriterium | Sted | Brudd | Status |
|---|---|---|---|---|
| B1 | 4.1.2 Navn, rolle, verdi | `CasRow.tsx`, rader som vises som tekst | Fokuserbart element med `aria-label`, men uten rolle (axe: «incomplete») | Rettet: `role="textbox"`. Test: `a11y` «gir hvert element med aria-label en rolle» |
| B2 | 4.1.2 / 1.3.1 | `ui/src/cas/mathlive.ts` (MathLive) | Navnet til CAS-feltet hadde SSML-merker (`<mark name="…"/>`), som NVDA fikk med | Rettet: `textToSpeechMarkup = "ssml_step"` fjerner merkene. Test: samme som B1 |
| B3 | 2.4.3 Fokusrekkefølge | `ExamBanner.tsx`, «Lukk» på eksamensvarselet | Fokus falt til starten av siden | Rettet: fokus til inntastingen, ellers til banneret. Test: `a11y` «gir fokus tilbake til inntastingen når eksamensvarselet lukkes» |
| B4 | 2.4.3 | `TabRecoveryDialog.tsx`, «Forkast …» og «Behold» (webappen) | Knappen byttes ut, og fokus falt til `body` (`autofocus` virker bare når dialogen åpnes) | Rettet: fokus til det nye valget. Test: `a11y-web` «gjenopprettingen består axe, og fokus blir i dialogen …» |
| B5 | Alle (dekning) | Eksamensprofilen i webappen: kandidatnummer, toppfeltet, «profilen virker ikke», gjenoppretting med profil | Var ikke prøvd med axe | Ingen brudd i lyst og mørkt tema, og ingen vannrett rulling ved 320 px (`a11y-web`) |
| B6 | 4.1.3 Statusmeldinger | `role="status"` som monteres sammen med teksten: `ExamDialogs`, `TabRecoveryDialog`, `SettingsExport`, `CustomToolDialogs`, `AnimationExportDialog`, `AnswerSheet`, `Workspace`, `ProbabilityDistribution` | Rollen er der (4.1.3 er formelt oppfylt), men noen skjermlesere kunngjør ikke en region som settes inn med teksten | Åpen: må måles med VoiceOver og NVDA før mønsteret endres (T5) |
| B7 | ARIA-praksis (ikke et WCAG-brudd) | Fanene i arbeidsområdet | NVDA: hver fane er et eget tabstopp, «tab 1 of 6» | Åpen: tastaturet virker (2.1.1); ett stopp med piltaster er vanlig for faner |
| B8 | 1.4.10 Reflow | Regnearkets rutenett, grafikk og 3D | Todimensjonalt innhold, unntatt i kriteriet | Siden ruller ikke sidelengs ved 320 px i 2D, Sannsynlighet, Kalkulator, 3D, Regneark og Python, og i Innstillinger og eksamensprofilen (`a11y`, `a11y-web`). Besvarelsen er ikke målt |
| B9 | 1.4.3 / 1.4.11 | Egne objekt- og bakgrunnsfarger | Kontrolleres ikke | Åpen (fra før, se «Kjente mangler») |
| B10 | 1.4.12 Tekstavstand | Hele appen | Ikke prøvd | Åpen |
| B11 | 2.5.3 Etikett i navn | Formknappene i CAS (`=`, `≈`), aksenavnene i 2D | axe: «incomplete» | Ikke brudd: knappene viser symboler, og aksenavnets navn inneholder den synlige teksten |

axe sitt «incomplete» for `color-contrast` gjelder elementer over lerret og overlappende flater; testen
måler kontrasten på fargevariablene selv («har nok kontrast …» i `a11y`).

## Hva som støttes

### Tastatur
- Hopplenken «Hopp til inntastingen» er første stopp med Tab.
- Synlig fokusring overalt; egen lys ring i den mørke topplinjen.
- Dialoger holder fokus inne, lukkes med Escape (unntatt gjenoppretting, som må besvares) og gir
  fokus tilbake dit det var.
- **Objektliste** i Grafikk og 3D: velg og flytt objekter, juster glidere og bruk
  verktøy uten pekeren, også ved å skrive koordinater.

### Skjermleser
- Hvert objekt beskrives i vanlig språk på bokmål, nynorsk og engelsk, f.eks. «Funksjonen f av x er
  lik x i andre minus 3; nullpunkter ved x lik minus 1,73 og 1,73; bunnpunkt i (0, minus 3)».
- Kjeglesnitt beskrives med undertype, plassering og likning, f.eks. «Ellipsen c med sentrum (0, 0)
  og halvakser 3 og 2; likning …».
- Grafikkfeltet har en oppsummering: utsnittet, antall objekter og navnene.
- Formler (KaTeX) har en etikett lest fra uttrykkstreet («brøk: teller …, nevner …»,
  «kvadratroten av …»). MathML følger fortsatt med.
- Resultater leses opp rolig: nye objekter, CAS-rader, kalkulatorsvar, verktøy og flytting.
  Meldinger samles i 0,4 sekunder. Feil meldes som varsler.
- Landemerker (topptekst, navigasjon, hovedinnhold, navngitte paneler), overskrifter og
  rutenettroller i regnearket.

Beskrivelsene lages i `crates/setika-api/src/a11y.rs` og `a11y/speech.rs` (kommandoene `a11y_*`).

### Syn
- Standardpaletten for objekter er valgt for fargeblinde (simulert protanopi, deuteranopi og
  tritanopi) og har minst 4,5 : 1 mot flatene i begge temaer. Egne farger fra egenskapsdialogen
  kontrolleres ikke.
- **Innstillinger → Generelt → Skill objekter med mønster og form**: kurver og linjer får strek etter
  fargen, punktene får hvert sitt merke etter tur (punkter har ingen palettfarge), i 2D og 3D.
  Merket vises ved øyet i CAS-raden. Mønsteret erstatter motorens egen strek på kurver; en strek
  valgt i egenskapene på andre objekter står. Eier: `patternOf` i `ui/src/shared/a11y.ts`.
- Utvalgte stolper og areal i sannsynlighetsvisningen har skravur (og stolpene kontur).
- «Mer kontrast» i systemet gir et høykontrasttema.
- Tekststørrelse opp til 28 px (200 %). I lave eller smale vinduer legges panelene under hverandre
  og siden kan rulles, ned til 320 piksler bredde.
- Trykkflater er minst 24 × 24 piksler.

### Bevegelse
«Reduser bevegelse» i systemet slår av overganger. Ingenting animeres av seg selv. Starter brukeren
en glider eller rotasjon i 3D, går den i hopp, ett i sekundet. Zoom skjer alltid uten glidning.

## Hurtigtaster

| Hvor | Tast | Gjør |
|---|---|---|
| Overalt | Tab / Skift+Tab | Neste / forrige |
| Overalt | Escape | Lukk, avbryt verktøy, gå til «Flytt» |
| Overalt | ⌘/Ctrl + S, O, N, P, komma | Lagre, åpne, ny, skriv ut, innstillinger |
| Overalt | ⌘/Ctrl + Z, Skift+⌘/Ctrl+Z, ⌘/Ctrl+Y | Angre, gjør om |
| Overalt | F1 | Kommandohjelp |
| Dialogene for egne verktøy | Tab, Mellomrom, piltaster (ikonvalg) | Velg utdata, inndata og ikon; ↑/↓-knappene endrer rekkefølgen |
| Verktøylinjer, faner | Piltaster, Home, End | Flytt mellom knappene |
| Panelskille | Piltast venstre/høyre | Endre bredden |
| CAS-rad | Enter / Ctrl/⌘+Enter / Alt+Enter | Regn ut / gi desimaltall / regn ut og behold inntastingen |
| CAS-rad | Pil opp/ned | Bytt rad |
| CAS-rad | Skift+Enter, bare når raden spør med «Lag glidere» | Lag glidere (det samme som knappen); ellers vanlig Enter |
| CAS-rad med objekt, uten ulagret endring | F2 / ⌘/Ctrl + D | Gi nytt navn / dupliser |
| CAS-rad med objekt | ⌘/Ctrl + Skift + Mellomrom | Merk eller avmerk (merk flere) |
| Grafikkfeltet | Piltaster | Flytt utsnittet |
| Grafikkfeltet | + / − / Home | Zoom inn / ut / hjem |
| Grafikkfeltet | N | Velg neste punkt, gliderfelt eller flyttbare tekst |
| Grafikkfeltet | Skift + piltast | Flytt valgt punkt, gliderfelt eller tekst litt |
| Grafikkfeltet | Enter | Åpne objektlisten, eller gi verktøyet det valgte punktet |
| Grafikkfeltet | Shift+F10 | Egenskaper for det valgte |
| Objektliste | Tab eller piltaster | Neste objekt |
| Objektliste | Enter / Mellomrom | Velg objektet, eller gi det til verktøyet |
| Objektliste, valgt objekt | Piltaster / Skift + piltaster | Flytt ett rutesteg / en tidel |
| Objektliste, valgt punkt i 3D | Page Up / Page Down | Opp / ned |
| Objektliste, glider | Piltaster, Page Up/Down, Home, End | Ett steg, ti steg, minst, størst |
| Objektliste | Shift+F10 | Egenskaper |
| Objektliste | Escape | Slipp objektet; deretter lukk listen |
| 3D-feltet | Piltaster | Roter |
| 3D-feltet | N, Skift+piltaster, Page Up/Down | Velg punkt, flytt det, flytt i høyden |
| CAS | Enter / ⌘/Ctrl+Enter / Alt+Enter | Regn ut / desimaltall / behold |
| CAS | Pil opp/ned | Mellom radene |
| Konstruksjonsforklaring (tabellen) | Pil opp/ned, Home, End | Forrige / neste steg, start, slutt |
| Kalkulator | Pil opp/ned | Tidligere regnestykker |
| Aksenavn i 2D-grafikken | Tab, Enter, Escape | Boksen nås med Tab; Enter redigerer og lagrer, Escape avbryter |
| Regneark | Piltaster, Home, End, Page Up/Down (Skift merker) | Flytt i rutenettet |
| Regneark | F2 / Enter / Tab | Rediger / ned / til høyre |
| Regneark | Alt + piltast venstre/høyre | Kolonnebredde |
| Regneark | ⌘/Ctrl+D | Fyll nedover |
| Regneark | ⌘/Ctrl+R | Fyll mot høyre fra venstre kolonne i merkingen |
| Regneark | Shift+F10 | Meny |
| Sannsynlighetsgraf | Piltaster (Skift: nedre grense) | Flytt grensene |

## Bildeeksport

SVG har en beskrivelse i `desc`, PNG i `iTXt` (Description) og GIF i en kommentar.
Animasjoner oppgir objekt og intervall. PNG-serier oppgir også bildenummer.
Visningsprogrammet avgjør om teksten leses opp. Feilmeldinger for animasjoner og egne
verktøy finnes i språkfilene for bokmål, nynorsk og engelsk.

## Kjente mangler

- VoiceOver i WKWebView er prøvd automatisk, ikke av et menneske (se under). NVDA er prøvd automatisk
  mot webappen i Edge (2026-12-19, se «NVDA»); JAWS og NVDA mot Windows-appen er ikke prøvd.
- Mønstervalget gjelder ikke 3D eller
  eksporterte bilder.
- Utskriftsvisningens bilde har bare
  en kort alternativ tekst, men objektene står som tekst under.
- Egne objektfarger og bakgrunnsfarger brukeren velger, kontrolleres ikke for kontrast.
- Rutenettlinjer er med vilje svake (bortsett fra med «mer kontrast»); akser og tall holder kravene.
- Navnet på en CAS-rad er den skrevne formen; den opplest formen ligger som beskrivelse på raden og
  som etikett på formelen. Hva VoiceOver faktisk leser først, må sjekkes.
- Regnearkets celler leses uten kolonnenavn i overskriften for raden; cellens adresse står i
  redigeringsfeltets navn.
- Opplest matematikk dekker vanlige uttrykk; sjeldne kommandoer leses som «navn av argumenter».
- Feilmeldinger fra motoren uten egen kode finnes bare på bokmål.

## Automatisk testing

```
pnpm -C ui e2e                      # hele settet
pnpm -C ui e2e:files e2e/a11y-axe.test.mjs e2e/a11y.test.mjs   # bare universell utforming
pnpm -C ui e2e:web e2e/a11y-web.test.mjs e2e/a11y-axe.test.mjs    # webappen og eksamensprofilen
A11Y_RECORD=funn.json pnpm -C ui e2e:files e2e/a11y-axe.test.mjs e2e/a11y.test.mjs   # skriv ned funn uten å feile
```

`a11y-axe` kjører axe på alle visninger og dialoger i begge temaer; `a11y` har tastatur, skjermleser
og visning. Med `A11Y_RECORD=funn.json` skriver hver fil sin egen: `funn.a11y-axe.json` og
`funn.a11y.json` (agentens valg ved delingen 2026-12-08, så filene ikke skriver over hverandre).

Testen kjører axe-core (`wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, pluss regler for landemerker og
overskrifter) på alle delapper, regnearket, verditabellen, menyene og dialogene i lyst og mørkt
tema, og krever null brudd. I tillegg prøves tastaturbruk, fargekontrast, trykkflater, forstørring,
mønstre og redusert bevegelse. axe kan ikke måle kontrast på lerretene; det gjør testen selv på
fargevariablene.

## Sjekkliste for VoiceOver (macOS, manuelt)

Start appen (`cargo tauri dev` eller den bygde appen) og VoiceOver med ⌘+F5. VO = Ctrl+Option.

Punktene krysset av under er kjørt automatisk, ikke av et menneske; et menneske må fortsatt gå gjennom
hele lista (T5). `pnpm -C ui a11y:voiceover` (se [TESTING.md](TESTING.md) «Skjermleser») ga 12 av 12
2026-12-19 mot den ekte appen (WKWebView) og dekker også CAS-feltets navn uten SSML-merker, svar, brøk,
omtrentlig svar, piltaster mellom rader, hint, glidere, deloppgave og fullføring. NVDA-prøven står under.

- [x] Første Tab leser «Hopp til inntastingen», og Enter flytter til inntastingsfeltet. (NVDA i Edge
      mot webappen, ekte tastetrykk, 2026-12-19. Ikke VoiceOver: WebDriver gir ikke ekte Tab.)
- [ ] VO+U (rotoren) viser landemerker for navigasjon, hovedinnhold og panelene, og overskriftene.
- [ ] Skriv `f(x) = x^2 - 3`: «Lagt til: Funksjonen f av x …» leses én gang.
- [ ] Flytt VO-markøren til raden: formelen leses forståelig, ikke tegn for tegn og ikke to ganger.
- [ ] Skriv `g(x) = (x+1)/(x-2)` og `h(x) = sqrt(x+1)`: teller, nevner og rot er til å skille.
- [x] Skriv noe feil: feilmeldingen leses. (`a11y:voiceover`, 2026-12-19)
- [ ] Tab til koordinatsystemet: navn, hjelp og oppsummering leses.
- [ ] Enter: objektlisten åpnes og første objekt leses. Pilene går mellom objektene.
- [ ] Skriv `A = (1, 2)`, velg A i listen og flytt med pilene: ny posisjon leses, uten opphopning.
      (Pilene må nå appen; slå eventuelt av Hurtignavigering i VoiceOver.)
- [ ] Skriv `a = 2`: glideren i listen leses som glider og justeres med pilene.
- [ ] Planverktøy: velg «Linjestykke», velg to punkter i listen; fremdrift og «Laget: …» leses.
- [ ] 3D: skriv `P = (1, 2, 3)`, flytt det fra listen med piler og Page Up.
- [x] CAS: regn ut `x^2 = 4` med «Løs»: svaret leses. (`a11y:voiceover` leser svar og løsninger på
      rader, 2026-12-19; `Løs` med akkurat dette uttrykket er ikke kjørt)
- [ ] Kalkulator: regn ut `sqrt(8)`: svaret leses.
- [ ] Regneark: celleadresse og innhold leses når du går i rutenettet.
- [ ] Sannsynlighet: endre grensen: sannsynligheten leses.
- [ ] Åpne Innstillinger og Egenskaper: tittelen leses, VoiceOver holder seg i dialogen, Escape gir
      fokus tilbake. (Delvis: Innstillinger med `a11y:voiceover` 2026-12-19, tittel og fokus tilbake;
      Egenskaper og at VoiceOver holder seg i dialogen er ikke kjørt.)
- [ ] Bytt til nynorsk og engelsk og gjenta noen av punktene med passende VoiceOver-stemme.
- [ ] Slå på «Mer kontrast» og «Reduser bevegelse» i Systeminnstillinger → Tilgjengelighet og se at
      appen følger etter.
- [ ] Sett tekststørrelsen til 28 px og se at ingenting blir utilgjengelig.

## NVDA (Windows, automatisk prøve)

2026-12-19, sporet `uu`: NVDA 2026.3.2 (flyttbar kopi, `-m -l 12`) i Windows-VM-en på hermes, Edge mot
`https://cas.lektorseland.no/app/` og `?profil=matematikk` (den utrullede `main`, før rettingene i
bruddlista). Tastetrykkene var ekte (QEMU), og talen ble lest fra NVDAs logg. VM-en har ingen lyd, og
NVDA hadde bare engelsk stemme, så uttalen er ikke prøvd.

- [x] Siden starter med fokus i CAS-feltet; landemerkene «main», «CAS» og skjemaet leses.
- [x] Hopplenken er første stopp i tabrekkefølgen, og Enter gir fokus i feltet.
- [x] `1+1` og Enter: «Rad 1: 2» leses.
- [x] Kandidatnummerdialogen: tittel, forklaring og feltet («required») leses; etter nummeret leses
      toppfeltet «Eksamensprofil: Matematikk, Kandidatnr. 1001», og fokus går til CAS-feltet.
- Funn: SSML-merker i feltnavnet (B2, rettet), fanene som egne tabstopp (B7, åpen).
- [ ] Grafikk, objektlisten, regneark, sannsynlighet, Python og dialogene med NVDA.
- [ ] NVDA mot Windows-appen (WebView2): krever et Windows-bygg fra en pushet gren.

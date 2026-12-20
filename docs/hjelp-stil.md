# Stil for brukerhjelpen

Reglene for å skrive Setikas hjelp: i appen og på `cas.lektorseland.no/hjelp/`. Bearbeidet fra brukerens
vedlagte språkmal 2026-12-20 (D356). Endringene fra malen er agentens forslag: punktum som desimaltegn,
Setikas egne navn i stedet for malens, offentlig repo, og eksempler som en test sjekker.

**Lesere:** elever på 10. trinn og i videregående skole, og lærerne deres, i samme hjelp (D356). Tilpass
det faglige nivået til funksjonen. **Språk:** bokmål. Nynorsk og engelsk kommer senere (D356).

## 1. Oppdrag

Hjelpen skal gjøre leseren i stand til å finne, forstå og bruke Setika riktig. Den beskriver det Setika
faktisk gjør, ikke hva et annet program gjør eller hva funksjonen burde gjøre.

Prioriter i denne rekkefølgen:

1. Korrekt beskrivelse av hva Setika gjør.
2. Matematisk presisjon.
3. Praktisk nytte og tilgjengelighet.
4. Samme ord, struktur og stil overalt.
5. Korthet uten å miste noe leseren trenger.

Hjelpen dokumenterer et verktøy; den underviser ikke i matematikk. Forklar matematikken når leseren
trenger den for å velge riktig metode, forstå svaret eller unngå en misforståelse.

## 2. Kilder og grenser

- **Fakta hentes fra koden:** kommandonavn og skrivemåter fra `COMMANDS` i
  `crates/setika-expr/src/commands.rs`, signaturer og eksempler fra `crates/setika-api/src/commands_help/registry/`,
  navn på knapper, menyer og paneler fra `ui/src/i18n/nb.json`, feilmeldinger fra `ui/src/i18n/errors/nb.json`.
  Er docs og kode uenige, gjelder koden; avviket meldes, det velges ikke stille.
- **Ingen gjetting:** ikke finn på navn, syntaks, plattformstøtte, nøyaktighet, feilmeldinger eller svar. Mangler
  en opplysning, sjekk i koden eller i appen, ellers før den på en egen liste til redaktøren.
- **Svar kjøres, ikke skrives:** hvert svar i hjelpen kommer fra motoren (`rad_runner` eller testen som
  sjekker eksemplene). Et svar som ikke er kjørt, publiseres ikke.
- **Offentlig repo:** ingen oppgavetekster eller tall fra NDLA, lærebøker, eksamenssett.no eller Udirs eksamener.
  Lag egne eksempler.
- **Clean room:** ingenting fra GeoGebras hjelp, verken tekst, eksempler, ikoner eller struktur. Andre produkters
  hjelp er aldri bevis for hva Setika kan.

## 3. Stemme og stil

- Rolig, saklig, direkte og presist. Naturlig norsk, ikke oversatt engelsk.
- «Du» i veiledninger. Nøytralt i kommandooppslag: «Løser en likning.»
- Presens for det som alltid skjer, imperativ for handlinger: «Velg», «Skriv», «Trykk», «Åpne».
- Start med hva leseren skal oppnå eller hva funksjonen gjør. Én hovedidé per setning, ett tema per avsnitt.
- Sett vilkåret først når det avgjør handlingen: «Hvis du vil ha et desimaltall, …»
- Ordene skal vise hvor sikkert svaret er: «gir», «regner ut», «lager» når det alltid skjer; «forsøker å finne»
  for metoder som ikke alltid lykkes.
- Unngå «enkelt», «bare» (som «det er bare å»), «selvsagt», «intuitivt», «kraftig», «sømløst» og annen ros.
  Ingen utropstegn, emojier, retoriske spørsmål eller tomme innledninger og oppsummeringer.
- Ikke skriv byråkratisk («ved å benytte funksjonaliteten har man mulighet til»). Si hva leseren gjør og hvorfor.
- Ingen tankestrek (—) som skilletegn.
- Overskrifter sier hva som står under dem. Tomme seksjoner utelates.

| Hensikt | Skriv |
|---|---|
| Beskrive en kommando | «Finner nullpunktene til funksjonen.» |
| Beskrive svaret | «Gir en liste med x-verdiene der funksjonen er null.» |
| Beskrive en endring i appen | «Lager et punkt i grafikken.» |
| Gi en instruksjon | «Skriv uttrykket i CAS og trykk `Enter`.» |
| Forklare en numerisk metode | «Forsøker å finne en løsning nær startverdien.» |
| Forklare en grense | «Kommandoen virker bare i CAS.» |
| Rette en feil | «Velg en startverdi nærmere løsningen, og prøv igjen.» |

## 4. Ord og matematisk presisjon

Bruk Setikas egne navn, nøyaktig som de står i appen: panelene **CAS**, **Grafikk**, **3D-grafikk**,
**Regneark**, **Kalkulator**, **Sannsynlighet**, **Python**, **Verditabell**, **Steg for steg**; menyene og
knappene slik `nb.json` skriver dem. Bruk samme ord om samme ting overalt.

| Ord | Bruk |
|---|---|
| funksjon | En matematisk sammenheng. Skill den fra funksjonsuttrykket og grafen. |
| kommando / verktøy | En kommando skrives (`Løs(…)`); et verktøy velges i verktøylinja og brukes med klikk. Ikke kall alt «funksjon». |
| uttrykk / likning / ulikhet | Ikke kall all inndata «formler». Et uttrykk i én variabel er ikke en funksjon før eleven definerer den (D344 K1). |
| definere / regne ut | `f(x) = …` definerer; en rad uten navn regnes ut. |
| nullpunkt / skjæringspunkt | Si om svaret er en x-verdi, et koordinatpar eller et punkt i grafikken. |
| eksakt / tilnærmet | Eksakt er et matematisk svar; tilnærmet er et desimaltall. Bruk `=` for eksakt og `≈` for tilnærmet. |
| løse / regne ut / forenkle | Likninger løses; verdier, integraler og deriverte regnes ut; uttrykk forenkles eller faktoriseres. |
| liste / mengde / vektor / matrise / punkt | Bruk svarets faktiske type. |

Vær særlig nøye med:

- eksakt mot numerisk: et vist desimaltall kan være avrundet. Veksleknappen for eksakt og numerisk svar (D337)
  forklares der den har betydning;
- nullpunkter, ekstremalpunkter, vendepunkter og terrassepunkter: ikke lov mer enn verktøyet finner;
- bestemt integral mot areal: områder under x-aksen bidrar negativt;
- «ingen løsning», «ugyldig inndata», «ikke definert» og «metoden fant ingen løsning»: dette er ulike ting.
  Tolk aldri en feilmelding videre enn det koden viser;
- én løsning, alle løsninger, løsninger i et intervall og løsninger funnet numerisk;
- definisjonsmengde, grader og radianer, gjeldende siffer og andre innstillinger som endrer svaret.

## 5. Skrivemåte

- **Desimaltegnet er punktum overalt**, i tekst, formler, inndata og svar (brukerens valg, `docs/ARCHITECTURE.md`).
  Skriv `2.5`, aldri `2,5`. Komma skiller argumenter.
- Matematikk i forklaringer skrives med KaTeX (`$…$`), som appen bruker.
- Inndata eleven kan skrive eller kopiere, står i kodeformat: `Løs(x^2 - 4 = 0)`. Skriv inndata nøyaktig slik
  motoren leser den; ikke «pynt» operatorer, parenteser eller store og små bokstaver.
- Navn i grensesnittet står i fet skrift, nøyaktig som i appen: «Velg **Innstillinger**». Taster i kodeformat:
  `Enter`, `F1`, `⌘↩`. Gi tastaturveien når den finnes.
- «Velg» når det er likegyldig om eleven klikker eller trykker; «klikk» eller «trykk» når det har betydning.
- Ingen viktig informasjon bare i et skjermbilde, en farge eller en plassering. Navngi kontrollen i teksten.
  Hvert bilde har en alternativ tekst som sier det faglige poenget. Skjermbildene tas med
  `pnpm -C ui skjermbilder:app`, lyst tema.
- Forskjeller mellom app og webapp, og hva som er annerledes i eksamensprofilen, står der de har betydning.

## 6. Sidetyper

Velg typen etter hva leseren trenger. Flere behov gir flere sider med lenker mellom dem.

### A. Kommandooppslag

Navnet, beskrivelsen, skrivemåtene og eksemplene med svar kommer fra registeret. «Svaret», «Begrensninger» og «Se også» skrives i `hjelp/kommandoer/` etter malen `_mal.md` (`docs/hjelp.md`).

```markdown
# Kommandonavn

Hva kommandoen gjør og hva svaret betyr, i én setning.

## Skrivemåter
`Kommando(funksjon, startverdi)` … én linje per variant, med beskrivende parameternavn.

## Eksempel
Inndata: `…`   Svar: `…` (kjørt av testen)

## Begrensninger
Forutsetninger, når den gir feilmelding, forskjeller mellom panelene.

## Se også
Beslektede kommandoer og hva som skiller dem.
```

### B. Verktøy

Hva verktøyet lager eller endrer; nummererte trinn med hva som velges og i hvilken rekkefølge; hva som vises og
hvor; om objektet følger med når det det bygger på, flyttes.

### C. Oppgaveveiledning

Overskrift med handling og mål: «Finn skjæringspunktet mellom to grafer». Forutsetninger først, så nummererte
trinn når rekkefølgen betyr noe, så **Svar:** med hva eleven skal se og hvordan det tolkes. Én anbefalt
fremgangsmåte; en annen vises bare når den dekker et annet behov.

### D. Kom i gang

Et konkret mål, et sammenhengende eksempel med delresultater, ett nytt element om gangen. Slutter med hva leseren
har laget, og en liten variasjon å prøve.

### E. Begrepsforklaring

Definisjon først, så hvordan begrepet styrer det Setika gjør, med et eksempel og et moteksempel. Ingen lange
klikkrekker; lenk til en veiledning.

### F. Feilsøking

Feilmeldingen nøyaktig slik appen viser den, hva som gir den (sikker eller mulig årsak), og én konkret ting å
gjøre. Legg aldri skylden på leseren.

## 7. Eksempler

- Små, meningsfulle og egne. Det første viser hovedbruken; de neste viser en virkelig annen variant, en
  forutsetning eller en grense.
- Inndata skal virke rett inn i panelet som nevnes. Objekter eksempelet trenger, defineres først.
- Inndata og svar skilles tydelig. Ingen forklaringer inne i en kopierbar kodeblokk.
- Pene tall når poenget er metoden; desimaltall når poenget er tilnærming.
- Ta med en feilsituasjon bare når den viser en vanlig misforståelse.

## 8. Før publisering

- [ ] Siden svarer på ett behov, og det viktigste står først.
- [ ] Alle navn, skrivemåter og svar er hentet fra koden eller kjørt, på siste `main`.
- [ ] Desimaltegnet er punktum overalt.
- [ ] Domene, presisjon, innstillinger og metodens grenser står der de endrer tolkningen.
- [ ] Ingen tekst blander matematisk sannhet med hva algoritmen klarte.
- [ ] Leseren kan følge trinnene uten å gjette hvor, hva eller i hvilken rekkefølge.
- [ ] Ordene er de samme som i appen og i resten av hjelpen.
- [ ] Innholdet virker uten skjermbilder, farge og mus.
- [ ] Ingen tekst fra NDLA, lærebøker, eksamener eller GeoGebra.

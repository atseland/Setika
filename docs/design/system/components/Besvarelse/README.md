Kode: ui/src/components/answers/AnswerPanel.tsx, ui/src/components/view/AdjustFigure.tsx, ui/src/styles/answers.css, ui/src/answers/answers.ts

# Besvarelse

Panelet til høyre for arbeidsområdet (`section.answer-panel`) som setter sammen svaret på den valgte oppgaven. Eleven slår det på og av med «Besvarelse» i oppgaveraden. Motoren regner ut alt (`answer_view`); panelet viser det og sender elevens valg. Panelet står ved siden av alle arbeidsområdene, er `min(400px, 42%)` bredt og har `linje`-kant til venstre.

- **Hode** (`.answer-head`): «Besvarelse» og en status (`.answer-status`): «Alle deloppgaver har svar» eller «Mangler svar: a), c)». Statusen står bare når oppgaven har deloppgaver.
- **Seksjon per deloppgave** (`.answer-section`, overskrift `b)`): radene fra CAS-loggen, figuren og svarfeltet. Brukeren har valgt alfabetisk rekkefølge for bokstavene fra CAS og regneark. «Endre navn» flytter også svaret og utsnittet. Rader uten merke samles i en første seksjon uten bokstav. En seksjon uten svar får merknaden «Mangler svar» (`.answer-missing`).
- **Rader** (`.answer-row`): radnummer i parentes (`.answer-nr`, med merket «3D» i `.tag3d` for rader fra 3D), inndata og svar (`.answer-math`), og en knapp til høyre (`.answer-toggle`, `aria-pressed`) som tar raden med (●) eller ut (○) av besvarelsen. En rad som er tatt ut, dempes (`.off`). En rad med feil viser «feil i raden» (`.answer-failed`) og blir ikke med i PDF-en. En post fra sannsynlighetspanelet er en vanlig rad her: «Binomisk(20, 0.3): P(X ≥ 8)» og svaret.
- **Figur** (`.answer-figure`): bildet av grafikken for deloppgaven, med knappen «Juster» som åpner en dialog der figuren flyttes (dra) og zoomes (rull eller knapper), med «Tilpass», «1:1» (like lange enheter vannrett og loddrett) og «Ferdig». Uten valgt utsnitt rammer figuren inn alle punkter, linjestykker og figurer; for funksjoner nullpunkter, topp og bunn, skjæringer mellom grafene, y-aksen (når den ikke drar rammen langt ut) og endene av definisjonsmengden, med litt luft. Funksjoner uten definisjonsmengde letes det i fra −10 til 10, uavhengig av grafikkvinduet. Samme regel som «Vis alt» i grafikkvinduet. Er aksene i grafikken ikke strukket, og innholdet ellers ville blitt en smal stripe (uten sirkler, kjeglesnitt, buer, mangekanter og vinkler), velger figuren ulik målestokk; ellers følger den grafikkens.
- **3D-figur** (`.answer-space`): bildet av de inkluderte 3D-radene for deloppgaven, med oppgavens kamera.
- **Ta med i besvarelsen** (`.answer-attachments`): to avkrysninger, «Regneark» og «Python-kode». Uten avkrysning kommer ingen av dem med i PDF-en.
- **Svarfelt** (`.answer-field`): en tekstboks per bokstav, «Skriv svaret ditt her …». Det som skrives, lagres av motoren. Avviser motoren det, står feilen under feltet (`.answer-error`, `role="alert"`).
- **Svar uten deloppgave** (`.answer-orphan`, `role="note"`): finnes svaret til en bokstav som ikke lenger har noe merke i loggen, vises det med «Slett». Slettingen kan angres fra beskjeden etterpå.
- **Tom tilstand:** «Ingen deloppgaver ennå. Skriv a) i CAS.»
- Mens «Forhåndsvis PDF» er på, er panelet `inert`.
- Se Deloppgavemerke for hvordan bokstavene lages og Levering for hva som kommer med i PDF-en.

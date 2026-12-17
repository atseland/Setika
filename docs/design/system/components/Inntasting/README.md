Kode: ui/src/components/math/DecimalSuggestion.tsx, ui/src/components/math/CompletionLayer.tsx, ui/src/styles/help.css, ui/src/components/math/Komponist.tsx, ui/src/components/cas/CasComposer.tsx, ui/src/components/math/MathField.tsx, ui/src/design/components.css

# Inntasting

**Desimalkomma i statistikk og summering (brukerens valg O1).** Under svaret står «Komma skiller tall.» med et klikkbart forslag til hele uttrykket. Mellomrom etter komma fjerner tvetydigheten. I CAS retter knappen samme rad. I kalkulatoren får den nye utregningen en egen linje i historikken.

Inntastingsfeltet nederst i paneler, med sendeknappen inne i feltet. Det samme mønsteret brukes i CAS-panelet (2D og 3D), kalkulatoren og når et Python-program venter på svar.

- Bruk `.komponist` (nederst i panelet, med `linje` over) med en `.etikett` over feltet: «Rad 5», «Regnestykke». I Python står etiketten bare for skjermleser. I CAS står «Ny deloppgave *d*)» (Alt+D) til høyre på samme linje (`.etikettrad`). Mens en beregning tar tid, står «Avbryt» (`.tekstknapp.kant.chip`) på samme plass.
- `.inntasting` har inndata og eventuelle ikonknapper (Matematisk tastatur, Kommandohjelp) foran `.sendknapp`. Kalkulatoren og Python skriver i `mono`.
- Matematisk tastatur har fanene 123, f(x), ABC og αβγ. Krøllparenteser finnes bare som tasten «Liste» `{▢}` i f(x)-fanen, som setter inn paret med markøren mellom (E48, stedfortrederens valg 2026-12-16): eleven skal ikke lese løse `{` og `}` som at krøllparenteser er påkrevd.
- I CAS er inndataen et mattefelt (`.mattefelt`, MathLive `<math-field>`): brøk, eksponent og rot vises som matte mens eleven skriver, med valgt matematikkskrift, 20px. MathLive skriver variablene som vanlige bokstaver. Med Lete Sans Math skråstiller nettleseren bokstavene i feltet. I svaret bruker MathML skriftens matematiske kursivtegn. Feltet har ingen egen fokusring, meny eller tastaturknapp; fokusringen er den på `.inntasting`. Feltet fyller hele bredden (minst 44px høyt), så et klikk til høyre for teksten gir også fokus. Markøren er `blekk`, og merkingen og boksen markøren står i, er tonet med `fokus` og `matte`.
- `.sendknapp` er en 44 px knapp med `radius-m` i `matte` med ↑. Navnet sier hva som skjer og hvilken tast som gjør det samme: «Regn ut (Enter)», «Send svaret (Enter)». Den er den eneste hovedknappen i visningen.
- Fokus på feltet gir `fokus`-kant, 1px tykkere kant (box-shadow) og 3px `fokus`-ring rundt hele `.inntasting` (også som klassen `.er-fokus`, satt av `Komponist`, så ringen står selv om vinduet ikke har tastaturfokus).
- Feil: `.er-feil` gir 2px `penn`-kant og `aria-invalid`. Meldingen står over feltet som et feilkort, med ikon og en forklaring i elevens ord.
- Over feltet i CAS står også neste-steg-knappene for det som er skrevet.
- Forslag mens du skriver vises som en liste rett over feltet (`role="listbox"`). Hver rad er én linje med bare navnet og formen (`.completion-label`, `mono`), uten type og beskrivelse (T2). Kommandoer, funksjoner og konstanter har en liten (i) (`.completion-info`, ikonet `info`) til høyre som åpner kommandohjelpen for forslaget ved klikk. Den er for mus og er ikke et eget kontrollelement (en knapp inne i et valg i listen er nestet, og axe avviser det); med tastaturet åpner F1 hjelpen for det valgte forslaget, og linjen under listen og skjermleserteksten sier det.

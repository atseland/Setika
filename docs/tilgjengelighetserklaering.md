# Tilgjengelighetserklæring for Setika

*Utkast, sist endret 2. januar 2027.*

Setika er et CAS- og matteprogram for 10. trinn og videregående skole. Erklæringen gjelder webappen på
https://cas.lektorseland.no/app/ og appen for macOS, Windows og Linux. De har samme grensesnitt.

## Status

**Delvis i samsvar med WCAG 2.1 på nivå A og AA.**

De automatiske testene finner ingen brudd. Vi skriver likevel «delvis», fordi deler av appen ikke er prøvd
med skjermleser, og fordi vi kjenner til svakhetene under.

## Kjente svakheter

| Hva | Hvem det gjelder | Hva du kan gjøre |
|---|---|---|
| Når en rad i CAS har en feil og du trykker Enter, kan feilmeldingen bli lest to ganger. | Skjermleser | Ingen ting går tapt. Meldingen kan leses på nytt fra feltet. |
| Sjeldne kommandoer leses som navnet og det som står i parentesen, ikke som en setning. Grensene i ∑ og ∫ kan få feil navn når formelen er limt inn. | Skjermleser | Les raden slik den er skrevet. |
| Bildet i utskriftsvisningen har bare en kort beskrivelse. | Skjermleser | Objektene står som tekst under bildet. |
| Mønster og form i stedet for farge gjelder ikke i bilder du eksporterer. | Fargeblinde | Gi objektene ulik strek eller navn før du eksporterer. |

Dette er ikke brudd på kravene, men greit å vite:

- Regnearket, grafikkfeltet og 3D må rulles i to retninger på smale skjermer. Kravet har unntak for slikt innhold.
- Velger du egne farger på objekter eller bakgrunn, kontrollerer ikke appen kontrasten. Fargene appen foreslår, har
  en kontrast på minst 4,5 : 1.

## Hva som er prøvd

Setika er vurdert av utvikleren selv, ikke av en uavhengig part.

- **Automatisk kontroll (axe)** av visningene, menyene og de vanlige dialogene i lyst og mørkt tema, også i
  eksamensprofilen. Landingssiden, hjelpen og skjemaet for tilbakemelding ble kontrollert 2. januar 2027.
- **Automatiske tester** av tastatur, synlig fokus, kontrast, størrelsen på knapper, forstørring ned til
  320 piksler bredde, økt tekstavstand, mønstre for fargeblinde og redusert bevegelse.
- **VoiceOver på macOS:** 19 automatiske prøver av CAS, glidere, feilmeldinger og innstillinger i appen.
- **NVDA på Windows:** CAS, formler og eksamensprofilen, i webappen og i appen for Windows, sist 28. desember 2026.

Dette er ikke prøvd:

- en full gjennomgang av et menneske som bruker skjermleser
- grafikkfeltet, regnearket, sannsynlighet, Python og de fleste dialogene med NVDA
- nynorsk og engelsk med skjermleser, og norsk stemme i NVDA
- JAWS på Windows og Orca på Linux
- økt tekstavstand i dialogene

## Meld fra om feil

Finner du noe som ikke er tilgjengelig, bruk skjemaet på https://cas.lektorseland.no/tilbakemelding/ eller skriv til
setika@lektorseland.no. Vi svarer innen 14 dager.

Er du ikke fornøyd med svaret, kan du melde fra til
[Tilsynet for universell utforming av ikt](https://www.uutilsynet.no/).

## Til skoler og skoleeiere

Plikten til å ha en tilgjengelighetserklæring ligger hos virksomheten som tar løsningen i bruk, ikke hos den som har
laget den. Offentlige skoler, og private skoler med rett til statstilskudd, må ta webappen med i sin egen erklæring
på uustatus.no. Dere kan bygge på teksten over. Se
[Tilsynets spørsmål og svar](https://www.uutilsynet.no/tilgjengelighetserklaering/ofte-stilte-sporsmal-om-tilgjengelighetserklaeringen/894)
og [forskriften om universell utforming av IKT](https://lovdata.no/forskrift/2013-06-21-732).

En oversikt over hvert krav i WCAG 2.1, og hva som støttes, står i [universell-utforming.md](universell-utforming.md).
Erklæringen oppdateres minst én gang i året.

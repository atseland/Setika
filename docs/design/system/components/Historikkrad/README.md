Kode: ui/src/components/cas/CalculatorPanel.tsx, ui/src/styles/calculator.css, ui/src/design/components.css

# Historikkrad

En rad i kalkulatorhistorikken. Hele raden er én knapp som setter inn svaret i feltet.

- Fra venstre: ans-pillen (`.nr`, 64px, `radnummer` i `blekk` (over 12:1 i begge temaer) på en svak tone av `blekk`), regnestykket i `matte` 22px (`.kalk-historikk .inn`) og svaret til høyre i 26px (`.kalk-historikk .svar`, begge i `ui/src/styles/calculator.css`).
- Eksakte svar får desimaltilnærmingen under i `blekk-dempet` («≈ 0.1172», også «→ x ≈ 1.414»; linjen har `data-approximate` når den vises med ≈).
- Et langt regnestykke eller svar holder seg i sin egen boks (#168), som i CAS-loggen: formelen brytes ved regnetegnene, og det som ikke kan brytes, som et langt tall, rulles sidelengs inne i boksen. Regnestykket får minst 40 % av raden; et svar som ikke får plass ved siden av, står på egen linje under, høyrestilt.
- Brøker er stablet (`.brok`), også i eksponenter.
- Det visuelle innholdet er `aria-hidden`. Knappen har et uttalt navn: «16 opphøyd i en halv er lik 4, ans1. Velg for å sette inn svaret.»
- Siste rad står nederst, rett over funksjonstastene, og får `papir`-bakgrunn.

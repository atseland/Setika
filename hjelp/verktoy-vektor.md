---
id: verktoy-vektor
type: verktøy
title: Verktøyene i Vektor
summary: Lag vektorer, enhetsvektorer og projeksjoner, og gjør om mellom punkt og vektor med klikk i Grafikk.
commands: Vektor, Enhetsvektor, Projeksjon, Punkt
---

Gruppa **Vektor** står i verktøylinja over **Grafikk**, med hurtigtasten `4`. Får ikke verktøylinja plass, for eksempel når **Brukerhjelp** er åpen eller vinduet er smalt, ligger den i **Konstruer**. Velg ▾ ved knappen for å se verktøyene. Hvert verktøy legger til en rad i **CAS** med kommandoen eleven ellers ville skrevet.

- **Vektor**: Klikk start og slutt. Kommando: [Vektor](kommando:Vektor).
- **Enhetsvektor**: Klikk en vektor. Kommando: [Enhetsvektor](kommando:Enhetsvektor).
- **Projeksjon**: Klikk vektoren som skal projiseres, så vektoren eller linjen den projiseres på. Kommando: [Projeksjon](kommando:Projeksjon).
- **Gjør om til punkt/vektor**: Klikk et punkt eller en vektor. Et punkt gir posisjonsvektoren, en vektor gir punktet den peker på fra origo. Kommando: [Vektor](kommando:Vektor), [Punkt](kommando:Punkt).

```cas
A = (1, 1)
→ A = (1, 1)
B = (4, 5)
→ B = (4, 5)
u = Vektor(A, B)
→ u = [3, 4]
Enhetsvektor(u)
→ v = [3/5, 4/5]
Projeksjon(u, [1, 0])
→ w = [3, 0]
Vektor(A)
→ u_1 = [1, 1]
Punkt(u)
→ C = (3, 4)
```

Lengde, skalarprodukt og vinkelen mellom to vektorer har ingen egen knapp. Skriv kommandoen i CAS, eller bruk **Vinkel** under **Mål**. Veiledningen [Regn med vektorer i planet](vektorer-planet.md) viser hvordan.

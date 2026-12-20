---
id: verktoy-vektor
type: verktøy
title: Verktøyene i Vektor
summary: Lag vektorer, enhetsvektorer og projeksjoner, og gjør om mellom punkt og vektor med klikk i Grafikk.
commands: Vektor, Enhetsvektor, Projeksjon, Punkt
---

Gruppa **Vektor** er den fjerde knappen i verktøylinja over **Grafikk**, med hurtigtasten `4`. Velg ▾ ved knappen for å se verktøyene. Hvert verktøy legger til en rad i **CAS** med kommandoen eleven ellers ville skrevet.

| Verktøy | Slik bruker du det | Kommando |
|---|---|---|
| **Vektor** | Klikk start og slutt. | [Vektor](kommando:Vektor) |
| **Enhetsvektor** | Klikk en vektor. | [Enhetsvektor](kommando:Enhetsvektor) |
| **Projeksjon** | Klikk vektoren som skal projiseres, så vektoren eller linjen den projiseres på. | [Projeksjon](kommando:Projeksjon) |
| **Gjør om til punkt/vektor** | Klikk et punkt eller en vektor. Et punkt gir posisjonsvektoren, en vektor gir punktet den peker på fra origo. | [Vektor](kommando:Vektor), [Punkt](kommando:Punkt) |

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

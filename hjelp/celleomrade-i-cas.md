---
id: celleomrade-i-cas
type: feilsøking
title: Celleområdet hører til regnearket
summary: Hvorfor CAS ikke leser celler som A1:B4, og hvordan du bruker dataene fra regnearket.
commands: RegLin
errors: cellRange, cas.cellNotNumber
---

Meldingen står i raden i stedet for et svar:

```cas
RegLin(A1:B4)
Feil: Celleområdet A1:B4 hører til regnearket, og CAS-radene leser ikke celler. Marker cellene i regnearket og velg Regresjon …, eller skriv dataene som en liste: data := {(1, 2), (2, 4)}.
```

**Årsak:** Celleadresser som `A1:B4` finnes bare i **Regneark**. En rad i **CAS** kan ikke lese dem.

**Gjør dette:** Velg én av to veier:

- Gjør regresjonen fra regnearket. Se [Lag en regresjon fra data i regnearket](regresjon-fra-regnearket.md).
- Skriv punktene rett inn i kommandoen i CAS:

```cas
RegLin((1, 2), (2, 4), (3, 5), (4, 8))
→ f(x) = 1.9*x
```

## En liste laget i regnearket

En liste du lager med **Lag liste** i regnearket, følger cellene. Mangler en av cellene et tall, får radene som bruker
listen, en feil som sier hvilken celle det er. Skriv et tall i cellen, eller lag listen på nytt uten den.

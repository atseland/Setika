---
id: celleomrade-i-cas
type: feilsøking
title: Celleområdet hører til regnearket
summary: Hvorfor CAS ikke leser celler som A1:B4, og hvordan du bruker dataene fra regnearket.
commands: RegLin
errors: cellRange, cas.cellNotNumber, cas.cellName, cas.cellLinked, cell.casName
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

## Navnet på én celle i en rad

I en CAS-rad er `B3` en bokstav, også når cellen B3 har et innhold. Raden regner med bokstaven, og merknaden under sier
at CAS ikke leser cellen. Skriv tallet i raden, eller lag en liste i regnearket med **Lag liste**.

Lager raden noe i grafikken, som `f(x) := A1*x`, følger grafen og radene under tallet i cellen A1. Merknaden under raden
sier det. Skriv tallet i raden hvis figuren ikke skal endre seg med cellen.

Det gjelder andre veien også: et tall du har definert i CAS, som `k := 100`, finnes ikke i regnearket. Skriv tallet i en
celle, og vis til cellen i formelen.

## En liste laget i regnearket

En liste du lager med **Lag liste** i regnearket, følger cellene. Mangler en av cellene et tall, får radene som bruker
listen, en feil som sier hvilken celle det er. Skriv et tall i cellen, eller lag listen på nytt uten den.

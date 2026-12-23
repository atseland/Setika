---
id: punkt-og-vektor
type: feilsøking
title: Regn med punkter og vektorer
summary: Feilmeldingene når et punkt brukes som et tall eller en vektor, og hva du skriver i stedet.
commands: Vektor, Midtpunkt
errors: cas.pointSum, cas.pointDifference, cas.pointDifferenceGeneral, cas.pointProduct, cas.pointOperation, cas.pointMidpoint, parse.pointPairName
---

Et punkt er et sted, ikke et tall eller en vektor. Setika regner ikke med punkter som om de var vektorer, og meldingen sier hva du skriver i stedet.

```cas
A = (1, 2)
→ A = (1, 2)
B = (4, 6)
→ B = (4, 6)
A + B
Feil: To punkter kan ikke legges sammen.
B - A
Feil: Skriv Vektor(A, B).
(4, 6) - (1, 2)
Feil: Bruk Vektor med startpunkt og sluttpunkt.
3A
Feil: Bruk Vektor(A) for å regne med posisjonsvektoren.
A + 2 (1, 1)
Feil: Bruk posisjonsvektoren til punktet.
(A + B)/2
Feil: Skriv Midtpunkt(A, B).
```

**Årsak:** Raden legger sammen to punkter, trekker et punkt fra et annet, ganger eller deler et punkt med et tall, eller bruker et punkt der det skal stå en vektor.

**Gjør dette:** Skriv vektorer med hakeparenteser, eller bruk `Vektor` og `Midtpunkt`:

```cas
Vektor(A, B)
→ u = [3, 4]
A + 2 [1, 1]
→ C = (3, 4)
Midtpunkt(A, B)
→ D = (5/2, 4)
```

Et punkt pluss en vektor gir et punkt. Se [Regn med vektorer i planet](vektorer-planet.md). I rommet gjelder det samme, se [Et tall ganger et punkt i rommet](punkt-ganger-tall.md).

To punktbokstaver etter hverandre er lengden av linjestykket, så `AB = …` gir en melding. Et navn får en verdi med `:=`:

```cas
AB = Vektor(A, B)
Feil: AB er lengden av linjestykket mellom punktene. Et navn får en verdi med «:=». Mente du AB := Vektor(A, B)?
AB := Vektor(A, B)
→ AB := [3, 4]
```

---
id: verktoy-punkt
type: verktøy
title: Verktøyene i Punkt
summary: Lag punkter, skjæringspunkter, midtpunkter og punkter på et objekt med klikk i Grafikk.
commands: Skjæring, Midtpunkt, Sentrum, PunktPå
---

Gruppa **Punkt** står i verktøylinja over **Grafikk**, med hurtigtasten `2`. Får ikke verktøylinja plass, for eksempel når **Brukerhjelp** er åpen eller vinduet er smalt, ligger den i **Konstruer**. Velg ▾ ved knappen for å se alle verktøyene i gruppa. Når et verktøy er valgt, står det øverst i **Grafikk** hva verktøyet venter på. `Esc` eller **Avbryt** stopper verktøyet.

Hvert verktøy legger til en rad i **CAS** med kommandoen det brukte. Du kan endre raden etterpå, eller skrive kommandoen selv.

## Punkt

Lager et punkt der du klikker.

1. Velg **Punkt**.
2. Klikk der punktet skal ligge. Klikker du på en linje, en sirkel eller en graf, blir punktet liggende på den.

Et klikk på et punkt som finnes fra før, lager ikke noe nytt. Du kan også skrive punktet i CAS:

```cas
A = (1, 2)
→ A = (1, 2)
```

## Skjæringspunkt

Lager skjæringspunktene mellom to objekter.

1. Velg **Skjæringspunkt**.
2. Klikk i krysset mellom to kurver. Eller klikk på den ene kurven og så på den andre; da lages alle skjæringspunktene mellom dem.

Raden i CAS bruker kommandoen Skjæring:

```cas
f(x) := x^2 - 4
→ f(x) = x^2 - 4
g(x) := x + 2
→ g(x) = x + 2
Skjæring(f, g)
→ A = (-2, 0)
→ B = (3, 5)
```

Veiledningen [Finn skjæringspunktet mellom to grafer](skjaering-to-grafer.md) viser hele fremgangsmåten.

## Midtpunkt

Lager midtpunktet mellom to punkter, på et linjestykke, eller sentrum i en sirkel.

1. Velg **Midtpunkt**.
2. Klikk to punkter, eller klikk ett linjestykke eller én sirkel.

```cas
A = (0, 0)
→ A = (0, 0)
B = (4, 2)
→ B = (4, 2)
Midtpunkt(A, B)
→ C = (2, 1)
```

## Punkt på objekt

Lager et punkt som ligger fast på en linje, en sirkel, en mangekant eller en graf. Du kan dra punktet langs objektet.

1. Velg **Punkt på objekt**.
2. Klikk på objektet.

Raden i CAS bruker kommandoen [PunktPå](kommando:PunktPå).

## Når objektene flyttes

Et skjæringspunkt og et midtpunkt følger med når objektene de bygger på, flyttes. Et punkt på et objekt blir liggende på objektet.

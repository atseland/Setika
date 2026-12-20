---
id: skjaering-to-grafer
type: veiledning
title: Finn skjæringspunktet mellom to grafer
summary: Definer to funksjoner, og finn punktene der grafene møtes med Skjæring.
commands: Skjæring, Løs
---

Du trenger to funksjoner. Skriv dem i **CAS** med `:=`, så tegnes grafene i **Grafikk**.

1. Skriv den første funksjonen i en tom rad, og trykk `Enter`.
2. Skriv den andre funksjonen i neste rad, og trykk `Enter`.
3. Skriv `Skjæring(f, g)` med navnene på de to funksjonene, og trykk `Enter`.

```cas
f(x) := x^2 - 4
→ f(x) = x^2 - 4
g(x) := x + 2
→ g(x) = x + 2
Skjæring(f, g)
→ A = (-2, 0)
→ B = (3, 5)
```

**Svar:** Skjæring gir ett punkt per skjæringspunkt, med koordinatene. Punktene tegnes i **Grafikk** og følger med hvis du endrer en av funksjonene. Her finner Setika punktene eksakt. Kan de bare finnes ved et numerisk søk, leter Setika i utsnittet, og punktene står med ≈ og en merknad om at det kan finnes flere.

## Med verktøylinja

Velg **Skjæring** i gruppa **Graf**, klikk den ene grafen og så den andre. Setika skriver raden `Skjæring(f, g)` i CAS for deg. Klikker du y-aksen og en graf, gir verktøyet skjæringspunktet med y-aksen.

## Når du bare trenger x-verdiene

Sett funksjonsuttrykkene lik hverandre i Løs. Da får du x-verdiene, ikke punktene:

```cas
Løs(f(x) = g(x))
→ x = -2 ∨ x = 3
```

## Når grafene ikke møtes

Finner Skjæring ikke noe punkt, står det en melding i raden i stedet for et svar. Se [Objektene skjærer ikke hverandre](skjaerer-ikke.md).

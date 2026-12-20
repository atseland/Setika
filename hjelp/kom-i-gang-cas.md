---
id: kom-i-gang-cas
type: kom-i-gang
title: Kom i gang med CAS
summary: Skriv en rad i CAS, regn den ut, og bruk svaret videre i nye rader.
commands: Løs, Faktoriser
---

**CAS** regner med symboler: likninger, funksjoner, deriverte og integraler. Du finner det i fanen **2D** øverst.

## Regn ut en rad

1. Skriv i feltet nederst i **CAS**.
2. Trykk `Enter`.

Svaret står under inntastingen i samme rad:

```cas
Løs(x^2 = 4)
→ x = -2 ∨ x = 2
```

Tegnet foran svaret sier hva slags svar det er: `=` foran et eksakt svar, og `→` foran løsninger og definisjoner. Et desimaltall står uten tegn foran; knappen til høyre i raden viser da ≈. Se [Eksakt og tilnærmet svar](eksakt-og-tilnaermet.md).

## Bruk et svar videre

Klikk på radnummeret til venstre for å sette inn `$1` for rad 1. `$1` følger svaret hvis du endrer rad 1. `Shift`-klikk setter inn `#1`, som kopierer svaret slik det er nå.

```cas
x^2 - 4x + 3
= x^2 - 4*x + 3
Faktoriser($1)
= (x - 3)*(x - 1)
Løs($1 = 0)
→ x = 1 ∨ x = 3
```

## Taster

| Tast | Gjør |
|---|---|
| `Enter` | regner ut |
| `Ctrl+Enter` (`⌘+Enter` på Mac) | gir desimaltall |
| `Alt+Enter` | beholder inntastingen |
| pil opp og ned | bytter rad |

Når du har skrevet noe i feltet, står hjelpeknappene Løs, Faktoriser og Integral over det. Under **Flere** finner du flere kommandoer.

## Neste steg

- [Definer en funksjon og regn ut verdier](definer-funksjon.md)
- [Løs en andregradslikning](andregradslikning.md)
- [Gangetegn, og når du må skrive *](gangetegn.md)

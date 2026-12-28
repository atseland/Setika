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

Tegnet foran svaret sier hva slags svar det er: `=` foran et eksakt svar, og `→` foran løsninger og definisjoner. Et avrundet svar har `≈` i svaret, for eksempel `≈ 1.414` eller `→ a ≈ 1.235`. Se [Eksakt og tilnærmet svar](eksakt-og-tilnaermet.md).

## Parenteser

Når du skriver `(`, setter feltet inn `)` og lar markøren stå mellom dem. Skriv innholdet, og skriv `)` for å gå ut av parentesen. Trykker du Backspace i en tom parentes, slettes begge tegnene. Markerer du noe og skriver `(`, får det parentes rundt seg. Står markøren rett foran noe du har skrevet, settes bare `(` inn, og du skriver `)` selv der parentesen skal slutte.

## Bruk et svar videre

Klikk på radnummeret til venstre for å sette inn `$2` for rad 2. `$2` følger svaret hvis du endrer rad 2. `Shift`-klikk setter inn `#2`, som kopierer svaret slik det er nå. Slettes rad 2, står `$2` som du skrev det, og raden sier at raden den viste til, er slettet.

```cas
x^2 - 4x + 3
= x^2 - 4*x + 3
Faktoriser($2)
= (x - 3)*(x - 1)
Løs($2 = 0)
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

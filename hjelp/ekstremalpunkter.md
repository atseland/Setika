---
id: ekstremalpunkter
type: veiledning
title: Finn topp-, bunn- og vendepunkter med CAS
summary: Finn ekstremalpunktene og vendepunktene til en funksjon med Ekstremalpunkt og Vendepunkt.
commands: Ekstremalpunkt, Toppunkt, Bunnpunkt, Vendepunkt
---

Du trenger en oppgave der **CAS** er åpent, og en funksjon som er definert, se [Definer en funksjon](definer-funksjon.md).

1. Skriv `Ekstremalpunkt(f)` i en tom rad.
2. Trykk `Enter`.

**Svar:** Raden sier hvilke punkter som er toppunkter og hvilke som er bunnpunkter. Punktene får navn (A, B, …) og vises i **Grafikk**:

```cas
f(x) := x^3 - 6x^2 + 9x
→ f(x) = x^3 - 6*x^2 + 9*x
Ekstremalpunkt(f)
→ {Toppunkt = (1, 4), Bunnpunkt = (3, 0)}
→ A = (1, 4)
→ B = (3, 0)
```

Toppunkt og Bunnpunkt gir bare den ene sorten:

```cas
f(x) := x^3 - 6x^2 + 9x
→ f(x) = x^3 - 6*x^2 + 9*x
Toppunkt(f)
= {(1, 4)}
Bunnpunkt(f)
= {(3, 0)}
```

## Vendepunkter

```cas
f(x) := x^3 - 6x^2 + 9x
→ f(x) = x^3 - 6*x^2 + 9*x
Vendepunkt(f)
= {(2, 2)}
```

## Når funksjonen har en definisjonsmengde

Har funksjonen en definisjonsmengde, kan svaret være funnet numerisk. Da står det en merknad under. Endepunktene i intervallet er ikke med i svaret:

```cas
f(x) := x^3 - 6x^2 + 9x, 0 <= x <= 5
→ f(x) = x^3 - 6*x^2 + 9*x, 0 <= x <= 5
Ekstremalpunkt(f)
→ {Toppunkt = (1, 4), Bunnpunkt = (3, 0)}
→ A = (1, 4)
→ B = (3, 0)
Merknad: Funnet numerisk. Det kan finnes flere punkter; sjekk med grafen.
```

Alle skrivemåtene står i kommandooppslagene for [Ekstremalpunkt](kommando:Ekstremalpunkt) og [Vendepunkt](kommando:Vendepunkt).

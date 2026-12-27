---
id: ekstremalpunkter
type: veiledning
title: Finn topp-, bunn- og vendepunkter med CAS
summary: Finn ekstremalpunktene og vendepunktene til en funksjon med Ekstremalpunkt og Vendepunkt.
commands: Ekstremalpunkt, Toppunkt, Bunnpunkt, Vendepunkt, Maks, Min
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

Toppunkt og Bunnpunkt gir bare den ene sorten. Med et navn foran er navnet punktet, og du kan regne med det, når funksjonen er definert (`f(x) := …`) og har endelig mange slike punkter. Har den flere, får det første fra venstre navnet, og de andre får neste ledige navn:

```cas
T = Toppunkt(f)
= {(1, 4)}
→ T = (1, 4)
x(T)
= 1
Bunnpunkt(f)
= {(3, 0)}
→ C = (3, 0)
```

Med et nummer velger du ett av punktene: `Toppunkt(f, 2)` er det andre toppunktet fra venstre.

## Vendepunkter

```cas
V = Vendepunkt(f)
= {(2, 2)}
→ V = (2, 2)
```

## Når funksjonen har en definisjonsmengde

Har funksjonen en definisjonsmengde, gjelder svaret bare i den. Endepunktene i intervallet er ikke med i svaret. Kan punktene bare finnes numerisk, står det en merknad under. Her heter funksjonen $g$, fordi $f$ alt er definert:

```cas
g(x) := x^3 - 6x^2 + 9x, 0 <= x <= 5
→ g(x) = x^3 - 6*x^2 + 9*x, 0 <= x <= 5
Ekstremalpunkt(g)
→ {Toppunkt = (1, 4), Bunnpunkt = (3, 0)}
→ D = (1, 4)
→ E = (3, 0)
```

Den største og minste verdien i definisjonsmengden gir Maks og Min. Endepunktene er med, så svaret kan være en annen verdi enn i toppunktet eller bunnpunktet:

```cas
Maks(g)
= 20
Min(g)
= 0
```

Med verktøyene i **Graf** finner du punktene med klikk på grafen, se [Finn nullpunkter og ekstremalpunkter med verktøyene i Graf](nullpunkter-ekstremalpunkter.md). Alle skrivemåtene står i kommandooppslagene for [Ekstremalpunkt](kommando:Ekstremalpunkt), [Vendepunkt](kommando:Vendepunkt), [Maks](kommando:Maks) og [Min](kommando:Min).

---
id: verktoy-graf
type: verktøy
title: Verktøyene i Graf
summary: Finn nullpunkter, ekstremalpunkter, vendepunkter, skjæringspunkter og tangenter til en graf, og lag en verditabell.
commands: Nullpunkt, Ekstremalpunkt, Vendepunkt, Skjæring, SkjæringYAkse, Tangent, PunktPå
---

Gruppa **Graf** står i verktøylinja etter **Mål**. Velg ▾ ved knappen for å se verktøyene. De virker på en funksjon, en linje eller en likning. Hvert verktøy unntatt **Verditabell** legger til en ny rad i **CAS** med kommandoen.

Har du klikket en graf først, brukes den med en gang. Ellers står det «Velg en funksjon», og du klikker grafen eller funksjonsraden. `Esc` stopper verktøyet.

| Verktøy | Slik bruker du det | Raden i CAS |
|---|---|---|
| **Nullpunkter** | Velg en funksjon. | `Nullpunkt(f)` |
| **Ekstremalpunkt** | Velg en funksjon. | `Ekstremalpunkt(f)` |
| **Vendepunkt** | Velg en funksjon. | `Vendepunkt(f)` |
| **Skjæring** | Velg en funksjon, så den andre grafen eller funksjonsraden. Klikk y-aksen i stedet for den andre grafen for å få skjæringen med y-aksen. | `Skjæring(f, g)` eller `SkjæringYAkse(f)` |
| **Tangent** | Klikk på grafen der tangenten skal gå. | `A := PunktPå(f, 1)` og `g := Tangent(A, f)` |
| **Verditabell** | Åpner **Verditabell** for funksjonene i CAS. | |

```cas
f(x) := x^3 - 3x
→ f(x) = x^3 - 3*x
Nullpunkt(f)
→ x = -sqrt(3) ∨ x = 0 ∨ x = sqrt(3)
→ A = (-sqrt(3), 0)
≈ A = (-1.732050808, 0)
→ B = (0, 0)
→ C = (sqrt(3), 0)
≈ C = (1.732050808, 0)
Ekstremalpunkt(f)
→ {Toppunkt = (-1, 2), Bunnpunkt = (1, -2)}
→ D = (-1, 2)
→ E = (1, -2)
Vendepunkt(f)
= {(0, 0)}
```

**Tangent** lager et punkt på grafen der du klikket, og tangenten i punktet. Du kan også skrive tangenten i et gitt x i CAS:

```cas
f(x) := x^2 - 2x
→ f(x) = x^2 - 2*x
Tangent(3, f)
→ g: y = 4*x - 9
```

Veiledningene [Finn nullpunkter og ekstremalpunkter](nullpunkter-ekstremalpunkter.md) og [Finn skjæringspunktet mellom to grafer](skjaering-to-grafer.md) viser hele fremgangsmåten.

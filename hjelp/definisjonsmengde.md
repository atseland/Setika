---
id: definisjonsmengde
type: begrep
title: Definisjonsmengde
summary: Hva definisjonsmengden til en funksjon er, og hva den endrer i grafen og svarene.
commands: Maks, Min, Ekstremalpunkt, Integral
errors: cas.undefinedAt, cas.outsideDomain, cas.integralOutsideDomain, cas.integralDomainBounds, list.extremeDomain
---

Definisjonsmengden er x-verdiene funksjonen gjelder for. I Setika står den som en ulikhet etter et komma i definisjonen, som `f(x) := 2x + 1, 0 <= x <= 5`. Hvordan du gir en funksjon en definisjonsmengde, står i [Tegn en graf med definisjonsmengde](graf-definisjonsmengde.md).

## Hva den endrer

Grafen tegnes bare i definisjonsmengden. Utenfor den har funksjonen ingen verdi:

```cas
f(x) := 2x + 1, 0 <= x <= 5
→ f(x) = 2*x + 1, 0 <= x <= 5
f(7)
Feil: Ikke definert for x = 7.
```

Maks og Min gir største og minste verdi i definisjonsmengden, også i endepunktene:

```cas
g(x) := x^3 - 6x^2 + 9x, 0 <= x <= 5
→ g(x) = x^3 - 6*x^2 + 9*x, 0 <= x <= 5
Maks(g)
= 20
Min(g)
= 0
```

Nullpunkt og Ekstremalpunkt gir bare punktene i definisjonsmengden, og endepunktene regnes ikke som ekstremalpunkter.

Et bestemt integral må ha grensene i definisjonsmengden. Er en grense en bokstav, får svaret definisjonsmengden til funksjonen som grenser for bokstaven. Maks og Min med flere ledd sammenligner leddene uten mengden, så de gir en feilmelding når en funksjon i leddene har en definisjonsmengde:

```cas
u(x) := 2x, 0 <= x <= 1
→ u(x) = 2*x, 0 <= x <= 1
Integral(u; 0, 1)
= 1
Integral(u; 0, 2)
Feil: Integralet er ikke definert: intervallet går utenfor definisjonsmengden til funksjonen.
A(t) := Integral(u; 0, t)
→ A(t) = t^2, 0 <= t <= 1
Maks(u(x), x)
Feil: «Maks» med flere ledd tar ikke med definisjonsmengden til funksjonene i leddene, så svaret kunne gjelde utenfor mengden.
```

En funksjon eller et uttrykk som bygger på en funksjon med definisjonsmengde, får mengden med. Grense, Taylor, Bytt og trappesummene regner bare i definisjonsmengden. Setter du inn et uttrykk i funksjonen, regnes mengden om. Kan mengden ikke føres med, for eksempel i `u(sin(x))`, i en likning som `y = u(x)` eller i et navn uten variabel som `c := u(t)`, gir raden en feilmelding:

```cas
v(x) := u(x - 1)
→ v(x) = 2*x - 2, 1 <= x <= 2
v(3)
Feil: Ikke definert for x = 3.
u(x^2)
→ 2*x^2, -1 <= x <= 1
Deriver(u)
→ 2, 0 <= x <= 1
Grense(u(x); x, 2)
Feil: Ikke definert for x = 2.
```

## Uten definisjonsmengde

Uten definisjonsmengde gjelder funksjonen for alle x der uttrykket har en verdi. `f(0)` for $f(x) = \frac{1}{x}$ gir derfor feilmeldingen «Ikke definert for x = 0.».

Setika regner med reelle tall. Et tall der uttrykket ikke har en reell verdi, gir derfor en feilmelding, ikke et komplekst tall:

```cas
h(x) := sqrt(x)
→ h(x) = sqrt(x)
h(-4)
Feil: Ikke definert for x = −4.
ln(-1)
Feil: ln(−1) er ikke definert: tallet ligger utenfor definisjonsmengden.
```

Skriver du `i` selv, eller bruker raden et navn med `i` i verdien (som `w := 2 + i`), regner raden med komplekse tall.

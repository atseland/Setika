---
id: verktoy-glider
type: verktøy
title: Glider
summary: Lag en glider for et tall og se hvordan grafen og konstruksjonen endrer seg når du drar.
commands: SettVerdi
---

En glider er et tall du kan dra mellom to grenser. Grafer og objekter som bruker tallet, følger med.

## Fra CAS

Skriv en funksjon eller et objekt med et navn som ikke er definert, for eksempel `a`:

```cas
f(x) := a x^2
→ f(x) = a*x^2
```

Under svaret står knappen «Lag glider a». Velg knappen, eller trykk `Skift+Enter` i feltet. Uten en verdi for $a$ kan grafen ikke tegnes: velger du øyet, sier raden at grafen ikke kan vises fordi $a$ ikke er definert. Glideren står under raden med verdien 1. Dra den, så endres grafen til $f$. En funksjon, et punkt eller et tall du lager under med $f$, som `g(x) := f(x) + 1`, `P := (1, f(1))` eller `f(2)`, viser tallet og følger glideren. Det gjør også kommandoer som gir et tall eller punkter, som `Integral(f(x); 0, 1)`, `Nullpunkt(f)` og `Ekstremalpunkt(f)`. Får grafen flere nullpunkter eller skjæringspunkter mens du drar, kommer de også med. Andre rader under, som `a + 1`, `Integral(f)` og `Løs(f(x) = 0)`, bruker fortsatt $a$, ikke tallet. Blir en slik rad udefinert for verdien glideren står på, som `f(x)/f(x)` når glideren står på 0, sier raden at den ikke er definert. Har to rader over hver sin glider $a$, og en rad under bruker begge uten å kunne regne med tallene, sier raden at det ikke er sikkert hvilken $a$ som menes. En $a$ du skriver selv i en rad under, er et annet navn enn glideren: `f(1) - a` gir `2 - a` når glideren står på 2. Kan raden ikke holde dem atskilt, som `Løs(f(x) = a)`, sier den at $a$ er både en glider og et fritt navn, og du kan bruke et annet navn. Det samme gjelder en funksjon med $a$ som variabel, som `h(a) := f(a) + a`: skriv `h(u) := f(u) + u`. Definerer du $a$ selv under, som `a := 5`, er det også et annet navn enn glideren: `f(1) + a` gir 7, mens `f(x)` sier at $a$ er både en glider og et fritt navn. **Intervall og steg** ved glideren endrer **Minste verdi**, **Største verdi** og **Steg**.

Det samme gjelder et tall i en konstruksjon, som radiusen i `Sirkel((0, 0), r)` eller `Kule((0, 0, 0), r)`, vinkelen i `Roter(A, (0, 0), v)`, faktoren i `Skaler(A, (0, 0), k)`, parameteren i `PunktPå(f, b)` og retningen i `PunktIAvstand(A, 2, v)`. Raden har ingen svarlinje, og under raden står knappen «Lag glider r». Er `r` definert i en rad over (`r := 3`), bruker sirkelen det tallet og følger med når du endrer det. En rad under teller ikke.

## Med verktøyet

1. Velg **Alle verktøy** (`Alt+V`).
2. Velg **Glider** under **Annet**.
3. Klikk i **Grafikk** der glideren skal stå.

Glideren starter på 1, går fra -5 til 5 og har steg 0.1.

Et punkt laget med glideren, som `PunktPå(f, α)`, følger glideren når du drar den. Selve punktet kan du ikke dra; dra glideren. Nummeret på en løsning, et antall og grensene i et søk tar et fast tall: `Skjæring(f, g, α)` og `RegulærMangekant(A, B, α)` sier at tallet ikke kan være en glider.

Et tall definert i CAS, som `a = 2`, er ikke en glider. Det gir et fast tall i resten av radene.

[SettVerdi](kommando:SettVerdi) gir glideren en ny verdi fra CAS: `SettVerdi(α, 3)`. Raden har ingen svarlinje. Et tall definert i CAS må vises i **Grafikk** (øyet) før det er en glider som kan settes.

## Slette tallet

Slettes raden `a := 2`, står radene som bruker $a$. `f(x) := a x^2` viser igjen $a$ i stedet for 2, og grafen forsvinner fra **Grafikk**. Definerer du $a$ på nytt i en rad over, tegnes grafen igjen. Slettes raden til en funksjon eller et punkt, slettes også radene som tegner noe med den. **Angre** gir alt tilbake.

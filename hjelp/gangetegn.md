---
id: gangetegn
type: begrep
title: Gangetegn, og når du må skrive *
summary: Hvor Setika leser ganging uten tegn, og hvor du må skrive * mellom faktorene.
commands: Utvid
errors: parse.notAFunction, parse.spacedProduct, parse.product, parse.functionPower, parse.inverseNotation, parse.inverseCall, parse.inverseAlone
---

Ganging uten tegn er lov der det bare kan bety én ting. Der Setika ellers måtte gjette, må du skrive `*`.

Uten tegn går det med et tall foran en bokstav eller en parentes, mellom to parenteser, med π eller e, og med én bokstav foran x eller y:

```cas
Utvid(2(x + 1))
= 2*x + 2
Utvid((x + 1)(x - 1))
= x^2 - 1
Utvid(2πr)
= 2*π*r
Utvid(xy)
= x*y
```

## Et navn foran en parentes

Et navn rett foran en parentes leses som et funksjonskall. Er navnet ikke en funksjon, gir raden en feil, og du må skrive `*`:

```cas
Utvid(p(1 - p))
Feil: p er ikke en funksjon. Mente du p*(1 - p)?
Utvid(p*(1 - p))
= p - p^2
```

Det gjelder også `x` og andre enkeltbokstaver: skriv `3x*(x - 2)`, ikke `3x(x - 2)`. En funksjon du har definert, som `f(x) := x^2`, kan du kalle med `f(3)`.

En potens av funksjonsverdien står etter parentesen, og den inverse funksjonen er `Invers(f)`. `f^(-1)` alene kan også bety én delt på `f`, og leses ikke:

```cas
f(x) := 2x + 1
→ f(x) = 2*x + 1
f^2(3)
Feil: En potens av f(…) står etter parentesen. Mente du f(3)^2?
f(3)^2
= 49
f^(-1)
Feil: f^(-1) kan bety to ting. Skriv Invers(f) for den inverse funksjonen, eller 1/f(x) for én delt på f.
```

Det samme gjelder innebygde funksjoner som `ln`. Bare de trigonometriske har skrivemåten: `sin^(-1)(x)` er `asin(x)`.

```cas
ln^(-1)(x)
Feil: ln^(-1) leses ikke. Mente du den inverse funksjonen, Invers(ln(x))?
Invers(ln(x))
→ e^x
```

## To bokstaver

To bokstaver uten tegn mellom, som `ab`, leses som ett navn. Et mellomrom er heller ikke et gangetegn:

```cas
Utvid(ab)
Feil: Ukjent navn ab. Mente du a*b?
Utvid(a b)
Feil: Mellomrom er ikke gangetegn i a b. Mente du a*b?
```

Under feilen står en knapp med forslaget. Velg den for å rette raden, eller skriv `*` selv. Hva feilmeldingene betyr, står i [Mente du … med *?](mangler-gangetegn.md).

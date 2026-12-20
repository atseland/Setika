---
id: integral-feil
type: feilsøking
title: Integralet kan ikke regnes ut
summary: Feilene når Integral ikke finner en antiderivert, eller integralet divergerer.
commands: Integral
errors: cas.cannotIntegrate, cas.divergentIntegral
---

## Ingen antiderivert

```cas
Integral(e^(x^2))
Feil: Fant ingen antiderivert med de metodene som er støttet. Et bestemt integral, med tall som grenser, kan ofte regnes ut likevel.
```

**Årsak:** Mange funksjoner har ingen antiderivert som kan skrives med vanlige funksjoner.

**Gjør dette:** Hvis du trenger et bestemt integral, skriver du grensene. Svaret er da et desimaltall:

```cas
Integral(e^(x^2); x, 0, 1)
≈ 1.463
```

## Integralet divergerer

```cas
Integral(1/x; x, 0, 1)
Feil: Integralet er uegentlig eller divergerer i intervallet.
```

**Årsak:** Funksjonen går mot uendelig i intervallet, og Setika fant ingen endelig verdi for integralet.

**Gjør dette:** Sjekk grensene og grafen. Velg et intervall der funksjonen har en verdi i hvert punkt.

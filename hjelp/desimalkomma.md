---
id: desimalkomma
type: feilsøking
title: Bruk punktum som desimaltegn
summary: Feilen når et desimaltall er skrevet med komma.
commands: Løs
errors: decimalComma
---

Meldingen står i raden i stedet for et svar:

```cas
2,5 + 1
Feil: Bruk punktum som desimaltegn: 2.5
```

**Årsak:** Setika bruker alltid punktum som desimaltegn. Komma skiller to ting fra hverandre, for eksempel to likninger i Løs.

**Gjør dette:** Velg knappen under feilen, eller skriv punktum i tallet, og trykk `Enter`.

```cas
2.5 + 1
= 3.5
```

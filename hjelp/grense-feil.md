---
id: grense-feil
type: feilsøking
title: Grenseverdien finnes ikke
summary: Feilen når Grense ikke finner noen grenseverdi.
commands: Grense
errors: cas.noLimit
---

Meldingen står i raden i stedet for et svar:

```cas
Grense(1/x; x, 0)
Feil: Grenseverdien finnes ikke, eller kunne ikke bestemmes.
```

**Årsak:** Ofte er grenseverdiene fra venstre og fra høyre ulike. Da finnes ikke grenseverdien. Meldingen kommer også når Setika ikke klarer å bestemme den.

**Gjør dette:** Regn ut grenseverdien fra hver side. Skriv `+` for høyre og `-` for venstre:

```cas
Grense(1/x; x, 0, +)
= ∞
Grense(1/x; x, 0, -)
= -∞
```

Er de to like, er det grenseverdien. Se [Finn en grenseverdi](grenseverdi.md).

---
id: differensiallikning
type: veiledning
title: Løs en differensiallikning i CAS
summary: Løs en differensiallikning med LøsODE, med eller uten startverdier.
commands: LøsODE
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv likningen inne i `LøsODE( )` i en tom rad. Skriv $y'$ som `y'` og $y''$ som `y''`.
2. Hvis du har startverdier, skriver du dem etter et komma, for eksempel `y(0) = 3`.
3. Trykk `Enter`.

**Svar:** Med startverdi får du én løsning:

```cas
LøsODE(y' = 2y, y(0) = 3)
→ y = 3*e^(2*x)
```

Uten startverdi får du den generelle løsningen med konstanten `C_1`. Den har ingen graf:

```cas
LøsODE(y' = 2y)
→ y = C_1*e^(2*x)
Merknad: Den generelle løsningen har konstanter (C_1, C_2) og ingen graf. Gi en startverdi for å tegne den, for eksempel LøsODE(y' = 2y, y(0) = 1).
```

## Andre orden

En andreordens likning trenger to startverdier, for $y$ og for $y'$:

```cas
LøsODE(y'' + y = 0, y(0) = 0, y'(0) = 1)
→ y = sin(x)
```

Alle skrivemåtene står i [kommandooppslaget for LøsODE](kommando:LøsODE).

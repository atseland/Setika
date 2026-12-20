---
id: rommet-i-planet
type: feilsøking
title: Uttrykk i rommet i 2D
summary: Feilmeldingene når et punkt eller en vektor med tre koordinater skrives i 2D.
errors: plane.spaceValue, plane.spaceVector
---

Et punkt eller en vektor med tre koordinater hører til rommet. I fanen **2D** gir raden en feil:

```cas
P = (1, 2, 3)
Feil: Dette er et uttrykk i rommet.
u = [1, 2, 3]
Feil: En vektor med tre koordinater hører til 3D.
```

**Årsak:** **Grafikk** er planet. Det samme gjelder plan, kuler og legemer.

**Gjør dette:** Velg fanen **3D**, og skriv raden der. Se [Kom i gang med 3D-grafikk](3d-grafikk.md).

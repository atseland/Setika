---
id: ugyldige-parametre-i-fordelingen
type: feilsøking
title: Ugyldige parametre i en fordeling
summary: Hva meldingene om parametre og antall argumenter i sannsynlighetskommandoene betyr.
commands: InversNormal, Binomisk
errors: prob.commandParameters, prob.p, prob.commandArity
---

Meldingen står i raden i stedet for et svar:

```cas
InversNormal(0, 1, 95)
Feil: InversNormal har ugyldige parametre: antall og trekk er ikke-negative heltall, sannsynligheten ligger mellom 0 og 1, standardavviket er større enn 0, og frihetsgradene er positive.
```

**Årsak:** Ett av tallene passer ikke til fordelingen. Meldingen lister kravene til alle fordelingene, så sjekk det som gjelder kommandoen du bruker. Ofte er en sannsynlighet skrevet i prosent, som 95 i stedet for 0.95.

**Gjør dette:** Skriv sannsynligheten som et desimaltall fra 0 til 1:

```cas
InversNormal(0, 1, 0.95)
≈ 1.645
```

## Når meldingen nevner p

Binomisk sier mer presist hva som er galt:

```cas
Binomisk(10, 1.2, 3)
Feil: p må være et tall fra 0 til 1.
```

## Når antallet argumenter er feil

```cas
Binomisk(20, 0.3, 4, sann, 1)
Feil: Binomisk har feil antall argumenter: parametrene til fordelingen, verdien, og eventuelt sann eller usann for kumulativ.
```

Etter verdien kan det bare stå `sann` eller `usann`. Hvis du vil ha sannsynligheten for et intervall, trekk to kumulative sannsynligheter fra hverandre. Se [Regn ut binomiske sannsynligheter](binomisk-fordeling.md).

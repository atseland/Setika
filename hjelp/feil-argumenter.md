---
id: feil-argumenter
type: feilsøking
title: Kommandoen forventer andre argumenter
summary: Feilmeldingen når en geometrikommando får feil antall eller feil slags argumenter.
commands: Sirkel, Midtpunkt, Mangekant
errors: geo.arguments
---

Meldingen sier hva kommandoen forventer, og hva den fikk:

```cas
A = (1, 2)
→ A = (1, 2)
Sirkel(A)
Feil: «Sirkel» forventer et sentrum og et punkt, et sentrum og en radius, eller tre punkter, fikk ett argument.
Midtpunkt(A)
Feil: «Midtpunkt» forventer to punkter, et linjestykke eller en sirkel, fikk «A», som er et punkt.
Mangekant((0, 0), (1, 0))
Feil: «Mangekant» forventer minst tre punkter, fikk 2 argumenter.
```

**Årsak:** Et argument mangler, det er for mange, eller et argument er av feil slag.

**Gjør dette:** Skriv argumentene meldingen nevner. Skrivemåtene står i oppslaget for kommandoen, for eksempel [Sirkel](kommando:Sirkel). Begynner du å skrive kommandonavnet i CAS, foreslår feltet skrivemåtene.

```cas
A = (1, 2)
→ A = (1, 2)
Sirkel(A, 3)
→ c: (x - 1)^2 + (y - 2)^2 = 9
```

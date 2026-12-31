---
id: feil-argumenter
type: feilsøking
title: Kommandoen forventer andre argumenter
summary: Feilmeldingen når en kommando får feil antall eller feil slags argumenter.
commands: Sirkel, Midtpunkt, Mangekant, Lengde
errors: geo.arguments, arity, cas.usage, parse.missingArgument
---

Meldingen sier hva kommandoen forventer, og hva den fikk:

```cas
A = (1, 2)
→ A = (1, 2)
Sirkel(A)
Feil: «Sirkel» forventer et sentrum og et punkt, et sentrum og en radius, eller tre punkter, fikk ett argument.
Midtpunkt(A)
Feil: «Midtpunkt» forventer to punkter, et linjestykke, en sirkel eller en bue, fikk «A», som er et punkt.
Mangekant((0, 0), (1, 0))
Feil: «Mangekant» forventer minst tre punkter, fikk 2 argumenter.
```

Andre kommandoer sier bare at antallet er feil:

```cas
Lengde(1, 2)
Feil: Feil antall argumenter til «Lengde».
```

Står navnet på en funksjon uten noe etter, mangler argumentet:

```cas
2*sin
Feil: «sin» mangler et argument.
```

Er antallet riktig, men et argument av feil slag, viser meldingen skrivemåten:

```cas
Lengde(1)
Feil: Feil bruk av «Lengde». Bruk: Lengde(linjestykke)
```

**Årsak:** Et argument mangler, det er for mange, eller et argument er av feil slag.

**Gjør dette:** Skriv argumentene meldingen nevner. Skrivemåtene står i oppslaget for kommandoen, for eksempel [Sirkel](kommando:Sirkel).

```cas
Sirkel(A, 3)
→ c: (x - 1)^2 + (y - 2)^2 = 9
```

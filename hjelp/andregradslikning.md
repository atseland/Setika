---
id: andregradslikning
type: veiledning
title: Løs en andregradslikning i CAS
summary: Finn løsningene av en andregradslikning med Løs, og les svaret.
commands: Løs
---

Du trenger en oppgave der **CAS** er åpent.

1. Skriv likningen inne i `Løs( )` i en tom rad i **CAS**. Skriv `^` for potens og `=` mellom de to sidene.
2. Trykk `Enter`.

**Svar:** Løs gir løsningene med ∨ («eller») mellom. Likningen $x^2 - 5x + 6 = 0$ har to løsninger:

```cas
Løs(x^2 - 5x + 6 = 0)
→ x = 2 ∨ x = 3
```

Leddene kan stå på begge sider av likhetstegnet. Du trenger ikke flytte dem over først:

```cas
Løs(x^2 - 4x = 5)
→ x = -1 ∨ x = 5
```

## Når likningen har én løsning

Har likningen bare én løsning, viser Løs den ene:

```cas
Løs(x^2 - 6x + 9 = 0)
→ x = 3
```

## Når du vil ha desimaltall

Løs gir eksakte svar, også når løsningene er irrasjonale tall. Hvis du vil ha desimaltall, velg knappen **=** til høyre i raden. Knappen viser da **≈**, og svaret står med avrundede desimaltall:

```cas
Løs(x^2 = 7)
→ x = -sqrt(7) ∨ x = sqrt(7)
⇄
→ x ≈ -2.646 ∨ x ≈ 2.646
```

## Når likningen ikke har reelle løsninger

Svaret $\{\}$ er den tomme mengden: ingen reelle tall passer i likningen. Har likningen komplekse løsninger, viser merknaden i raden dem. Er de for lange til å stå i merknaden, ber den deg bruke KLøs i stedet.

```cas
Løs(x^2 + 4 = 0)
= {}
Merknad: Ingen reelle løsninger. Komplekse løsninger (KLøs): x = -2*i ∨ x = 2*i
```

Står det «Ukjent kommando» i stedet for et svar, er navnet foran parentesen skrevet feil. Se [Ukjent kommando](ukjent-kommando.md).

Alle skrivemåtene og grensene til Løs står i [kommandooppslaget for Løs](kommando:Løs).

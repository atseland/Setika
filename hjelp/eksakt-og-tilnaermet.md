---
id: eksakt-og-tilnaermet
type: begrep
title: Eksakt og tilnærmet svar
summary: Hva = og ≈ betyr i CAS, og hvordan du bytter mellom eksakt svar, desimaltall og inntastingen.
commands: Løs
---

CAS gir eksakte svar når det går: brøker, røtter og $\pi$ står uregnet. Et tilnærmet svar er et avrundet desimaltall. Et avrundet svar har `≈` i svaret: foran tallet (`≈ 1.414`), eller mellom navnet og verdien når svaret har et navn (`a ≈ 1.235`, `A ≈ (1.414, 1.414)`). `=` står bare når det som vises, er lik verdien. Et desimaltall kan også være eksakt, og da står `=`. Knappen til høyre i raden viser formen svaret står i.

```cas
sqrt(8)
= 2*sqrt(2)
⇄
≈ 2.828
```

## Knappen til høyre i raden

Knappen viser formen svaret står i nå. Hvert klikk går videre til neste form:

| Knappen viser | Betyr |
|---|---|
| = | Eksakt. |
| ≈ | Desimaltall. |
| ✓ | Beholdt uregnet. Raden viser inntastingen og regnes ikke ut. |

Former raden ikke har, hoppes over. Har svaret ingen annen form, er knappen grå. Det er den også på en rad som lager en figur (`Tyngdepunkt`, `Skjæring`) og står med desimaltall fordi «Svar som» er satt til Desimal.

Du kan også velge form når du trykker på tastaturet:

| Tast | Gir |
|---|---|
| `Enter` | eksakt svar |
| `Ctrl+Enter` (`⌘+Enter` på Mac) | desimaltall |
| `Alt+Enter` | beholder inntastingen |

## Desimaltall i inntastingen

Skriver du et desimaltall, er svaret et desimaltall. Er det avrundet, er det tilnærmet, og knappen viser ≈. Er det eksakt, viser knappen `=`:

```cas
2000*1.05^10
≈ 3257.789
2.5 + 1
= 3.5
```

Skriv brøk i stedet for desimaltall hvis du vil ha et eksakt svar.

## Antall desimaler

Desimaltallene har 3 desimaler. Du endrer det i **Innstillinger**: velg **Antall desimaler** eller **Gjeldende siffer** under **Avrunding**, og skriv antallet i feltet **Antall**.

Med **Standard (3 desimaler)** står et desimaltall fra 100 000 på standardform, for eksempel `2.47*10^5`. Med **Antall desimaler** får også store tall så mange desimaler du har valgt, også når du velger 3: med 0 desimaler står `123456.7*2` som `246913`. Har tallet flere siffer enn Setika regner med, står det på standardform med minst 3 gjeldende siffer, for eksempel `1.23*10^11`.

Noen svar finnes bare tilnærmet, for eksempel når Løs leter numerisk. Da står det en merknad under svaret:

```cas
Løs(x^x = 5)
→ x ≈ 2.129
Merknad: Numerisk løsning. Det kan finnes flere; sjekk med grafen.
```

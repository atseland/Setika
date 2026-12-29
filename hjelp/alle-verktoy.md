---
id: alle-verktoy
type: verktøy
title: Alle verktøy
summary: Finn alle verktøyene i Grafikk, også dem som ikke står i verktøylinja, og søk etter verktøy og kommandoer.
commands: Speil, Roter, Forskyv, Skaler, GeometriskSted, Tyngdepunkt, Omsenter, Innsenter, Sirkelbue, Halvsirkel
---

**Alle verktøy** står i verktøylinja etter **Kalkulus**, med hurtigtasten `Alt+V`. Vinduet viser alle verktøyene for flaten du står i, sortert i grupper. Øverst er feltet **Finn et verktøy eller en kommando**, og **Sist brukt** viser verktøyene du brukte sist.

I **2D** har vinduet disse gruppene i tillegg til dem i verktøylinja:

- **Buer og sektorer**: **Halvsirkel**, **Sirkelbue**, **Bue gjennom tre punkter**, **Sektor**, **Sektor gjennom tre punkter**.
- **Trekant**: **Median i trekant**, **Tyngdepunkt**, **Omsenter**, **Innsenter**, **Innskrevet sirkel**.
- **Sted**: **Geometrisk sted**.
- **Avbildninger**: **Speiling**, **Rotasjon**, **Parallell­forskyvning**, **Skalering**.
- **Annet**: **Glider**, **Tekst**.

Øverst i **Grafikk** står det hva verktøyet venter på. Etter første klikk står det hva som er valgt, for eksempel «Velg ett punkt til.». Noen eksempler:

- **Speiling**: klikk objektet og deretter en linje eller et punkt.
- **Rotasjon**: klikk objektet og sentrum, og oppgi vinkelen.
- **Geometrisk sted**: klikk punktet som skal tegne stedet, deretter punktet på et objekt som flyttes.
- **Sirkelbue**: klikk sentrum, startpunktet og retningen buen ender i.

Når et verktøy spør om en lengde, en radius, en vinkel, et antall eller en faktor, kan du skrive et tall fra **CAS**. Har du raden `a := 2` og skriver `a` som radius, blir raden `c := Sirkel(A, a)`. Endrer du raden til `a := 5`, følger sirkelen med.

Hvert verktøy legger til en rad i **CAS**:

```cas
A = (0, 0)
→ A = (0, 0)
B = (4, 2)
→ B = (4, 2)
Roter(B, A, 90°)
→ B' = (-2, 4)
P = (3, 1)
→ P = (3, 1)
Speil(P, (0, 0))
→ P' = (-3, -1)
```

Med standardinnstillingen for vinkelmål er en vinkel uten gradtegn radianer: skriv `90°` eller `π/2`. Med **Grader overalt** i **Innstillinger** er tallet grader.

Er vinduet smalere enn 1024 px, eller får ikke hele verktøylinja plass på én rad, samles **Punkt**, **Linje**, **Vektor** og **Figur** i **Konstruer**.

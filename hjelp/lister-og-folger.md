---
id: lister-og-folger
type: veiledning
title: Lag lister og følger i CAS
summary: Lag en liste, en eksplisitt følge og en rekursiv følge, og regn med leddene.
commands: Følge, Sum, Sorter, Element, Antall, Filtrer
---

Du trenger en oppgave der **CAS** er åpent.

## Lag en liste

Skriv leddene i krøllparenteser og gi listen et navn. Kommandoene for lister tar navnet som argument:

```cas
l := {5, 2, 8, 2, 9}
→ l = {5, 2, 8, 2, 9}
Sorter(l)
= {2, 2, 5, 8, 9}
Element(l; 3)
= 8
Antall(l)
= 5
Filtrer(l; x > 4)
= {5, 8, 9}
```

Element teller fra 1. Filtrer bruker x for hvert ledd.

## Lag en eksplisitt følge

1. Definer følgen med en formel for ledd nummer n: `a(n) := Følge(3n - 1; n >= 1)`.
2. Regn ut et ledd ved å skrive nummeret i parentes: `a(10)`.

```cas
a(n) := Følge(3n - 1; n >= 1)
→ a(n) := Følge(3*n - 1; n >= 1)
a(10)
= 29
Løs(a(n) = 59)
→ n = 20
```

Leddnummeret er et helt tall. `a(1.5)` gir en feil, og Løs svarer bare med hele n. Skriv en ulikhet, som `Løs(a(n) > 100)`, for å finne når leddene blir store nok. I grafikkfeltet er følgen ett punkt for hvert ledd.

Hvis du vil se de første leddene, skriv grensene på begge sider:

```cas
Følge(3n - 1; 1 <= n <= 6)
= {2, 5, 8, 11, 14, 17}
Sum(3n - 1; n, 1, 20)
= 610
```

**Svar:** Følge med grenser gir en liste med leddene, og Sum gir summen av de 20 første leddene.

## Lag en rekursiv følge

En rekursiv følge trenger startverdien etter formelen. Formelen gjelder fra n = 2:

```cas
b(n) := Følge(b(n - 1) + 2n, b(1) = 1; n >= 2)
→ b(n) = b(n - 1) + 2*n
b(5)
= 29
Følge(b(n); 1 <= n <= 5)
= {1, 5, 11, 19, 29}
```

Raden med definisjonen viser formelen med tegnet ≟. Følgen er definert, og de neste radene bruker den.

Hvis følgen er aritmetisk eller geometrisk, kan du også bruke [AritmetiskLedd](kommando:AritmetiskLedd) og [GeometriskSum](kommando:GeometriskSum). Alle skrivemåtene står i [kommandooppslaget for Følge](kommando:Følge).

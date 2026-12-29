---
id: gjennomsnitt-median-standardavvik
type: veiledning
title: Finn gjennomsnitt, median og standardavvik
summary: Regn ut gjennomsnitt, median, kvartiler og standardavvik for et datasett i CAS.
commands: Snitt, Median, Standardavvik, UtvalgStandardavvik, Kvartil1, Kvartil3, Typetall, Variasjonsbredde, Antall
---

Du trenger en oppgave der **CAS** er åpent.

1. Gi datasettet et navn i en tom rad, med tallene i krøllparenteser: `data := {4, 7, 7, 9, 13}`.
2. Skriv kommandoene i hver sin rad, med navnet på datasettet inne i parentesen, og trykk `Enter` etter hver.

**Svar:** Svarene står eksakt, som brøker og kvadratrøtter, så lenge tallene i datasettet er hele tall eller brøker:

```cas
data := {4, 7, 7, 9, 13}
→ data := {4, 7, 7, 9, 13}
Snitt(data)
= 8
Median(data)
= 7
Typetall(data)
= {7}
Kvartil1(data)
= 11/2
Kvartil3(data)
= 11
Variasjonsbredde(data)
= 9
```

Kvartilene regnes med skolemetoden: medianen av nedre og øvre halvdel av dataene.

## Velg riktig standardavvik

Standardavvik deler på n og gjelder når dataene er hele populasjonen. UtvalgStandardavvik deler på n − 1 og gjelder når dataene er et utvalg:

```cas
Standardavvik(data)
= 2*sqrt(55)/5
UtvalgStandardavvik(data)
= sqrt(11)
```

Hvis du vil ha desimaltall, velg knappen **=** til høyre i raden.

I **Regneark** deler `STDAV` og `VARIANS` på n − 1, som i Excel. `Stdav` og `Varians` i CAS deler på n, så de samme dataene gir ulike tall i CAS og i regnearket.

## Når dataene står i en frekvenstabell

Skriv verdiene og frekvensene som to lister, med verdiene først:

```cas
verdier := {1, 2, 3, 4}
→ verdier := {1, 2, 3, 4}
frekvenser := {3, 5, 8, 4}
→ frekvenser := {3, 5, 8, 4}
Snitt(verdier, frekvenser)
= 53/20
Median(verdier, frekvenser)
= 3
Antall(verdier, frekvenser)
= 20
```

Står dataene i **Regneark**, kan du markere kolonnen og regne ut de samme tallene der. Se [Lag en regresjon fra data i regnearket](regresjon-fra-regnearket.md).

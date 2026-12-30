---
id: regresjon-fra-regnearket
type: veiledning
title: Lag en regresjon fra data i regnearket
summary: Skriv data i to kolonner, velg en modell og få funksjonen inn i CAS.
commands: RegLin, RegEksp, Forklaringsgrad
---

Du trenger dataene som to kolonner: x-verdiene i den ene og y-verdiene i den andre.

1. Velg **Regneark** i toppfeltet, og skriv x-verdiene i kolonne A og y-verdiene i kolonne B, ett tall per celle.
2. Marker cellene i begge kolonnene. Du kan klikke på overskriften til kolonne A og skift-klikke på overskriften til kolonne B.
3. Høyreklikk i markeringen og velg **Statistikk og regresjon**. Med tastaturet åpner `Shift+F10` den samme menyen, og på berøringsskjerm holder du fingeren i markeringen.
4. Velg **Regresjon …** nederst i dialogen.
5. Velg en modell i lista. Lista viser forklaringsgraden for hver modell, og grafikken viser kurven sammen med punktene.
6. Velg **Velg denne modellen**.

**Svar:** Setika skriver en rad i **CAS**, som `f(x) := RegLin(data)`, og funksjonen tegnes. Konstantene vises med tre desimaler, men funksjonen regner med flere siffer. Du kan bruke funksjonen videre, som `f(10)`.

Lista viser modellene i fast rekkefølge, ikke etter hvor godt de passer. Velg modellen etter hva dataene beskriver, og bruk forklaringsgraden til å sammenligne.

## Når dataene allerede står i CAS

Skriv punktene i regresjonskommandoen:

```cas
RegLin((1, 2), (2, 4), (3, 5), (4, 8))
→ f(x) = 1.9*x
Forklaringsgrad(f)
≈ 0.963
```

Bruker du celleadresser som `A1:B4` i CAS, gir raden en melding. Se [Celleområdet hører til regnearket](celleomrade-i-cas.md).

## Statistikk for én kolonne

Dialogen fra **Statistikk og regresjon** viser også antall, sum, gjennomsnitt, median, minste og største verdi, kvartilene og begge standardavvikene for cellene du har markert. Se [Finn gjennomsnitt, median og standardavvik](gjennomsnitt-median-standardavvik.md) for de samme tallene i CAS.

Lister regresjonen ikke en modell, kan dataene ha verdier modellen ikke tåler. Se [Modellen krever positive verdier](modellen-krever-positive-verdier.md).

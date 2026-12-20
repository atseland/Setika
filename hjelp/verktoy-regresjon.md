---
id: verktoy-regresjon
type: verktøy
title: Regresjon
summary: Skriv inn måledata, velg en modell og få funksjonen i CAS.
commands: RegLin
---

**Regresjon** står i halen av verktøylinja, ved **Vis grafikken**. Knappen åpner **Regresjon** med tabellen **Måledata**.

1. Velg **Regresjon**.
2. Skriv x og y i tabellen. `Tab` går til neste kolonne, `Enter` til neste rad. Du kan også lime inn to kolonner fra et regneark.
3. Tallene blir en rad i CAS, for eksempel `data := {(1, 2), (2, 4.1), (3, 5.9), (4, 8.2)}`, og punktene tegnes i **Grafikk**.
4. Velg modell. Rekkefølgen er **Proporsjonal**, **Lineær**, **Omvendt proporsjonal**, **Polynom**, **Potens**, **Eksponentiell**, **Logaritmisk**, **Logistisk**, **Harmonisk** og **Egen modell**.
5. Velg **Velg denne modellen**. Da kommer funksjonen som en ny rad i CAS.

Funksjonen følger med når du retter et tall i dataene. Du kan regne videre med den:

```cas
f(x) := RegLin({(1, 2), (2, 4.1), (3, 5.9), (4, 8.2)})
→ f(x) = 2.04*x - 0.05
f(10)
= 20.35
```

Desimaltegnet er punktum. Et tall skrevet med komma blir ikke en rad i tabellen.

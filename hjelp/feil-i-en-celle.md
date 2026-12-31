---
id: feil-i-en-celle
type: feilsøking
title: En celle i regnearket viser en feilkode
summary: Hva #SIRKEL, #REF, #DIV/0, #NAVN?, #VERDI, #TALL og #SYNTAKS i en celle betyr.
errors: cell.cycle, cell.ref, cell.divZero, cell.num, cell.unknownFunction, cell.multiply
---

Når **Regneark** ikke kan regne ut en formel, står en kode i cellen i stedet for verdien. Holder du pekeren over cellen, viser den hva koden betyr, og formelen.

| Kode i cellen | Årsak |
|---|---|
| `#SIRKEL` | Formelen viser til seg selv, direkte eller gjennom andre celler, som `=A1+1` i A1. |
| `#REF` | Cellen formelen pekte på, finnes ikke lenger: den er slettet, eller en utklipt celle er limt inn oppå den. |
| `#DIV/0` | Formelen deler på null eller på en tom celle, også midt i utregningen. |
| `#NAVN?` | Navnet er ukjent i regnearket, eller skrevet feil. Et tall som bare er definert i CAS, kjenner regnearket ikke. |
| `#VERDI` | En verdi passer ikke, som tekst der det skal stå et tall, et vilkår som ikke kan leses i AntallHvis, eller områder med ulik størrelse i SummerProdukt. |
| `#TALL` | Svaret eller en mellomregning er ikke et reelt tall, som kvadratroten av et negativt tall, eller er for stort. |
| `#SYNTAKS` | Formelen kan ikke leses, som `=A1B1` uten gangetegn. |

`###` er ikke en feil: tallet er for bredt for kolonnen. Med **Automatisk** desimaler viser cellen først tallet med færre desimaler, så med tierpotens, og `###` bare når ikke engang det får plass. Dra kanten i kolonneoverskriften for å gjøre kolonnen bredere; da kommer desimalene tilbake.

**Gjør dette:** Velg cellen og les formelen i feltet over cellene. Rett cellen formelen peker på, navnet eller tegnet som mangler. Ganging mellom to celler skrives med `*`: `=A1*B1`.

Funksjonene regnearket kjenner, står i kommandooppslaget under **Regneark**. Excel-navnene `ANTALL.HVIS`, `STDAV.S`, `STDAV.P`, `VARIANS.S` og `VARIANS.P` (og de engelske `STDEV.S`, `STDEV.P`, `VAR.S` og `VAR.P`) virker også. Som i Excel deler `STDAV`, `STDEV`, `VARIANS` og `VAR` uten endelse på $n - 1$. I CAS deler `Stdav` og `Varians` på $n$, så de samme dataene gir ulike tall der. Finnes ikke funksjonen du trenger, regn ut leddene i en hjelpekolonne og summer kolonnen med [Sum](kommando:Sum).

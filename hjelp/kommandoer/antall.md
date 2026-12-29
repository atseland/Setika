---
kommando: Antall
---

## Svaret

Gir hvor mange tall det er. I **Regneark** teller Antall cellene med tall i et område, og tomme celler og tekst telles ikke. I CAS teller den leddene i en liste eller tallene skilt med komma, også ledd med bokstaver.

## Begrensninger

- I CAS leses to lister som verdier og frekvenser, og svaret er summen av frekvensene: `Antall({5, 6, 7}, {4, 5, 6})` er 15.
- Frekvensene må være hele tall som ikke er negative, én for hver verdi.

## Se også

- [AntallHvis](kommando:AntallHvis): teller bare verdiene som oppfyller et vilkår.

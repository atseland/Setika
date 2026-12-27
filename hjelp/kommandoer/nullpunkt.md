---
kommando: Nullpunkt
---

## Svaret

For en funksjon du har definert, som `f`, gir Nullpunkt punktene der grafen skjærer x-aksen, ett per linje med navn som A og B, og lager dem i **Grafikk**. For et uttrykk gir den x-verdiene der uttrykket er null, med ∨ («eller») mellom. Har funksjonen uendelig mange nullpunkter, står de som en familie, for eksempel $x = k \cdot \pi$ der $k$ er et helt tall. Kan Setika vise at funksjonen ikke har nullpunkter, er svaret $\{\}$.

## Begrensninger

- Nullpunkter funnet numerisk står med ≈. Da kan det finnes flere enn dem som vises; sjekk med grafen.
- Finner et numerisk søk ingen nullpunkter, står det en feilmelding om at søket ikke fant noen løsning, ikke $\{\}$. Det beviser ikke at funksjonen mangler nullpunkter.
- Har funksjonen en definisjonsmengde, gir Nullpunkt bare nullpunktene i den. Er x-verdiene eksakte uten at Setika kan vise at de er alle, som for $\sin(x)$ med $0 \le x \le 7$, står x-verdiene på linja over punktene.
- Med et navn foran, `N = Nullpunkt(f)`, er `N` det første punktet, for eksempel $(-2, 0)$, og står først. De andre punktene får egne navn. Har funksjonen uendelig mange nullpunkter eller ingen, får navnet svaret slik det står.
- Har uttrykket flere bokstaver, skrives variabelen etter semikolon: `Nullpunkt(a x - 2; x)`.

## Se også

- [Løs](kommando:Løs): løser likninger av alle slag, også $f(x) = 3$.
- [Ekstremalpunkt](kommando:Ekstremalpunkt): finner topp- og bunnpunktene.
- [SkjæringYAkse](kommando:SkjæringYAkse): punktet der grafen skjærer y-aksen.

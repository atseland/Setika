# D340: Sannsynlighet, Fordelinger

Tatt i den ekte appen (lyst tema, 1200x750) med `UI_REVIEW_SET=sannsynlighet pnpm -C ui skjermbilder:app <mappe>`.

- `70-binomisk.png`: binomisk, P(X ≤ 7), grafikkfelt med tittel, boks og CAS-linje.
- `71-hypergeometrisk.png`: tre parametre. Utregningen og «Sett inn i besvarelsen» står på samme sted som i 70.
- `72-tabell.png`: Tabell-visningen. Bildet som settes inn, viser alltid grafen (stedfortrederens godkjenning, R6 utgår).

Avvik fra `docs/design/utkast/a4-sannsynlighet.html` og `d346-sannsynlighet.png` (agentens valg):
- Feltene og knappene er 40–44 px høye, ikke 28 px som i utkastet, etter designsystemets trykkflater. Panelet er derfor tettere enn i utkastet, men alt får plass i 1200x750.
- «Sett inn i besvarelsen» bruker designsystemets primærknapp (mørk), ikke grønn.
- Tall i boksen som er avrundet, får ≈ (σ ≈ 1.581, Var(X) ≈ 1.959); eksakte tall står uten (rettingsrunden S1).
- Verditekst over søylene følger én regel for alle fordelinger: den vises når den bredeste teksten får plass i søylebredden (S2). Derfor har hypergeometrisk i 71 tekst, og binomisk med 26 søyler i 76 har det ikke.
- Boksen står i en topprad ved siden av tittelen og dekker aldri grafen.

# D341: skjermbilder mot utkastene

Tatt fra den ekte appen i lyst tema med `UI_REVIEW_SET=besvarelse pnpm -C ui skjermbilder:app "$PWD/kjoring/skjermbilder/D341"`. Stegene står i `ui/e2e-app/ui-review.mjs` (`answerSet()`).

| Bilde | Viser |
|---|---|
| `d341-tom.png` | ny oppgave uten merkede rader: «Ingen deloppgaver ennå.» (D347) |
| `d341-cas-figur.png` | a) og b) med CAS-rader (inntasting grå, svar med →, nummer) og figuren ved siden av |
| `d341-tekstsvar-tekst.png` | tekstsvaret i tekst |
| `d341-tekstsvar-formel.png` | i formel etter ⌘M, med verktøylinja og hintet om mellomrom mellomrom eller → |
| `d341-tekstsvar-ferdig.png` | ferdig: formlene satt i samme størrelse som teksten |
| `d341-regneark.png` | regnearket med verdier og formler, diagrammet ved siden av |
| `d341-python.png` | Python uten bokstav under oppgaveoverskriften (D343): koden i full bredde med linjenumre, utskrift til venstre og plott til høyre |

## Sammenlignet med `a5-besvarelse-1.png`, `a5-besvarelse-2.png` og `a5-tekstsvar-matte.png`

Som i utkastene: rekkefølgen i deloppgaven (rader, figur ved siden av, «Tekstsvar:» under), inntasting grå og svaret med pil, nummer foran radene, regnearket med verdier og formler, Python med linjenumre og utskrift/plott side om side, tekstsvaret i tre tilstander med formelen som eget felt.

Avvik, med grunn:
1. **Flaten har ikke sider.** Utkastene viser A4-sider; D341 sier én lang hvit flate. Sidene lages først i PDF-eksporten.
2. **●/○ ved radene og «Endre navn» og «Mangler svar» ved bokstaven** står i flaten. De styrer hva som kommer med, og er ikke med i PDF-en. Utkastet viser bare utskriften.
3. **«Ta med i besvarelsen»** står under oppgaveoverskriften når oppgaven har regneark eller Python. Det er der regnearket og Python legges ved; utkastet viser ikke valget.
4. **Diagrammet i regnearket var lite.** Rettet (G2), se under.
5. **Figuren til b) hadde aksetall som kolliderte.** Rettet (G1), se under.
6. **Brede svar brytes ved siden av figuren** (b: «{Bunnpunkt = (1, −4)}» over to linjer) i stedet for å skyve figuren under. Agentens valg, så figuren holder plassen sin.
7. **«Ferdig» er mørk**, ikke grønn som i `a5-tekstsvar-matte.png`: den bruker appens primærknapp (samme som «Eksporter PDF …»), så det finnes én primærknapp-stil.

## Etter rettingen (G1, G2)

Stedfortreder godkjente med rettinger. Nye bilder, de gamle står urørt for sammenligning:
- `d341-a-etter.png`: a) har luft under bunnpunktet (1, −4). Bunnpunktet mellom nullpunktene tas med i utsnittet.
- `d341-b-etter.png`: i b) er x-aksen med i utsnittet, så «y» ikke står over «0», og «−2» står ikke på x-aksen. Y-skjæringen er alltid med (R2).
- `d341-regneark-etter.png`: diagrammet er like bredt som figuren (340 px), og tittelen og aksetallene er omtrent like store som aksetallene i CAS-figuren.

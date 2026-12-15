Kode: ui/src/components/toolbar/ToolGuide.tsx, ui/src/styles/verktoy.css, ui/src/design/components.css

# Hjelpepille

Forteller hva det aktive verktøyet i grafikken venter på. Den brukes i både 2D (`components/view/GraphicsView.tsx`) og 3D (`components/view/SpaceView.tsx`).

- Pillen (`.hjelpepille`) står øverst og midt i grafikken. Den har `flate`, `kontur`-kant og `radius-pille`. Teksten ligger i en `aria-live`-region (`role="status"`).
- Den viser ikonet til verktøyet (i `matte`), «**Verktøy:** neste steg» med elevens ord og «Avbryt Esc» (en `.tekstknapp.kant`). Når flere objekter er valgt, står antallet ved siden av.
- Teksten endrer seg for hvert klikk: «Velg sentrum, og så et punkt på sirkelen.»
- Uten aktivt verktøy er pillen skjult, men området finnes, så skjermleseren leser opp verktøyet når det velges.
- I et grafikkpanel smalere enn 360 px ligger knappene i hjørnet i en kolonne øverst til høyre. Da holder pillen seg til venstre for kolonnen (`right: 76px`), bryter «Avbryt» til en egen rad og får `radius-m` i stedet for pillerunding. Testen i `ui/e2e/layout-ux.test.mjs` sjekker at hver knapp kan trykkes midt på med et aktivt verktøy.

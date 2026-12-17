Kode: ui/src/design/components.css, ui/src/styles/dialog.css

# Felt

Tekstfelt og nedtrekkslister i dialoger og egenskaper.

- `.felt-gruppe`: `.etikett` over feltet og `.hjelp` under. Hjelpeteksten sier hva som er lov, ikke bare hva feltet heter.
- `.felt` har `kontur`-kant og `radius-m`. Fokus gir `blekk`-kant og 3px `fokus`-ring.
- Inndata som er matematikk eller kode, settes i `mono`. Vanlig tekst (navn, filnavn) bruker `tekst`.
- `.velg` legger en pil over en ekte `<select>`, eller over en knapp som åpner appens meny (fordelingsvelgeren i Sannsynlighet, `#probability-distribution`, T30; se Meny). Den innebygde pilen er slått av (også `a11y.css`-pilen for øvrige select-er, som unntar `.velg select`), så det vises bare én pil.

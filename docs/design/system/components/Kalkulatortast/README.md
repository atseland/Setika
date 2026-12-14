Kode: ui/src/components/cas/CalculatorPanel.tsx, ui/src/components/math/MathKeyboard.tsx, ui/src/styles/calculator.css

# Kalkulatortast

Taster i kalkulatoren og det matematiske tastaturet.

- `.kalk-tast` er minst `kalkulatortast` (56px) høy, med `kant-tydelig`-kant (lyst tema = `linje`; mørkt tema `#64718f`, 3,45:1 mot flaten, WCAG 1.4.11) og `radius-s`. Talltaster (`.tall`) har `flate`, regnearter (`.op`) har `papir` og fet skrift, tekst- og tastene med navn bruker `.tekst`, og redigeringstastene (←, →, ⌫, Forrige, Tøm felt) bruker `.rediger`: gjennomsiktig med stiplet kant og dempet tekst, så de ikke ser ut som mattetegn.
- Under 680px vindushøyde ligger Talltaster og Funksjoner ved siden av hverandre også i smal bredde, tastaturet (`.kalk-tastatur`) kan rulle, og loggen (`.kalk-historikk`) har alltid plass til minst én rad (`historikkrad` + 28px). Grader/Radianer (`.kalk-topp`) gjelder hele dokumentet: hint (`calc.angleHint`) og en melding ved bytte sier det.
- Funksjonstastene viser bare det PC-tastaturet mangler. Teksten er matematikk (kursiv *x*, stablet 1/*x*), og navnet til skjermleser er uttalt: «i andre», «kvadratrot», «en delt på x».
- Hele tastaturet er én `role="toolbar"`: én tabulatorstopp, og piltastene flytter mellom tastene.
- Regnearter er nøytrale, ikke fargede. Den eneste hovedknappen er ↑ i feltet.

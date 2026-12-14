Kode: ui/src/components/common/Splitter.tsx, ui/src/components/python/PythonSplitter.tsx, ui/src/design/components.css

# Delelinje

Skillet mellom CAS og grafikk, eller mellom editor og Resultat i Python. Det kan dras og flyttes med tastatur.

- `.delelinje` er 12 px bred. I arbeidsområdet ligger draområdet sentrert over den 1 px brede streken. Det har et lite håndtak (`.grep`, 4 × 40px, `kontur`) som blir `blekk` og lengre ved hover og fokus.
- `role="separator"` med `aria-valuenow`, `aria-valuemin`, `aria-valuemax` og en `aria-valuetext` som sier fordelingen med ord. Piltastene flytter, og fordelingen kan være fra 25 til 75 %.
- I Python gir dobbeltklikk resultatet hele bredden. I CAS gjenoppretter dobbeltklikk eller Enter standardbredden. Home og End går til yttergrensene. Grafikken har minst 320 px når det er plass til begge panelene.

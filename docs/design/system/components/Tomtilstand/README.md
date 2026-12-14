Kode: ui/src/components/python/PythonConsole.tsx, ui/src/styles/python.css, ui/src/design/components.css

# Tomtilstand

Det som vises før det finnes innhold. Appen bruker den bare i Resultat i Python (`.python-empty.tomtilstand`): terminalikon, «Resultatet kommer her» og hvordan du kjører programmet. CAS-loggen har en rolig variant (`.cas-empty.tomtilstand`): én linje om å skrive nederst og trykke Enter og tre eksempler i `.kode`; den forsvinner når første rad finnes, og eksemplene er ikke klikkbare. De andre panelene viser en kort hjelpetekst (`.hint`) eller er tomme.

- Et nøytralt ikon (40px, `blekk-dempet`, strek 1,6), en overskrift som sier hva som kommer, og én setning om hvordan.
- Ikonet skal ikke se klikkbart ut. Bruk ingen fylt sirkel og ingen ▶.
- Hurtigtaster i teksten står i `.tast` og følger plattformen.

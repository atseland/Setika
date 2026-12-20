Kode: ui/src/components/common/Panelhode.tsx, ui/src/components/app/Workspace.tsx

# Panelhode

Panelhodet står øverst i et panel eller kort: tittel til venstre og få, rolige handlinger til høyre. Det brukes i CAS-panelet (2D og 3D, bare i drill-visning) og Regneark. Grafikken, 3D-kortet og Python har ikke noe eget panelhode (tittelen er der bare for skjermleser).

- Høyden er `panelhode-hoyde` (60px; 48px når vinduet er lavere enn 680px), med `linje` under. Tittelen er paneltittel (`.panelhode h2` i `ui/src/styles/shell.css`, Figtree 20 fet; 22 med undertittel, `.panelhode-tekst h2`). Under tittelen kan det stå en linje (`.panelhode-under`, for eksempel formelen Egenskaper gjelder).
- **Drill-in:** når CAS-panelet viser noe som er åpnet fra loggen (Verditabell, Regresjon eller Steg for steg), får hodet en tilbakepil med navnet «Tilbake til CAS». Loggen beholder teksten og valget mens visningen er åpen. Regresjon lukkes først når det som står i tabellen, er skrevet. Paneler har aldri egne faner.
- I CAS-panelet har hodet tilbakepilen og vinkelmerket «Grader» når vinkelenheten er grader. Verditabell, Regresjon, Steg for steg og «Vis grafikken» står i verktøylinja (`Verktoykolonne`).
- I Regneark har hodet «Vis grafikken» (ikonknapp med `aria-pressed`) og vinkelmerket.
- I `Hjelpepanel` har hodet tilbakepilen «Tilbake til Innhold» og en lukkeknapp.
- 3D-kortet har ikke panelhode; «Visning ▾» står i verktøylinja.
- En meny fra panelhodet skal bare ligge øverst så lenge den er åpen. Ellers ville panelhodet lagt seg over dialoger og den mørke bakgrunnen bak dem.

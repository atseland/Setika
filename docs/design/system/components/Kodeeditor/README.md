Kode: ui/src/components/python/PythonEditor.tsx, ui/src/components/python/PythonPanel.tsx, ui/src/styles/python.css, ui/src/design/components.css

# Kodeeditor

Python-editoren. Den er bygget på CodeMirror 6 (`components/python/PythonEditor.tsx`), ikke på egne klasser. Utseendet settes med et CodeMirror-tema i samme fil, som bare bruker designets tokens. Hver oppgave har ett program, og editoren har ingen filfaner.

- Filnavnet i editorhodet har 16 px avstand til venstre kant.
- Koden står i `kodelinje` (mono 17/28). Linjenummer står i `blekk-dempet`. Aktiv linje får `papir`, og nummeret blir fet `blekk`.
- Syntaksfarger kommer fra variablene `--syn-keyword`, `--syn-string`, `--syn-number`, `--syn-comment` og `--syn-def` (satt øverst i `ui/src/styles/python.css`, fra designets tokens):
  - nøkkelord fet `matte`
  - tall og strenger `fysikk`
  - kommentarer kursiv `blekk-dempet`
  - innebygde funksjoner fet
- Innrykksguider (`.cm-indent`) viser blokkene.
- Feil: linjen får `fysikk-flate` (`.cm-error-line`), nummeret får «!» i `penn` (`.cm-error-marker`), og ordet får `penn`-bølgestrek (`.cm-error-word`). Feilkortet i Resultat forklarer feilen.
- Bunnlinjen (`.kodefot`) viser «Esc og så Tab går ut av editoren» bare når editoren har fokus, og linje og kolonne til høyre.
- Kodehodet (`.korthode.python-head`) viser programnavnet, **deloppgavevelgeren** (`.python-subtask`, en `select` med «Ingen deloppgave», de som finnes og neste ledige bokstav; byttet lagrer først det som er skrevet, og hver bokstav har sin egen kode og utskrift), merket «Koden er endret etter siste kjøring» (`.python-outdated`, `statuschip`) når utskriften i dokumentet kom fra en annen kode enn den som står, «Valg for Python» (plassering, linjebryting, sjekk mens du skriver, navneforslag og hvor mye skjermleseren leser) og ⋯-menyen (åpne program, eksporter som .py, kopier resultatet som bilde). Kjørknappen står i Resultat, ikke her.

Kode: ui/src/components/answers/AnswerSheet.tsx, ui/src/components/answers/AnswerParts.tsx, ui/src/components/answers/TextAnswer.tsx, ui/src/components/view/AdjustFigure.tsx, ui/src/styles/answers.css, ui/src/styles/text-answer.css, ui/src/answers/answers.ts, ui/src/answers/answerText.ts

# Besvarelse

Én redigerbar forhåndsvisning av hele besvarelsen (D341). Eleven åpner den med segmentet «Arbeid | Besvarelse» i oppgaveraden (se Oppgavefaner). Motoren regner ut innholdet (`delivery_view`); flaten viser det og sender elevens valg med oppgavens `source`, så alle oppgavene kan redigeres uten å bytte fane.

- **Flaten** (`.answer-sheet`) ligger over arbeidsområdet, som skjules mens besvarelsen er åpen. Til venstre står sidekolonnen fra Levering (`.delivery-side`: topptekst, valgene, listen over deloppgaver som mangler svar, og «Ikke med i PDF-en»). Til høyre ruller `.answer-scroll` ett langt hvitt ark (`.answer-paper`, 210 mm bredt, papirfarger i begge tema) uten sideskift. Sidene lages først i PDF-en (se Levering). På telefon (under 640 px) står sidekolonnen over arket, og de ruller sammen.
- **Oppgave** (`.answer-task`): oppgavenavnet og, når oppgaven har regneark eller Python, valgene «Regneark» og «Python-kode» (`.answer-attachments`). Bare deloppgaver med merke vises (D347). En oppgave uten merker og uten innhold viser «Ingen deloppgaver ennå.».
- **Delen uten bokstav** (PLs valg Q1): rader uten merke og et Python-program uten bokstav (D343) står under oppgaveoverskriften, med eget tekstsvar. I en oppgave uten bokstaver står den alltid; den regnes aldri som manglende svar.
- **Deloppgave** (`.answer-section`, overskrift `b)` med «Endre navn» i den aktive oppgaven): radene til venstre og figuren ved siden av (`.d-work`), så 3D-figuren, bildepostene og «Tekstsvar:». Mangler svaret, står «Mangler svar» (`.answer-missing`).
- **Rader** (`.d-row`): nummer (`.d-nr`), inntastingen grå og mindre (`.d-in`) og svaret med pil (`.d-result`). Lange rader brytes mellom løsningene, som i CAS (se CASrad). En rad som ennå er for bred ved siden av figuren, legger figuren under radene og krympes, som i PDF-en (`fit.ts`); flaten ruller ikke. Knappen til høyre (`.answer-toggle`, `aria-pressed`) tar raden med (●) eller ut (○); en rad som er ute, dempes (`.d-off`). Valget angres med Ctrl+Z og gjøres om med Ctrl+Y, også mens flaten er åpen. Rader fra 3D har merket «3D» (`.tag3d`).
- **Figur** (`.answer-figure`, 340 × 255 px): utsnittet rammer inn punktene radene finner (nullpunkter, skjæringer, topp og bunn) og y-skjæringen. Finner radene ingen punkter, brukes grafikkens utsnitt, uten å utvides til 1:1 når det da ville blitt en stripe. «Juster» åpner dialogen (`.answer-adjust`) der figuren dras og zoomes; feltet (`.answer-adjust-view`) viser figuren i samme mål som i PDF-en, forstørret til dialogens bredde, med «Tilpass», «1:1» og «Ferdig». Dialogen er 640 px bred, så −, +, «Tilpass», «1:1», «Avbryt» og «Ferdig» står på én linje (#110); i et smalere vindu brytes «Avbryt» og «Ferdig» sammen (`.answer-adjust-finish`). Et aksetall ved kanten vises helt: figuren får en marg der tallet trenger plass, og grafen klippes fortsatt ved utsnittet (#108). I «Juster» står utsnittet i en fast rute med ramme rundt, så figuren følger musen også når margen endres.
- **Regneark og Python:** regnearket vises med verdier og formler, diagrammet ved siden av i figurbredden (340 px), med tekstene større enn i arket (`SheetChart textScale`), så de leses som aksetallene i CAS-figuren. Får en celle ikke plass ved diagrammet, står diagrammet under tabellen. Python står i full bredde med linjenumre (`.d-codelines`), utskriften til venstre og plottene til høyre (`.d-plots`).
- **Bildeposter** (`.answer-image`): bilder lagt inn med `answer_add_image`, med «Slett» som kan angres.
- **Svar uten deloppgave** (`.answer-orphan`, `role="note"`): svaret til en bokstav som ikke lenger har merke, med «Slett» som kan angres.
- **Tekstsvar:** se Tekstsvar under.
- Feil fra motoren står under feltet (`.answer-error`, `role="alert"`).

## Tekstsvar

Et tekstfelt med matte (`TextAnswer.tsx`, `role="textbox"`, navnet «Svar på b)»). Feltet (`.ta-edit`) ligger i en boks (`.ta-box`) med tre tilstander i `data-mode`:

- **done:** svaret vises som tekst med formler satt med Lete Sans Math. Tomt felt viser «Skriv svaret ditt her …» (`.ta-empty`).
- **text:** eleven skriver. Verktøylinja (`.ta-bar`) har «Sett inn matte» med snarveien ⌘M / Ctrl+M og «Ferdig».
- **math:** markøren står i en formel (`.ta-math` med et MathLive-felt). Verktøylinja viser «Tilbake til tekst», knapper for brøk, rot, potens og indeks (`.ta-tools`), og hintet (`.ta-hint`): «To mellomrom eller → på slutten går ut av formelen». Esc går ett nivå ut: fra formel til tekst, fra tekst til ferdig.

Formlene lagres som LaTeX i teksten, `\(…\)`, og linjeskift som `\n`. En ferdig formel er et eget element (`span.ta-math[data-latex]`, ikke redigerbart som tekst), Lim inn og Enter gir ren tekst og linjeskift.

**Klikk på svar (D342):** mens et tekstsvar er i bruk, kan eleven klikke på et CAS-svar i samme besvarelse (eller i CAS-loggen): verdien settes inn som en ferdig formel der markøren sto. Flatene og tastaturet er de samme som i CASrad (Alt+↑ i tekstsvaret markerer svaret på siste rad over i samme deloppgave). Rammen og pekeren vises bare mens et tekstsvar har fokus (`.answer-section:has(.ta-box:focus-within)`); ellers gjør et klikk på svaret i besvarelsen ingenting. Målet fanges ved trykket, før tekstsvaret mister fokus, og markøren settes tilbake der den sto (`registerTextAnswerTarget`). Er en formel åpen, holdes den åpen gjennom trykket (`hold`), og verdien settes inn i den, som med tastaturet; et drag eller et klikk uten verdi lukker den som før.

Se Deloppgavemerke for hvordan bokstavene lages og Levering for PDF-en.

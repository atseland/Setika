Kode: ui/src/components/common/ContextMenu.tsx, ui/src/components/probability/ProbabilityDistribution.tsx, ui/src/shared/popup.ts, ui/src/design/components.css

# Meny

Menyer for Arkiv, høyreklikk og ⋯ på rader, radmenyen i CAS og menyen i regnearket (høyreklikk, Shift+F10, langt trykk; se CASrad), «Flere» ved CAS-inntastingen, tolkningsmerket i CAS og varianter av verktøy.

- `.meny` har `role="menu"` og `.menyvalg` har `role="menuitem"` (`menuitemradio` med `aria-checked` for valg). Valget har ikon først, tekst, haken (`.hake`) for et valgt `menuitemradio` og eventuell hurtigtast i `.snarvei` til høyre. Haken står etter teksten, så valgene står kant i kant med gruppetitlene uten innrykk (T23).
- Variantmenyene bruker samme verktøyikon og familiefarge som hovedknappen. Navnet vises ved siden av ikonet.
- Hurtigtasten skrives for plattformen (`shortcut()` i `ui/src/shared/shortcuts.ts`): `Ctrl+D` på Windows og Chromebook, `⌘D` på Mac.
- Menyvalg som åpner en dialog, slutter med « …». Slett står alltid sist, etter en skillelinje, med navnet på objektet.
- Grupper skilles med `<hr>` og eventuelt en `.merkelapp`. Fordelingsvelgeren i Sannsynlighet (T30) er en knapp i `.velg` med `aria-haspopup="menu"` som åpner menyen med gruppene «Diskret» og «Kontinuerlig»; valgene er `menuitemradio` med ✓ på den valgte.
- I webappen har den første gruppen i Arkiv (Ny, Åpne, Lagre, Lagre som) en fast overskrift som sier at dokumentet bare huskes i denne fanen og slettes når fanen lukkes, og at læreren må lagre selv. Der nettleseren lagrer rett til fila (Chromium, `fileAccess()`) står «Lagre selv» (`filemenu.webNoteFile`), ellers «Lagre (last ned) selv» (`filemenu.webNote`, R3 T3-C-3). Overskriften er gruppens navn for skjermleser. En overskrift brytes ved 300px, så menyen ikke blir bred.
- Uthevet valg (piltaster eller hover) får `matte-flate`. Esc lukker og gir fokus tilbake til knappen som åpnet menyen. Et nytt klikk på knappen som åpnet menyen, lukker den (T16): `watchDismiss` får knappen som `opener` når den har `aria-haspopup`, lukker ved trykket og tar bort klikket som følger, så knappen ikke åpner menyen igjen. Er det ikke plass under knappen, står menyen over den, ikke oppå den, så knappen kan trykkes igjen (T33).
- Flater som åpnes av en knapp (Visning, Python-valg, Python-fil og ⋯-menyene) og høyreklikkmenyen deler oppførselen i `ui/src/shared/popup.ts` (`createPopup`, `watchDismiss`): klikk utenfor lukker uten å flytte fokus, Esc lukker også når fokus har falt ut av flaten og gir fokus tilbake til knappen, og første element i flaten får fokus ved åpning. Appens egne Esc-snarveier tar ikke tasten mens flaten er åpen. Rolle, `aria-haspopup`, `aria-expanded` og `aria-controls` settes i komponenten, siden rollen er ulik (meny, dialog, gruppe).

# Hurtigtaster

Hver kommando har én hurtigtast. Appen finner plattformen selv og viser tasten slik den plattformen skriver den: i menyer (`.snarvei`), verktøytips (`title`) og hjelpetekst (`.tast`). Tasten oppgis også i `aria-keyshortcuts`, med `Control` på Windows og Chromebook og `Meta` på Mac. `shortcut(kommando, plattform)` i `ui/src/shared/shortcuts.ts` gir alle tre, og tabellen `KEYS` der er kilden til hvilke kommandoer som har hvilken tast. Unntaket er Gi nytt navn, som virker på en valgt CAS-rad og en oppgavefane og er F2 skrevet rått i `casRowKeys` (`ui/src/components/cas/CasRowExtras.tsx`) og `ui/src/components/app/TaskTabs.tsx`.

## Regler

- **Menyer** viser kompakt form: `Ctrl+N`, `Ctrl+Shift+S` og `⌘N`, `⇧⌘S`.
- **Løpende tekst og verktøytips** bruker mellomrom rundt pluss: «Ctrl + Enter», «⌘ + Enter».
- **Mac** bruker tegnene ⌘ ⇧ ⌥ ⌃ ↩ ⌫ i rekkefølgen ⌃⌥⇧⌘. Windows og Chromebook skriver Ctrl, Shift og Alt.
- **Ingen kommando kan bare nås med en F-tast eller Delete.** Chromebook har ikke disse tastene, så der vises Søk+1 (F1) og Alt+Backspace (Delete).
- **Knapper** viser aldri hurtigtasten inne i knappen, bare i verktøytipset.
- **Webappen** viser ikke Ctrl+N for Ny: Chrome og Edge åpner et nytt nettleservindu og gir ikke
  tasten til siden (R2-WEB L1-C-06). I Safari på Mac vises heller ikke ⌘O for Åpne: Safari åpner sin
  egen filvelger, og en Setika-fil valgt der åpnes ikke i appen (`safariTakesOpen`).

## Kommandoer

Kommandoene med fast tast (Ny, Åpne, Lagre, Lagre som, Eksporter, Skriv ut, Innstillinger, Hjelp, Angre, Gjør om, Slett, Kjør, Stopp, formel i tekstsvar og avbryt verktøy) og tastene på hver plattform står i `KEYS` i `ui/src/shared/shortcuts.ts`. Det som ikke står der:

| Handling | Tast |
|---|---|
| Gi nytt navn (rad, oppgavefane) | F2 |
| Legg til / Regn ut / Send svaret | Enter (Return på Mac) |
| Velg verktøygruppe i linja | 1–7 (`ui/src/App.tsx`) |
| Gå ut av Python-editoren | Esc, så Tab (`ui/src/components/python/PythonEditor.tsx`) |

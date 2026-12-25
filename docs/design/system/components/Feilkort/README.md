Kode: ui/src/components/python/PythonErrorCard.tsx, ui/src/components/math/InputError.tsx, ui/src/design/components.css

# Feilkort

Forklarer en feil med elevens ord og gir en vei videre.

- `.feilkort` har `fysikk-flate`, `radius-l` og `role="alert"`. Ikonet er `penn`. Rødt brukes aldri.
- Overskriften sier hva som gikk galt. Teksten under foreslår en løsning («Mente du **radius**?»).
- I CAS står kilden under meldingen (`code`), med det feilaktige stedet markert (`mark`). Kan ikke mattefeltets innhold leses som tekst (`latex.*`), står feltets innhold der som formel, slik eleven skrev det (#102). Kortet forsvinner når eleven redigerer raden, så kilden aldri viser noe annet enn feltet.
- Én eller to handlinger som `.tekstknapp.kant` (rett feilen, gå til linjen). Koden gjentas ikke, editoren markerer allerede linjen.
- Den tekniske meldingen ligger sammenfoldet nederst: «Vis feilmeldingen fra Python».

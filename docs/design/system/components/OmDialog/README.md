Kode: ui/src/components/app/AboutDialog.tsx, ui/src/components/settings/SettingsDialogs.tsx, ui/src/styles/dialog.css

# Om-dialog

«Om Setika» er en vanlig modal dialog (se Dialog) med `class="about-dialog"`. Den åpnes fra Arkiv-menyen («Om Setika»). Apache 2.0 krever at NOTICE vises der appen viser tredjepartsmerknader, og det er her.

- **Tittel og lukking:** «Om Setika» med lukkeknapp («Lukk Om Setika»), og «Lukk» som hovedknapp nederst. Fokus står på lukkeknappen når dialogen åpnes, ikke på første lenke i NOTICE (E129).
- **Øverst:** «Setika» med «versjon *x*» (fra `package.json`) og «av Lektor Seland».
- **Personvern:** overskrift og fem korte avsnitt (`privacy.*`): ingen informasjonskapsler, ingen bruksmåling, ingen KI, hva tjeneren lagrer (bare en teknisk logg), og hva som lagres på maskinen. Påstandene er sjekket i `docs/personvern.md` (KR9).
- **Tilgjengelighet:** overskrift og lenke til tilgjengelighetserklæringen (KR7). Den står ikke i `NOTICE`, som følger med i andres versjoner.
- **Opphav** (`.about-notice`): linjene fra `NOTICE` i repoet, med nettadresser som lenker. I appen åpnes lenkene i systemets nettleser.
- **Lisens:** Apache License 2.0 som en sammenleggbar tekst (`.about-license`) som kan rulles og få fokus med tastaturet.
- **Tredjepartslisenser:** grupper (skrifter, Python-delen) med en sammenleggbar lisenstekst per del.
- **Kilde:** tekstene leses fra `LICENSE`, `NOTICE`, `docs/lisenser-skrifter.md`, `docs/lisenser-python.md` og `docs/lisenser/` og bakes inn når appen bygges, så dialogen virker uten nett og kan ikke komme ut av takt med filene.

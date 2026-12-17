# Spor `fil` (bølge 2)

Gren `t3/fil-app-platform-fixes`, worktree `t3-9f7d5d1c-28f4071f18383ff5`, fra main 34eba951.

## Ferdig
- 9d6c0961 E38 (4): `src-tauri/tauri.windows.conf.json` (bare NSIS, per bruker, norsk). Test `windows_bundle_is_per_user_nsis_in_norwegian` (setika-app). E73 (3): Linux-målene i `ui/scripts/licenses.py`, `licenses.json` laget på nytt (440 pakker), test `licenses_cover_every_cargo_package_on_every_platform`.
- 6c1cc6fd E87 (1)–(3): `ui/src/web/pageImages.ts` (grenser før tegning, manglende bilde), `jpeg_info` krever hel JPEG (`render/export.rs`). Tester: `ui/unit/page-images.test.ts`, `delivery.rs` (avkortet JPEG), e2e `web.test.mjs` «laster ikke ned en PDF av sidebilder der et bilde mangler».
- fa6565a5 E60 F7 (eldre underversjon avvises, `setika-doc/src/file.rs`, test `older_versions_are_refused`), E60 F2 (`PythonPanel.tsx`, e2e i `python-save.test.mjs`).
- 7ab051c4 E36 (1): lagring uten endring skriver ikke på nytt (`storage/host.rs`), test `saving_without_changes_leaves_the_file_as_it_was`.
- 28be8e67 E86 (1), (2), E89 (a), (b), E36 (7): `persist.ts`, `engine.ts`, `engine.worker.ts`. Tester i `ui/unit/web-persist.test.mjs` og `web.test.mjs`.

- d47d7fb3 E38 (21), (22): `Host::document_file`, `launch::waiting_for`, `forget_launched` går gjennom køen. Test `after_recovery_only_another_file_is_opened` (setika-app). e2e:app 44/44.
- 4e8e66c8 E73 (1), (2): `src-tauri/src/pdf.rs` (`stamp_dates`, `forget_in_recent` på Linux). Test-modul `dates`, `ui/e2e-app/pdf.test.mjs` sjekker dato og «Nylige filer». Linux på hermes 5/5 (`.git/linux-e2e/20261217-015734.log`).
- 2a632591 E26 (5): `recovery.rs` (kopi uten låsfil bare fra død prosess, hengende lenke er lås). Test `a_copy_without_its_lock_file_is_taken_only_from_a_process_that_is_gone`.
- 4c4987bc python-save F2-testen skrevet om (består, men skiller ikke rettingen fra gammel kode).
- 28ed2b9e `ui/e2e-app/linux/kjor.sh` speiler med `rsync --delete` og .gitignore-filter (en rest fra et annet spor knakk bygget på hermes).
- Flettet main (b2b46781, bare `kjoring/logg.md`). Workspace clippy og check rene, smoke:web 11/11.
- c6ca1a7a kjor.sh-kommentar og `docs/linux-test.md` beskriver speilingen.
- Etter flettingen: e2e:app 44/44 (`.git/testkjor/18ef28acecc9248e/cf16a6720475`), de 26 filene fra `affected` 317 ok, 0 feil (`.git/testkjor/18ef28acecc9248e/bb03da32070f`). E73 (2)-testen feiler med `forget_in_recent` slått av (4 mot 3 oppføringer), så den skiller rettingen.


## Rettingsrunden (PL, etter Astra)
- F1 efba0929: `ui/e2e-app/linux/mappe.sh` sjekker at målmappen på hermes er en ekte mappe under hjemmemappen uten lenker, før `rsync --delete`. Test `ui/unit/linux-mappe.test.mjs`. Hermes 5/5 (`.git/linux-e2e/20261217-024955.log`).
- F2 (persist.ts): størrelsesgrensen er fjernet; ingen kopi slettes for plassens skyld, bare av alderen (implementererens valg, `docs/webapp.md`). Tester «en bortlagt fane har arbeidet over grensen, også etter «Forkast»/«Gjenopprett»», feilet på gammel kode.
- F3 54a17e86: `latest = null` etter vellykket Ny/Åpne i `engine.ts`; `notStarted` prøver igjen når en motor har virket. e2e «starter ikke det forrige dokumentet igjen når motoren stopper rett etter Ny», og FSA-testen etter Åpne er endret; begge feilet på gammel kode.
- F4 51f54fe7, 7288c297: `Host::open` setter avtrykket (`saved_form`, i `deep::run`). Tester `saving_an_opened_file_without_changes_keeps_its_modified_time` og e2e «lagrer en åpnet fil uten endring med de samme bytene»; begge feilet uten rettingen.
- F5 ff906550: E60 F2 fantes ikke på main: Solid 2 holder `value` på `<select>`, målt verdi var «a» hele tiden uten tilbakestilling. Rettingen er tatt ut; testen sjekker velgeren uten venting (vern).
- ARCHITECTURE-setningen om filsystemer uten låser er rettet (12eb31d7).
- E26 (5): (b) rettet 12eb31d7, `lock_retrying` (test `a_passing_lock_error_is_tried_again`). (a) plattformen: uten låser i filsystemet kan bare en PID på denne maskinen sjekkes; en økt på en annen maskin mot samme mappe kan ingen prosess-sjekk se. (c) dekket av 2a632591: en kopi uten låsfil tas bare når PID-en bevislig er borte; at den pausede økten mister låsfila sin, kommer av at filsystemet ikke kan låse og opprette i ett steg.
- Etter fletting av main (bare kjøringsfiler): Rust 1431 ok, unit 121, smoke:web 11/11, e2e:web web+web-lagring 73/73, 26 e2e-filer 317 ok, smoke 11/11, e2e:app 44/44.

## Pågår
- Ingenting. Sluttrapport til PL.

## Avtaler med PL
- Utelatt (eierskap): E60 F8 og «nytt navn under input()» (`panels/python.rs`, spor `ui`), E36 (4) (`backend/transport.ts`), E26 (1) (krever at `RecoveryDialog.tsx` spør `recoverable()` igjen etter «Forkast»).
- E26 (2) er bevisst (trygg retning), E26 (3) foreldet (Q22: lagring skriver over), E36 (5) er et UX-forslag.

## Forkastet
- E89 (b): å skrive nye kopier over redningskopien når flyttingen feiler (ville slettet den eneste lagrede kopien).
- E26 (1) bare i backend: `due()` er falsk mens `found` er satt, så autolagring ville stått.

## Neste
- `cargo clean` etter rapporten. PL fletter; `ui` overtar `engine.ts` og `components/python/` etterpå.

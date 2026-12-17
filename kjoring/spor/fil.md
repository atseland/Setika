# Spor `fil` (bølge 2)

Gren `t3/fil-app-platform-fixes`, worktree `t3-9f7d5d1c-28f4071f18383ff5`, fra main 34eba951.

## Ferdig
- 9d6c0961 E38 (4): `src-tauri/tauri.windows.conf.json` (bare NSIS, per bruker, norsk). Test `windows_bundle_is_per_user_nsis_in_norwegian` (setika-app). E73 (3): Linux-målene i `ui/scripts/licenses.py`, `licenses.json` laget på nytt (440 pakker), test `licenses_cover_every_cargo_package_on_every_platform`.
- 6c1cc6fd E87 (1)–(3): `ui/src/web/pageImages.ts` (grenser før tegning, manglende bilde), `jpeg_info` krever hel JPEG (`render/export.rs`). Tester: `ui/unit/page-images.test.ts`, `delivery.rs` (avkortet JPEG), e2e `web.test.mjs` «laster ikke ned en PDF av sidebilder der et bilde mangler».
- fa6565a5 E60 F7 (eldre underversjon avvises, `setika-doc/src/file.rs`, test `older_versions_are_refused`), E60 F2 (`PythonPanel.tsx`, e2e i `python-save.test.mjs`).
- 7ab051c4 E36 (1): lagring uten endring skriver ikke på nytt (`storage/host.rs`), test `saving_without_changes_leaves_the_file_as_it_was`.
- 28be8e67 E86 (1), (2), E89 (a), (b), E36 (7): `persist.ts`, `engine.ts`, `engine.worker.ts`. Tester i `ui/unit/web-persist.test.mjs` og `web.test.mjs`.

## Pågår
- e2e:web for web.test.mjs og web-lagring.test.mjs. Deretter E26, E38 (21), (22), E73 (1), (2).

## Avtaler med PL
- Ingen ennå. Utelatt (eierskap): E60 F8 og «nytt navn under input()» ligger i `panels/python.rs` (spor `ui`). E36 (4) krever `backend/transport.ts`.

## Forkastet
- E89 (b): å skrive nye kopier over redningskopien når flyttingen feiler (ville slettet den eneste lagrede kopien).

## Neste
- E26 i `setika-doc/src/recovery.rs`.

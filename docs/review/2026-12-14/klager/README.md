# Strukturklager 2026-12-14

Seks Sonnet-agenter leste hver sin del av kodebasen (skrivebeskyttet, ingen bygg eller tester) og klaget på struktur, unødvendig kode og vedlikehold. Funnene er agentenes lesning, merket [kode]/[docs]; bare K1, K2 (to `invoke_handler`-lister), K4 og K5 er kontrollert av orkestratoren. Backlog, ikke bestemt (forslag fra agentene).

Rapporter: [api.md](api.md), [cas-expr-num.md](cas-expr-num.md), [geo-space.md](geo-space.md), [workspace-tauri.md](workspace-tauri.md), [ui.md](ui.md), [tester.md](tester.md).

| Kode | Funn | Kilde |
|---|---|---|
| K1 | `skolecas-api/src/cas_rows.rs` er 4771 linjer med minst åtte ansvar; `pass()` er 494 linjer. | api F1 |
| K2 | Kommandonavn registreres tre steder (`rpc::dispatch`, `handles()`-par, `contract::READ/WRITE_COMMANDS`), og `src-tauri` har to nesten like `invoke_handler`-lister. | api F2, workspace F3 |
| K3 | UI-kall har håndskrevne nyttelast- og svartyper (172 `call<T>`); Rust kan endre felt uten at `tsc` merker det. | ui F1 |
| K4 | `ui/e2e/affected.mjs` foreslår bare 2 av python-e2e-filene og mangler regler for flere andre filer. | tester F6 |
| K5 | `skolecas-api/tests/` har 71 filer uten `common/`; hjelpere kopiert ~40 ganger; 163 testbinærer. | tester F1, F2 |
| K6 | Matematikk i api-laget (diskrete kvantiler, Douglas-Peucker, kjeglesnittlikninger). | api F4 |
| K7 | `Definition` speilet i åtte match-tabeller i geo; skjult `thread_local!`-tilstand i utregningen. | geo F1, F2 |
| K8 | Duplikater: 3D-syntaks i space og geo, `CasMode` i api og doc, `Command` = `CasOp`, utkastlogikk i `answers.ts` og `delivery.ts`. | geo F3, api F6, cas F3, ui F2 |
| K9 | `skolecas-api` er 39 % av workspacet og drar rasterisering/eksport inn i wasm-bygget. | workspace F1 |
| K10 | Popup-menyen kopiert 4–5 ganger i ui; `state.ts` har fem ansvar; mulige importsirkler (ikke bekreftet). | ui F3, F5 |

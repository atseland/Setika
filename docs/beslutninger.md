# Beslutninger bak CLAUDE.md

`CLAUDE.md` sier hva som gjelder nå. Her står når og hvorfor reglene kom, og hvem som valgte dem. Nyeste først.

| Dato | Hvem | Regel | Hvorfor |
|---|---|---|---|
| 2026-12-14 | Brukeren | Ingen bakoverkompatibilitet før appen er signert for Mac (public beta). Spor av bakoverkompatibilitet i kodebasen fjernes. | Det finnes ingen gamle filer som må kunne åpnes, og rester fra før sammenslåingen til én flate (2026-12-09) lå igjen og villedet agentene. |
| 2026-12-14 | Brukeren («Enig med alle, kjør», R1–R4) | `CLAUDE.md` ryddet for historikk (denne fila tok den over). Redigeringsvakta i `agent-guard.sh` er fjernet: Bash-redigering i `crates/`, `ui/` og `src-tauri/` nektes ikke lenger. Rundereglene står bare i `CLAUDE.md` («Review og rettingsrunder»). | På 8 dager nektet redigeringsvakta 211 kall i 83 økter. Mange var falske treff (omdirigering til `/tmp`, skrapemappa), og resten var agenter som prøvde den naturlige veien igjen og igjen. `git diff` og testene fanger feil i en redigering uansett. |
| 2026-12-14 | Agentens valg, ut fra brukerens beta-regler T1, T2, T5 | Beta-reglene (bare blokkere og viktige rettes, triage før retting, én rettingsrunde, regresjon rettes uten ny kontroll) gjelder nå generelt og erstatter «maks to rettingsrunder per gren». | Runde 1 og 2 i betaen brukte ca. 4,5 timer på retting og nye kontroller av mindre funn og kanttilfeller. Runde 3 under de nye reglene flettet alle grenene på ca. 2,5 timer uten blokkere i vanlig bruk. Brukeren kan snu dette. |
| 2026-12-14 | Brukeren | `rydd-worktrees.sh --nå <worktree>` rett etter fletting og push. | Disken. |
| 2026-12-13 | Brukeren | Beta-gjennomgangen, se `docs/review/2026-12-13/beta/README.md`. | Første offentlige beta. |
| 2026-12-11 | Brukeren | Biome-formatering stopper `pnpm -C ui build`; oxlint med Solid 2-regler og typebevisste regler; lint-regler bare som `error` (vurdering i `docs/review/2026-12-11/lint-kartlegging.md`). Designsjekken i build. | Felles format og færre stille feil. |
| 2026-12-11 | Brukeren | Orkestratoren kan kjøre full e2e ved milepæler; agenter i worktrees aldri. Skjermbilder til UI-review fra den ekte appen, lyst tema først. | Full e2e ble kjørt for ofte; skjermbilder fra hodeløs nettleser var misvisende. |
| 2026-12-09 | Brukeren | `e2e:app` regnes ikke som hele suiten. Samme kode og kommando gir det lagrede resultatet fra køen. (Q8 om redigering med Edit ble fjernet 2026-12-14.) | Unngå å kjøre det samme på nytt. |
| 2026-12-08 | Brukeren | Doc-tester kjøres med `cargo test --doc` ved siden av nextest. E2e kjører fem filer samtidig med testserveren bygget én gang. Maks to e2e-kjøringer samtidig på maskinen; én kjøring er én løype gjennom filene. | Full e2e tok ca. 15 min og ble kjørt for ofte. |
| 2026-12-06 | Brukeren | CI er slått av til lansering. | Kjøretid og kostnad før lansering. |
| 2026-12-04 | Brukeren, etter review av agentenes arbeid | Reglene under «Arbeidsmåte»: felles kontrakter før parallelle bølger, ustabil test stopper flettingen, flettekø, status, sluttrapport, commit før ventinger, drep på PID. | Agentene kolliderte i delte filer og lot ustabile tester gå. |

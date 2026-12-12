# To flater: kjente kappløp etter Codex-review runde 2 (spor E)

Rettet 2026-12-12 (E29). Testene i `ui/e2e/to-flater.test.mjs` holder tilbake svar eller
simulerer hentefeil. Radene har fortsatt radnummer, i tråd med brukerens valg O1.

| Kode | Rettelse |
|---|---|
| F2 | Arbeidsflaten og angreknappene venter på siste flatevalg. Hurtigtastene følger samme regel. |
| F3 | Slippet husker flaten før det venter på siste bevegelse. |
| F6 | Ved tre hentefeil bekrefter motoren retur til sist viste flate før den åpnes. |
| F11 | Forslag og tolkningsvalg ignoreres mens sletting venter på svar. |
| F12 | Ved sent svar på «Flytt til 3D» synkroniseres motoren med elevens nyeste fanevalg. |

Ikke verifisert: e2e-testen for F10 (dobbeltklikk) er ikke sjekket rød på koden før rettingen.

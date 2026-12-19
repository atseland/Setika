# Personvern i Setika

KR9 i [udir-krav.md](udir-krav.md): personvern på én side. Teksten eleven ser, står i «Om Setika» (Arkiv-menyen,
`ui/src/components/app/AboutDialog.tsx`, tekstene `privacy.*` på bokmål, nynorsk og engelsk). Her står hver påstand
med det som viser den. Sjekket 2026-12-19 (langkjøringen, spor `bygg`); sjekk igjen når appen, webtjeneren eller
`deploy/Caddyfile` i Math-RAG endres.

| Påstand | Bevis |
|---|---|
| **Ingen informasjonskapsler** | Ingen kode setter `document.cookie` (søk i `ui/src`). `ui/e2e/web-domene.test.mjs` sjekker at ingen svar har `Set-Cookie`, at nettleseren ikke har noen informasjonskapsel og at `document.cookie` er tom, fra sidelast til Python. https://cas.lektorseland.no/ og `/app/` svarte uten `Set-Cookie` 2026-12-19 (Caddy som statisk filtjener). |
| **Ingen bruksmåling, ingen reklame, ingenting fra andre nettsteder** | `ui/scripts/check-offsite.mjs` stopper bygget når det peker ut av domenet (KR3, [drift.md](drift.md)); `web-domene.test.mjs` viser at nettleseren ikke ber om noe utenfor domenet; CSP-en er `default-src 'self'` (`src-tauri/tauri.conf.json`). Feil i grensesnittet går til skallets stderr (`ui/src/shared/crash.ts`, `log_frontend_error` i `src-tauri/src/lib.rs`), ikke ut av maskinen. Lenker i «Om Setika» åpnes bare når eleven klikker, og er tekst under eksamen. |
| **Ingen KI** | Ingen avhengighet eller kode kaller en språkmodell eller en KI-tjeneste (søk etter leverandørnavn i `ui/src`, `crates/`, `src-tauri/src` og manifestene). Svarene kommer fra motoren i `crates/` og Pyodide i nettleseren. |
| **Ingenting av det eleven skriver, lagres på tjeneren** | Webappen er statiske filer (`ui/dist-web/`); motoren og Python kjører i nettleseren, og ingen kode sender dokumenter eller inndata til tjeneren. Desktopappen har ingen tjener. |
| **Tjeneren fører en teknisk logg** | Caddy på cas.lektorseland.no logger hver forespørsel som JSON (`log` i `static_site`, `deploy/Caddyfile` i Math-RAG): klientens IP-adresse, tid, sti og nettleser. Informasjonskapsler, `Authorization`, `Referer` og spørrestrengen fjernes (`redact`). Docker roterer loggen ved 10 MB × 3 (`deploy/README.md` i Math-RAG) [docs]; den ukentlige sikkerhetskopien av hele tjeneren hos Hostinger kan ha den med [docs]. |
| **Det som lagres, ligger på maskinen** | Desktop: dokumentene der eleven lagrer dem, og en sikkerhetskopi av økten i appens datamappe (`autosave-<id>.setika`, [ARCHITECTURE.md](ARCHITECTURE.md)). Webappen: dokumentet per fane i IndexedDB og `sessionStorage` (`ui/src/web/persist.ts`), valg som språk og innstillinger i `localStorage` (`ui/src/state/choices.ts`), alt i nettleserens lager for nettstedet. |
| **Automatisk oppdatering (desktop, KR16)** | Bare i bygg der eieren har lagt inn nøkkel og adresse (`pakking/oppdatering/tauri.updater.conf.json`); bygget som sendes ut nå, og bygg for appbutikkene og webappen har den ikke (`configured` i `src-tauri/src/update.rs`, testen `the_shipped_config_has_no_updater`). Når den er på, sender appen én `GET` ved oppstart til én fast adresse uten variabler (testen `the_template_needs_a_key_and_an_address_before_it_counts`), med `User-Agent: tauri-plugin-updater/<versjon>` (`UPDATER_USER_AGENT` i pluginen) og ellers ingen egne headere; tjeneren ser IP-adresse, tid og User-Agent, ikke appens versjon, plattform eller noe eleven har skrevet. Finnes en ny versjon, lastes pakken for plattformen ned fra adressen i svaret, så tjeneren ser da også plattformen (Windows, macOS eller Linux). Appen sjekker ikke når den ikke kan bytte ut seg selv uten administratorpassord (`installable`: macOS-appen i en mappe eleven ikke kan skrive, Linux utenom AppImage). Eleven kan slå den av i innstillingene, skolen sentralt (`docs/utrulling.md`), og den sjekker og installerer aldri under eksamen (`may_update`). Teksten `privacy.update` i «Om Setika» vises bare i bygg med oppdatering. |

## Ikke dekket her

- **Landingssiden** (https://cas.lektorseland.no/, repoet `lektorseland_no`) er ikke sjekket utover at den svarer uten
  `Set-Cookie`. Den lenker ikke til denne teksten; det krever en endring der og eierens ja for utrulling.
- **Egen hosting** ([drift.md](drift.md)): den som hoster en kopi, eier sin egen logg og må si det i sin egen erklæring.
- **Eksamen:** hva som lagres i eksamensmodus, står i [eksamensmodus.md](eksamensmodus.md).

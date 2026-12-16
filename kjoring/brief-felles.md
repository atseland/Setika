# Felles brief for sporene (skrevet av PL)

Les dette, mandatet øverst i `CLAUDE.md` (det går foran «Fra før kjøringen») og `docs/ARCHITECTURE.md` for ditt
område før du endrer noe. Briefen fra PL sier hvilke delpunkter og filer du eier.

## Mål

Hvert delpunkt du får, skal være rettet i vanlig bruk og i nærliggende tilfeller: rett årsaken, ikke bare
eksempelet, og ikke la halve løsninger stå. Ingen nye feil. Et galt svar som ser riktig ut er verst; en
feilkode godtas bare der matematikken eller plattformen ikke kan gi et riktig svar, og da sier meldingen hva
eleven kan gjøre. Valg skal dra mot bedre UI/UX.

## Arbeidsgang

1. Gjenskap feilen før retting: `cargo run -p setika-api --example gap_runner < saker.jsonl` (se formatet i
   `crates/setika-api/examples/gap_runner.rs`), en test eller i appen. Lar den seg ikke gjenskape, skriv det i
   rapporten med det du prøvde, og gå videre.
2. Test på laveste lag som feiler uten rettingen (sjekk at den feiler først).
3. Før commit, i worktreen: `cargo fmt --all`, `pnpm -C ui format`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo nextest run -p <crate>` og `cargo test --doc -p <crate>` for berørte crates, `cargo check --workspace --all-targets`,
   `pnpm -C ui build` når UI er endret, `UPDATE_TS=1 cargo test -p setika-api --test contract` når kommandoer
   eller DTO-er er endret. E2e: `pnpm -C ui affected` sier hvilke filer; kjør dem i én kommando i forgrunnen
   (Bash-timeout 600000): `pnpm -C ui e2e:files e2e/<fil>.test.mjs …`. Kode 75 = køen er full, prøv igjen senere.
   `pnpm -C ui e2e:app` når endringen gjelder `src-tauri/`, 3D/WebGL eller WKWebView. Aldri hele suiten.
4. Commit ofte, med norsk melding. Oppdater `kjoring/spor/<spor>.md` ved hver commit: ferdig (stier,
   kommandoer, testnavn), pågår, avtaler med PL, forkastede veier med grunn, neste handling.
5. Når alt er gjort: flett inn `main` (`git merge main`), kjør de berørte testene igjen, commit, og kjør
   `cargo clean` i worktreen til slutt.

## Regler

- Rør bare filer briefen gir deg. Trenger du en fil et annet spor eier, eller en ny kommando i `commands.rs` eller
  en DTO-endring som du ikke eier: skriv det i rapporten og løs det du kan uten.
- Feilkoder: nye nøkler i `ui/src/i18n/errors/{nb,nn,en}.json` kan legges til (alle tre språk). Bare sporet som
  eier feilkodene, endrer eller fjerner eksisterende nøkler. Rediger aldri `ui/src/generated/` for hånd.
- `docs/gjenstar.md` rører du ikke. PL fjerner punktene etter fletting. Andre docs (`LIMITATIONS.md`,
  `en-flate.md`, `inntasting.md`, `ARCHITECTURE.md`) oppdaterer du når oppførselen endres, og fører valg du tar
  der andre finner dem, merket som ditt forslag.
- Repoet er offentlig: skriv aldri NDLA-oppgavetekster eller tall fra NDLA-sakene inn i repoet. Ingen
  hemmeligheter. Clean room: ingenting fra GeoGebra.
- Prosesser stoppes på lagret PID, aldri `pkill`/`killall`. Ingen globale installasjoner. Ikke `--release`.
- Subagenter (Haiku eller Sonnet) kan lese og søke for deg, men kjører ikke e2e og aldri med effort `max`.
  Står du fast, spør `advisor` (Fable).
- Ingen push. Ingen endring i `CLAUDE.md`.
- Etter en komprimering: les `kjoring/spor/<spor>.md` først.

## Rapport til PL (siste melding)

Delt i **gjort** (per delpunkt: hva, testnavn, commit), **utelatt** (med grunn) og **ikke verifisert**, med
funn merket [kode] eller [docs]. Siste linje: gren, siste commit-hash, og testkommandoene med resultat og sti
til loggen under `<git-common-dir>/testkjor/`.

## Ferdig når

- Hvert delpunkt er rettet med test som feilet før rettingen, eller står under «utelatt» med grunn.
- fmt, clippy, nextest og doc-tester for berørte crates, `cargo check --workspace --all-targets`, `pnpm -C ui build`
  (ved UI-endring), contract-testen (ved DTO/kommando) og de berørte e2e-filene er grønne etter at `main` er
  flettet inn.
- Docs som beskriver oppførselen er oppdatert; åpne punkter i docs står fortsatt åpne.
- `kjoring/spor/<spor>.md` er oppdatert, og `cargo clean` er kjørt.

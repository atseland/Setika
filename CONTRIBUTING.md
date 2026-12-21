# Bidra til Setika

Setika er en norsk CAS- og matteapp for elever og lærere på 10. trinn og i videregående skole. Den skal gi riktige
svar og aldri et galt svar som ser riktig ut. Denne fila er skrevet for kodeagenter (Codex, Claude Code, Gemini i
Antigravity og andre) og for menneskene som styrer dem. Følg den hele, også når oppgaven du har fått virker liten.

## Alle endringer går gjennom en pull request

- Push aldri direkte til `main`. Lag en gren fra siste `main` (i en fork hvis du ikke har skrivetilgang), commit
  der og åpne en pull request mot `main` i `atseland/Setika`.
- Én sammenhengende endring per PR. Rett ikke ting du kom over underveis i samme PR; nevn dem i beskrivelsen.
- Ikke slå sammen din egen PR, og ikke bruk `--no-verify` eller hopp over en sjekk som feiler. Eieren slår sammen.
- Push til `main` ruller ut webappen på https://cas.lektorseland.no/app/. Derfor gjelder dette også om du har
  skrivetilgang. Unntaket er eierens egne agenter, som følger `CLAUDE.md`.

## Før du skriver kode

1. Les `docs/ARCHITECTURE.md`. Backend er Rust (crates/ og src-tauri/); `ui/` er bare visning.
2. Se om saken står i `docs/gjenstar.md` eller i en issue, og om et valg allerede er tatt i `docs/beslutninger.md`.
   Et valg som står der, gjelder.
3. Appen er ferdig bygget. Nye funksjoner, ny UX og nye kommandoer avtales i en issue før du skriver kode. En PR
   med en ny funksjon som ikke er avtalt, blir lukket.

## Regler som ikke kan brytes

- **Riktighet først.** Gi heller en feilmelding enn et svar du ikke er sikker på. Rett årsaken på laveste lag,
  ikke bare eksempelet.
- **Clean room:** kopier aldri kode, tekst, ikoner eller ressurser fra GeoGebra, og ikke bruk dem som fasit.
- **Repoet er offentlig.** Skriv aldri inn oppgavetekster, tall eller fasiter fra NDLA, lærebøker,
  eksamenssett.no eller Udirs eksamener, heller ikke i tester. Lag egne tall. Ingen hemmeligheter, nøkler eller
  personopplysninger.
- **Desimaltegnet er punktum** i inndata og visning.
- **Ganging uten tegn** er lov bare der den er entydig (`2x`, `2(x+1)`). Et navn foran `(` som ikke er en
  funksjon, krever `*`. Detaljer i `docs/inntasting.md`.
- **Ingen bakoverkompatibilitet:** et formatbytte kan gjøre eldre filer uleselige. Ikke skriv kode for å lese
  gamle formater.
- **Feilmeldinger er koder** (`msg!`), med tekster bare i `ui/src/i18n/errors/{nb,nn,en}.json`.
- **Genererte filer** i `ui/src/generated/` redigeres aldri for hånd (se under).
- **Hjelpen følger koden.** Endrer du noe eleven ser eller kan gjøre, oppdaterer du hjelpen i samme PR:
  registeret i `crates/setika-api/src/commands_help/registry/` og sidene i `hjelp/`, etter `docs/hjelp-stil.md`.
- **Eksamensmodus:** featuren `e2e-webdriver` skal aldri med i et bygg som sendes ut. Start aldri Safe Exam
  Browser på din egen maskin; den tar over maskinen.
- **Utrulling:** ikke endre `.githooks/`, CI eller noe som ruller ut, uten at det er avtalt i en issue.

## Sjekker før du åpner PR-en

Kjør disse og ta med resultatet i beskrivelsen:

```sh
cargo fmt --all
pnpm -C ui format
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run -p <crate>        # for hver crate du har endret
cargo test --doc -p <crate>         # nextest kjører ikke doc-tester
cargo check --workspace --all-targets
pnpm -C ui build                    # kjører også lint og designsjekken
pnpm -C ui unit
pnpm -C ui affected                 # sier hvilke e2e-filer endringen berører
pnpm -C ui e2e:files e2e/<fil>.test.mjs …
```

- Endrer du kommandoer eller DTO-er: `UPDATE_TS=1 cargo test -p setika-api --test contract`.
- Endrer du hjelpen eller noe den viser: `UPDATE_HJELP=1 cargo test -p setika-api --test hjelp`.
- Retter du en feil i en utregning: gjenskap den først med
  `cargo run -p setika-api --example rad_runner < saker.jsonl`, og legg til en test som feiler uten rettingen.
- Endrer du noe eleven ser: legg ved et skjermbilde i lyst tema.
- Kjør ikke hele e2e-suiten (`pnpm -C ui e2e`); de berørte filene er nok. Mer om testene i `docs/TESTING.md`.

## Beskrivelsen av PR-en

Skriv på norsk (bokmål), kort og konkret:

- **Hva og hvorfor:** feilen eller issuen, og årsaken du fant.
- **Endringen:** hva du endret, og valg du tok som ikke er åpenbare fra diffen.
- **Testet:** kommandoene over med resultat, og testen som feiler uten rettingen.
- **Ikke verifisert:** det du ikke fikk kjørt, for eksempel Windows, Linux eller den ekte appen, og hvorfor.
- **Agent:** hvilket verktøy og hvilken modell som skrev endringen.

## Lisens

Setika er lisensiert under Apache License 2.0 (`LICENSE`). Det du bidrar med, lisensieres under samme lisens
(punkt 5 i lisensen). Navnet Setika er ikke en del av lisensen; se `TRADEMARK.md`.

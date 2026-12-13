# Oppdrag for reviewere i runde 1

Du er reviewer i runde 1 av beta-gjennomgangen av SkoleCAS. Les først `docs/review/2026-12-13/beta/README.md` (mål, brukerens valg og alvorlighetsgrad), og deretter `CLAUDE.md` og `docs/ARCHITECTURE.md`. Skriv på norsk (bokmål).

Målgruppen er lærere i videregående skole som bruker appen på Windows (først) og Mac. Finn det som hindrer en offentlig beta, i området du har fått tildelt.

## Regler

- **Bare lesing.** Ikke endre filer i `crates/`, `ui/`, `src-tauri/` eller andre steder i repoet. Ikke commit. Det eneste du skriver i repoet, er rapportfilen din.
- **Skrivefiler** for eksperimenter legges i `/tmp/skolecas-beta-r1/<din-id>/`.
- **Ikke kjør e2e** (`pnpm e2e*`), `e2e:app` eller `skjermbilder:app`. Ikke start utviklingsservere.
- **Kjør gjerne motoren:**
  - CAS-rader slik appen kjører dem: `cargo run -q -p skolecas-api --example gap_runner < saker.jsonl`. Formatet står øverst i `crates/skolecas-api/examples/gap_runner.rs`.
  - Rust-tester for et crate: `cargo nextest run -p <crate> <filter>`.
  - En fasit med SymPy eller SciPy: `uv run --with sympy --with scipy python ...`.
  - Mange agenter deler `target/`, så et bygg kan vente på låsen. Det er normalt.
- **Clean room:** ikke kopier kode, tekst eller ressurser fra GeoGebra.
- **Ikke rapporter det som allerede står som kjent begrensning** i `crates/skolecas-cas/LIMITATIONS.md` eller i `docs/gjenstar.md`, med mindre du mener det er en blokker for betaen. Si i så fall hvorfor.

## Hva som teller

- **Viktigst er det en lærer treffer i vanlig bruk:** feil svar som ser riktige ut, krasj, heng, datatap, og flyter som ikke lar seg fullføre.
- **Gjenskap det du kan.** Et funn du har kjørt, veier mer enn et funn du bare har lest i koden.
- **Kvalitet over antall.** 5 sikre funn er bedre enn 30 gjetninger. Maks 25 funn.

## Rapport

Skriv rapporten til `docs/review/2026-12-13/beta/runde1/<område>-<modell>.md`, for eksempel `L2-gpt.md` eller `L2-claude.md`. Hvert funn har denne formen:

```
### <område>-<G|C>-<nr>: <kort tittel>
- Alvor: blokker | viktig | mindre
- Hvor: flate/felt (CAS, 2D, 3D, regneark, …), språk, grader/radianer hvis relevant
- Gjenskaping: eksakt inndata og trinn
- Observert: …
- Forventet: … (med fasit eller begrunnelse)
- Bevis: [kjørt] <kommando> | [kode] <fil:linje> | [docs] <fil>
- Forslag: én–to setninger om retting
- Sikkerhet: høy | middels | lav
```

Avslutt rapporten med tre avsnitt:
- **Dekket:** hva du gikk gjennom.
- **Ikke dekket:** hva du ikke rakk.
- **Ikke verifisert:** hva du ikke fikk sjekket.

Svar til slutt med filstien og antall funn per alvorlighetsgrad.

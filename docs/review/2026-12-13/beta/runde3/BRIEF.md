# Oppdrag for reviewere i runde 3

Du er reviewer i runde 3 av beta-gjennomgangen av SkoleCAS. Les først `docs/review/2026-12-13/beta/README.md`. Der står målet, brukerens valg, alvorlighetsgraden, justeringene F1–F6 og loggen over hva runde 1 og 2 rettet. Les så `CLAUDE.md` og `docs/ARCHITECTURE.md`. Skriv på norsk (bokmål).

Målgruppen er lærere i videregående skole. De bruker appen på Windows først og på Mac. Webappen slippes også, så lærerne kan prøve uten å installere.

**Dette er nytt i runde 3 (F6, brukerens valg 2026-12-14):** runde 1 og 2 fant mest matematiske kanttilfeller. Runde 3 følger læreren gjennom de vanlige flytene. Spørsmålet er om en lærer som får betaen i dag, kommer gjennom uten å stå fast, miste arbeid eller få et galt svar som ser riktig ut. Se på `main` slik den er nå (commit `<SHA settes ved start>`). Se også rettingene fra runde 2: `git log --oneline e0e2b101..<SHA>` og diffen for området ditt.

Ikke rapporter det som står i `runde1/funn.md`, `runde2/funn.md`, `docs/gjenstar.md` eller `crates/skolecas-cas/LIMITATIONS.md`. Unntaket er når en retting ikke virker, eller når du mener noe der er en blokker for betaen. Si i så fall hvorfor. Konstruerte matematiske kanttilfeller teller ikke i denne runden.

## Områder

- **T1: Første møte og filer.**
  - Installasjon og første start på Windows (`docs/windows-test.md`, `src-tauri/`). Startvinduet ved 1366 × 768 og 125–150 % skalering.
  - Språkvalg (nb, nn, en).
  - Åpne en elevfil med dobbeltklikk (`.skcas`).
  - Lagre, Lagre som, sikkerhetskopier og «Filen er endret».
  - Åpne en fil fra en eldre versjon.
- **T2: Lage en prøve eller et undervisningsopplegg.** Et dokument med oppgaver, CAS, graf, konstruksjon, regneark og sannsynlighet, så PDF-eksport. Følg en realistisk R1-, S1- eller 1T-oppgave fra start til PDF, og se særlig på:
  - om tekst, feilmeldinger og hjelp leder læreren videre;
  - om PDF-en viser det læreren forventer.
- **T3: Webappen som prøveversjon** (`docs/webapp.md`, `ui/src/web/`, `crates/skolecas-web`).
  - Åpne en fil, lagre den og fortsette dagen etter.
  - Hva skjer når nettleseren lukkes eller krasjer.
  - Forskjeller fra skrivebordsappen som en lærer vil bli forvirret av.
- **T4: Regresjoner fra runde 2.** Gå gjennom diffen `e0e2b101..<SHA>` i CAS, geometri, statistikk, webapp og skrivebordsapp. Finn nye gale svar eller ødelagte flyter i vanlig bruk. Bruk varianter nær tilfellene som er testet.

## Regler

- **Bare lesing.**
  - Ikke endre filer i `crates/`, `ui/`, `src-tauri/` eller andre steder i repoet.
  - Ikke commit. Det eneste du skriver i repoet, er rapportfilen din.
- **Skrivefiler** for eksperimenter legges i `/tmp/skolecas-beta-r3/<din-id>/`.
- **Ikke kjør** e2e (`pnpm e2e*`), `e2e:app` eller `skjermbilder:app`, og ikke start utviklingsservere. Orkestratoren kjører den ekte appen og Windows-VM-en.
  - Trenger et funn bekreftelse i den ekte appen eller på Windows, skriv nøyaktige trinn under «Ikke verifisert».
- **Kjør gjerne motoren:**
  - CAS-rader slik appen kjører dem: `cargo run -q -p skolecas-api --example gap_runner < saker.jsonl`.
  - Rust-tester: `cargo nextest run -p <crate> <filter>`.
- **Clean room:** ikke kopier kode, tekst eller ressurser fra GeoGebra.

## Hva som teller (F1)

- **Blokker:** et galt svar som ser riktig ut, datatap eller ødelagt fil, krasj eller heng, eller en lærerflyt som ikke lar seg fullføre, i vanlig bruk. Feil som bare finnes på Windows, teller like mye.
- **Viktig:** noe en lærer treffer i vanlig bruk og blir forvirret eller hindret av.
- **Mindre:** resten. Skriv hvert mindre funn på én linje, uten den fulle malen. Mindre funn rettes ikke i betaen (T1). De føres i `docs/gjenstar.md`.
- **Utløses (T5):** merk hvert funn med enten «vanlig bruk» (en lærer eller elev treffer det i en vanlig oppgave) eller «kanttilfelle» (krever uvanlig inndata, ekstreme tall, timing eller oppsett). Et kanttilfelle rettes bare ved datatap, en ødelagt fil eller et sikkerhetshull.
- Utelat spekulative forbedringer og herding som ikke henger sammen med en lærerflyt.
- Gjenskap det du kan. Kvalitet over antall: maks 15 funn.
- Runde 3 er den siste før betaen (T3).

## Rapport

Skriv rapporten til `docs/review/2026-12-13/beta/runde3/<område>-<modell>.md`, for eksempel `T2-gpt.md` eller `T2-claude.md`. Hvert blokkerende eller viktig funn har denne formen:

```
### <område>-<G|C>-<nr>: <kort tittel>
- Alvor: blokker | viktig
- Utløses: vanlig bruk | kanttilfelle
- Flyt: hva læreren prøver å gjøre
- Gjenskaping: eksakt inndata og trinn
- Observert: …
- Forventet: …
- Bevis: [kjørt] <kommando> | [kode] <fil:linje> | [docs] <fil>
- Regresjon fra runde 2, eller fantes før
- Forslag: én–to setninger, den minste rettingen (F2)
- Sikkerhet: høy | middels | lav
```

Avslutt med tre avsnitt: **Dekket**, **Ikke dekket** og **Ikke verifisert**. Under «Ikke verifisert» skriver du trinnene orkestratoren bør prøve i den ekte appen eller på Windows.

Svar til slutt med filstien og antall funn per alvorlighetsgrad.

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
  skrivetilgang. Unntaket er eieren selv.

## Før du skriver kode

1. Les [AGENTS.md](AGENTS.md). Den gjelder alle agenter, også din: reglene som aldri forhandles, hvor koden ligger,
   hvordan en feil rettes, og sjekkene før commit.
2. Finn saken blant [issuene](https://github.com/atseland/Setika/issues), og se om et valg allerede er tatt i
   `docs/beslutninger.md`. Et valg som står der, gjelder.
3. Appen er ferdig bygget. Nye funksjoner, ny UX og nye kommandoer avtales i en issue før du skriver kode. En PR
   med en ny funksjon som ikke er avtalt, blir lukket. Finner du en feil uten issue, lag en issue først, eller
   forklar feilen i PR-en hvis rettingen er liten og feilen åpenbar.

## Beskrivelsen av PR-en

Skriv på norsk (bokmål), kort og konkret:

- **Hva og hvorfor:** feilen og årsaken du fant. Skriv `Closes #n` for issuen PR-en retter (GitHub forstår bare de engelske ordene).
- **Endringen:** hva du endret, og valg du tok som ikke er åpenbare fra diffen.
- **Testet:** sjekkene i AGENTS.md med resultat, og testen som feiler uten rettingen. «Testene består» alene er
  ikke nok. Endrer du noe eleven ser, legg ved et skjermbilde i lyst tema (last det opp i PR-en; ikke commit det).
- **Ikke verifisert:** det du ikke fikk kjørt, for eksempel Windows, Linux eller den ekte appen, og hvorfor.
- **Agent:** hvilket verktøy og hvilken modell som skrev endringen.

## Lisens

Setika er lisensiert under Apache License 2.0 (`LICENSE`). Det du bidrar med, lisensieres under samme lisens
(punkt 5 i lisensen). Navnet Setika er ikke en del av lisensen; se `TRADEMARK.md`.

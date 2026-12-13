Kode: ui/src/components/CasRow.tsx, ui/src/components/MathField.tsx, ui/src/components/CasRowExtras.tsx, ui/src/components/CasRowSlider.tsx, ui/src/components/CasNextSteps.tsx, ui/src/styles/cas.css, ui/src/design/components.css

# CASrad

Visning → Lineær matematikk viser lagrede uttrykk og svar med vanlig tekst i CAS. Flere → Kopier som tekst tar med inntasting, svar og eventuelle vilkår. Redigering skjer i mattefeltet.

En rad i CAS-loggen: inndata over og svaret under, begge i `matte`. CAS-loggen eier alle objekter i 2D og 3D: en rad er en definisjon, et uttrykk, et punkt, en funksjon eller et legeme, og det eleven lager med verktøyene i grafikken, blir også rader. Raden er `li.cas-row.casrad`.

- **Venstre kolonne** (`.cas-left`): radnummeret (`.nr`, en knapp som setter inn en henvisning til raden) og øyet (`.cas-eye`, `aria-pressed`) som viser eller skjuler objektet i grafikken. En konstant derivert kan vises med øyet som en vannrett graf i 2D. Et rent tall får ikke øye. Når «Skill objekter med mønster og form» er på, står objektets merke (`.pattern-badge`) ved øyet. Merket følger valgt strek. En figurrad har en fargeprikk (`.cas-dot`) foran inndataen; den har objektets egen farge (som merket), med `matte` som reserve.
- **Midten:** `.inn` (inndata) og `.svar` med svaret i `matte`. Inndataen vises som matte (`.cas-input-vist`, 20px, ruller vannrett); et likningssett står som klamme med én likning per linje. Fokus eller klikk gjør raden til et mattefelt (`.mattefelt`, se Inntasting) med `fokus`-kant rundt `.inn`. Deloppgavemerker og rader motoren ikke kan skrive som matte, vises som tekst. Løsningsmengder skrives med «→ { *x* = −2, *x* = 2 }».
- **Lange svar og inndata** brytes ved relasjoner og regnetegn på øverste nivå (`mathBreak.ts`; hver del er en `.math-part`). Er en enkelt del bredere enn raden, ruller svaret vannrett med «…» i kanten.
- **Høyre kolonne** (`.cas-side`): Egenskaper (`.cas-props`) for objektet raden eier, og Slett.
- **Tolkningsmerket** (`.cas-tag`) står etter svaret: «Definisjon», «Likning» eller «Uklart». Når motoren har tolket inntastingen, er det en knapp (`.cas-tag-valg`) som åpner en meny for å endre hvordan raden leses. «Mente du:» (`.cas-ask`) tilbyr to knapper når tolkningen er uklar.
- **Bytt eksakt og desimal** (`.cas-flip`) er en ikonknapp som bytter svaret i raden.
- **Sjekk og tilbud** er `.tekstknapp.kant`: «Sjekk i stedet om …» (`.cas-check`) når `=` ikke kan svare sant eller usant, og «Flytt til 3D» eller «Mente du: …» (`.cas-offer`) når raden hører til den andre flaten.
- **Glidere:** står det ukjente navn i raden, tilbyr den «Lag glidere *a*, *b*» (`.cas-make-sliders`, også Skift+Enter). En rad som definerer en glider (`a := 2`) får glideren under seg (`CasRowSlider`): dra, spill av og endre grensene. Glideren er felles for hele appen (`input[type="range"]` i `ui/src/styles.css`, også sannsynlighet og egenskaper): håndtak med 2 px kant i `--primar` (≥ 3:1 mot spor og flate), fylt del av sporet i `--matte` og resten i `--linje`; komponenten setter `--fyll` (`glideFyll`). Fokus er den vanlige fokusringen rundt hele glideren.
- **Den aktive raden** (`.er-aktiv`, `matte-flate`) viser neste-steg-knappene (`.nestesteg`) som `.tekstknapp.kant`: Løs = 0, Faktoriser, Integrer og Flere ▾. Under et datasett kommer «Regresjon …».
- **Deloppgavemerke:** en rad som bare er `a)`, `b)` osv. vises som en overskrift uten svar (`.cas-merke`). Se komponenten Deloppgavemerke.

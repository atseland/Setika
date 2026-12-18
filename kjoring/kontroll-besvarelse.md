VERDICT: BLOCKERS (Tap av formel mens MathLive lastes). Jeg fant én regresjon med mulig datatap. Ingen andre bekreftede blokkere i de undersøkte flytene. Kontrollen er statisk, ikke verifisert i appen eller SEB.

Review comment:

- [P1] Bevar eksisterende formel når MathLive fortsatt lastes — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-22fa4f89-ae4fbbee944954b5/ui/src/components/answers/TextAnswer.tsx:283-287
  Regresjon fra grenen, kanttilfelle med datatap, påvist i koden. Åpne et lagret tekstsvar med en formel før MathLive er lastet, klikk på formelen og gå ut med Esc eller flytt fokus før lastingen er ferdig. `closeFormula` fjerner da `pending.span` uten å undersøke om den inneholder en eksisterende formel. Neste tekstendring lagrer svaret uten formelen. Tegn som allerede er skrevet i `pending.typed`, går også tapt. Bevar eksisterende innhold ved avbrudd, og fjern bare en ny, tom formel. Dette er en blokker etter [CLAUDE.md](CLAUDE.md#review-og-rettingsrunder).
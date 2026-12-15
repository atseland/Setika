Kode: ui/src/components/common/Dialog.tsx, ui/src/styles/dialog.css, ui/src/design/components.css

# Dialog

Modale dialoger for korte oppgaver: gi nytt navn, ny fil, eksporter, send figur, innstillinger og kommandohjelp.

- `.dialog` har `flate`, `radius-xl` og `scrim` bak. Den har `role="dialog"`, `aria-modal="true"` og `aria-labelledby` som peker på tittelen.
- Tittelen (`dialogtittel`) er et spørsmål eller en handling. Under kan en kort `.mat-s`-linje vise hva dialogen gjelder.
- Felt har etikett over og hjelpetekst under.
- `.dialogfot`: hovedknappen nederst til høyre med et verb («Gi nytt navn», «Lagre …»), Avbryt foran. Et tredje valg som «Ikke lagre» står helt til venstre som `.tekstknapp`. «Filen er endret» (`ChangedDialog`, når fila på disk er endret siden den ble åpnet eller lagret) bruker samme mønster: «Lagre som kopi …» er hovedvalget, «Avbryt» ligger foran, og det som kan fjerne den andre versjonen, «Skriv over», står helt til venstre. «Gjenopprette arbeid?» (`TabRecoveryDialog`, webappen, etter krasj) er en dialog med en liste over kopier (`.kopier`; har fanen ulagret arbeid, mangler «Gjenopprett», og en linje over listen sier hvorfor): hver rad har tittel, tid og størrelse og knappene «Gjenopprett» (hovedvalg), «Last ned» og «Forkast …» helt til venstre, som bytter til «Behold» (til venstre) og «Forkast for godt» (hovedvalg) på stedet; nederst står «Ikke nå» helt til venstre og «Åpne en fil …». «Dokumentet er ikke lagret» (`CloseOfferDialog`, webappen, etter at eleven ble stående ved lukking) har «Last ned dokumentet» som hovedvalg og «Fortsett å arbeide» foran. «Dokumentet kunne ikke hentes tilbake» (`RescueDialog`, webappen) har ingen lukkeknapp og ingen Esc: «Last ned kopien» er hovedvalget, «Forkast kopien» står helt til venstre, og etter nedlastingen spør dialogen «Ble filen lagret?» med «Ja, filen er lagret» som hovedvalg (bare det forkaster kopien) og «Nei, last ned på nytt» foran.
- Hovedknappen i dialoger er `.tekstknapp.primar` (Innstillinger «Bruk», Egenskaper «Ferdig»), i begge temaer. Et felt i dialogen som kan rulles (`.rullesignal`, `components.css`) viser skygge i kanten med mer innhold og et alltid synlig rullefelt.
- **Lav flate:** under 680px vindushøyde har dialogen 16 × 20px padding og 12px mellom delene (28px og 20px ellers), og Egenskaper har tettere felt, faner og bunnfelt, så rulleområdet får mer av høyden (ca. 300 px ved 536px høyde mot 224 før). Innstillinger og Kommandohjelp (`dialog-ramme`) har egne mål.
- Teksten i dialogen bruker appens vanlige skrift (`tekst`). Bare matematikk står i `matte`.
- Fokus går til første felt når dialogen åpnes, og tilbake til knappen som åpnet den når den lukkes. Esc lukker.

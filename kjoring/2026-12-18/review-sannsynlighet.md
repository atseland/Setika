# Review sannsynlighet (Astra), Rust
VERDICT: BLOCKERS (CAS-kommandoen gir null for en positiv p-verdi). Den binomiske haleinndelingen følger ellers beregningsmotorens regel. Jeg fant ingen konkret feil i fanelagringen eller fjerningen av den gamle posttypen. Vurderingen bygger på kodegjennomgang, ikke kjørte tester.

Full review comments:

- [P1] Unngå at CAS-kommandoen gir null for en positiv p-verdi — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/crates/setika-api/src/hypothesis.rs:340-343
  [kode] Kanttilfelle, påvist ved kodegjennomgang. Med binomisk test, n = 60, p₀ = 0.5 og 60 treff, er høyresidig p-verdi 2⁻⁶⁰. Kommandoen `1 - Binomisk(60, 0.5, 59, sann)` gir derimot 0 fordi den kumulative sannsynligheten avrundes til 1 i `f64`. `probability/cas.rs::cas_value` regner sammensatte uttrykk numerisk. Samme feil rammer høyrehaler i Fordelinger (`probability.rs:433–434`). Generer et numerisk stabilt uttrykk som gir samme verdi som panelet. Se [CLAUDE.md:7](CLAUDE.md#L7).

- [P2] Behold p-verdiområdet når observasjonen ligger utenfor utsnittet — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/crates/setika-api/src/probability/chart.rs:229-234
  [kode] Vanlig bruk, påvist ved kodegjennomgang. En tosidig t-test med data `39 41` og μ₀ = 0 gir t = 40, én frihetsgrad og p ≈ 0.0159. `window` begrenser utsnittet til [−10, 10], og utvidelsen her avviser begge grensene ±40. Dermed blir både `shades` og `marks` tomme, selv om testen har en klart synlig p-verdi i resultatboksen. Bildet i besvarelsen mangler hele markeringen som D346 krever. Sørg for at testens haler og klammer vises også utenfor standardutsnittet.
# Review sannsynlighet (Astra), UI
VERDICT: BLOCKERS (F1, F2, F3, F4). Koden kan blande beregninger mellom deloppgaver, overskrive arbeid ved Angre og sette inn et annet bilde enn det eleven ser. Funnene bygger på kodegjennomgang, ikke kjøring i nettleseren.

Full review comments:

- [P1] F1: Knytt beregningssvaret til innstillingene det gjelder — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/ui/src/components/probability/ProbabilityDistribution.tsx:189-198
  [kode] Vanlig bruk. Bytt fra a) med n = 10 til b) med n = 30 og trykk «Sett inn» før den nye beregningen er ferdig. `computed()` inneholder fortsatt resultatet fra a), mens `titleText()` og `currentTab()` allerede bruker b). Bildet kan dermed få n = 30 i tittelen, men graf og E/Var/σ for n = 10. Hypotesetest har samme problem med `reply()` ved fanebytte og ugyldig inntasting. `newest()` avviser forsinkede svar, men ugyldiggjør ikke det gamle svaret mens man venter. Knytt resultatet til den aktuelle forespørselen og sperr innsetting til det stemmer. Dette bryter [mandatet om riktige svar](CLAUDE.md#L7).

- [P1] F2: Hindre at inversberegning endrer en annen deloppgave — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/ui/src/components/probability/ProbabilityDistribution.tsx:517-521
  [kode] Vanlig bruk. Opprett b) som kopi av a), skriv en ny sannsynlighet i svarfeltet i a) og klikk direkte på b). Feltets `onChange` starter `solve()` når det mister fokus. Hvis svaret kommer etter fanebyttet, har begge fanene samme grenser og beregningsgrunnlag, så kontrollene i `solve()` slipper gjennom og `change()` lagrer de nye grensene i b). Ved ulikt beregningsgrunnlag forsøker funksjonen til og med å løse på nytt i b). Behold identiteten til fanen som startet beregningen gjennom hele operasjonen.

- [P1] F3: Bevar nye endringer når sletting av siste fane angres — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/ui/src/probability/tabs.ts:75-79
  [kode] Vanlig bruk. Slett den eneste deloppgaven a), fyll inn nye tall i den unavngitte fanen og trykk deretter «Angre». Meldingen med knapp blir stående, men `restore()` forkaster hele den unavngitte fanen uten å sjekke om eleven har endret den. Det samme skjer hvis eleven sletter b) og deretter gjør gjenværende a) til «Ingen deloppgave». Bruk informasjonen om erstatningsfanen og trekk tilbake eller tilpass Angre når den ikke lenger kan gjennomføres uten å overskrive annet arbeid.

- [P1] F4: Sett inn tabellen når eleven har valgt Tabell — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/ui/src/components/probability/ProbabilityDistribution.tsx:186-188
  [kode] Vanlig bruk. Velg binomisk fordeling, åpne Tabell og trykk «Sett inn i besvarelsen». `insert()` sender alltid `r.chart` til graftegneren, uavhengig av `shownView()`. Besvarelsen får dermed en graf i stedet for sannsynlighetstabellen eleven ser og ønsker å dokumentere. Dette avviker fra D341 Q26/Q27 om et bilde av grafikkfeltet. Gjengi den valgte visningen i bildet.

- [P2] F5: Ta med normaltilnærmingen og advarselen i bildet — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-2e181d21-ff1091874b6d527a/ui/src/components/probability/ProbabilityDistribution.tsx:200-204
  [kode] Vanlig bruk. Velg binomisk fordeling med n = 10 og p = 0.1 og slå på Normaltilnærming. Grafikkfeltet viser tilnærmingens verdi og eventuell advarsel om dårlig tilnærming, men `insert()` sender bare E(X), Var(X) og σ til bildeboksen. Den stiplede kurven kommer med uten forklaringen eller advarselen. Ta med de synlige tilnærmingsopplysningene og tegnforklaringen slik at besvarelsen dokumenterer det samme som grafikkfeltet.
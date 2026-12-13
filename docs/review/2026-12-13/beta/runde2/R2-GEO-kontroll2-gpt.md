VERDICT: BLOCKERS (F1, F2, F3, F4). Det opprinnelige greneksemplet er rettet, men definisjonsmengden er fortsatt ikke sikkert bevist. Av de sju uttrykkene er `0^x` et moteksempel. Kontrollert i kode, ikke kjørt.

Full review comments:

- [P1] F1: Skill isolerte fellespunkter fra overlappende intervaller — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ee433e7a-be8167bb9477f078/crates/skolecas-geo/src/graph.rs:341-344
  Bevist, vanlig bruk [kode], regresjon fra grenen. `f(x):=x, x<=0` og `g(x):=x, x>=0` har bare punktet (0,0) felles. `analysis::zeros_of` melder `cas.zeroEverywhere` før definisjonsvilkårene filtreres, og `overlap` godtar dette som bevis for et helt område. Dermed skjuler `graphsOverlap` et ekte isolert punkt. Kontroller den felles definisjonsmengden før overlapp meldes.

- [P1] F2: Behold vilkår fra funksjoner som settes inn — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ee433e7a-be8167bb9477f078/crates/skolecas-geo/src/graph.rs:367-369
  Bevist, vanlig bruk [kode], fantes på main. Med `h(x):=x, x<100`, `f(x):=h(x)` og `g(x):=x` passerer alle prøvepunktene. `symbolic::expand` setter inn `h` og forkaster vilkåret som `Evaluator::within` samlet. Kontrollen av fremmede kall skjer etterpå, så `sameGraphs` kan fortsatt gis for ulike definisjonsmengder. Sjekk kallene før ekspansjon eller bevar vilkårene.

- [P1] F3: Avvis null som grunntall med variabel eksponent — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ee433e7a-be8167bb9477f078/crates/skolecas-cas/src/lib.rs:516-519
  Bevist, kanttilfelle [kode], regresjon fra grenen. `defined_everywhere(0^x, "x")` gir `true`: `constraint::as_written` ber om positivt grunntall, men `add` ignorerer grunntallet fordi det ikke inneholder `x`. Listen blir tom selv om funksjonen er udefinert for negative x. Krev også bevis for konstante grunntall ved variabel eksponent.

- [P2] F4: Meld også overlapp på avgrensede intervaller — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-ee433e7a-be8167bb9477f078/crates/skolecas-geo/src/input.rs:677-679
  Bevist, vanlig bruk [kode], fantes på main. For `f(x):=x` og `g(x):=x, 0<=x<=1` gir `roots_found` `cas.zeroOnInterval`. `graph::attempt` behandler det som et tomt svar med `everywhere=false`, så den nye `graphsOverlap`-meldingen uteblir selv om grafene sammenfaller på hele intervallet. Skill bevist intervalloverlapp fra et søk uten treff.
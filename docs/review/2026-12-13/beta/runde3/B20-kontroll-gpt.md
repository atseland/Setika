VERDICT: BLOCKERS (F1). Ja, en elev som vil regne videre med sannsynligheten via radnummeret, får en henvisning som ikke virker. Gjennomgangen er statisk. Jeg har ikke kjørt appen eller verifisert PDF-en.

Full review comments:

- [P1] F1: La $n-henvisninger bruke svaret fra sannsynlighetsposten — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-c6661a5d-5eeadb7b4da1384c/crates/skolecas-api/src/cas_rows.rs:1667-1672
  Bevist [kode], vanlig bruk, regresjon fra grenen. Sett inn en binomisk sannsynlighet som rad 1, klikk radnummeret og regn ut `1-$1` i rad 2. Knappen setter inn henvisningen, men `results.push(None)` gjør at `substitute` avviser den. På main fungerer samme videreberegning med fordelingskommandoen panelet viser som rad 1. La posten gi sannsynligheten med full presisjon videre til etterfølgende rader.

- [P2] F2: Bevar uttrykk i grensene når posten opprettes — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-c6661a5d-5eeadb7b4da1384c/crates/skolecas-api/src/probability/post.rs:43-47
  Bevist [kode], kanttilfelle, regresjon fra grenen. Sett glideren `m=0`, velg Normal med forventning `m`, standardavvik 1 og øvre grense `m`, sett inn posten og flytt glideren til 1. Panelet gir fortsatt 0,5, mens posten gir omtrent 0,1587 fordi grensen ble lagret som `0`. Bevar eksplisitte grenseuttrykk og bruk den beregnede teksten bare for tomme standardgrenser.

- [P2] F3: Bevar diskrete intervaller uten heltall — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-c6661a5d-5eeadb7b4da1384c/crates/skolecas-api/src/probability/post.rs:46-46
  Bevist [kode], kanttilfelle, regresjon fra grenen. Velg Binomisk med intervallet 2,2 til 2,8. Panelet beregner korrekt 0, men posten lagrer de avrundede grensene 3 og 2. Ved ny beregning avviser `interval` disse som omvendte grenser, og posten faller ut av besvarelsen. Bevar de opprinnelige grensene slik at samme intervall kan beregnes igjen.
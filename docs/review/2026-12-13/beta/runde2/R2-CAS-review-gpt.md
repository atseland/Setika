VERDICT: BLOCKERS (V1, V5). To regresjoner gir misvisende svar. V6 og V8 gjelder visning. C-7 endrer bare visningen, ikke verdien som regnes videre med. Feilkodene finnes i nb, nn og en. Testene ligger stort sett på riktig lag. Statisk gjennomgang, ikke kjørt.

Full review comments:

- [P1] V1: Kontroller heltallskravet på grensen, ikke automatisk på n — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-1efe8e27-5ce5c6eb246e692d/crates/skolecas-cas/src/command/counts.rs:87-91
  Bevist, regresjon fra grenen, vanlig bruk. `AritmetiskLedd(3,4,2n)=43` har løsningen n=11/2 fordi leddnummeret er 11. `countNotWhole` sier uttrykkelig at ingen hele antall ledd passer, og er derfor ikke et ærlig avslag. Dessuten kan `whole` forkaste gyldige brøkrøtter uten melding når andre røtter beholdes. Kontroller selve grensen, eller gi en nøytral feilmelding når heltallskravet på den ukjente ikke kan begrunnes.

- [P1] V5: Bevar antall sifre eleven ber Numerisk om — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-1efe8e27-5ce5c6eb246e692d/crates/skolecas-cas/src/command/run.rs:561-566
  Bevist, regresjon fra grenen, vanlig bruk med eksplisitt presisjon. `Numerisk(1/3, 15)` setter nå tilnærmingsmerket. Dermed går svaret gjennom `cas_rows::run` sin avrunding til 12 gjeldende sifre før visning, selv uten valgt dokumentavrunding. Store svar på standardform kan dessuten avrundes på nytt til 10 sifre av `decimalize`. Skill merket som skal arves av neste rad fra behovet for ny avrunding.

- [P2] V6: Skill eksakte tierpotenser fra avrundede svar — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-1efe8e27-5ce5c6eb246e692d/crates/skolecas-cas/src/numeric.rs:642-646
  Bevist, regresjon fra grenen, vanlig bruk. `large_standard_form` tolker også en eksakt heltallsmantisse skrevet av eleven som et allerede avrundet svar. Dermed beholdes `Numerisk(3*10^12)` på standardform, mens `Numerisk(10^12)` blir et utskrevet heltall. Bruk informasjon om faktisk avrunding fremfor uttrykkets form alene.

- [P2] V8: Ikke merk uendrede symbolske svar som tilnærmede — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-1efe8e27-5ce5c6eb246e692d/crates/skolecas-cas/src/command/run.rs:564-565
  Bevist, regresjon fra grenen, vanlig bruk. `Numerisk(x+1)` beholder det eksakte uttrykket, men `decide` returnerer alltid `None` når det finnes frie symboler. Dermed får både svaret og senere rader som bruker det, `≈` uten at noe er avrundet. Kontroller strukturell likhet før `decide`, og bruk en symbolsk likhetskontroll der det er nødvendig.
Kode: ui/src/components/view/OutsideNotice.tsx, ui/src/state/outside.ts, ui/src/styles/verktoy.css

# Utenforbeskjed

Sier fra i grafikken når noe eleven nettopp har laget eller skrevet om i CAS, ikke er synlig: «g er utenfor utsnittet» (D385). Utsnittet flytter seg aldri av seg selv.

- Beskjeden (`.utenfor`) er en boks med `flate`, `kontur`-kant og `radius-l`. Den har «Vis alt» (`.tekstknapp.kant`, samme som i hjørnet) og en lukkeknapp (`.ikonknapp`). Fokus går til grafikkfeltet etter begge.
- Den står øverst, på den siden av y-aksen med mest plass. Er et verktøy aktivt, eller ligger x-aksen øverst, står den under hjelpepillen. I et panel smalere enn 360 px holder den seg til venstre for knappekolonnen.
- Ett til tre objekter nevnes ved navn, flere telles. Det er aldri mer enn én beskjed.
- Den går når objektet blir synlig, skjules eller slettes, eller når eleven lukker den. Den kommer tilbake først når inntastingen til objektet endres. En åpnet fil, en annen oppgave og et objekt som kommer igjen med «Angre», gir ingen beskjed.
- Motoren avgjør hva som er synlig, ut fra det som er tegnet (`crates/setika-api/src/render/outside.rs`). Så vidt inne er inne. Det «Vis alt» ikke kan ramme inn (ulikheter og kurver uten kjent form), gir ingen beskjed.
- Skjermleseren får teksten én gang (`announce`). Beskjeden er ikke med i eksport, utskrift eller figuren i besvarelsen, for den er ikke en del av tegnelisten.

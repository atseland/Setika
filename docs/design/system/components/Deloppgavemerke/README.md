Kode: ui/src/components/cas/CasRow.tsx, ui/src/components/cas/CasComposer.tsx, ui/src/styles/cas.css, crates/setika-api/src/assignments/subtasks.rs

# Deloppgavemerke

Merket for en deloppgave, som `a)`, `b)` eller `c)`, skrevet som en vanlig rad i CAS-loggen. Reglene står i `crates/setika-api/src/assignments/subtasks.rs`; frontend viser bare det motoren har bestemt.

- **Regelen:** en rad som bare er én bokstav (a–z, store eller små) og `)` er et merke. Raden tolkes aldri som uttrykk og får ikke svar. Radene under, fram til neste merke, hører til deloppgaven. Bokstaven gis som liten. Skissen for reglene ligger i `docs/design/besvarelse/p3-merker.html`.
- **Utseende i loggen:** raden får klassen `.cas-merke`: fet bokstav i `matte`, en tynn `matte`-strek under feltet og litt luft over. Den har ingen svarlinje og ingen skillelinje til raden under. Inndataene er vanlig tekst som kan redigeres.
- **Skjermleser:** feltet får navnet «CAS-inntasting for rad *n*, Deloppgave *b*)». Det står i navnet, ikke i en beskrivelse, fordi MathLive bare gir navnet videre til tekstfeltet som har fokus.
- **Samme bokstav to ganger:** står bokstaven alt over i loggen, får merket en kort merknad (`.cas-subtask-again`) om at radene under også hører til den deloppgaven.
- **Start deloppgave (D347):** over inntastingsfeltet i CAS står knappen «Start deloppgave ▾» (`.cas-new-subtask`, Alt+D). Den og Alt+D åpner Bokstavliste med bokstavene i bruk i 2D og 3D grå og bokstaven etter den høyeste i bruk markert, uten «Ingen deloppgave» og «Slett». Valgt bokstav legges som merke nederst (`cas_add_subtask` med bokstaven; motoren velger raden). Merker etter h skrives som rad.
- **Videre:** besvarelsen (se Besvarelse) har en seksjon per bokstav, og oppgavefanen får en prikk når en deloppgave mangler svar.

## Regneark

Brukeren har valgt et skille over en rad fra radmenyen. Skillet har ingen adresse og påvirker ingen cellereferanser. «Endre navn» på skillet gjelder både arket og CAS-loggene. To deloppgaver kan slås sammen hvis høyst én har tekstsvar.

I `SheetPanel` veksler «Vis formler» mellom verdier og formeltekst. F4 veksler mellom de fire låsingene av en cellereferanse. «Format» styrer desimaler (lista «Desimaler» og knappene «Flere desimaler» og «Færre desimaler», som i Excel: de går ett trinn fra antallet cellen eller utvalget viser nå, mellom 0 og 15, og «Færre» er av ved 0), prosent, tusenskille, justering, fet skrift, bakgrunn og kantlinjer.

Agentens forslag for datautveksling er å lese det første arket i en XLSX-fil fra markert celle. Importen tar med innhold og støttede formler. Andre formler blir synlig tekst med varsel. Eksporten tar også med formatering og diagrammer.

I «Diagram» velger eleven type og aksenavn. Første kolonne gir etiketter, de øvrige gir tallserier. Histogram bruker intervaller og frekvens. Søylene har klassebredde på x-aksen og frekvenstetthet på y-aksen. Brukeren har valgt redigerbare Excel-diagrammer og bilde som reserve for histogram med negative eller ikke-heltallige grenser.

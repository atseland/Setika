Kode: ui/src/components/app/Header.tsx, ui/src/components/app/FileMenu.tsx, ui/src/components/view/ViewMenu.tsx, ui/src/styles/shell.css

# Toppfelt

Toppfeltet er appens navigasjon mellom arbeidsområder. Det har logomerket, filknappen (dokumentnavn og status, åpner Arkiv), de seks arbeidsområdene som hovedfaner, Angre og Gjør om, Visning-menyen og menyknappen ☰. Oppgavefanene ligger i en egen rad rett under (se Oppgavefaner).

- Høyden er `toppfelt`. Feltet ligger på `topp`, uten kant og uten skygge.
- Hovedfanene er `.fane.hovedfane` med `role="tab"` i en `role="tablist"` med navnet «Arbeidsområde». Rekkefølgen er fast: 2D, 3D, Regneark, Python, Sannsynlighet, Kalkulator. Fanen «2D» viser CAS-panelet og grafikken. Faner som er skjult i Innstillinger, tas ut, men fanen som er framme, blir stående, og rekkefølgen endres aldri.
- Valgt fane har `aria-selected="true"`, fet tekst og understreking i `topp-valgt`.
- Fanelinja er ett tabstopp: bare den valgte fanen har `tabindex="0"`. Piltastene, Home og End flytter fokus mellom fanene, og Enter eller mellomrom velger (E133).
- Filknappen (`.filknapp`) har `aria-haspopup="menu"` og et navn med både dokument og status: «Arkiv: Uten navn, Ikke lagret». Statusen leser `documentDirty` (`ui/src/document/files.ts`): i webappen står «Ikke lagret» til filen er skrevet (File System Access i Chromium) eller eleven har svart ja på «Ble filen lagret?» (andre nettlesere). Feiler skrivingen, står «Ikke lagret». Menyknappen ☰ ytterst til høyre åpner den samme menyen. I webappen står det øverst i Arkiv at den ikke tar sikkerhetskopi og ikke husker filer eller oppsett (se Meny).
- «Besvarelse» står nå i raden for oppgaver og levering.
- Ikonknappene har `title` med hurtigtasten for plattformen.
- Toppfeltet velger form etter hva som får plass, ikke etter faste bruddpunkter: `data-topbar` er `normal`, `smal` (merkenavnet «Setika» står bare for skjermleser, logoen blir stående), `kompakt` (merkenavnet, statusen og «Visning» står bare for skjermleser) eller `brutt` (som `kompakt`, men statusen vises, og arbeidsområdene står på en egen linje; telefon, D405). I `brutt` bryter fanene bare når de ikke får plass på én linje. `smal` slår til når filknappen ellers blir smalere enn dokumentnavnet og statusen. Dokumentnavnet står alltid på én linje og avkortes med ellipse (`smal` er et forslag fra W41, ikke brukerens valg).
- Ikke legg flere knapper her. Nye funksjoner hører hjemme i et arbeidsområde, i Arkiv eller i Visning.

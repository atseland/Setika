# Review flate (Astra), Rust
VERDICT: BLOCKERS (Tangentlinje under Linje). Ettklikksendringen fra Graf fjerner en eksisterende konstruksjonsflyt fra Linje. Funnet er påvist ved kodegjennomgang mot main, ikke ved kjøring av appen.

Review comment:

- [P1] Behold graf først og punkt etterpå for Tangentlinje under Linje — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-da375b17-d292ffa8a0a9aea2/crates/setika-geo/src/tools/slots.rs:110-112
  Vanlig bruk, regresjon fra grenen, påvist i koden. Velg Tangentlinje under Linje, klikk på `f(x) = x²` og deretter på `(5, 20)` for å konstruere de to tangentene gjennom punktet. Før ventet verktøyet på punktet. Nå avslutter første klikk konstruksjonen med én tangent på grafen. Både `tangents` og `graphTangent` er koblet til `Tool::Tangents`, så ettklikksregelen gjelder begge inngangene. Den eksisterende testen i `graph_points.rs` er endret til motsatt klikkrekkefølge og dekker ikke lenger denne flyten. Begrens ettklikksregelen til inngangen fra Graf, slik at Linje beholder den tidligere funksjonaliteten. Se [D344](docs/beslutninger.md#L187).
# Review flate (Astra), UI
VERDICT: BLOCKERS (F1, F2). Langt trykk kan også utløse en radhandling, og verktøylinja håndhever ikke den avtalte breddegrensen. Regresjon har dessuten falt ut av «Sist brukt». Vurderingen bygger på kodegjennomgang, ikke kjøring i nettleser eller på berøringsskjerm.

Full review comments:

- [P1] F1: Stopp klikket som følger et langt trykk på raden — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-da375b17-d292ffa8a0a9aea2/ui/src/components/cas/CasRow.tsx:155-158
  Vanlig bruk, påvist i koden, ikke testet på iPad. Hold fingeren på øyeknappen eller Slett i en funksjonsrad i over 500 ms. Timeren åpner radmenyen, men ingen kode stopper det etterfølgende klikket dersom nettleseren sender det ved slipp. Dermed kan raden skjules eller slettes samtidig som eleven åpner menyen. Undertrykk klikket etter et fullført langt trykk, uten å påvirke korte trykk.

- [P2] F2: Bruk kompakt form under 1024 px selv om full form får plass — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-da375b17-d292ffa8a0a9aea2/ui/src/components/toolbar/ToolColumn.tsx:53-57
  Vanlig bruk, påvist i koden. Ved eksempelvis 1000 px i 3D, der Graf-gruppa og Regresjon mangler, beholdes full form dersom knappene får plass. D344 krever Konstruer og kompakt form under 1024 px. `choose()` bruker bare faktisk overløp, ikke den avtalte grensen. Behold målingen for innhold som trenger ekstra plass, men håndhev også breddegrensen. Testen i `cas-tools.test.mjs` sjekker ikke denne grensen i 3D.

- [P2] F3: Behold Regresjon i listen over sist brukte verktøy — /Users/mainframe/.t3/worktrees/SkoleCAS/t3-da375b17-d292ffa8a0a9aea2/ui/src/toolbox/workTools.ts:82-86
  Vanlig bruk, påvist i koden. Åpne Regresjon i 2D, lukk panelet og åpne Alle verktøy. Regresjon mangler nå under «Sist brukt», selv om `selectTool()` fortsatt registrerer valget. `recent()` i `geometryTools.ts` filtrerer på `toolsOf()`, som tidligere fikk Regresjon fra `mathGroups()`. Den nye oppføringen direkte i `AllTools.tsx` når ikke dette filteret. Legg Regresjon til blant tilgjengelige verktøy i 2D uten å legge den tilbake i Graf-gruppa.
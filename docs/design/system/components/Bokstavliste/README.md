Kode: ui/src/components/common/LetterList.tsx, ui/src/components/common/letters.ts, ui/src/design/components.css

# Bokstavliste

Lista a)–h) der eleven velger bokstaven til en deloppgave. Én komponent for alle flatene: CAS («Start deloppgave ▾», D347), Python (fanene og «+», D343) og Sannsynlighet (fanene og «+», D346). Flaten avgjør hva som er i bruk og hva som skjer ved et valg; lista viser og velger. Endringer går gjennom eieren av designsystemet (deloppgave-sporet i bølge 1).

## Bruk

```tsx
import LetterList from "../common/LetterList";
import { nextLetter } from "../common/letters";

<Show when={open()}>
  <LetterList
    anchor={button}                       // knappen som åpnet lista
    label={t("cas.subtaskList")}          // navnet skjermleseren leser
    used={used()}                         // bokstavene i bruk på flaten (C1)
    selected={tab()?.letter}              // fanens egen bokstav (✓), ikke i CAS
    preferred={nextLetter(used())}        // markert ved åpning; Enter velger den
    none={only() ? { onPick: () => setLetter(undefined) } : undefined}
    remove={{ label: t("probability.removeSubtask"), onPick: remove }}
    onPick={(letter) => setLetter(letter)}
    onClose={() => setOpen(false)}
  />
</Show>
```

| Prop | Påkrevd | Betyr |
|---|---|---|
| `anchor` | ja | Knappen lista legges inntil. Lista har `position: fixed` (i en `Portal`), venstre kant mot knappen, og åpner nedover når den får plass under, ellers oppover (`opensUp`). |
| `align` | nei | `start` (standard): venstre kant mot knappen; `end`: høyre kant mot knappen (CAS, der knappen står til høyre over feltet). |
| `label` | ja | `aria-label` på `role="menu"`. |
| `used` | ja | Bokstaver i bruk på denne flaten (C1: i CAS 2D og 3D sammen, i Python et program, i Sannsynlighet en fane). De vises grå med «i bruk» (`.i-bruk`), har `aria-disabled="true"` og kan ikke velges, men kan få fokus så skjermleseren leser dem. Bokstaver etter h kan stå i lista og teller med for `nextLetter`. |
| `selected` | nei | Bokstaven som gjelder nå: fet med ✓ (`aria-checked="true"`). Den regnes ikke som i bruk selv om den står i `used`. |
| `preferred` | nei | Bokstaven som er markert (`.er-aktiv`) og har fokus ved åpning, så Enter velger den. Mangler den, er i bruk eller står etter h: den valgte, ellers første ledige bokstav. |
| `none` | nei | Gir «Ingen deloppgave» (`subtask.none`) etter bokstavene, med strek over. Har ✓ når `selected` mangler. D343 og D346 viser den bare når fanen er den eneste; CAS aldri. |
| `remove` | nei | Gir «Slett …» nederst, etter en strek, med søppelikon (`.slett`). Teksten kommer fra flaten. Bare D346. |
| `onPick` | ja | Kalles med bokstaven (`"d"`) etter at lista er lukket. |
| `onClose` | ja | Lista er lukket (valg, Esc, Tab, klikk utenfor eller nytt klikk på knappen). Flaten fjerner den. |
| `returnFocus` | nei | Hvor fokus går ved lukking. Uten den: dit fokus var da lista ble åpnet. |
| `restoreFocus` | nei | Flaten gir fokus tilbake selv, i stedet for `returnFocus`: kalles med en gang lista lukkes, med `true` når en bokstav ble valgt. CAS bruker den fordi mattefeltet (MathLive) ellers tar fokuset først etter 60 ms, og taster i pausen går tapt: CAS gir tastemottakeren i feltet fokus straks, og raden fokus igjen når merket står i loggen. |

`nextLetter(used)` i `letters.ts` gir standardbokstaven etter D347: bokstaven etter den høyeste som er i bruk, `a` når ingen er brukt, og ingenting etter h. `LETTERS` er a–h.

## Tastatur og skjermleser

- Lista får fokus på den markerte bokstaven. ↑ og ↓ flytter (og går rundt), Home og End går til første og siste. Musen markerer valget den beveges over (ikke et valg som bare havner under en musepeker som står stille). Fokus flyttes med «roving tabindex»: bare det markerte valget har `tabindex="0"`.
- Enter og mellomrom velger det markerte, når det kan velges. En bokstavtast (a–h) velger den bokstaven når den er ledig; er den i bruk, markeres den bare.
- Esc og Tab lukker uten valg. Fokus går tilbake dit det var da lista ble åpnet: til feltet når markøren sto i en CAS-rad, ellers til knappen (agentens forslag: i CAS blir markøren i feltet når lista åpnes med Alt+D eller et klikk på knappen, som ikke tar fokus fra feltet).
- Bokstavene er `menuitemradio` med `aria-checked`; «Slett …» er `menuitem`. Knappen som åpner lista har `aria-haspopup="menu"` og `aria-expanded`.

## Utseende

Bygger på Meny (`.meny`, `.menyvalg`, `.hake`): `.bokstavliste` har valgene i Menys høyde (44 px), markert valg i `matte-flate`, grå tekst for bokstaver i bruk, fet tekst for den valgte og `geometri`-farge for «Slett …». Utkast: `docs/design/utkast/a8-python-deloppgaver.png`, `a8-python-slett.png` og `d346-sannsynlighet.html`.

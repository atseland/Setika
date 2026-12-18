Kode: ui/src/components/common/SubtaskBar.tsx, ui/src/design/components.css

# Deloppgavebar

Baren over en flate der hver deloppgave har sin egen del: Python (ett program per deloppgave, D343) og Sannsynlighet (én tilstand per deloppgave, D346). Én komponent for begge. Baren viser fanene og åpner Bokstavliste; flaten eier delene og avgjør hva et valg gjør (flytte, lage, bytte, slette). CAS bruker den ikke: der er deloppgavene merker i loggen (D347).

## Tilstander

- **Ingen bokstav ennå** (`tabs` er tom eller bare `""`, og `selected` er `""`): baren er én knapp, «Gjør til deloppgave» (`.deloppgavebar-gjor`). Den åpner bokstavlista; valget gir `onMake(letter)`. Alle bokstaver a–h kan velges, også en som ikke finnes i CAS.
- **Med bokstav:** «Deloppgaver:» (`.deloppgavebar-etikett`), én fane per del (`.fane.deloppgavefane` i `role="tablist"`) og «+» (`.deloppgavebar-ny`, «Ny deloppgave») etter fanene.
  - Klikk på en annen fane gir `onSelect(letter)`.
  - Den valgte fanen har ▾ og åpner bokstavlista med fanens bokstav valgt (✓). Valget gir `onRelabel(letter)`. «Ingen deloppgave» står bare når fanen er den eneste, og gir `onRelabel("")`. Er det bare én fane, er det ingen velger utenom denne fanen (Q51).
  - «+» åpner bokstavlista med bokstavene i bruk grå og neste bokstav markert (`nextLetter`); valget gir `onAdd(letter)`. Eleven velger bokstav før delen lages.
- **Delen uten bokstav sammen med andre** (Python: et program uten bokstav fra før, eller gitt tilbake med «Angre»): den får fanen «Ingen deloppgave» først. Lista bak ▾ har da ingen «Ingen deloppgave», bare bokstavene. Flaten avgjør om flyttingen krever et spørsmål først (Python: T28-advarselen).

## Bruk

```tsx
import SubtaskBar from "../common/SubtaskBar";

<SubtaskBar
  tabs={tabs()}              // ["b", "d"], eller [""] før første bokstav
  selected={letter()}        // delen som vises
  used={tabs()}              // valgfri: bokstavene i bruk på flaten (C1); standard er tabs
  onMake={(l) => move("", l)}
  onAdd={(l) => create(l)}
  onSelect={(l) => show(l)}
  onRelabel={(l) => move(letter(), l)}
  remove={{ label: t("probability.removeSubtask"), onPick: remove }}  // valgfri
  disabled={busy()}
/>
```

| Prop | Påkrevd | Betyr |
|---|---|---|
| `tabs` | ja | Delene i fanerekkefølge: bokstaven, eller `""` for delen uten bokstav. |
| `selected` | ja | Delen som vises (`""`: uten bokstav). |
| `used` | nei | Bokstavene i bruk på flaten (C1). Uten den: bokstavene i `tabs`. Den valgte fanens egen bokstav regnes ikke som i bruk i dens egen liste. |
| `onMake` | ja | «Gjør til deloppgave»: delen uten bokstav får bokstaven. |
| `onAdd` | ja | «+»: lag en ny del med bokstaven. |
| `onSelect` | ja | Vis en annen del. |
| `onRelabel` | ja | Ny bokstav på den valgte delen; `""` er «Ingen deloppgave». |
| `remove` | nei | Et valg nederst i lista bak ▾, etter en strek, med søppelikon (Bokstavlistes `remove`). Sannsynlighet: «Slett deloppgaven». Python har «Slett programmet» i ⋯-menyen i stedet (D343). |
| `disabled` | nei | Knappene er `aria-disabled` og gjør ingenting (Python mens programmet kjører). |

## Tastatur og skjermleser

- Fanene er `role="tab"` i en `role="tablist"` med navnet «Deloppgaver». Den valgte har `aria-selected="true"`, `tabindex="0"`, `aria-haspopup="menu"` og `aria-expanded`; de andre har `tabindex="-1"`. ← og →, Home og End flytter fokus mellom fanene; Enter og mellomrom velger (manuell aktivering, for et bytte kan ta tid).
- «Gjør til deloppgave» og «+» har `aria-haspopup="menu"` og `aria-expanded`. Lista lukkes med Esc og Tab, og fokus går tilbake til knappen (Bokstavliste).

## Utseende

En rad på 44 px over hele flaten, på `papir` med `linje` under. Fanene bruker `.fane`: valgt fane fet med 3 px `blekk`-strek under, de andre `blekk-dempet`. «Deloppgaver:» i `blekk-dempet`, 14 px. Utkast: `docs/design/utkast/a8-python-deloppgaver.png` og `d346-sannsynlighet.html`. Avvik fra Python-utkastet: «Slett programmet» står ikke i bokstavlista (D343 legger det i ⋯-menyen).

// Verdien skjermleseren leser i CAS-feltet (#116, #117). MathLives tastemottaker (`role=combobox`,
// `contenteditable`) er tom når markøren står i formelen, og har LaTeX-en for utvalget når noe er
// markert (MathLive 0.111.4, `onSelectionDidChange`). NVDA leser teksten der som feltets verdi:
// «blank» for en hel formel, og «\placeholder{} selected» etter `2/`. Her står i stedet formelen slik
// den leses (Speech Rule Engine via `speech.ts`): hele feltet når ingenting er markert,
// og det markerte når noe er det.
//
// Navnet er Setikas alene («CAS-inntasting for rad 2»), ikke «navn: formel» som MathLive skriver ved
// hver endring: med formelen i både navn og verdi ville skjermleseren lest den to ganger.
//
// MathLive tømmer mottakeren etter en tast den har tatt (`keydown`) og ved `input`, etter at utvalget
// er endret. Teksten skrives derfor i en mikrooppgave, når MathLive er ferdig med hendelsen. MathLive
// leser aldri teksten i mottakeren: tegnene kommer fra `InputEvent.data`, og kopiering fra modellen.
import type { CasMathField } from "./field";
import { ariaField } from "./field";
import { spokenLatex } from "./liveSpeech";

/** Sluttegnet bak teksten uten utvalg (U+200B), se `writeValue`. */
const END = "\u200B";

/** LaTeX lest opp (MathLives `convertLatexToSpeakableText`). */
type Speak = (latex: string) => string;
let speakLatex: Speak = () => "";
/** `latex` lest opp på appens språk. */
export const readLatex: Speak = (latex) => speakLatex(latex).replace(/\s+/g, " ").trim();

/** Feltene som skriver verdien sin; `refreshFieldValue` skriver den på nytt i feltet med fokus. */
const writers = new WeakMap<Element, () => void>();

/** Skriv verdien på nytt i feltet med fokus, f.eks. når talemotoren har lastet språket (R2). */
export function refreshFieldValue() {
  const focused = document.activeElement;
  if (focused) writers.get(focused)?.();
}

/** Statusfeltet MathLive skriver opplesningen av markøren og endringene i. */
export const liveText = (element: Element) =>
  element.shadowRoot?.querySelector<HTMLElement>("[role=status]") ?? undefined;

/** Tøm statusfeltet: det som står der, gjelder formelen feltet hadde før (#156). */
export function clearLive(element: Element) {
  const live = liveText(element);
  if (live?.textContent) live.textContent = "";
}

/** Skriver formelen som verdi når feltet endres, får fokus eller får et nytt utvalg. */
export function speakFieldValue(element: CasMathField, speak: Speak): () => void {
  speakLatex = speak;
  let queued = false;
  const write = () => {
    queued = false;
    writeValue(element);
  };
  const later = () => {
    if (queued) return;
    queued = true;
    queueMicrotask(write);
  };
  for (const type of ["selection-change", "input", "focusin"])
    element.addEventListener(type, later);
  element.shadowRoot?.addEventListener("keydown", later);
  // MathLives «line» setter formelen inn i navnet; den står i verdien.
  element.addEventListener("announce", (event) => {
    if ((event as CustomEvent<{ command?: string } | null>).detail?.command === "line") {
      event.preventDefault();
    }
  });
  writers.set(element, later);
  return later;
}

function writeValue(element: CasMathField) {
  const sink = ariaField(element);
  // MathLive gir mottakeren tekst bare mens den har fokus; uten fokus leses ingenting.
  if (!sink || sink === element || element.shadowRoot?.activeElement !== sink) return;
  // Et utvalg leses som én formel: MathLives `spoken-text` for et utvalg leser hvert tegn for seg og
  // setter dem sammen uten mellomrom. Går utvalget ut av en brøk eller rot, gir MathLive leddene uten
  // brøken (`\frac{2}{3}` blir `23`); da leses hele formelen umerket, aldri et annet tall.
  const collapsed =
    element.selectionIsCollapsed ||
    !element.selection.ranges.every((range) => sameLevel(element, range));
  // LaTeX-en leses, ikke `spoken-text`, så tegnene MathLive ikke leser, kan byttes ut (#215).
  const latex = collapsed ? element.value : element.getValue(element.selection, "latex");
  const spoken = readLatex(spokenLatex(latex));
  // Uten utvalg står markøren foran et nullbreddes mellomrom til slutt: NVDA leser tegnet ved
  // markøren når piltastene flyttes, og sa «blank» i slutten av teksten (#116). Tegnet uttales ikke.
  const text = collapsed && spoken ? `${spoken}${END}` : spoken;
  if (sink.textContent !== text) sink.textContent = text;
  const selection = document.getSelection();
  if (!selection) return;
  // Markert: teksten er merket, som før. Ellers står markøren foran sluttegnet, så piltastene ikke
  // leser enkelttegn i teksten.
  const node = sink.firstChild;
  if (collapsed) {
    if (node) selection.collapse(node, spoken.length);
    else selection.collapse(sink, 0);
  } else selection.selectAllChildren(sink);
}

/**
 * Leddene i utvalget har samme forelder: første og siste ligger på samme dybde som leddet foran
 * utvalget, ingen ligger grunnere, og ingen gren begynner inni (MathLives tomme `first`-ledd, med
 * LaTeX `""`). Ellers lister MathLive leddene fra flere grener etter hverandre.
 */
function sameLevel(element: CasMathField, [from, to]: readonly [number, number]): boolean {
  const start = Math.min(from, to);
  const end = Math.max(from, to);
  const level = element.getElementInfo(start)?.depth;
  if (level === undefined || element.getElementInfo(end)?.depth !== level) return false;
  for (let offset = start + 1; offset <= end; offset++) {
    const info = element.getElementInfo(offset);
    if (info?.depth === undefined || info.depth < level) return false;
    if (info.depth === level && info.latex === "") return false;
  }
  return true;
}

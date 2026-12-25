// Klikk på svar (D342). Motoren sender delene av svaret (`ResultLine.parts`); her bestemmes bare
// hvor verdien settes inn og hvordan tastaturet går mellom svarene.
//
// - Målet er tekstsvaret som er i bruk (verdien blir en ferdig formel), ellers CAS-feltet eleven
//   skrev i (verdien som ren tekst ved markøren). Målet fanges ved trykket, før fokus flytter seg.
// - Tastaturet: Alt+↑ i et inndatafelt markerer svaret på raden over; ↑/↓ går til andre rader,
//   hele svaret først og →/← mellom flatene; Enter setter inn, Esc avbryter. Fokus blir i feltet,
//   og det markerte leses opp.
//
// Svarene finnes i DOM-en: `[data-answer]` rundt svaret på en rad, `.result-answer[data-pickable]`
// for svaret på hver linje (betingelsen under står utenfor), `[data-part]` for flatene (Formula), og `[data-answer-scope]` rundt radene et
// felt kan hente fra (CAS-loggen, en deloppgave i besvarelsen).
import { shownApproximate } from "./approximate";
import type { AnswerPart, ResultLine } from "../backend/api";
import { announce, speak } from "../shared/a11y";
import { t } from "../i18n";

/** Det et klikk setter inn: teksten i CAS-feltet, LaTeX-en i et tekstsvar. */
export interface Picked {
  text: string;
  latex: string;
}
type Target = (value: Picked) => void;

/** Tekstsvaret som er i bruk: hvor verdien settes inn, og `hold`, som lar en åpen formel stå
    åpen mens fokus er borte for klikket. */
export interface TextAnswerTarget {
  insert: Target;
  hold: () => void;
}

let textAnswerTarget: () => TextAnswerTarget | undefined = () => undefined;
/** CAS-loggene (`[data-answers-cas]`) og hvordan hver setter inn. */
const casLists = new Map<Element, Target>();
const casTarget = (at: Element) => {
  const scope = at.closest("[data-answers-cas]");
  return scope ? casLists.get(scope) : undefined;
};

/** Tekstsvaret som er i bruk, om noe (registreres av `TextAnswer`). */
export function registerTextAnswerTarget(get: () => TextAnswerTarget | undefined) {
  textAnswerTarget = get;
}

/** CAS-panelet `scope` og hvordan det setter inn en verdi. Gir funksjonen som melder det av. */
export function registerCasTarget(scope: Element, insert: Target) {
  casLists.set(scope, insert);
  return () => void casLists.delete(scope);
}

/** Linjen er klikkbar: hele svaret kan settes inn, eller den har flater. */
export const pickable = (line: ResultLine) =>
  line.insert !== undefined || line.parts?.some((p) => p.pick) === true;

/** Verdien for flate `index` på linjen, eller hele linjen. */
export function valueOf(line: ResultLine, index?: number): Picked | undefined {
  if (index !== undefined) {
    const part = line.parts?.[index];
    return part?.pick ? { text: part.pick.text, latex: unbraced(part.latex) } : undefined;
  }
  return line.insert === undefined ? undefined : { text: line.insert, latex: line.value.latex };
}

/** `{-1}` står i klammer i svaret for fortegnets skyld; alene trengs de ikke. */
function unbraced(latex: string) {
  if (!latex.startsWith("{") || !latex.endsWith("}")) return latex;
  let depth = 0;
  for (let i = 0; i < latex.length; i++) {
    if (latex[i] === "{") depth++;
    else if (latex[i] === "}") depth--;
    // Klammen som åpner, lukkes før slutten: `{a}{b}` er to grupper.
    if (depth === 0 && i < latex.length - 1) return latex;
  }
  return latex.slice(1, -1);
}

// --- Klikk ---------------------------------------------------------------------------------

let pressedTarget: Target | undefined;

/** Ved trykket på et svar: hvor et klikk skal sette inn, før fokus forlater feltet. */
export function pressAnswer(at: Element) {
  const text = textAnswerTarget();
  text?.hold();
  pressedTarget = text?.insert ?? casTarget(at);
}

/** Trykket gikk til et verktøy (radvalg): klikket som følger, setter ikke inn noe. */
export function forgetAnswerPress() {
  pressedTarget = undefined;
}

/**
 * Klikket på linjen `line`: flaten under pekeren, ellers hele svaret. Er tekst markert med dra,
 * settes ingenting inn.
 */
export function clickAnswer(event: MouseEvent, line: ResultLine) {
  const target = pressedTarget;
  pressedTarget = undefined;
  if (!target || event.button !== 0) return;
  const selection = document.getSelection();
  if (selection && !selection.isCollapsed && selection.toString().trim() !== "") return;
  const part = (event.target as Element).closest("[data-part]");
  const value = valueOf(line, part ? Number(part.getAttribute("data-part")) : undefined);
  if (!value) return;
  event.preventDefault();
  target(value);
}

// --- Tastaturet ----------------------------------------------------------------------------

interface Stop {
  /** Elementet som markeres: linjen eller flaten. */
  elements: Element[];
  line: ResultLine;
  part?: number;
}

interface Picking {
  target: Target;
  groups: Element[];
  group: number;
  stop: number;
  stops: Stop[];
}

let picking: Picking | undefined;
/** Linjene for hvert svarelement, satt av `ResultLines`. */
const linesOf = new WeakMap<Element, () => ResultLine>();

/** `ResultLines` melder hvilken linje et element viser. */
export function registerLine(element: Element, line: () => ResultLine) {
  linesOf.set(element, line);
}

const MARK = "svar-markert";

function stopsIn(group: Element): Stop[] {
  const stops: Stop[] = [];
  for (const element of group.querySelectorAll(".result-answer[data-pickable]")) {
    const line = linesOf.get(element)?.();
    if (!line) continue;
    if (line.insert !== undefined) stops.push({ elements: [element], line });
    // En flate som er brutt over flere linjer, er flere elementer med samme nummer.
    const parts = new Map<number, Element[]>();
    for (const part of element.querySelectorAll("[data-part]")) {
      const index = Number(part.getAttribute("data-part"));
      if (line.parts?.[index]?.pick) parts.set(index, [...(parts.get(index) ?? []), part]);
    }
    for (const [part, elements] of parts) stops.push({ elements, line, part });
  }
  return stops;
}

function picks(line: ResultLine): AnswerPart[] {
  return (line.parts ?? []).filter((p) => p.pick);
}

/** Det skjermleseren sier om det markerte: «x = −1, løsning 1 av 2». */
async function describe(stop: Stop) {
  // En del av et avrundet svar (`(1, 1.414)` i `A ≈ (1, 1.414)`) leses også som omtrent.
  const approximate = shownApproximate(stop.line);
  if (stop.part === undefined) {
    const said = await speak(stop.line.value.text, approximate);
    return t("cas.pick.whole", { said });
  }
  const pick = stop.line.parts?.[stop.part]?.pick;
  if (!pick) return "";
  const same = picks(stop.line).filter((p) => p.pick?.kind === pick.kind);
  const n = same.findIndex((p) => p === stop.line.parts?.[stop.part ?? -1]) + 1;
  const said = await speak(pick.said, approximate);
  if (same.length === 1) return said;
  return t(`cas.pick.${pick.kind}`, { said, n, count: same.length });
}

function show(state: Picking) {
  for (const old of document.querySelectorAll(`.${MARK}`)) old.classList.remove(MARK);
  const stop = state.stops.at(state.stop);
  if (!stop) return;
  for (const element of stop.elements) element.classList.add(MARK);
  const first = stop.elements[0];
  (first.closest(".result-line") ?? first).scrollIntoView({ block: "nearest" });
  void describe(stop).then((message) => {
    if (picking === state && state.stops.at(state.stop) === stop) announce(message, "answer-pick");
  });
}

/** Gå til svaret nummer `group`; rader uten svar å hente hoppes over i retning `step`. */
function goTo(state: Picking, group: number, step: number) {
  for (let at = group; at >= 0 && at < state.groups.length; at += step) {
    const stops = stopsIn(state.groups[at]);
    if (stops.length > 0) {
      Object.assign(state, { group: at, stops, stop: 0 });
      show(state);
      return true;
    }
  }
  return false;
}

export function stopPicking() {
  picking = undefined;
  for (const old of document.querySelectorAll(`.${MARK}`)) old.classList.remove(MARK);
}

/** Målet for feltet `field` som har fokus: tekstsvaret, eller CAS-feltet selv. */
function targetFor(field: Element): Target | undefined {
  if (field.closest(".ta-box")) return textAnswerTarget()?.insert;
  return casTarget(field);
}

/** Alt+↑ i feltet `field`: marker svaret på nærmeste rad over. */
function start(field: Element): boolean {
  const scope = field.closest("[data-answer-scope]");
  const target = targetFor(field);
  if (!scope || !target) return false;
  const groups = [...scope.querySelectorAll("[data-answer]")];
  // Svarene som står før feltet; det siste av dem er raden over.
  const above = groups.filter(
    (g) =>
      g.compareDocumentPosition(field) & Node.DOCUMENT_POSITION_FOLLOWING && !g.contains(field),
  );
  const state: Picking = { target, groups, group: -1, stop: 0, stops: [] };
  if (!goTo(state, above.length - 1, -1)) return false;
  picking = state;
  return true;
}

const plain = (e: KeyboardEvent) => !e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey;

/** Tastene mens et svar er markert, og Alt+↑ som starter. Fanges før feltet får dem. */
function onKey(event: KeyboardEvent) {
  if (event.isComposing) return;
  const state = picking;
  if (!state) {
    if (
      event.key === "ArrowUp" &&
      event.altKey &&
      !event.ctrlKey &&
      !event.metaKey &&
      !event.shiftKey
    ) {
      const field = document.activeElement;
      if (field && start(field)) {
        event.preventDefault();
        event.stopImmediatePropagation();
      }
    }
    return;
  }
  const consume = () => {
    event.preventDefault();
    event.stopImmediatePropagation();
  };
  const upOrDown = event.key === "ArrowUp" || event.key === "ArrowDown";
  if (upOrDown && (plain(event) || event.altKey)) {
    consume();
    const step = event.key === "ArrowUp" ? -1 : 1;
    goTo(state, state.group + step, step);
  } else if ((event.key === "ArrowLeft" || event.key === "ArrowRight") && plain(event)) {
    consume();
    const next = state.stop + (event.key === "ArrowLeft" ? -1 : 1);
    if (next >= 0 && next < state.stops.length) {
      state.stop = next;
      show(state);
    }
  } else if (event.key === "Enter" && plain(event)) {
    consume();
    const stop = state.stops.at(state.stop);
    stopPicking();
    const value = stop && valueOf(stop.line, stop.part);
    if (value) state.target(value);
  } else if (event.key === "Escape") {
    consume();
    stopPicking();
  } else if (!["Alt", "Shift", "Control", "Meta"].includes(event.key)) {
    // En annen tast avbryter og gjør det den ellers gjør.
    stopPicking();
  }
}

/** Lytt etter tastene og trykk som avbryter. Gir funksjonen som slutter å lytte. */
export function watchAnswerPicking() {
  const cancel = () => picking && stopPicking();
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("pointerdown", cancel, true);
  return () => {
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("pointerdown", cancel, true);
  };
}

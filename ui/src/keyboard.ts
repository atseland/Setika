// Hvilket felt skjermtastaturet skriver i, og om det vises.
import { createSignal } from "solid-js";
import { keyboardChoice, setKeyboardChoice } from "./choices";
import type { MathfieldElement } from "mathlive";
import { insertKey } from "./cas/mathlive";

export const [keyboardOpen, setKeyboardOpen] = createSignal(false);
let target: HTMLInputElement | undefined;
let spikeTarget: MathfieldElement | undefined;

/** SPIKE: kjør `edit` på math-feltet hvis det er målet; sant når det ble gjort. */
function onSpike(edit: (field: MathfieldElement) => void) {
  if (target || !spikeTarget?.isConnected) return false;
  spikeTarget.focus();
  edit(spikeTarget);
  return true;
}

const mathInput = (node: EventTarget | null) =>
  node instanceof HTMLInputElement && node.hasAttribute("data-math") ? node : undefined;

export function watchFocus() {
  // Nettleseren kan ikke si om det finnes et fysisk tastatur. Uten et eget valg åpnes
  // skjermtastaturet derfor bare når feltet berøres med finger eller penn.
  let touched = false;
  const pressed = (event: PointerEvent) => (touched = event.pointerType !== "mouse");
  const typed = () => (touched = false);
  // Tastaturet lukkes ikke når fokus flytter seg: da ville innholdet hoppe under pekeren midt i
  // et klikk, og klikket gå tapt.
  const focused = (event: FocusEvent) => {
    // SPIKE: et <math-field> blir mål for tastaturet (se cas/mathlive.ts).
    if (event.target instanceof HTMLElement && event.target.localName === "math-field") {
      spikeTarget = event.target as MathfieldElement;
      target = undefined;
      if (keyboardChoice() === "open" || (keyboardChoice() === "auto" && touched))
        setKeyboardOpen(true);
      return;
    }
    const input = mathInput(event.target);
    if (!input) return;
    target = input;
    if (keyboardChoice() === "open" || (keyboardChoice() === "auto" && touched))
      setKeyboardOpen(true);
  };
  // Et felt som alt har fokus, får ikke et nytt `focusin` når det berøres.
  const tapped = (event: MouseEvent) => {
    if (touched && keyboardChoice() !== "closed" && mathInput(event.target)) setKeyboardOpen(true);
  };
  document.addEventListener("pointerdown", pressed, true);
  document.addEventListener("keydown", typed, true);
  document.addEventListener("focusin", focused);
  document.addEventListener("click", tapped);
  return () => {
    document.removeEventListener("pointerdown", pressed, true);
    document.removeEventListener("keydown", typed, true);
    document.removeEventListener("focusin", focused);
    document.removeEventListener("click", tapped);
  };
}

export function closeKeyboard() {
  // Fokus først: `focusin` åpner tastaturet etter valget, og skal ikke lese et valg som ikke er
  // ferdig satt. Lukkingen under vinner uansett.
  if (target?.isConnected) target.focus();
  setKeyboardChoice("closed");
  setKeyboardOpen(false);
}

/** Skjul uten å huske det, f.eks. når feltene byttes ut. */
export const hideKeyboard = () => setKeyboardOpen(false);

export function toggleKeyboard() {
  if (keyboardOpen()) return closeKeyboard();
  setKeyboardChoice("open");
  setKeyboardOpen(true);
  if (target?.isConnected) target.focus();
}

function withTarget(edit: (input: HTMLInputElement, start: number, end: number) => void) {
  const input = target;
  if (!input?.isConnected) return;
  const focusWasOnKeys = document.activeElement;
  input.focus();
  edit(input, input.selectionStart ?? input.value.length, input.selectionEnd ?? input.value.length);
  // Tastaturbrukere blir stående på tasten de trykket.
  if (focusWasOnKeys instanceof HTMLElement && focusWasOnKeys.closest("[data-keyboard]")) {
    focusWasOnKeys.focus();
  }
}

const changed = (input: HTMLInputElement) =>
  input.dispatchEvent(new Event("input", { bubbles: true }));

/** Sett inn tekst ved markøren; `back` flytter markøren tilbake, f.eks. inn i en parentes. */
export function insert(text: string, back = 0) {
  if (onSpike((field) => insertKey(field, text))) return;
  withTarget((input, start, end) => {
    input.setRangeText(text, start, end, "end");
    const caret = start + text.length - back;
    input.setSelectionRange(caret, caret);
    changed(input);
  });
}

export function backspace() {
  if (onSpike((field) => field.executeCommand("deleteBackward"))) return;
  withTarget((input, start, end) => {
    if (start === end && start === 0) return;
    // Hele tegnet, også når det består av to UTF-16-enheter.
    const width = /[\udc00-\udfff]$/.test(input.value.slice(0, start)) ? 2 : 1;
    input.setRangeText("", start === end ? start - width : start, end, "end");
    changed(input);
  });
}

export function moveCaret(step: number) {
  const command = step < 0 ? "moveToPreviousChar" : "moveToNextChar";
  if (onSpike((field) => field.executeCommand(command))) return;
  withTarget((input, start) => {
    const caret = Math.max(0, Math.min(input.value.length, start + step));
    input.setSelectionRange(caret, caret);
  });
}

export function submit() {
  if (target?.isConnected) target.form?.requestSubmit();
}

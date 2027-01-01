// Hvilket felt skjermtastaturet skriver i, og om det vises. Målet er et vanlig `<input>` merket
// `data-math`, eller CAS-feltets `<math-field>`; der settes tastene inn som LaTeX ved markøren.
import { createSignal, flush } from "solid-js";
import { keyboardChoice, setKeyboardChoice } from "../state/choices";
import { isMathField, withPlaceholders, type CasMathField } from "./field";
import { asText, inputToLatex } from "./latexBridge";
import { leaveFractions } from "./fractionExit";
import { deleteFromExponent, forgetHop, powerInExponent, typeInExponent } from "./exponentExit";
import { deleteEmptyPair, typeParen } from "./parens";
import { typeWord } from "./wordOperator";
import { track } from "../backend/transport";
import { watchAnswerPicking } from "./answerPick";

export const [keyboardOpen, setKeyboardOpen] = createSignal(false, { ownedWrite: true });
let target: HTMLInputElement | CasMathField | undefined;

const mathInput = (node: EventTarget | null) =>
  (node instanceof HTMLInputElement && node.hasAttribute("data-math")) || isMathField(node)
    ? node
    : undefined;

export function watchFocus() {
  // Nettleseren kan ikke si om det finnes et fysisk tastatur. Uten et eget valg åpnes
  // skjermtastaturet derfor bare når feltet berøres med finger eller penn.
  let touched = false;
  const pressed = (event: PointerEvent) => (touched = event.pointerType !== "mouse");
  const typed = () => (touched = false);
  // Tastaturet lukkes ikke når fokus flytter seg: da ville innholdet hoppe under pekeren midt i
  // et klikk, og klikket gå tapt.
  const focused = (event: FocusEvent) => {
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
  const unwatchPicking = watchAnswerPicking();
  return () => {
    unwatchPicking();
    document.removeEventListener("pointerdown", pressed, true);
    document.removeEventListener("keydown", typed, true);
    document.removeEventListener("focusin", focused);
    document.removeEventListener("click", tapped);
  };
}

export function closeKeyboard() {
  // Valget settes før fokus, så `focusin` i feltet ikke åpner tastaturet igjen. Tastaturet fjernes
  // før fokus flyttes, så fokuset ikke faller til `body` når tasten som hadde det, forsvinner.
  setKeyboardChoice("closed");
  setKeyboardOpen(false);
  flush();
  if (target?.isConnected) target.focus();
}

/** Skjul uten å huske det, f.eks. når feltene byttes ut. */
export const hideKeyboard = () => setKeyboardOpen(false);

export function toggleKeyboard() {
  if (keyboardOpen()) return closeKeyboard();
  setKeyboardChoice("open");
  setKeyboardOpen(true);
  if (target?.isConnected) target.focus();
}

/**
 * Kjør `edit` på feltet med fokus i det; tastaturbrukere blir stående på tasten de trykket. `writes`:
 * feltet endres, og ikke bare markøren.
 */
function withField(
  onInput: (input: HTMLInputElement, start: number, end: number) => void,
  onMath: (field: CasMathField) => void,
  { field = target, writes = true }: { field?: typeof target; writes?: boolean } = {},
) {
  if (!field?.isConnected) return;
  const focusWasOnKeys = document.activeElement;
  field.focus();
  if (isMathField(field)) onMath(writes ? field.typingField() : field);
  else {
    const end = field.value.length;
    onInput(field, field.selectionStart ?? end, field.selectionEnd ?? end);
  }
  if (focusWasOnKeys instanceof HTMLElement && focusWasOnKeys.closest("[data-keyboard]")) {
    focusWasOnKeys.focus();
  }
}

const changed = (input: HTMLElement) => input.dispatchEvent(new Event("input", { bubbles: true }));

/**
 * Tastene som er noe annet i mattefeltet enn teksten de skriver: brøk, potens og rot får en
 * boks å skrive i (`#?`), og `/` tar det som står foran som teller (`#@`).
 */
const LATEX: Record<string, string> = {
  "^2": "^2",
  "/": "\\frac{#@}{#?}",
  "sqrt()": "\\sqrt{#?}",
  "||": "\\left|#?\\right|",
  "*": "\\cdot",
  π: "\\pi",
  ":=": "\\coloneqq",
  "°": "\\degree",
  _: "_{#?}",
  "%": "\\%",
  "{}": "\\lbrace #?\\rbrace",
};

/**
 * Tasten som LaTeX: kjente tegn fra tabellen, ellers teksten selv. Står markøren inne i teksten
 * (`back`, en funksjon som `log(, )`), blir hvert tomt argument en plassholder.
 */
function asLatex(text: string, back: number) {
  const known = LATEX[text];
  if (known) return known;
  if (back === 0) return withPlaceholders(text, []);
  const caret = text.length - back;
  const holes: [number, number][] = [[caret, caret]];
  for (let at = text.indexOf(", ", caret); at >= 0; at = text.indexOf(", ", at + 1)) {
    holes.push([at + 2, at + 2]);
  }
  return withPlaceholders(text, holes);
}

/** Sett inn tekst ved markøren; `back` flytter markøren tilbake, f.eks. inn i en parentes. */
export function insert(text: string, back = 0) {
  withField(
    (input, start, end) => {
      input.setRangeText(text, start, end, "end");
      const caret = start + text.length - back;
      input.setSelectionRange(caret, caret);
      changed(input);
    },
    (field) => {
      // Mellomrom skrives ikke i feltet; det går ut av brøken eller potensen (F5, valg e), eller
      // gjør `og` og `eller` til tegnet, som fra tastaturet (#286).
      if (text === " ") {
        forgetHop(field);
        if (typeWord(field, text)) return void changed(field);
        return void field.executeCommand("moveAfterParent");
      }
      for (const key of text) typeWord(field, key);
      // Komma og `)` går ut av nevneren som fra tastaturet (#75, `fractionExit.ts`).
      if (field.selectionIsCollapsed) leaveFractions(field, text);
      // Eksponenten følger samme regel som fra tastaturet (#130, D101 og D92): et siffer i tom
      // eksponent hopper ut, et siffer eller punktum rett etter hoppet går inn igjen, og `)` som
      // lukker eksponentens første parentes går ut.
      if (!field.selectionIsCollapsed) forgetHop(field);
      else if (typeInExponent(field, text)) return void changed(field);
      // Parentesene lukkes og hoppes over som fra tastaturet (#47).
      if (typeParen(field, text)) return void changed(field);
      // Potens-tasten lager den samme tomme eksponenten som `^` fra tastaturet, uten markert
      // plassholder, så sifferet etterpå hopper ut som der. Rett etter en eksponent lages den nye
      // inne i den, så eksponenten som står, ikke overskrives.
      if (text === "^") {
        if (!field.selectionIsCollapsed || !powerInExponent(field))
          field.executeCommand(["typedText", "^"]);
        return void changed(field);
      }
      field.insert(asLatex(text, back), { format: "latex", selectionMode: "placeholder" });
      changed(field);
    },
  );
}

/** Feltet tastene sist gikk til (CAS-feltet eleven skriver i). */
export const typingField = () => (target?.isConnected ? target : undefined);

/**
 * Sett inn en verdi fra et svar som ren tekst ved markøren (klikk på svar, D342). I mattefeltet
 * leses teksten av motoren, som ved innliming, så `sqrt(2)` blir en rot.
 */
export function insertValue(text: string, into?: HTMLInputElement | CasMathField) {
  withField(
    (input, start, end) => {
      input.setRangeText(text, start, end, "end");
      changed(input);
    },
    (field) => {
      const done = track();
      void inputToLatex(text)
        .catch(() => null)
        .then((latex) => {
          field.insert(latex ?? asText(text), { format: "latex", selectionMode: "after" });
          changed(field);
        })
        .finally(done);
    },
    { field: into ?? target },
  );
}

export function backspace() {
  withField(
    (input, start, end) => {
      if (start === end && start === 0) return;
      // Hele tegnet, også når det består av to UTF-16-enheter.
      const width = /[\udc00-\udfff]$/.test(input.value.slice(0, start)) ? 2 : 1;
      input.setRangeText("", start === end ? start - width : start, end, "end");
      changed(input);
    },
    (field) => {
      // Rett etter en eksponent slettes det siste tegnet i den, som fra tastaturet (#129).
      if (!field.selectionIsCollapsed || !deleteFromExponent(field)) {
        forgetHop(field);
        // Et tomt par fjernes samlet (#47).
        if (deleteEmptyPair(field)) return;
        field.executeCommand("deleteBackward");
      }
      changed(field);
    },
  );
}

export function moveCaret(step: number) {
  withField(
    (input, start) => {
      const caret = Math.max(0, Math.min(input.value.length, start + step));
      input.setSelectionRange(caret, caret);
    },
    (field) => {
      forgetHop(field);
      field.executeCommand(step < 0 ? "moveToPreviousChar" : "moveToNextChar");
    },
    { writes: false },
  );
}

export function submit() {
  if (!target?.isConnected) return;
  const form = isMathField(target) ? target.closest("form") : target.form;
  form?.requestSubmit();
}

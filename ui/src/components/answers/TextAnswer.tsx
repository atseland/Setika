// Tekstsvaret med matte (D341, utkastet docs/design/utkast/a5-tekstsvar-matte.png). Tre tilstander:
// - i tekst: feltet med «Sett inn matte ⌘M» og «Ferdig»;
// - i formel: et `<math-field>` der formelen står, knapper for brøk, rot, potens, indeks og tegn,
//   og hintet om hvordan man går ut; «Ferdig» er skjult;
// - ferdig (fokus utenfor): svaret slik PDF-en viser det.
// ⌘/Ctrl+M lager en formel der markøren står og går tilbake til teksten. To mellomrom, eller → på
// slutten av formelen, går ut. Esc går ett nivå ut.
//
// Teksten lagres med formlene som `\(…\)` (answers/answerText.ts). Mens feltet er i bruk eier
// DOM-en innholdet: det leses ut ved hver endring og sendes som utkast, men skrives aldri tilbake,
// så markøren står. Utenfor bruk følger feltet det lagrede svaret.
import { createEffect, createSignal, For, onCleanup, onSettled, Show } from "solid-js";
import { render } from "@solidjs/web";
import type { MathfieldElement, MoveOutEvent } from "mathlive";
import { confirmedOr, draftOf, failureOf, writeAnswer } from "../../answers/answers";
import { answerLines, serializeAnswer, typedLatex, type Piece } from "../../answers/answerText";
import { harden, loadMathlive } from "../../cas/mathlive";
import { leavingDocument } from "../../state/documentScope";
import { logError, reasonText } from "../../backend/transport";
import { ariaBool } from "../../shared/aria";
import { pressed, shortcut } from "../../shared/shortcuts";
import { t } from "../../i18n";
import { warnUser } from "../../state/toast";
import Formula from "../common/Formula";
import { registerTextAnswerTarget } from "../../cas/answerPick";
import "../../styles/text-answer.css";

/** Knappene i formelmodus: LaTeX-en som settes inn, og navnet skjermleseren leser. */
const STRUCTURES = [
  { latex: "\\frac{#@}{#?}", label: "answers.mathFraction", shown: "a/b" },
  { latex: "\\sqrt{#@}", label: "answers.mathRoot", shown: "√x" },
  { latex: "#@^{#?}", label: "answers.mathPower", shown: "xⁿ" },
  { latex: "#@_{#?}", label: "answers.mathIndex", shown: "xₙ" },
] as const;
const SIGNS = [
  ["\\cdot", "·"],
  ["\\pm", "±"],
  ["\\le", "≤"],
  ["\\ge", "≥"],
  ["\\approx", "≈"],
  ["\\ne", "≠"],
  ["\\pi", "π"],
] as const;

/** Markør som ikke tas med i svaret: gir nettleseren en plass å sette markøren etter en formel. */
const ZWSP = "\u200B";

type Mode = "done" | "text" | "math";

/** Feltet som er i bruk, for klikk på svar (D342). */
let current: { insert: (latex: string) => void; hold: () => void } | undefined;
// Målet fanges ved trykket på svaret, før tekstsvaret mister fokus.
registerTextAnswerTarget(() => {
  const api = current;
  return api && { insert: (value) => api.insert(value.latex), hold: api.hold };
});

export default function TextAnswer(props: {
  task: number;
  /** Bokstaven, eller `""` for delen uten bokstav. */
  letter: string;
  /** Svaret fra siste henting. */
  saved: string;
  /** Navnet skjermleseren leser, «Svar på a)». */
  label: string;
}) {
  const value = () =>
    draftOf(props.task, props.letter) ?? confirmedOr(props.task, props.letter, props.saved);
  const failure = () => failureOf(props.task, props.letter);
  const [mode, setMode] = createSignal<Mode>("done");
  const [empty, setEmpty] = createSignal(true);
  let box!: HTMLDivElement;
  let edit!: HTMLDivElement;
  /** Teksten DOM-en sist ble fylt med eller lest som. */
  let shown: string | undefined;
  /** Formlene som er satt med Solid, og hvordan de fjernes. */
  const formulas = new Map<HTMLElement, () => void>();
  /** Formelen som redigeres nå, og feltet i den. */
  let editing: { span: HTMLElement; field: MathfieldElement } | undefined;
  /** En formel som åpnes mens MathLive lastes, med tegnene som er skrevet i mellomtiden. */
  let pending: { span: HTMLElement; typed: string } | undefined;
  /** Markøren i teksten sist den stod der, så «Sett inn matte» finner den igjen. */
  let lastRange: Range | undefined;

  function setFormula(span: HTMLElement, latex: string) {
    formulas.get(span)?.();
    span.textContent = "";
    span.dataset.latex = latex;
    formulas.set(
      span,
      render(() => <Formula latex={latex} />, span),
    );
  }

  function mathSpan(latex: string) {
    const span = document.createElement("span");
    span.className = "ta-math";
    span.contentEditable = "false";
    setFormula(span, latex);
    return span;
  }

  /** Fyll feltet med det lagrede svaret. */
  function fill(text: string) {
    for (const dispose of formulas.values()) dispose();
    formulas.clear();
    edit.textContent = "";
    answerLines(text).forEach((pieces, i) => {
      if (i > 0) edit.append(document.createElement("br"));
      for (const piece of pieces)
        edit.append(
          piece.kind === "math" ? mathSpan(piece.latex) : document.createTextNode(piece.text),
        );
    });
    // En linje som slutter med linjeskift, trenger et ekstra for å vises.
    if (text.endsWith("\n")) edit.append(document.createElement("br"));
    shown = text;
    setEmpty(text === "");
  }

  /** Les svaret ut av feltet. */
  function read(): string {
    const pieces: Piece[] = [];
    const text = (s: string) => {
      const clean = s.replaceAll(ZWSP, "").replaceAll("\u00a0", " ");
      const last = pieces.at(-1);
      if (last?.kind === "text") last.text += clean;
      else if (clean) pieces.push({ kind: "text", text: clean });
    };
    const walk = (node: Node) => {
      for (const child of node.childNodes) {
        if (child instanceof Text) text(child.data);
        else if (child instanceof HTMLBRElement) {
          // Det siste linjeskiftet er bare plassen nettleseren trenger for å vise den tomme linjen.
          if (child !== edit.lastChild) text("\n");
        } else if (child instanceof HTMLElement && child.classList.contains("ta-math")) {
          const latex = child.dataset.latex?.trim() ?? "";
          if (latex) pieces.push({ kind: "math", latex });
        } else if (child instanceof HTMLElement) {
          // En blokk nettleseren har laget (div ved Enter i noen nettlesere) er en ny linje.
          const block = /^(DIV|P)$/.test(child.tagName);
          if (block && pieces.length) text("\n");
          walk(child);
        }
      }
    };
    walk(edit);
    // Formler som er slettet med Backspace, ryddes.
    for (const [span, dispose] of formulas)
      if (!edit.contains(span)) {
        dispose();
        formulas.delete(span);
      }
    return serializeAnswer(pieces);
  }

  function changed() {
    const text = read();
    setEmpty(text === "");
    if (text === shown) return;
    shown = text;
    writeAnswer(props.task, props.letter, text);
  }

  // Utenfor bruk følger feltet svaret: en ny henting, en angring av en sletting.
  createEffect(
    () => ({ text: value(), active: mode() !== "done" }),
    ({ text, active }) => {
      if (!active && text !== shown) fill(text);
    },
  );

  /** Markøren i feltet, eller på slutten. */
  function caret(): Range {
    const selection = document.getSelection();
    if (selection?.rangeCount) {
      const range = selection.getRangeAt(0);
      if (edit.contains(range.startContainer)) return range;
    }
    if (lastRange && edit.contains(lastRange.startContainer)) return lastRange;
    const range = document.createRange();
    range.selectNodeContents(edit);
    range.collapse(false);
    return range;
  }

  function placeCaret(range: Range) {
    const selection = document.getSelection();
    selection?.removeAllRanges();
    selection?.addRange(range);
  }

  /** Lag en formel der markøren står og rediger den. */
  function newFormula(latex = "") {
    edit.focus();
    const range = caret();
    range.deleteContents();
    const span = mathSpan(latex);
    range.insertNode(span);
    return span;
  }

  /** Venter formelen `span` fortsatt på MathLive? */
  const waitsFor = (span: HTMLElement) => pending?.span === span;

  /** Tegnene skrevet mens formelen `span` ventet på MathLive; `undefined` når åpningen er avbrutt. */
  function claimPending(span: HTMLElement) {
    const waiting = pending;
    if (waiting?.span !== span) return undefined;
    pending = undefined;
    return waiting.typed;
  }

  async function openFormula(span: HTMLElement) {
    if (editing?.span === span || pending?.span === span) return;
    if (editing || pending) closeFormula("stay");
    // Åpningen er registrert med en gang, så tegn som kommer mens MathLive lastes, går til formelen.
    pending = { span, typed: "" };
    setMode("math");
    const mathlive = await loadMathlive().catch(logError);
    if (!mathlive) {
      // Tegnene som er skrevet, blir stående i svaret. Neste åpning laster på nytt.
      if (waitsFor(span)) closeFormula("after");
      warnUser(() => t("math.loadFailed"));
      return;
    }
    const { MathfieldElement } = mathlive;
    const typed = claimPending(span);
    if (typed === undefined || !span.isConnected) return;
    const field = new MathfieldElement();
    formulas.get(span)?.();
    formulas.delete(span);
    span.textContent = "";
    span.classList.add("ta-editing");
    // Innstillingene kan bare settes når feltet står i dokumentet.
    span.append(field);
    harden(field);
    field.setAttribute("aria-label", t("answers.mathField"));
    field.value = span.dataset.latex ?? "";
    editing = { span, field };
    setMode("math");
    let spaces = 0;
    field.addEventListener("input", () => {
      span.dataset.latex = field.value;
      changed();
    });
    field.addEventListener(
      "keydown",
      (event) => {
        if (event.isComposing) return;
        const space = event.key === " " && !event.ctrlKey && !event.metaKey && !event.altKey;
        spaces = space ? spaces + 1 : 0;
        if (pressed(event, "math") || event.key === "Escape" || (space && spaces >= 2)) {
          event.preventDefault();
          event.stopPropagation();
          closeFormula(space ? "space" : "after");
        }
      },
      { capture: true },
    );
    field.addEventListener("move-out", (event) => {
      const { direction }: MoveOutEvent = event.detail;
      if (direction !== "forward" && direction !== "backward") return;
      event.preventDefault();
      closeFormula(direction === "forward" ? "after" : "before");
    });
    // MathLive monterer feltet etter at det er satt inn; fokus settes på nytt når det er klart.
    field.addEventListener(
      "mount",
      () => {
        if (editing?.field !== field) return;
        field.focus();
        field.executeCommand("moveToMathfieldEnd");
      },
      { once: true },
    );
    field.focus();
    field.executeCommand("moveToMathfieldEnd");
    if (typed) field.executeCommand(["typedText", typed]);
  }

  /**
   * Gå ut av formelen. `after`/`before`: markøren i teksten etter eller foran den; `space`: med et
   * mellomrom etter; `stay`: fokus er alt på vei et annet sted; `click`: eleven klikket i teksten,
   * og nettleseren setter markøren der.
   */
  function closeFormula(where: "after" | "before" | "space" | "stay" | "click") {
    const open = editing;
    if (!open) {
      // Gikk eleven ut før MathLive var lastet, står en formel som fantes, og tegnene som er
      // skrevet, legges til den; bare en ny, tom formel tas bort.
      if (pending) {
        const { span, typed } = pending;
        pending = undefined;
        const latex = (span.dataset.latex ?? "") + typedLatex(typed);
        if (!latex.trim()) span.remove();
        else if (typed) {
          setFormula(span, latex);
          changed();
        }
        setMode(where === "stay" ? "done" : "text");
      }
      return;
    }
    editing = undefined;
    const { span, field } = open;
    const latex = field.value.trim();
    field.remove();
    span.classList.remove("ta-editing");
    let anchor: Node | null = span;
    // Står markøren etter `anchor` (teksten foran en tom formel) eller foran den?
    let afterAnchor = false;
    if (latex) setFormula(span, latex);
    else {
      // En tom formel tas bort; markøren står der den var.
      afterAnchor = span.previousSibling !== null;
      anchor = span.previousSibling ?? span.nextSibling;
      span.remove();
    }
    changed();
    if (where === "stay") {
      setMode("done");
      return;
    }
    if (where === "click") {
      setMode("text");
      return;
    }
    setMode("text");
    edit.focus();
    const range = document.createRange();
    if (!anchor || !anchor.isConnected) {
      range.selectNodeContents(edit);
      range.collapse(false);
    } else if (anchor === span && where === "before") {
      range.setStartBefore(span);
    } else if (anchor === span) {
      // Etter formelen trenger nettleseren en tekst å sette markøren i.
      let next = span.nextSibling;
      if (where === "space") {
        const spaceNode = document.createTextNode(" ");
        span.after(spaceNode);
        next = spaceNode;
        range.setStart(spaceNode, 1);
      } else {
        if (!(next instanceof Text)) {
          next = document.createTextNode(ZWSP);
          span.after(next);
          range.setStart(next, 1);
        } else range.setStart(next, 0);
      }
      if (where === "space") changed();
    } else if (anchor instanceof Text) {
      range.setStart(anchor, afterAnchor ? anchor.length : 0);
    } else if (afterAnchor) {
      range.setStartAfter(anchor);
    } else {
      range.setStartBefore(anchor);
    }
    range.collapse(true);
    placeCaret(range);
  }

  function insertMath() {
    if (mode() === "math") closeFormula("after");
    else void openFormula(newFormula());
  }

  function finish() {
    if (editing || pending) closeFormula("stay");
    (document.activeElement as HTMLElement | null)?.blur();
    setMode("done");
  }

  /** Lim inn og slipp gir ren tekst; Enter gir et linjeskift, ikke en ny blokk. */
  function beforeInput(event: InputEvent) {
    const type = event.inputType;
    // Tegn skrevet rett etter Ctrl+M, før formelfeltet finnes eller har fått fokus, hører til
    // formelen.
    if (pending && event.target === edit) {
      event.preventDefault();
      if (type === "insertText" && event.data) pending.typed += event.data;
      return;
    }
    if (editing && event.target === edit) {
      event.preventDefault();
      if (type === "insertText" && event.data) {
        editing.field.focus();
        editing.field.executeCommand(["typedText", event.data]);
      }
      return;
    }
    if (type.startsWith("format")) {
      event.preventDefault();
      return;
    }
    if (type === "insertParagraph") {
      event.preventDefault();
      document.execCommand("insertLineBreak");
      return;
    }
    if (type === "insertFromPaste" || type === "insertFromDrop") {
      event.preventDefault();
      const text = event.dataTransfer?.getData("text/plain") ?? "";
      text.split(/\r?\n/).forEach((line, i) => {
        if (i > 0) document.execCommand("insertLineBreak");
        if (line) document.execCommand("insertText", false, line);
      });
    }
  }

  function paste(event: ClipboardEvent) {
    // WebKit sender ikke alltid `beforeinput` med data for liming.
    const text = event.clipboardData?.getData("text/plain");
    if (text === undefined) return;
    event.preventDefault();
    text.split(/\r?\n/).forEach((line, i) => {
      if (i > 0) document.execCommand("insertLineBreak");
      if (line) document.execCommand("insertText", false, line);
    });
  }

  function keyDown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (pressed(event, "math")) {
      event.preventDefault();
      event.stopPropagation();
      insertMath();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      finish();
    }
  }

  // Fokus forlater boksen.
  function leave() {
    if (editing || pending) closeFormula("stay");
    setMode("done");
    if (current === api) current = undefined;
  }
  // Trykket på et svar holder formelen åpen til klikket er brukt (D342): klikket setter inn der
  // markøren sto, slik tastaturet gjør. Et drag eller et klikk uten verdi forlater boksen etterpå.
  let held = false;
  /** Klikket satte inn en verdi mens trykket holdt formelen åpen. */
  let used = false;
  function hold() {
    held = true;
    used = false;
    const release = () => {
      window.removeEventListener("pointerup", release, true);
      window.removeEventListener("pointercancel", release, true);
      // Klikket kommer etter `pointerup` i samme tur; det er brukt når dette kjører.
      setTimeout(() => {
        held = false;
        if (box.contains(document.activeElement)) return;
        // WKWebView flytter fokuset til siden etter klikket; eleven skriver videre i formelen.
        if (used && editing) editing.field.focus();
        else leave();
      }, 0);
    };
    window.addEventListener("pointerup", release, true);
    window.addEventListener("pointercancel", release, true);
  }

  const api = {
    hold,
    insert: (latex: string) => {
      if (editing) {
        used = held;
        editing.field.insert(latex, { format: "latex", selectionMode: "after" });
        editing.field.focus();
        return;
      }
      // Etter et klikk på et svar har feltet mistet fokus: markøren settes tilbake der den sto.
      if (!box.contains(document.activeElement)) {
        const at = lastRange?.cloneRange();
        edit.focus();
        if (at && edit.contains(at.startContainer)) placeCaret(at);
      }
      const span = newFormula(latex);
      const range = document.createRange();
      range.setStartAfter(span);
      range.collapse(true);
      placeCaret(range);
      changed();
    },
  };

  const selectionChanged = () => {
    const selection = document.getSelection();
    if (!selection?.rangeCount) return;
    const range = selection.getRangeAt(0);
    if (edit.contains(range.startContainer)) lastRange = range.cloneRange();
  };
  onSettled(() => {
    document.addEventListener("selectionchange", selectionChanged);
    return () => document.removeEventListener("selectionchange", selectionChanged);
  });
  onCleanup(() => {
    if (current === api) current = undefined;
    for (const dispose of formulas.values()) dispose();
  });

  const mathKey = shortcut("math");
  return (
    <div class="text-answer">
      <h4 class="d-sub ta-title">{t("answers.textAnswer")}</h4>
      <div
        ref={box}
        class="ta-box"
        data-mode={mode()}
        onFocusIn={() => {
          current = api;
          if (mode() === "done") setMode("text");
        }}
        onFocusOut={(event) => {
          const to = event.relatedTarget;
          if (to instanceof Node && box.contains(to)) return;
          // Fokus går til feltet inne i formelen (skyggetreet) når den åpnes.
          if (editing && (to === editing.field || editing.field.contains(to as Node | null)))
            return;
          if (held) return;
          leave();
        }}
      >
        <div
          ref={edit}
          class={["ta-edit d-answer", { "ta-empty": empty() }]}
          contenteditable={leavingDocument() ? "false" : "true"}
          role="textbox"
          aria-multiline="true"
          aria-label={props.label}
          aria-invalid={ariaBool(failure() !== undefined)}
          aria-keyshortcuts={mathKey.keys}
          data-placeholder={t("answers.placeholder")}
          spellcheck
          onBeforeInput={beforeInput}
          onPaste={paste}
          onInput={changed}
          onKeyDown={keyDown}
          onMouseDown={(event) => {
            // Klikk i teksten lukker formelen som er åpen; markøren havner der eleven klikket.
            if (editing && !editing.span.contains(event.target)) closeFormula("click");
          }}
          onClick={(event) => {
            const span = event.target.closest(".ta-math");
            if (span instanceof HTMLElement && !span.classList.contains("ta-editing"))
              void openFormula(span);
          }}
        />
        <Show when={mode() !== "done"}>
          <div class="ta-bar" role="toolbar" aria-label={t("answers.mathTools")}>
            <button
              type="button"
              class="ta-mode"
              aria-keyshortcuts={mathKey.keys}
              onPointerDown={(event) => event.preventDefault()}
              onClick={insertMath}
            >
              {mode() === "math" ? t("answers.backToText") : t("answers.insertMath")}
              <kbd>{mathKey.shown}</kbd>
            </button>
            <Show when={mode() === "math"}>
              <span class="ta-tools">
                <For each={STRUCTURES}>
                  {(s) => (
                    <button
                      type="button"
                      class="ta-tool"
                      aria-label={t(s.label)}
                      title={t(s.label)}
                      onPointerDown={(event) => event.preventDefault()}
                      onClick={() => {
                        editing?.field.insert(s.latex, {
                          format: "latex",
                          selectionMode: "placeholder",
                        });
                        editing?.field.focus();
                      }}
                    >
                      {s.shown}
                    </button>
                  )}
                </For>
                <span class="ta-sep" aria-hidden="true" />
                <For each={SIGNS}>
                  {([latex, shown]) => (
                    <button
                      type="button"
                      class="ta-tool"
                      onPointerDown={(event) => event.preventDefault()}
                      onClick={() => {
                        editing?.field.insert(latex, { format: "latex", selectionMode: "after" });
                        editing?.field.focus();
                      }}
                    >
                      {shown}
                    </button>
                  )}
                </For>
              </span>
            </Show>
            <span class="fyll" />
            <Show when={mode() === "text"}>
              <button type="button" class="tekstknapp primar ta-done" onClick={finish}>
                {t("answers.done")}
              </button>
            </Show>
          </div>
          <Show when={mode() === "math"}>
            <p class="ta-hint">
              {t("answers.mathHintLead")} <kbd>{t("answers.keySpace")}</kbd>{" "}
              <kbd>{t("answers.keySpace")}</kbd> {t("answers.mathHintOr")} <kbd>→</kbd>{" "}
              {t("answers.mathHintEnd")}
            </p>
          </Show>
        </Show>
      </div>
      <Show when={failure()}>
        {(reason) => (
          <p class="answer-error" role="alert">
            {reasonText(reason())}
          </p>
        )}
      </Show>
    </div>
  );
}

// Autoforslag og parameterhint for alle felt merket `data-complete`. Én lytter for hele appen, så
// panelene bare trenger merket. Forslagene kommer fra motoren; her vises de og velges de.
//
// Tastene lyttes på selve feltet, så de tas før panelets egne (Enter, piltaster og Escape).
import { createEffect, createSignal, For, onSettled, Show } from "solid-js";
import {
  fieldInput,
  fieldOf,
  openHelp,
  recent,
  showCommand,
  remember,
  textAt,
  touched,
  write,
  writeMath,
  writing,
  type TextTarget,
} from "../../cas/help";
import { ariaRef, caretBox, inSubscript, isMathField, setAria, setAriaRef } from "../../cas/field";
import { announce } from "../../shared/a11y";
import {
  helpApi,
  type Completion,
  type SignatureHint,
  type Suggestion,
} from "../../backend/helpApi";
import { language, t } from "../../i18n";
import { fail } from "../../state";
import "../../styles/help.css";
import Icon from "../common/Icon";
import { track } from "../../backend/transport";
import { newest } from "../../backend/queue";
import { ariaBool } from "../../shared/aria";
import { pageZoom } from "../../shared/zoom";

/** Så lenge det skrives uten opphold hentes ingenting; Enter rett etter siste tegn sender inn. */
const PAUSE_MS = 90;
/** Plassen listen helst vil ha under feltet. */
const ROOM = 280;
const WIDTH = 420;

/** `type`: det skrives. `ask`: brukeren ber om listen. `hint`: bare markøren flyttet seg. */
type Reason = "type" | "ask" | "hint";

interface Popup {
  input: TextTarget;
  value: string;
  caret: number;
  completion: Completion;
}

interface Shown {
  input: TextTarget;
  hint: SignatureHint;
}

interface Place {
  left: number;
  top?: number;
  bottom?: number;
  height: number;
}

// Fokus kan flyttes under opprydding. Blur lukker forslagene synkront.
const [popup, setPopup] = createSignal<Popup | undefined>(undefined, { ownedWrite: true });
const [hint, setHint] = createSignal<Shown | undefined>(undefined, { ownedWrite: true });
const [active, setActive] = createSignal(0);
const [announcement, setAnnouncement] = createSignal("", { ownedWrite: true });
/** Øker når noe ruller, så listen følger feltet. */
const [scrolled, setScrolled] = createSignal(0);

/** Plassholderne som er satt inn i et felt og som Tab hopper mellom (mattefeltet har egne). */
const pending = new WeakMap<HTMLInputElement, Set<string>>();

let timer: number | undefined;
/** Hver ny forespørsel, og alt som lukker lista, gjør svaret underveis foreldet. */
const ask = newest();
// Den utsatte hentingen regnes som underveis.
let delayed: (() => void) | undefined;

function forget() {
  window.clearTimeout(timer);
  delayed?.();
  ask();
}

function close() {
  forget();
  setPopup(undefined);
  setHint(undefined);
  setAnnouncement("");
}

function schedule(input: TextTarget, reason: Reason) {
  forget();
  const done = (delayed = track());
  timer = window.setTimeout(
    () => {
      void request(input, reason);
      done();
    },
    reason === "ask" ? 0 : PAUSE_MS,
  );
}

async function request(input: TextTarget, reason: Reason) {
  const current = ask();
  const { value, caret } = textAt(input);
  try {
    const completion = await helpApi.complete(value, caret, {
      field: fieldOf(input),
      language: language(),
      recent: recent(),
      force: reason === "ask",
    });
    // Svaret gjelder bare teksten det ble spurt om.
    if (!current() || document.activeElement !== input || textAt(input).value !== value) return;
    const listed =
      reason !== "hint" &&
      completion.suggestions.length > 0 &&
      !(isMathField(input) && inSubscript(input));
    setActive(0);
    setPopup(listed ? { input, value, caret, completion } : undefined);
    setHint(completion.signature ? { input, hint: completion.signature } : undefined);
    if (listed) setAnnouncement(t("complete.count", { n: completion.suggestions.length }));
    else setAnnouncement(reason === "ask" ? t("complete.none") : "");
  } catch (reason) {
    fail(reason);
  }
}

function accept(shown: Popup, suggestion: Suggestion) {
  const { input, completion } = shown;
  // Et klikk på en liste teksten har gått fra, skal ikke erstatte noe annet.
  if (textAt(input).value !== shown.value) return;
  const from = completion.from;
  close();
  input.focus();
  if (isMathField(input)) {
    // Ordet foran markøren byttes ut; plassholderne blir MathLives, og den første merkes.
    writeMath(input, suggestion.insert, suggestion.placeholders, shown.caret - from);
    remember(suggestion.id);
    return schedule(input, "hint");
  }
  write(input, suggestion.insert, from, completion.to);
  const first = suggestion.placeholders.at(0);
  if (first) {
    const tokens = pending.get(input) ?? new Set<string>();
    for (const [a, b] of suggestion.placeholders) tokens.add(suggestion.insert.slice(a, b));
    pending.set(input, tokens);
    input.setSelectionRange(from + first[0], from + first[1]);
  } else {
    input.setSelectionRange(from + suggestion.caret, from + suggestion.caret);
  }
  remember(suggestion.id);
  schedule(input, "hint");
}

/** Merk neste (eller forrige) uutfylte plassholder. Uten flere går Tab videre som vanlig. */
function jump(input: TextTarget, back: boolean): boolean {
  // Mattefeltet hopper selv mellom sine plassholdere (`MathField`).
  if (!(input instanceof HTMLInputElement)) return false;
  const found: [number, number][] = [];
  for (const token of pending.get(input) ?? []) {
    for (let at = input.value.indexOf(token); at >= 0; at = input.value.indexOf(token, at + 1)) {
      found.push([at, at + token.length]);
    }
  }
  found.sort((a, b) => a[0] - b[0]);
  const start = input.selectionStart ?? 0;
  const end = input.selectionEnd ?? start;
  const next = back ? found.filter((p) => p[1] <= start).at(-1) : found.find((p) => p[0] >= end);
  if (!next) return false;
  input.setSelectionRange(next[0], next[1]);
  setPopup(undefined);
  schedule(input, "hint");
  return true;
}

/** Har forslaget en side i kommandohjelpen? Egne navn og egne verktøy har ikke. */
const documented = (suggestion: Suggestion) =>
  suggestion.kind === "command" || suggestion.kind === "function" || suggestion.kind === "constant";

/** Kommandohjelpen for forslaget, fra infoknappen; feltet beholder fokus til dialogen tar det. */
function explain(suggestion: Suggestion) {
  close();
  showCommand(suggestion.id);
}

function keys(raw: Event) {
  const event = raw as KeyboardEvent;
  if (event.isComposing) return;
  const input = event.currentTarget as TextTarget;
  const command = event.ctrlKey || event.metaKey;
  const plain = !command && !event.altKey;
  const consume = () => {
    event.preventDefault();
    event.stopPropagation();
  };
  // Med Skift er det raden som merkes (CAS-raden, `casRowKeys`), ikke forslagslista.
  if (command && !event.shiftKey && event.code === "Space") {
    consume();
    return schedule(input, "ask");
  }
  const shown = popup();
  // En liste som ikke gjelder teksten slik den står nå, tar ingen taster.
  const now = textAt(input);
  const current =
    shown && shown.value === now.value && shown.caret === now.caret ? shown : undefined;
  if (event.key === "F1") {
    consume();
    // Med listen framme gjelder F1 forslaget som er valgt (T2); ellers kommandoen ved markøren.
    const chosen = current?.completion.suggestions[active()];
    close();
    if (chosen && documented(chosen)) return showCommand(chosen.id);
    return void openHelp(input);
  }
  if (current && plain) {
    const list = current.completion.suggestions;
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      consume();
      const next = (active() + (event.key === "ArrowDown" ? 1 : -1) + list.length) % list.length;
      setActive(next);
      // I mattefeltet når `aria-activedescendant` ikke fram til VoiceOver i WKWebView (målt med
      // VoiceOver-testen, E74 (2)), og heller ikke statusflaten her: forslaget sies i appens felles
      // kunngjøringsflate. Et vanlig felt har det fra før.
      if (isMathField(input)) announce(list[next].label, "completion");
      return;
    }
    if ((event.key === "Enter" || event.key === "Tab") && !event.shiftKey) {
      consume();
      return accept(current, list[active()]);
    }
  }
  if (event.key === "Escape" && (popup() || hint())) {
    consume();
    return close();
  }
  if (event.key === "Tab" && plain && jump(input, event.shiftKey)) return consume();
  if (event.key === "Enter") close();
}

const typed = (event: Event) => {
  if (!writing) schedule(event.currentTarget as TextTarget, "type");
};

const moved = (event: Event) => {
  if (
    event instanceof KeyboardEvent &&
    !["ArrowLeft", "ArrowRight", "Home", "End", "Tab"].includes(event.key)
  ) {
    return;
  }
  setPopup(undefined);
  schedule(event.currentTarget as TextTarget, "hint");
};

function detach(event: Event) {
  const input = event.currentTarget as TextTarget;
  // MathLive sender også `blur` uten at fokus forlater feltet; da blir lista koblet til.
  if (document.activeElement === input) return;
  // I capture-fasen: mattefeltet tar ellers tastene i sitt skyggetre før lista får dem.
  input.removeEventListener("keydown", keys, true);
  input.removeEventListener("input", typed);
  input.removeEventListener("keyup", moved);
  input.removeEventListener("click", moved);
  input.removeEventListener("blur", detach);
  close();
}

function attach(node: unknown) {
  const input = fieldInput(node);
  if (!input) return;
  touched(input);
  input.addEventListener("keydown", keys, true);
  input.addEventListener("input", typed);
  input.addEventListener("keyup", moved);
  input.addEventListener("click", moved);
  input.addEventListener("blur", detach);
}

const canvas = document.createElement("canvas").getContext("2d");

/** Under markøren når det er plass, ellers over feltet. Et hint alene legges helst over. */
function place(input: TextTarget, from: number, listed: boolean): Place {
  const zoom = pageZoom();
  const at = input.getBoundingClientRect();
  const box = { left: at.left / zoom, top: at.top / zoom, bottom: at.bottom / zoom };
  if (isMathField(input)) {
    const caret = caretBox(input);
    return around(box, caret ? caret.left / zoom : box.left, listed);
  }
  const style = getComputedStyle(input);
  let offset = 0;
  if (canvas) {
    canvas.font = `${style.fontStyle} ${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    offset = canvas.measureText(input.value.slice(0, from)).width;
  }
  const edge = parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft);
  const wanted =
    box.left + Math.min(Math.max(0, edge + offset - input.scrollLeft), at.width / zoom);
  return around(box, wanted, listed);
}

function around(box: { top: number; bottom: number }, wanted: number, listed: boolean): Place {
  const [width, height] = [window.innerWidth / pageZoom(), window.innerHeight / pageZoom()];
  const left = Math.max(8, Math.min(wanted, width - WIDTH - 8));
  const below = height - box.bottom - 12;
  const above = box.top - 12;
  const under = listed ? below >= ROOM || below >= above : above < 90;
  return under
    ? { left, top: box.bottom + 4, height: below }
    : { left, bottom: height - box.top + 4, height: above };
}

function Signature(props: { hint: SignatureHint }) {
  const parts = () => {
    const [from, to] = props.hint.params[props.hint.active] ?? [0, 0];
    const label = props.hint.label;
    return [label.slice(0, from), label.slice(from, to), label.slice(to)];
  };
  return (
    <div class="completion-hint" id="completion-hint" role="tooltip">
      <code>
        {parts()[0]}
        <strong data-active-param>{parts()[1]}</strong>
        {parts()[2]}
      </code>
      <Show when={props.hint.others > 0}>
        <span class="completion-others">{t("complete.others", { n: props.hint.others })}</span>
      </Show>
    </div>
  );
}

export default function CompletionLayer() {
  let list!: HTMLUListElement;

  onSettled(() => {
    const focused = (event: FocusEvent) => attach(event.target);
    const helpKey = (event: KeyboardEvent) => {
      if (event.key !== "F1" || event.defaultPrevented) return;
      event.preventDefault();
      if (!(event.target instanceof Element && event.target.closest("dialog"))) void openHelp();
    };
    document.addEventListener("focusin", focused);
    // MathLive gir fokuset etter en pause og sender da `focus` på feltet, ikke alltid `focusin`.
    document.addEventListener("focus", focused, true);
    window.addEventListener("keydown", helpKey);
    window.addEventListener("resize", close);
    // Skjermtastaturet sender inn uten at feltet får en tast.
    document.addEventListener("submit", close, true);
    const follow = () => setScrolled((n) => n + 1);
    document.addEventListener("scroll", follow, true);
    attach(document.activeElement);
    return () => {
      document.removeEventListener("focusin", focused);
      document.removeEventListener("focus", focused, true);
      window.removeEventListener("keydown", helpKey);
      window.removeEventListener("resize", close);
      document.removeEventListener("submit", close, true);
      document.removeEventListener("scroll", follow, true);
      close();
    };
  });

  // Feltet forteller skjermleseren om listen er framme og hvilket forslag som er valgt.
  let expanded: TextTarget | undefined;
  createEffect(
    () => {
      const shown = popup();
      return shown && { input: shown.input, at: active() };
    },
    (shown) => {
      const before = expanded;
      expanded = shown?.input;
      if (before && before !== shown?.input) {
        setAria(before, "aria-expanded", "false");
        setAriaRef(before, "aria-activedescendant", []);
      }
      if (!shown) return;
      setAria(shown.input, "aria-expanded", "true");
      setAriaRef(shown.input, "aria-activedescendant", [`completion-${shown.at}`]);
    },
  );

  let described: TextTarget | undefined;
  createEffect(
    () => hint()?.input,
    (input) => {
      const before = described;
      described = input;
      const describe = (field: TextTarget, on: boolean) => {
        const others = ariaRef(field, "aria-describedby").filter((id) => id !== "completion-hint");
        setAriaRef(field, "aria-describedby", on ? [...others, "completion-hint"] : others);
      };
      if (before && before !== input) describe(before, false);
      if (input) describe(input, true);
    },
  );

  createEffect(
    () => (popup() ? active() : undefined),
    (at) => {
      if (at !== undefined) list.children[at]?.scrollIntoView({ block: "nearest" });
    },
  );

  const position = () => {
    scrolled();
    const shown = popup();
    const input = shown?.input ?? hint()?.input;
    if (!input) return undefined;
    return place(input, shown?.completion.from ?? textAt(input).caret, shown !== undefined);
  };
  const css = () => {
    const at = position();
    if (!at) return { display: "none" };
    return {
      left: `${at.left}px`,
      top: at.top === undefined ? "auto" : `${at.top}px`,
      bottom: at.bottom === undefined ? "auto" : `${at.bottom}px`,
      "max-height": `${Math.max(80, at.height)}px`,
    };
  };

  return (
    <>
      <div
        class="completion"
        // Et landemerke mens forslagene eller hjelpen er framme.
        role="region"
        aria-label={t("a11y.completion")}
        style={css()}
        // Markøren blir stående i feltet.
        onPointerDown={(e) => e.preventDefault()}
        onMouseDown={(e) => e.preventDefault()}
      >
        <Show when={hint()}>{(shown) => <Signature hint={shown().hint} />}</Show>
        <ul
          ref={list}
          id="completions"
          class="completion-list"
          role="listbox"
          aria-label={t("complete.list")}
          hidden={!popup()}
        >
          <For each={popup()?.completion.suggestions ?? []}>
            {(suggestion, index) => (
              <li
                id={`completion-${index()}`}
                role="option"
                aria-selected={ariaBool(active() === index())}
                onPointerMove={() => setActive(index())}
                onClick={() => {
                  const open = popup();
                  if (open) accept(open, suggestion);
                }}
              >
                <code class="completion-label">{suggestion.label}</code>
                <Show when={documented(suggestion)}>
                  {/* Musens vei til hjelpen; tastaturet bruker F1 (står under listen). Ikke en knapp:
                      en knapp inne i et valg i listen er et nestet kontrollelement (axe), og
                      skjermleseren får F1 fra hjelpeteksten. */}
                  <span
                    class="completion-info"
                    aria-hidden="true"
                    title={t("complete.about", { name: suggestion.id })}
                    onClick={(event) => {
                      event.stopPropagation();
                      explain(suggestion);
                    }}
                  >
                    <Icon name="info" />
                  </span>
                </Show>
              </li>
            )}
          </For>
        </ul>
        <Show when={popup()}>
          <p class="completion-keys" aria-hidden="true">
            {t("complete.keys")}
          </p>
        </Show>
      </div>
      <div class="visually-hidden" aria-live="polite" data-completion-status>
        {announcement()}
      </div>
    </>
  );
}

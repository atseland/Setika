// Mattefeltet i CAS (B15): `<math-field>` fra MathLive, brukt av komponisten nederst og av en
// lagret rad som redigeres. Feltet viser LaTeX; utkastet utenfor er tekstformen motoren leser
// (`latexBridge.ts`). Tastene som er våre (F1, F2), tas før MathLive får dem.
import { createEffect, createSignal, flush, onCleanup, onSettled, Show, untrack } from "solid-js";
import type { MoveOutEvent } from "mathlive";
import { harden, loadMathlive, mathliveNow } from "../../cas/mathlive";
import { asText, inputToLatex, latexToInput } from "../../cas/latexBridge";
import { ariaField, ariaRef, setAria, setAriaRef, type CasMathField } from "../../cas/field";
import { clearLive, speakFieldValue } from "../../cas/fieldValue";
import { logError, track } from "../../backend/transport";
import { t } from "../../i18n";
import RetryMessage from "../common/RetryMessage";
import { oneSided } from "../../cas/functionDomain";
import { leaveFractions } from "../../cas/fractionExit";
import {
  afterText,
  deleteFromExponent,
  forgetHop,
  powerInExponent,
  typeInExponent,
} from "../../cas/exponentExit";
import { deleteEmptyPair, typeParen } from "../../cas/parens";
import { forgetGap, typeWord } from "../../cas/wordOperator";

/** Taster som bare holdes nede sammen med andre, og ikke er et tegn. */
const MODIFIERS = new Set(["Shift", "Control", "Alt", "Meta", "AltGraph", "CapsLock"]);

/**
 * Er tasten et tegn, en sletting eller angre i feltet, så innholdet endres? Andre snarveier er det
 * ikke; å lime inn og klippe ut er egne hendelser (`paste`, `cut`).
 */
const writes = (event: KeyboardEvent) =>
  event.metaKey || (event.ctrlKey && !event.getModifierState("AltGraph"))
    ? /^[zy]$/i.test(event.key)
    : /^.$/u.test(event.key) || ["Dead", "Process", "Backspace", "Delete"].includes(event.key);

/** LaTeX eleven har skrevet, og teksten den ble (`undefined` til gjøringen er ferdig). */
export interface Typed {
  latex: string;
  /** Teksten feltet sto med før. */
  before?: string;
  text?: string;
  /** Gjøringen, til den er ferdig. Enter venter på den. */
  pending?: Promise<void>;
  /** LaTeX-en kunne ikke leses. */
  failed?: unknown;
}

/**
 * Det eleven sist skrev på en rad. Bare den siste gjøringen for raden får levere teksten, også når
 * raden i mellomtiden har fått et nytt felt eller et nytt nummer.
 */
export interface TypedAt {
  last: () => Typed | undefined;
  keep: (typed: Typed | undefined) => void;
  /** Raden `typed` hører til nå, eller `undefined` når noe nyere har tatt over. */
  rowOf: (typed: Typed) => number | undefined;
}

export default function MathField(props: {
  id?: string;
  /** Raden feltet hører til (`data-cas-row`), som piltastene og testene finner det med. */
  row: number;
  class: string;
  /** Navnet skjermleseren leser. */
  name: string;
  describedBy?: string;
  invalid?: boolean;
  /** Teksten som vises når feltet er tomt. */
  placeholder?: string;
  /** Utkastet, i tekstform. */
  value: string;
  /** LaTeX motoren har gitt for teksten `text` (den lagrede raden); spart for et kall. */
  known?: { text: string; latex: string | null };
  onInput: (text: string, row: number) => void;
  /**
   * LaTeX-en kunne ikke leses som tekst (`error`, med feltets `latex`), eller kan det igjen
   * (`undefined`).
   */
  onUnreadable?: (error: unknown, latex: string | undefined, row: number) => void;
  /** Der det eleven sist skrev på raden, står når feltet kan byttes ut (loggen). Ellers i feltet. */
  typed?: TypedAt;
  /** Kalles før eleven endrer feltet. Gir feltet endringen hører til når det er et annet enn dette. */
  beforeTyping?: () => CasMathField | undefined;
  onKeyDown?: (event: KeyboardEvent) => void;
  onFocus?: () => void;
  onBlur?: (event: FocusEvent) => void;
  /** Gi feltet fokus så snart det er lastet. */
  autofocus?: boolean;
}) {
  const [field, setField] = createSignal<CasMathField>();
  /** Teksten feltet nå svarer til (det det sist sendte ut eller fikk). */
  let shown: string | undefined;
  /** Øker for hver endring, så `load` ikke skriver over noe nyere når LaTeX-en kommer for sent. */
  let version = 0;
  let gone = false;
  let own: Typed | undefined;
  const typed: TypedAt = untrack(() => props.typed) ?? {
    last: () => own,
    keep: (next) => (own = next),
    rowOf: (asked) => (asked === own && !gone ? props.row : undefined),
  };
  /** Det skrevne som feltet viser; `undefined` når teksten er satt av `load`. */
  let showing: Typed | undefined;
  /** LaTeX-en i feltet som sist ble gjort om til tekst (eller satt inn av `load`). */
  let converted = "";
  /** Skriver formelen som feltets verdi for skjermleseren (`fieldValue.ts`). */
  let speakValue = () => {};

  async function load(element: CasMathField, text: string) {
    const mine = ++version;
    shown = text;
    forgetHop(element);
    typed.keep(undefined);
    showing = undefined;
    // Teksten er satt av programmet, så en lesefeil fra det eleven skrev før, gjelder ikke lenger.
    props.onUnreadable?.(undefined, undefined, props.row);
    element.text = text;
    clearLive(element);
    // LaTeX-en motoren allerede har for teksten, slik den er når feltet fylles; bare en snarvei
    // forbi omgjøringen, så den spores ikke (S11).
    const cached = untrack(() => props.known);
    const known = cached?.text === text ? cached.latex : undefined;
    let latex = known ?? null;
    if (!latex && text.trim() !== "") latex = await inputToLatex(text).catch(() => null);
    if (mine !== version) return;
    element.setValue(latex ?? (text.trim() === "" ? "" : asText(text)), {
      silenceNotifications: true,
    });
    converted = element.value;
    // Uten varsler fra MathLive; verdien skjermleseren leser, følger den nye teksten.
    speakValue();
  }

  /**
   * Raden er blitt et felt igjen: vis det eleven sist skrev i den. Straks, så neste tast ikke kommer
   * før teksten; en gjøring som er på vei, leverer fortsatt til raden, til eleven skriver mer.
   */
  function resume(element: CasMathField, value: string): boolean {
    const last = typed.last();
    if (!last || (last.text ?? last.before) !== value) return false;
    ++version;
    forgetHop(element);
    shown = value;
    element.text = value;
    element.setValue(last.latex, { silenceNotifications: true });
    converted = element.value;
    showing = last;
    speakValue();
    return true;
  }

  function changed(element: CasMathField) {
    ++version;
    const latex = element.value;
    converted = latex;
    const mine: Typed = { latex, before: shown };
    showing = mine;
    typed.keep(mine);
    const done = track();
    // En tom grense i definisjonsmengden betyr en ensidig grense (E47).
    const work = latexToInput(oneSided(latex)).then(
      (text) => {
        mine.text = text;
        const row = typed.rowOf(mine);
        if (row === undefined) return;
        // Feltet kan ha fått en annen rad imens.
        if (showing === mine) {
          shown = text;
          element.text = text;
        }
        props.onUnreadable?.(undefined, undefined, row);
        props.onInput(text, row);
      },
      (error: unknown) => {
        mine.failed = error;
        const row = typed.rowOf(mine);
        if (row !== undefined) props.onUnreadable?.(error, latex, row);
      },
    );
    mine.pending = work.finally(() => {
      mine.pending = undefined;
      done();
    });
  }

  function keys(element: CasMathField, event: KeyboardEvent) {
    if (event.isComposing) return;
    const other = writes(event) ? props.beforeTyping?.() : undefined;
    if (other) {
      // Fokuset står i det andre feltet nå, så nettleseren skriver tegnet der. Feltets egne taster
      // (parenteser, brøk, sletting) må det få selv.
      const copy = new KeyboardEvent("keydown", event);
      event.stopPropagation();
      if (!(ariaField(other)?.dispatchEvent(copy) ?? true)) event.preventDefault();
      return;
    }
    const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
    // Opp og ned flytter i brøken; først når MathLive ikke kommer videre, byttes rad (`move-out`).
    if ((event.key === "ArrowUp" || event.key === "ArrowDown") && plain) return;
    if (event.key === "Tab" && plain) {
      // Tab går til neste plassholder; uten plassholder flytter nettleseren fokus som før.
      event.stopPropagation();
      if (element.value.includes("\\placeholder")) {
        event.preventDefault();
        element.executeCommand(
          event.shiftKey ? "moveToPreviousPlaceholder" : "moveToNextPlaceholder",
        );
      }
      return;
    }
    // `\` åpner aldri LaTeX-modus, og `'` (fysisk Backslash-tast på norsk tastatur, F1) er derivert.
    if (event.key === "\\" || event.key === "'") {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "'") element.insert("'", { format: "latex" });
      return;
    }
    // MathLive bruker ellers mellomrom til navigering. Etter komma er det et bevisst skille.
    if (
      event.key === " " &&
      element.selectionIsCollapsed &&
      element.position > 0 &&
      element.getValue(element.position - 1, element.position) === ","
    ) {
      event.preventDefault();
      event.stopPropagation();
      element.insert("\\,", { format: "latex", selectionMode: "after" });
      return;
    }
    // `og` og `eller` blir tegnet med mellomrommet etter (#286). En skifttast alene teller ikke.
    if (!MODIFIERS.has(event.key) && typeWord(element, plain ? event.key : "")) {
      forgetHop(element);
      event.preventDefault();
      event.stopPropagation();
      changed(element);
      return;
    }
    // Et komma på nevnerens øverste nivå og en `)` uten partner i nevneren går ut av brøken før
    // MathLive skriver tegnet (#75, eierens valg Q7). Ellers blir eleven i brøken (B15).
    if (plain && element.selectionIsCollapsed) leaveFractions(element, event.key);
    // Backspace rett etter en eksponent sletter i den, i stedet for å gå inn uten å slette (#129).
    if (
      event.key === "Backspace" &&
      plain &&
      !event.shiftKey &&
      element.selectionIsCollapsed &&
      deleteFromExponent(element)
    ) {
      event.preventDefault();
      event.stopPropagation();
      changed(element);
      return;
    }
    // Backspace i et tomt par fjerner begge parentesene (#47).
    if (event.key === "Backspace" && plain && !event.shiftKey && deleteEmptyPair(element)) {
      forgetHop(element);
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    // `^` rett etter en eksponent lager en ny inne i den (`2^{3^{4}}`, slik motoren leser `2^3^4`),
    // i stedet for at MathLive markerer eksponenten som står, og neste tegn overskriver den (#171).
    if (event.key === "^" && plain && element.selectionIsCollapsed && powerInExponent(element)) {
      event.preventDefault();
      event.stopPropagation();
      changed(element);
      return;
    }
    // Et siffer eller punktum rett etter et hopp ut av eksponenten går inn igjen, og en `)` som
    // lukker eksponentens første parentes går ut (#60, D101 og D92). Skifttasten alene teller ikke.
    if (!MODIFIERS.has(event.key)) {
      if (!plain || !element.selectionIsCollapsed) forgetHop(element);
      else if (typeInExponent(element, event.key)) {
        event.preventDefault();
        event.stopPropagation();
        return;
      }
    }
    // `(` lukkes med en gang, og `)` går forbi den som står der (#47, D387).
    if (plain && typeParen(element, event.key)) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    // MathLive sender `input` en stund etter tasten. Kommer Enter før den, har ikke feltets siste
    // tegn blitt til tekst ennå, og Enter ville regnet ut den gamle teksten (og så satt den tilbake).
    if (event.key === "Enter" && element.value !== converted) changed(element);
    props.onKeyDown?.(event);
    if (event.defaultPrevented) event.stopPropagation();
  }

  let host!: HTMLDivElement;
  /** MathLive lot seg ikke laste; et nytt forsøk lager feltet. */
  const [missing, setMissing] = createSignal<() => Promise<void>>();
  // MathLives innstillinger kan bare settes når feltet står i dokumentet («Mathfield not
  // mounted»), så feltet lages etter at verten er satt inn, og ikke om raden er borte da.
  onSettled(() => {
    const create = ({
      MathfieldElement,
      convertLatexToSpeakableText,
    }: typeof import("mathlive")) => {
      if (gone || !host.isConnected) return;
      const element = new MathfieldElement() as CasMathField;
      // Innstillingene kan bare settes når feltet er i dokumentet («Mathfield not mounted»).
      host.append(element);
      harden(element);
      // MathLive gir tastemottakeren fokus først etter 60 ms (`onFocus`), og taster i mellomtiden
      // går til `body` og er tapt (#112). Mottakeren får fokus straks, så tastene går til feltet.
      const focus = element.focus.bind(element);
      element.focus = () => {
        focus();
        ariaField(element)?.focus({ preventScroll: true });
      };
      element.setAttribute("data-math", "");
      element.setAttribute("data-complete", "cas");
      element.text = "";
      // oxlint-disable-next-line solid/reactivity -- en hendelse fra programmet, som `input`
      element.setText = (text: string) => {
        props.onInput(text, props.row);
        return load(element, text);
      };
      // oxlint-disable-next-line solid/reactivity -- en hendelse fra skjermtastaturet
      element.typingField = () => props.beforeTyping?.() ?? element;
      element.addEventListener("input", () => changed(element));
      speakValue = speakFieldValue(element, convertLatexToSpeakableText);
      // Et klikk eller fokus bort: et siffer etterpå står der det skrives (#60).
      element.addEventListener("pointerdown", () => {
        forgetHop(element);
        forgetGap(element);
      });
      // Fokus til skjermtastaturet (tastaturbrukere) glemmer ikke hoppet: tastene skriver i feltet.
      element.addEventListener("focusout", (event) => {
        const to = event.relatedTarget;
        if (!(to instanceof Element && to.closest("[data-keyboard]"))) forgetHop(element);
      });
      // Tekst uten tast (en død `^`-tast gir `^1`): MathLive skriver den og hopper selv, og vi ser
      // etterpå om markøren står rett etter en eksponent av sifre (#60). MathLive stopper hendelsen
      // på tastaturfeltet, så den fanges på vei ned.
      for (const type of ["input", "compositionend"])
        element.shadowRoot?.addEventListener(
          type,
          (event) => {
            const data = (event as InputEvent | CompositionEvent).data;
            if (data && /[0-9.]$/.test(data)) afterText(element);
          },
          { capture: true },
        );
      element.shadowRoot?.addEventListener(
        "keydown",
        (event) => keys(element, event as KeyboardEvent),
        { capture: true },
      );
      element.shadowRoot?.addEventListener("focusin", (event) => {
        placeCaret(event.target);
        // MathLive lager tastemottakeren på nytt når feltet settes inn igjen, og elementene
        // beskrivelsen peker på kan ha kommet etter: sett tilstandene på nytt ved fokus.
        untrack(() => describe(element, props.describedBy, props.invalid));
      });
      // Tastemottakeren får høyden bare fra en tom linje (`line-height: 0.5`), og den kan falle
      // til 0 (sett etter språkbytte i Innstillinger). Med 0 × 0 tar Chromium ikke imot tekst.
      const fieldStyle = document.createElement("style");
      // Lete har kursiv som matematiske Unicode-tegn, mens MathLive setter vanlige bokstaver
      // i kursiv. La nettleseren skråstille den rette skriften i stedet for å merke den kursiv.
      fieldStyle.textContent = `
        .ML__keyboard-sink { min-width: 1px; min-height: 1px; }
        :host .ML__mathit { font-family: var(--felt-variabel, KaTeX_Math); font-style: italic; }
      `;
      element.shadowRoot?.append(fieldStyle);
      element.addEventListener("move-out", (event) => {
        const { direction }: MoveOutEvent = event.detail;
        if (direction !== "upward" && direction !== "downward") return;
        event.preventDefault();
        // Rad byttes bare fra øverste nivå (brukerens valg i B15): fra nevneren eller en
        // eksponent blir markøren stående. Offset 0 er alltid på øverste nivå.
        const depth = (offset: number) => element.getElementInfo(offset)?.depth ?? 0;
        if (depth(element.position) > depth(0)) return;
        // Som ved Enter: MathLives `input` for siste tegn kan komme etter at raden er forlatt.
        if (element.value !== converted) changed(element);
        // Etter at MathLive er ferdig med tasten: ellers tar feltet fokuset tilbake, og når raden
        // så slutter å være et felt, havner fokus på `body`. En mikrooppgave kjører før neste tast;
        // en tidtaker kom etter den, og tasten gikk til feltet eleven forlot (#166).
        const key = direction === "upward" ? "ArrowUp" : "ArrowDown";
        queueMicrotask(() => props.onKeyDown?.(new KeyboardEvent("keydown", { key })));
      });
      element.addEventListener("focus", () => props.onFocus?.());
      element.addEventListener("blur", (event) => props.onBlur?.(event));
      element.addEventListener("paste", (event) => paste(element, event), { capture: true });
      element.addEventListener("cut", (event) => cut(element, event), { capture: true });
      setField(() => element);
      if (!resume(element, props.value)) void load(element, props.value);
      if (props.autofocus) element.focus();
    };
    const mathlive = mathliveNow();
    if (mathlive) create(mathlive);
    else
      void loadMathlive().then(create, (reason: unknown) => {
        logError(reason);
        if (gone) return;
        setMissing(() => async () => {
          create(await loadMathlive());
          setMissing(undefined);
          // Først da har `field` det nye feltet.
          flush();
          untrack(field)?.focus();
        });
      });
  });

  /** Send utklippstavlen i `event` til feltets MathLive som en egen hendelse. */
  const passOn = (type: "copy" | "paste", to: CasMathField, { clipboardData }: ClipboardEvent) =>
    ariaField(to)?.dispatchEvent(
      new ClipboardEvent(type, { clipboardData, bubbles: true, cancelable: true, composed: true }),
    );

  /**
   * Ren tekst som limes inn, leses av motoren med vanlig regnerekkefølge (brukerens valg e). En
   * formel fra et mattefelt setter MathLive inn selv. Er raden sendt, går begge til neste rad (#211).
   */
  function paste(element: CasMathField, event: ClipboardEvent) {
    const text = event.clipboardData?.getData("text/plain");
    const formula = event.clipboardData?.types.includes("application/x-latex");
    if (!text && !formula) return;
    const other = props.beforeTyping?.();
    if (other) {
      event.preventDefault();
      event.stopPropagation();
      passOn("paste", other, event);
      return;
    }
    if (!text || formula) return;
    event.preventDefault();
    event.stopPropagation();
    forgetHop(element);
    const done = track();
    void inputToLatex(text)
      .then((latex) =>
        element.insert(latex ?? asText(text), { format: "latex", selectionMode: "after" }),
      )
      .finally(done);
  }

  /** Klippes det ut av et uttrykk som er sendt, kopieres det, og feltet går til neste rad (#211). */
  function cut(element: CasMathField, event: ClipboardEvent) {
    if (element.selectionIsCollapsed) return;
    const before = element.value;
    // Før raden byttes: da er utvalget borte.
    passOn("copy", element, event);
    if (!props.beforeTyping?.() && element.value === before) return;
    event.preventDefault();
    event.stopPropagation();
  }

  // Attributtene følger rad og tilstand; teksten skrives bare inn når den er en annen enn feltets.
  createEffect(
    () => ({
      element: field(),
      row: props.row,
      id: props.id,
      name: props.name,
      describedBy: props.describedBy,
      invalid: props.invalid,
      placeholder: props.placeholder,
    }),
    ({ element, row, id, name, describedBy, invalid, placeholder }) => {
      if (!element) return;
      element.dataset.casRow = String(row);
      if (id) element.id = id;
      // MathLive gir navnet videre til tastemottakeren selv (`aria-label` er observert).
      element.setAttribute("aria-label", name);
      describe(element, describedBy, invalid);
      element.placeholder = placeholder ? `\\text{${placeholder}}` : "";
    },
  );
  createEffect(
    () => ({ element: field(), value: props.value, row: props.row }),
    ({ element, value }) => {
      if (!element) return;
      // Samme tekst er samme innhold bare når det er det samme skrevne: LaTeX som ikke er gjort om
      // ennå, eller ikke kan leses, hører til raden den ble skrevet på.
      if (value === shown && (!showing || !props.typed || typed.last() === showing)) return;
      // Teksten til det feltet viser, ble klar hos feltet raden hadde før.
      if (showing && showing.text === value) {
        shown = value;
        element.text = value;
      } else if (!resume(element, value)) void load(element, value);
    },
  );
  onCleanup(() => {
    // MathLives `input` for siste tegn kan komme etter at raden er forlatt, f.eks. med et klikk. Har
    // raden fått en annen tekst imens, gjelder det ikke lenger.
    const element = untrack(field);
    if (
      element &&
      props.typed &&
      element.value !== converted &&
      untrack(() => props.value) === shown
    )
      changed(element);
    gone = true;
  });

  return (
    <div class={["mattefelt", props.class]} ref={host}>
      <Show when={missing()}>
        {(retry) => <RetryMessage inline text={t("math.loadFailed")} retry={() => retry()()} />}
      </Show>
    </div>
  );
}

/**
 * Rollen og tilstandene skjermleseren leser. Den står i MathLives tastemottaker, ikke i
 * `<math-field>` (som MathLive gir rollen `group`): kombinasjonsboksen er tastemottakeren, så
 * VoiceOver ikke sier «tekstfelt inne i en kombinasjonsboks», og beskrivelsen og forslaget leses
 * der fokus er (E74). Hintet fra fullføringslisten står i tillegg mens det er framme
 * (`CompletionLayer`).
 */
function describe(
  element: CasMathField,
  describedBy: string | undefined,
  invalid: boolean | undefined,
) {
  const sink = ariaField(element);
  if (!sink) return;
  if (sink.getAttribute("role") !== "combobox") {
    sink.setAttribute("role", "combobox");
    sink.setAttribute("aria-autocomplete", "list");
    sink.setAttribute("aria-expanded", "false");
    setAriaRef(element, "aria-controls", ["completions"]);
  }
  const hint = ariaRef(element, "aria-describedby").filter((ref) => ref === "completion-hint");
  setAriaRef(element, "aria-describedby", [...(describedBy?.split(" ") ?? []), ...hint]);
  setAria(element, "aria-invalid", invalid ? "true" : "false");
}

/**
 * MathLive tar tegnene fra `input` i tastemottakeren, og nettleseren setter bare inn tekst der
 * dokumentets utvalg står. Etter et klikk i en dialog som så lukkes (som «Bruk» i Innstillinger),
 * står utvalget ikke i mottakeren når fokus kommer tilbake med `focus()`: tastene når feltet, men
 * ingenting skrives (sett i Chromium). Derfor legges utvalget i mottakeren hver gang den får fokus.
 */
function placeCaret(target: EventTarget | null) {
  if (target instanceof HTMLElement && target.isContentEditable) {
    document.getSelection()?.collapse(target, 0);
  }
}

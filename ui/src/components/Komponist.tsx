// Inntastingen nederst i CAS: etikett (med en valgfri knapp til høyre), feltet i mono med ikonknappene Matematisk
// tastatur og Kommandohjelp, og den runde ↑-knappen inne i feltet. Meldinger om inntastingen
// (feil) legges som barn og står over etiketten. Forslag mens du skriver vises av CompletionLayer.
import type { JSX } from "@solidjs/web";
import { createEffect, createSignal } from "solid-js";
import type { MathfieldElement } from "mathlive";
import { openHelp } from "../help";
import { t } from "../i18n";
import KeyboardToggle from "./KeyboardToggle";
import { ariaBool } from "../aria";
import { bridgeText, harden, loadMathlive, MATHLIVE_SPIKE } from "../cas/mathlive";

/**
 * SPIKE: `<math-field>` i stedet for `<input>`, bare med `?mathlive`. Lages uten JSX, så Solid ikke
 * trenger typer for elementet. Feltets LaTeX står i `data-latex`; motoren får MathLives
 * ascii-math-eksport til Rust leser LaTeX.
 */
function SpikeField(props: {
  id: string;
  name: string;
  rowNumber?: number;
  value: string;
  onInput: (value: string) => void;
  onKeyDown?: (event: KeyboardEvent) => void;
  onFocus?: () => void;
}) {
  const [mounted, setMounted] = createSignal<MathfieldElement>();
  // Navn, rad og verdi følger komponisten (den nye raden får nytt nummer og tømmes etter Enter).
  // Verdien skrives bare inn når den er en annen enn feltets egen, så markøren står i fred.
  createEffect(
    () => ({ field: mounted(), name: props.name, row: props.rowNumber, value: props.value }),
    ({ field, name, row, value }) => {
      if (!field) return;
      field.setAttribute("aria-label", name);
      if (row !== undefined) field.dataset.casRow = String(row);
      if (bridgeText(field) !== value) {
        field.value = value;
        field.dataset.latex = field.value;
      }
    },
  );
  return (
    <div
      class="field mathlive-spike"
      // SPIKE: plass som <input> får av `.inntasting input`; ikke i designsystemet ennå.
      style={{ flex: "1 1 auto", "min-width": "0" }}
      ref={(host) => {
        void loadMathlive().then(({ MathfieldElement }) => {
          const field = new MathfieldElement();
          // Innstillingene kan bare settes når feltet er i dokumentet («Mathfield not mounted»).
          field.style.cssText =
            "display:block;width:100%;font-size:20px;border:0;background:transparent;color:var(--blekk)";
          host.append(field);
          harden(field);
          field.id = props.id;
          field.setAttribute("data-math", "");
          field.setAttribute("data-complete", "cas");
          setMounted(() => field);
          field.addEventListener("input", () => {
            field.dataset.latex = field.value;
            props.onInput(bridgeText(field));
          });
          field.addEventListener("keydown", (e) => props.onKeyDown?.(e));
          field.addEventListener("focus", () => props.onFocus?.());
        });
      }}
    />
  );
}

export default function Komponist(props: {
  /** Synlig etikett over feltet: «Ny inntasting», «Rad 5». */
  label: string;
  id: string;
  /** Hvilket felt forslagene hentes for. */
  complete: "cas";
  /** Navnet feltet har for skjermleser. */
  name: string;
  placeholder: string;
  value: string;
  onInput: (value: string) => void;
  onSubmit: () => void;
  /** Navnet på sendeknappen, med tasten: «Legg til (Enter)». */
  send: string;
  onKeyDown?: (event: KeyboardEvent) => void;
  onFocus?: () => void;
  inputRef?: (input: HTMLInputElement) => void;
  invalid?: boolean;
  describedBy?: string;
  /** Beskrivelsen skjermleseren leser etter navnet, f.eks. tastene som gjelder. */
  description?: string;
  rowNumber?: number;
  /** Står til høyre for etiketten, f.eks. «Ny deloppgave d)». */
  aside?: JSX.Element;
  children?: JSX.Element;
}) {
  let field!: HTMLInputElement;
  return (
    <div class="komponist">
      {props.children}
      <div class="etikettrad">
        <label class="etikett" for={props.id}>
          {props.label}
        </label>
        {props.aside}
      </div>
      <form
        class="linje"
        onSubmit={(event) => {
          event.preventDefault();
          props.onSubmit();
        }}
      >
        <div class={["inntasting", { "er-feil": props.invalid }]}>
          {MATHLIVE_SPIKE ? (
            <SpikeField
              id={props.id}
              name={props.name}
              rowNumber={props.rowNumber}
              value={props.value}
              onInput={(v) => props.onInput(v)}
              onKeyDown={(e) => props.onKeyDown?.(e)}
              onFocus={() => props.onFocus?.()}
            />
          ) : (
            <input
              ref={(el) => {
                field = el;
                props.inputRef?.(el);
              }}
              id={props.id}
              data-complete={props.complete}
              data-cas-row={props.rowNumber}
              role="combobox"
              aria-autocomplete="list"
              aria-expanded="false"
              aria-controls="completions"
              data-math
              type="text"
              class="field"
              value={props.value}
              onInput={(e) => props.onInput(e.currentTarget.value)}
              onFocus={() => props.onFocus?.()}
              onKeyDown={(e) => props.onKeyDown?.(e)}
              placeholder={props.placeholder}
              aria-label={props.name}
              aria-invalid={ariaBool(props.invalid)}
              aria-describedby={props.describedBy}
              aria-description={props.description}
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
            />
          )}
          <KeyboardToggle />
          <button
            type="button"
            class="ikonknapp"
            aria-label={t("help.commandHelp")}
            title={t("help.commandHelp")}
            aria-haspopup="dialog"
            aria-keyshortcuts="F1"
            onPointerDown={(e) => e.preventDefault()}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => void openHelp(field)}
          >
            <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="12" cy="12" r="9" />
              <path d="M9.5 9.2a2.6 2.6 0 1 1 3.6 2.4c-.7.3-1.1.9-1.1 1.6v.6" />
              <path d="M12 17h.01" />
            </svg>
          </button>
          <button type="submit" class="sendknapp" aria-label={props.send} title={props.send}>
            <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" />
            </svg>
          </button>
        </div>
      </form>
    </div>
  );
}

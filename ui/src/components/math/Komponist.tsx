// Inntastingen nederst i CAS: etikett (med en valgfri knapp til høyre), mattefeltet med ikonknappene Matematisk
// tastatur og Kommandohjelp, og den runde ↑-knappen inne i feltet. Meldinger om inntastingen
// (feil) legges som barn og står over etiketten. Forslag mens du skriver vises av CompletionLayer.
import type { JSX } from "@solidjs/web";
import { createSignal } from "solid-js";
import { openHelp } from "../../cas/help";
import { t } from "../../i18n";
import KeyboardToggle from "./KeyboardToggle";
import MathField, { type TypedAt } from "./MathField";
import { isMathField, type CasMathField } from "../../cas/field";
import { Glyph } from "../common/Icon";

export default function Komponist(props: {
  /** Synlig etikett over feltet: «Ny inntasting», «Rad 5». */
  label: string;
  id: string;
  /** Navnet feltet har for skjermleser. */
  name: string;
  placeholder: string;
  value: string;
  /** LaTeX motoren har gitt for en tekst; spart for et kall. */
  known?: { text: string; latex: string | null };
  /** `row`: raden teksten hører til, også når feltet har fått et nytt nummer siden den ble skrevet. */
  onInput: (value: string, row: number) => void;
  onUnreadable?: (error: unknown, latex: string | undefined, row: number) => void;
  /** Der det eleven sist skrev på raden, står (se `TypedAt`). */
  typed?: TypedAt;
  /** Se `MathField`. */
  beforeTyping?: () => CasMathField | undefined;
  onSubmit: () => void;
  /** Navnet på sendeknappen, med tasten: «Legg til (Enter)». */
  send: string;
  onKeyDown?: (event: KeyboardEvent) => void;
  onFocus?: () => void;
  invalid?: boolean;
  describedBy?: string;
  rowNumber: number;
  /** Står til høyre for etiketten, f.eks. «Start deloppgave ▾». */
  aside?: JSX.Element;
  children?: JSX.Element;
}) {
  // Fokus følges også i klassen: mattefeltet ligger i en skygge-DOM og vinduet kan mangle `:focus`.
  const [focused, setFocused] = createSignal(false);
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
        <div
          class={["inntasting", { "er-feil": props.invalid, "er-fokus": focused() }]}
          onFocusIn={() => setFocused(true)}
          onFocusOut={(event) => {
            if (!event.currentTarget.contains(event.relatedTarget as Node | null))
              setFocused(false);
          }}
        >
          <MathField
            id={props.id}
            row={props.rowNumber}
            class="field"
            name={props.name}
            describedBy={props.describedBy}
            invalid={props.invalid}
            placeholder={props.placeholder}
            value={props.value}
            known={props.known}
            typed={props.typed}
            beforeTyping={() => props.beforeTyping?.()}
            onInput={(value, row) => props.onInput(value, row)}
            onUnreadable={(error, latex, row) => props.onUnreadable?.(error, latex, row)}
            onKeyDown={(event) => props.onKeyDown?.(event)}
            onFocus={() => props.onFocus?.()}
          />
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
            onClick={() => {
              const field = document.getElementById(props.id);
              void openHelp(isMathField(field) ? field : undefined);
            }}
          >
            <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="12" cy="12" r="9" />
              <path d="M9.5 9.2a2.6 2.6 0 1 1 3.6 2.4c-.7.3-1.1.9-1.1 1.6v.6" />
              <path d="M12 17h.01" />
            </svg>
          </button>
          <button type="submit" class="sendknapp" aria-label={props.send} title={props.send}>
            <Glyph d="M12 19V5M5.5 11.5 12 5l6.5 6.5" />
          </button>
        </div>
      </form>
    </div>
  );
}

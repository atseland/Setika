import { createUniqueId, onSettled, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { t } from "../../i18n";
import { mainInput } from "../app/A11yAnnouncer";
import { Glyph } from "./Icon";

/** Modal dialog; nettleserens `<dialog>` holder fokus inne og lukker med Escape. Utseendet følger
 * designsystemets Dialog: tittel øverst til venstre, felt med etikett over, knapper nederst til høyre. */
export default function Dialog(props: {
  title: string;
  /** Vises under tittelen, f.eks. formelen dialogen gjelder. */
  subtitle?: JSX.Element;
  /** Esc og lukkeknappen. Uten `onCancel` må brukeren velge en av knappene (heller ikke Esc). */
  onCancel?: () => void;
  /** Lukkeknapp (×) ved tittelen, for dialoger som kan lukkes uten følger (Innstillinger, Eksporter).
   * Dialoger som krever et svar («Ble filen lagret?», «Dokumentet er ikke lagret») har ingen; Esc
   * gir der det trygge svaret (`onCancel`). Brukerens valg 2026-12-17, D334. */
  closable?: boolean;
  /** Navnet lukkeknappen leses som, når «Lukk dialogen» er for lite (`closable` er da underforstått). */
  closeLabel?: string;
  /** `ramme`: Innstillinger og Kommandohjelp, der innholdet har egne felt uten dialogens polstring. */
  size?: "ramme";
  /** Ekstra klasse på dialogen, f.eks. for en fast bredde. */
  class?: string;
  /** Legg dialogen et annet sted enn midt i vinduet; svaret rydder opp når den lukkes. */
  place?: (dialog: HTMLDialogElement) => () => void;
  children: JSX.Element;
}) {
  let dialog!: HTMLDialogElement;
  const before = document.activeElement;
  let leaving = false;
  let closer: HTMLButtonElement | undefined;
  const titleId = createUniqueId();
  onSettled(() => {
    const unplace = props.place?.(dialog);
    dialog.showModal();
    // Lukkeknappen står først, men fokus skal til dialogens første felt eller knapp, som før.
    // Er det første en lenke, blir fokus på lukkeknappen: Enter skal ikke åpne nettleseren (E129).
    if (closer && document.activeElement === closer) {
      const focusable = dialog.querySelectorAll<HTMLElement>(
        "input, select, textarea, button, a[href], [tabindex]:not([tabindex='-1'])",
      );
      const first = [...focusable].find((el) => el !== closer && !el.matches(":disabled"));
      if (first && !first.matches("a[href]")) first.focus();
    }
    return () => {
      leaving = true;
      unplace?.();
      dialog.close();
      // Fokus tilbake dit det var; er elementet borte, til inntastingen.
      if (before instanceof HTMLElement && before.isConnected && before !== document.body) {
        before.focus();
      } else mainInput()?.focus();
    };
  });
  return (
    <dialog
      ref={dialog}
      class={["dialog", props.size && `dialog-${props.size}`, props.class]}
      aria-labelledby={titleId}
      // WebView2 kan sende Escape til knappen uten å sende cancel til dialogen.
      // La redigeringsfelt og åpne menyer håndtere tasten selv.
      onKeyDown={(event) => {
        if (
          event.key !== "Escape" ||
          event.defaultPrevented ||
          event.isComposing ||
          !(event.target instanceof HTMLButtonElement) ||
          event.target.closest("dialog") !== dialog ||
          event.target.closest('[role="menu"]') ||
          event.target.getAttribute("aria-expanded") === "true"
        )
          return;
        event.preventDefault();
        event.stopPropagation();
        props.onCancel?.();
      }}
      onCancel={(event) => {
        event.preventDefault();
        props.onCancel?.();
      }}
      // Noen nettlesere lukker ved gjentatt Escape selv om «cancel» stoppes.
      onClose={() => !leaving && !props.onCancel && dialog.isConnected && dialog.showModal()}
    >
      <div class="dialoghode">
        <div>
          <h2 id={titleId}>{props.title}</h2>
          {props.subtitle && <div class="dialog-subtitle">{props.subtitle}</div>}
        </div>
        <Show when={(props.closable || props.closeLabel) && props.onCancel}>
          <button
            ref={closer}
            type="button"
            class="ikonknapp"
            aria-label={props.closeLabel ?? t("dialog.close")}
            title={t("common.close")}
            onClick={() => props.onCancel?.()}
          >
            <Glyph d="M6 6l12 12M18 6 6 18" />
          </button>
        </Show>
      </div>
      {props.children}
    </dialog>
  );
}

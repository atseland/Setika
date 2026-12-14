// Felles for flater som åpnes av en knapp og lukkes igjen: klikk utenfor, Escape, fokus inn ved
// åpning og tilbake til knappen ved Escape. Brukes av Visning, Python-valg, Python-fil og
// høyreklikkmenyen (`ContextMenu`, som også er Arkiv-menyen). Skjermleseren leser knappen og
// flaten gjennom `aria-expanded`/`aria-controls` på knappen og rollen på flaten; de settes i
// komponenten, siden rollen er ulik (meny, dialog, gruppe).
import { createEffect, createSignal, createUniqueId } from "solid-js";

export interface Dismiss {
  /** Er klikket inne i flaten (eller på knappen som åpnet den)? Da lukkes ikke flaten. */
  inside: (target: Node) => boolean;
  onOutside: () => void;
  /** Kalles for Escape; avgjør selv om tasten tas. */
  onEscape: (event: KeyboardEvent) => void;
  /** Lytt i fangstfasen, så appens egne tastesnarveier ikke tar Escape først. */
  escapeCapture?: boolean;
}

/** Lytt etter klikk utenfor og Escape på dokumentet. Returverdien fjerner lytterne. */
export function watchDismiss(dismiss: Dismiss): () => void {
  const outside = (event: Event) => {
    if (!dismiss.inside(event.target as Node)) dismiss.onOutside();
  };
  const capture = dismiss.escapeCapture ?? false;
  document.addEventListener("pointerdown", outside, true);
  document.addEventListener("keydown", dismiss.onEscape, capture);
  return () => {
    document.removeEventListener("pointerdown", outside, true);
    document.removeEventListener("keydown", dismiss.onEscape, capture);
  };
}

/**
 * En flate under en knapp. `focus` er velgeren for det første elementet som får fokus når flaten
 * åpnes. Escape lukker (også når fokus har falt ut av flaten) og gir fokus tilbake til knappen; et
 * klikk utenfor lukker uten å flytte fokus. Appens egen Escape (verktøy, tastatur) tar ikke tasten.
 */
export function createPopup(options: {
  focus: string;
  /** Ta bare Escape som kommer fra flaten selv (Python-menyene), så en dialog som er åpnet over
   * (Innstillinger) fortsatt får sin Escape. Uten dette tas Escape også når fokus har falt ut. */
  escapeFromPanelOnly?: boolean;
}) {
  const [open, setOpen] = createSignal(false);
  const panelId = createUniqueId();
  let button: HTMLElement | undefined;
  let panel: HTMLElement | undefined;

  /** Lukk; `refocus` gir fokus tilbake til knappen (ikke når et valg åpner noe annet). */
  const close = (refocus = true) => {
    setOpen(false);
    if (refocus) button?.focus();
  };

  // Lyttere og fokus følger om flaten er åpen.
  createEffect(open, (isOpen) => {
    if (!isOpen) return;
    queueMicrotask(() => panel?.querySelector<HTMLElement>(options.focus)?.focus());
    return watchDismiss({
      inside: (target) => !!panel?.contains(target) || !!button?.contains(target),
      onOutside: () => close(false),
      onEscape: (event) => {
        if (event.key !== "Escape" || event.defaultPrevented) return;
        if (options.escapeFromPanelOnly && !panel?.contains(event.target as Node)) return;
        event.preventDefault();
        event.stopPropagation();
        close();
      },
      escapeCapture: true,
    });
  });

  return {
    open,
    panelId,
    close,
    toggle: () => setOpen(!open()),
    /** `ref` for knappen. */
    setButton: (element: HTMLElement) => {
      button = element;
    },
    /** `ref` for flaten. */
    setPanel: (element: HTMLElement) => {
      panel = element;
    },
  };
}

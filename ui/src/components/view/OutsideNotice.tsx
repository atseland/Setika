// Beskjeden om at noe eleven nettopp har laget, ikke er synlig i grafikken (D385).
import { createEffect, createMemo, createSignal, Show } from "solid-js";
import { language, t } from "../../i18n";
import { announce, unannounce } from "../../shared/a11y";
import { objects } from "../../state";
import { dismiss, watched } from "../../state/outside";
import Icon from "../common/Icon";

/**
 * Utsnittet kan flyttes rett etter at objektet er laget (en modell sendt fra regnearket, «Vis alt»
 * fra en annen del av appen). Beskjeden venter så lenge, så den ikke blinker.
 */
const SETTLE_MS = 250;
/** Så mange objekter nevnes ved navn; flere telles. */
const NAMED = 3;
const KEY = "outside";

export default function OutsideNotice(props: {
  /** De av objektene som følges med på, som er utenfor utsnittet slik det vises. */
  outside: number[];
  /** Siden av tegneflaten beskjeden står på, så den ikke dekker y-aksen. */
  side: "left" | "right";
  /** Plassen fra kanten til y-aksen på den siden (px). */
  space: number;
  /** Et aktivt verktøy har hjelpepillen øverst; da står beskjeden under den. */
  below: boolean;
  onFit: () => void;
}) {
  const [shown, setShown] = createSignal<number[]>([]);
  const found = createMemo(() => props.outside.filter((id) => watched().includes(id)), {
    equals: (a, b) => a.join() === b.join(),
  });
  createEffect(found, (ids) => {
    // Det som ikke lenger er utenfor, forsvinner straks.
    setShown((before) => before.filter((id) => ids.includes(id)));
    if (ids.length === 0) return;
    const timer = setTimeout(() => setShown(ids), SETTLE_MS);
    return () => clearTimeout(timer);
  });

  const text = createMemo(() => {
    const ids = shown();
    if (ids.length === 0) return "";
    if (ids.length > NAMED) return t("graphics.outsideMany", { count: ids.length });
    const names = ids.map((id) => {
      const object = objects().find((o) => o.id === id);
      return object?.name ?? object?.text ?? "";
    });
    const list = new Intl.ListFormat(language(), { type: "conjunction" }).format(names);
    return t(ids.length === 1 ? "graphics.outsideOne" : "graphics.outsideFew", { names: list });
  });
  createEffect(text, (message) => {
    if (message) announce(message, KEY, true);
    else unannounce(KEY);
  });

  /** Knappen forsvinner; fokus blir i grafikkfeltet. */
  const leave = (button: HTMLElement) =>
    button.closest(".graphics")?.querySelector("canvas")?.focus();

  return (
    <Show when={text()}>
      <div
        class={["utenfor", props.side, { under: props.below }]}
        style={{ "--plass": `${props.space}px` }}
        role="group"
        aria-label={text()}
      >
        <span class="utenfor-tekst">{text()}</span>
        <button
          type="button"
          class="tekstknapp kant"
          onClick={(e) => {
            leave(e.currentTarget);
            props.onFit();
          }}
        >
          {t("graphics.fitAll")}
        </button>
        <button
          type="button"
          class="ikonknapp"
          aria-label={t("common.close")}
          title={t("common.close")}
          onClick={(e) => {
            leave(e.currentTarget);
            dismiss(shown());
          }}
        >
          <Icon name="close" />
        </button>
      </div>
    </Show>
  );
}

import { Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { t } from "../../i18n";

/** «Forkast …» i en dialog med én sikkerhetskopi: knappene byttes til «Behold» og «Forkast» på
 * stedet. `children` er de andre valgene, som står når det ikke spørres. */
export default function ConfirmDiscard(props: {
  label: string;
  asking: boolean;
  onAsk: (asking: boolean) => void;
  onDiscard: () => void;
  children: JSX.Element;
}) {
  /** Knappen som byttes ut, forsvinner med fokus; det nye valget får fokus (WCAG 2.4.3). */
  let kept = false;
  const focusNow = (el: HTMLElement) => queueMicrotask(() => el.focus());
  return (
    <Show
      when={props.asking}
      fallback={
        <>
          <button
            type="button"
            class="leading"
            ref={(el) => {
              if (!kept) return;
              kept = false;
              focusNow(el);
            }}
            onClick={() => props.onAsk(true)}
          >
            {props.label}
          </button>
          {props.children}
        </>
      }
    >
      {/* «Behold» får fokus: et gjentatt Enter fra «Forkast …» skal ikke forkaste for godt. */}
      <button
        type="button"
        class="leading"
        ref={focusNow}
        onClick={() => {
          kept = true;
          props.onAsk(false);
        }}
      >
        {t("web.recover.keep")}
      </button>
      <button type="button" class="tekstknapp primar" onClick={() => props.onDiscard()}>
        {t("web.recover.discardForGood")}
      </button>
    </Show>
  );
}

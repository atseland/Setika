// Bokstavlista a–h for deloppgaver, felles for CAS (D347), Python (D343) og Sannsynlighet (D346).
// Flaten sier hvilke bokstaver som er i bruk der (C1), hvilken som er markert og om «Ingen
// deloppgave» og «Slett …» skal være med. Reglene står i `letters.ts`; API-et i
// docs/design/system/components/Bokstavliste/README.md.
import { Portal } from "@solidjs/web";
import { createMemo, createSignal, For, onSettled, Show, untrack } from "solid-js";
import { t } from "../../i18n";
import { ariaBool } from "../../shared/aria";
import { watchDismiss } from "../../shared/popup";
import { ToolIcon } from "./Icon";
import {
  entries,
  isSelected,
  isUsed,
  keyAction,
  opensUp,
  pickable,
  startIndex,
  type Entry,
} from "./letters";
import { pageZoom } from "../../shared/zoom";

const letterOf = (entry: Entry) => (entry.kind === "letter" ? entry.letter : undefined);

export interface LetterListProps {
  /** Knappen som åpnet lista; lista legges inntil den, over eller under etter plassen. */
  anchor: HTMLElement;
  /** Kanten lista står kant i kant med knappen på: venstre (`start`, standard) eller høyre (`end`). */
  align?: "start" | "end";
  /** Navnet skjermleseren leser for lista. */
  label: string;
  /** Bokstavene som er i bruk på flaten: grå, merket «i bruk», og kan ikke velges. */
  used: readonly string[];
  /** Bokstaven som er valgt nå (fanens egen): fet med ✓. Uten den, og med `none`, har «Ingen» ✓. */
  selected?: string;
  /** Bokstaven som er markert når lista åpnes, og som Enter velger. Se `nextLetter`. */
  preferred?: string;
  onPick: (letter: string) => void;
  /** «Ingen deloppgave» etter bokstavene. */
  none?: { onPick: () => void };
  /** «Slett …» nederst, etter en strek; teksten gir flaten («Slett deloppgaven»). */
  remove?: { label: string; onPick: () => void };
  /** Lista er lukket, med eller uten valg. Flaten fjerner den da. */
  onClose: () => void;
  /** Hvor fokus går når lista lukkes; ellers dit fokus var da den ble åpnet. */
  returnFocus?: HTMLElement;
  /**
   * Flaten gir fokus tilbake selv (i stedet for `returnFocus`): kalles med en gang lista lukkes,
   * med `true` når en bokstav ble valgt. Fokus må settes straks, ellers går taster etter valget tapt.
   */
  restoreFocus?: (picked: boolean) => void;
}

export default function LetterList(props: LetterListProps) {
  let menu!: HTMLDivElement;
  // oxlint-disable-next-line solid/reactivity -- med vilje: der fokus var da lista ble åpnet
  const before = untrack(() => props.returnFocus) ?? document.activeElement;
  const list = createMemo(() =>
    entries({
      used: props.used,
      selected: props.selected,
      none: props.none !== undefined,
      remove: props.remove !== undefined,
    }),
  );
  const [active, setActive] = createSignal(untrack(() => startIndex(list(), props.preferred)));
  const items = () => [...menu.querySelectorAll<HTMLButtonElement>(".menyvalg")];

  const close = (picked = false) => {
    // Fokus ut av lista før den fjernes, og tilbake etter at den er fjernet: et mattefelt (MathLive)
    // tar fokuset etter en kort pause (60 ms) og gir opp hvis det aktive elementet byttes imens.
    if (menu.contains(document.activeElement)) (document.activeElement as HTMLElement).blur();
    props.onClose();
    // Flaten gir fokus med en gang, så taster rett etter valget ikke går tapt.
    if (props.restoreFocus) return props.restoreFocus(picked);
    setTimeout(() => {
      if (before instanceof HTMLElement && before.isConnected) before.focus();
    });
  };

  const pick = (entry: Entry) => {
    close(true);
    if (entry.kind === "letter") props.onPick(entry.letter);
    else if (entry.kind === "none") props.none?.onPick();
    else props.remove?.onPick();
  };
  const move = (to: number) => {
    setActive(to);
    items()[to]?.focus();
  };

  function place() {
    // Med større skrift er siden forstørret, og da regnes vinduet og knappen om til sidens piksler.
    const zoom = pageZoom();
    const box = props.anchor.getBoundingClientRect();
    const [top, bottom, left] = [box.top / zoom, box.bottom / zoom, box.left / zoom];
    const [width, height] = [window.innerWidth / zoom, window.innerHeight / zoom];
    const up = opensUp(height - bottom - 8, top - 8, menu.offsetHeight);
    menu.dataset.side = up ? "over" : "under";
    menu.style.maxHeight = `${Math.max(top, height - bottom) - 12}px`;
    const start = props.align === "end" ? box.right / zoom - menu.offsetWidth : left;
    menu.style.left = `${Math.max(4, Math.min(start, width - menu.offsetWidth - 4))}px`;
    menu.style.top = up
      ? `${Math.max(4, top - 4 - menu.offsetHeight)}px`
      : `${Math.min(bottom + 4, height - menu.offsetHeight - 4)}px`;
  }

  onSettled(() => {
    place();
    items()[untrack(active)]?.focus();
    return watchDismiss({
      inside: (target) => menu.contains(target),
      // Lukket med knappen som åpnet den: fokus tilbake som ved Esc. Et klikk andre steder flytter
      // fokuset selv.
      onOutside: (byOpener) => (byOpener ? close() : props.onClose()),
      onEscape: (event) => {
        if (event.defaultPrevented) return;
        if (document.activeElement && document.activeElement !== document.body) return;
        event.preventDefault();
        close();
      },
      // Et nytt klikk på knappen lukker lista (T16).
      opener: untrack(() => props.anchor),
    });
  });

  const text = (entry: Entry) =>
    entry.kind === "letter"
      ? `${entry.letter})`
      : entry.kind === "none"
        ? t("subtask.none")
        : (props.remove?.label ?? "");

  return (
    <Portal>
      <div
        ref={menu}
        class="menu meny bokstavliste"
        role="menu"
        aria-label={props.label}
        onKeyDown={(event) => {
          if (event.altKey || event.ctrlKey || event.metaKey) return;
          const result = keyAction(list(), active(), event.key);
          if (!result) return;
          event.preventDefault();
          event.stopPropagation();
          if (result.action === "move") move(result.to);
          else if (result.action === "pick") pick(list()[result.index]);
          else close();
        }}
      >
        <For each={list()}>
          {(entry, index) => (
            <>
              <Show when={entry.kind !== "letter" && list()[index() - 1]?.kind === "letter"}>
                <hr />
              </Show>
              <Show when={entry.kind === "remove" && list()[index() - 1]?.kind === "none"}>
                <hr />
              </Show>
              <button
                type="button"
                tabindex={index() === active() ? 0 : -1}
                role={entry.kind === "remove" ? "menuitem" : "menuitemradio"}
                aria-checked={entry.kind === "remove" ? undefined : ariaBool(isSelected(entry))}
                aria-disabled={ariaBool(isUsed(entry) || undefined)}
                data-letter={letterOf(entry)}
                class={[
                  "menyvalg",
                  {
                    "er-aktiv": index() === active(),
                    "er-valgt": isSelected(entry),
                    slett: entry.kind === "remove",
                  },
                ]}
                onFocus={() => setActive(index())}
                onPointerMove={() => index() !== active() && move(index())}
                onClick={() => {
                  if (pickable(entry)) pick(entry);
                }}
              >
                <Show when={entry.kind === "remove"}>
                  <ToolIcon name="trash" />
                </Show>
                <span class="menu-label">{text(entry)}</span>
                <Show when={isUsed(entry)}>
                  <span class="i-bruk">{t("subtask.used")}</span>
                </Show>
                <Show when={entry.kind !== "remove"}>
                  <span class="hake" aria-hidden="true">
                    {isSelected(entry) ? "✓" : ""}
                  </span>
                </Show>
              </button>
            </>
          )}
        </For>
      </div>
    </Portal>
  );
}

import { ToolIcon } from "./Icon";
import { createEffect, For, onSettled, Show, untrack } from "solid-js";
import { arrowNav } from "../../shared/focus";
import { ariaBool } from "../../shared/aria";
import { itemAt } from "../../shared/arrays";
import { watchDismiss } from "../../shared/popup";
import { pageZoom } from "../../shared/zoom";

export interface MenuItem {
  label: string;
  run: () => void;
  /** Hurtigtasten slik den vises, og slik `aria-keyshortcuts` vil ha den. */
  shortcut?: { shown: string; keys: string };
  /** Mindre tekst under navnet, f.eks. mappen til en fil. */
  detail?: string;
  /** Teksten som vises, når den er kortere enn navnet knappen leses opp som. */
  short?: string;
  /** Samme verktøyikon som på hovedknappen. */
  toolIcon?: string;
  /** Valget er ikke tilgjengelig ennå: vises dempet, og gjør ingenting. */
  disabled?: boolean;
  /** Et valg i en gruppe der ett er valgt: vises med hake og leses som radioknapp. */
  checked?: boolean;
}

/** Valg som hører sammen; gruppene skilles med en strek. */
export interface MenuSection {
  heading?: string;
  items: MenuItem[];
}

export default function ContextMenu(props: {
  toolFamily?: string;
  x: number;
  y: number;
  label: string;
  /** Enten en flat liste, eller grupper med skillelinjer. */
  items?: MenuItem[];
  sections?: MenuSection[];
  onClose: () => void;
  /** Hvor fokus går når menyen lukkes; ellers dit fokus var da den ble åpnet. */
  returnFocus?: HTMLElement;
  /** Knappen et nytt klikk lukker menyen med; ellers `returnFocus` når den har `aria-haspopup`. */
  opener?: HTMLElement;
}) {
  let menu!: HTMLDivElement;
  // oxlint-disable-next-line solid/reactivity -- med vilje: der fokus skulle tilbake da menyen åpnet
  // Der fokus var da menyen ble åpnet, og dit det går tilbake.
  const before = untrack(() => props.returnFocus) ?? document.activeElement;
  // Knappen et nytt klikk lukker menyen med, og som menyen ikke skal dekke.
  const opener = () =>
    untrack(() => props.opener) ??
    (before instanceof HTMLElement && before.hasAttribute("aria-haspopup") ? before : undefined);
  const close = () => {
    props.onClose();
    if (before instanceof HTMLElement && before.isConnected) before.focus();
  };
  /** Holder menyen inne i vinduet, også når valgene kommer etter at den er åpnet. */
  const at = () => ({ x: props.x, y: props.y });
  function place({ x, y }: { x: number; y: number }) {
    // Med større skrift er siden forstørret (i nettleseren), og da regnes vinduet og klikkstedet
    // om til sidens egne piksler.
    const zoom = pageZoom();
    const [width, height] = [window.innerWidth / zoom, window.innerHeight / zoom];
    menu.style.maxHeight = `${height - 8}px`;
    menu.style.left = `${Math.max(4, Math.min(x / zoom, width - menu.offsetWidth - 4))}px`;
    // Er det ikke plass under knappen som åpnet menyen, står menyen over knappen, ikke oppå den,
    // så et nytt klikk på knappen når fram og lukker menyen (T33).
    const top = opener()?.getBoundingClientRect().top;
    const fits = y / zoom + menu.offsetHeight + 4 <= height;
    const above = top === undefined ? undefined : top / zoom - 4 - menu.offsetHeight;
    menu.style.top = `${
      !fits && above !== undefined && above >= 4
        ? above
        : Math.max(4, Math.min(y / zoom, height - menu.offsetHeight - 4))
    }px`;
  }
  const buttons = () => [...menu.querySelectorAll<HTMLButtonElement>("button")];
  // Valget som hadde fokus, så fokus kan settes tilbake når valgene tegnes på nytt (forslagene til
  // en funksjon kommer etter at menyen er åpnet, foran valgene som står der). Valget kjennes på
  // navnet, ikke plassen; plassen brukes bare når valget er borte.
  let focusedAt = 0;
  let focusedItem: string | undefined;
  // Esc lukker menyen også når fokus er falt ut av den, til `body`.
  const escape = (event: KeyboardEvent) => {
    if (event.key !== "Escape" || event.defaultPrevented) return;
    if (document.activeElement && document.activeElement !== document.body) return;
    event.preventDefault();
    close();
  };
  onSettled(() => {
    place(untrack(at));
    buttons()[0]?.focus();
    return watchDismiss({
      inside: (target) => menu.contains(target),
      onOutside: () => props.onClose(),
      onEscape: escape,
      // Et nytt klikk på knappen som åpnet menyen, lukker den (T16).
      opener: opener(),
    });
  });
  const sections = () =>
    (props.sections ?? [{ items: props.items ?? [] }]).filter((s) => s.items.length > 0);
  createEffect(
    () => ({ shown: sections(), where: at() }),
    ({ where }) => {
      place(where);
      if (menu.contains(document.activeElement)) return;
      if (document.activeElement && document.activeElement !== document.body) return;
      const all = buttons();
      const same = all.find((button) => button.dataset.item === focusedItem);
      (same ?? itemAt(all, Math.min(focusedAt, all.length - 1)))?.focus();
    },
    { defer: true },
  );
  const entry = (item: MenuItem) => (
    <button
      type="button"
      role={item.checked === undefined ? "menuitem" : "menuitemradio"}
      aria-checked={ariaBool(item.checked)}
      data-item={item.label}
      class={["menyvalg", { "to-linjer": item.detail !== undefined && item.checked !== undefined }]}
      aria-disabled={ariaBool(item.disabled || undefined)}
      aria-label={item.short ? item.label : undefined}
      aria-description={item.detail}
      aria-keyshortcuts={item.shortcut?.keys}
      title={item.detail}
      onClick={() => {
        if (item.disabled) return;
        close();
        item.run();
      }}
    >
      <Show when={item.toolIcon}>{(name) => <ToolIcon name={name()} />}</Show>
      <span class="menu-label">
        {item.short ?? item.label}
        <Show when={item.detail}>
          <span class="menu-detail" aria-hidden="true">
            {item.detail}
          </span>
        </Show>
      </span>
      {/* Haken står etter navnet, så valgene står kant i kant med gruppetitlene (T23). */}
      <Show when={item.checked !== undefined}>
        <span class="hake" aria-hidden="true">
          {item.checked ? "✓" : ""}
        </span>
      </Show>
      <Show when={item.shortcut}>
        {(shortcut) => (
          <kbd class="menu-shortcut snarvei" aria-hidden="true">
            {shortcut().shown}
          </kbd>
        )}
      </Show>
    </button>
  );
  return (
    <div
      ref={menu}
      class="menu meny"
      data-family={props.toolFamily}
      role="menu"
      aria-label={props.label}
      onFocusIn={(event) => {
        const at = buttons().indexOf(event.target as HTMLButtonElement);
        if (at < 0) return;
        focusedAt = at;
        focusedItem = (event.target as HTMLButtonElement).dataset.item;
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape" || event.key === "Tab") {
          event.preventDefault();
          event.stopPropagation();
          close();
        } else arrowNav(event);
      }}
    >
      <For each={sections()}>
        {(section, index) => (
          <>
            <Show when={index() > 0}>
              <div class="menu-separator" role="separator" />
            </Show>
            <Show when={section.heading} fallback={<For each={section.items}>{entry}</For>}>
              {(heading) => (
                <div class="menu-group" role="group" aria-label={heading()}>
                  <span class="menu-heading" aria-hidden="true">
                    {heading()}
                  </span>
                  <For each={section.items}>{entry}</For>
                </div>
              )}
            </Show>
          </>
        )}
      </For>
    </div>
  );
}

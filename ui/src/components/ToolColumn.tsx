// Verktøyhodet øverst i grafikkortet (2D og 3D): faste grupper (hurtigtast 1–6 / 1–5) med
// ikon over norsk navn, separat pil for variantmeny, og «Alle verktøy» (Alt+V) til høyre.
// Måler tilgjengelig bredde og trekker ytterste grupper inn i «Alle verktøy» uten å droppe tekst.
import type { JSX } from "@solidjs/web";
import { createEffect, createMemo, createSignal, For, onSettled, Show } from "solid-js";
import { ariaBool } from "../aria";
import { loadTools, toolTitle } from "../customTools";
import {
  allToolsOpen,
  coreOfApp,
  coreTools,
  iconFor,
  selectTool,
  setAllToolsOpen,
  variantOf,
  type CoreTool,
} from "../geometryTools";
import { language, t } from "../i18n";
import { app, tool } from "../layout";
import ContextMenu, { type MenuSection } from "./ContextMenu";
import { iconPath, ToolIcon } from "./Icon";

export default function ToolColumn(props: {
  /** Ekstra kontroll helt til høyre i hodet (f.eks. «Visning ▾» i 3D), alltid synlig. */
  trailing?: JSX.Element;
}) {
  let bar!: HTMLDivElement;
  let allButton!: HTMLButtonElement;
  let trailingBox: HTMLDivElement | undefined;
  const cores = () => coreOfApp(app());
  void loadTools();

  const [menu, setMenu] = createSignal<{
    core: CoreTool;
    x: number;
    y: number;
    returnFocus?: HTMLElement;
  }>();
  // Den ene tabulatorstoppen i verktøyhodet: sist fokuserte knapp, ellers aktiv gruppe.
  // `ownedWrite`: «Alle verktøy» gir fokus tilbake hit i sin opprydding, og fokus setter denne.
  const [rover, setRover] = createSignal<string | undefined>(undefined, { ownedWrite: true });

  // Antall synlige verktøygrupper, styrt av målt bredde. Starter med alle, måles etter tegning.
  const [visibleCount, setVisibleCount] = createSignal(cores().length);
  const groupWidths = new Map<number, number>();
  let barWidth = 0;

  function recompute() {
    const all = cores();
    const style = getComputedStyle(bar);
    const pad = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
    const gap = parseFloat(style.columnGap || style.gap) || 4;
    // Mål synlige grupper som står i DOM nå.
    for (const el of bar.querySelectorAll<HTMLElement>("[data-group-index]")) {
      const idx = Number(el.dataset.groupIndex);
      const w = el.getBoundingClientRect().width;
      if (w > 0) groupWidths.set(idx, w);
    }
    const fixed =
      allButton.getBoundingClientRect().width +
      (trailingBox ? trailingBox.getBoundingClientRect().width + gap : 0);
    const available = Math.max(0, barWidth - pad - fixed);
    let used = 0;
    let count = 0;
    for (let i = 0; i < all.length; i++) {
      const w = groupWidths.get(i) ?? 72;
      const next = used + w + gap;
      if (next <= available + 0.5) {
        used = next;
        count = i + 1;
      } else {
        break;
      }
    }
    setVisibleCount(count);
  }

  // Ved språk- eller delappbytte endres etikettene: mål alle grupper på nytt.
  createEffect(
    () => [language(), app()] as const,
    () => {
      groupWidths.clear();
      setVisibleCount(cores().length);
      queueMicrotask(() => {
        barWidth = bar.clientWidth;
        recompute();
      });
    },
    { defer: true },
  );

  onSettled(() => {
    barWidth = bar.clientWidth;
    recompute();
    const observer = new ResizeObserver(([entry]) => {
      barWidth = entry.contentRect.width;
      recompute();
    });
    observer.observe(bar);
    return () => observer.disconnect();
  });

  const shownCores = createMemo(() => cores().slice(0, visibleCount()));

  // Er aktivt verktøy utenfor de synlige gruppene (valgt fra katalogen eller innfoldet gruppe)?
  const activeOutside = createMemo(() => {
    const current = tool();
    if (current === "move") return false;
    return !shownCores().some((c) => (coreTools(c) as string[]).includes(current));
  });

  const activeKey = createMemo(() => {
    const idx = shownCores().findIndex((c) => (coreTools(c) as string[]).includes(tool()));
    if (idx >= 0) return `core:${idx}`;
    return "all";
  });

  const stop = (key: string) => {
    const current = rover();
    if (current) {
      if (current === "all" || current === "trailing") return current === key ? 0 : -1;
      if (current.startsWith("core:") || current.startsWith("arrow:")) {
        const idx = Number(current.split(":")[1]);
        if (idx < visibleCount()) return current === key ? 0 : -1;
      }
    }
    return activeKey() === key ? 0 : -1;
  };

  function openMenu(core: CoreTool, anchor: HTMLElement, returnFocus?: HTMLElement) {
    const box = anchor.getBoundingClientRect();
    setMenu({ core, x: box.left, y: box.bottom + 4, returnFocus });
  }

  function menuSections(core: CoreTool): MenuSection[] {
    const toItem = (id: string) => ({
      label: toolTitle(id),
      icon: iconPath(id),
      checked: tool() === id,
      run: () => selectTool(id),
    });
    if (core.sections) {
      return core.sections.map((s) => ({
        heading: t(s.title),
        items: s.tools.map(toItem),
      }));
    }
    return [{ items: core.tools.map(toItem) }];
  }

  function onToolbarKeyDown(event: KeyboardEvent) {
    // Pilene i variantmenyen (eller Visning-menyen) er menyens egne.
    if ((event.target as HTMLElement).closest('[role="menu"]')) return;
    const target = event.target as HTMLElement;
    // Pil ned på en gruppeknapp med varianter åpner variantmenyen direkte.
    if (event.key === "ArrowDown") {
      const groupEl = target.closest<HTMLElement>("[data-group-index]");
      if (groupEl) {
        const idx = Number(groupEl.dataset.groupIndex);
        const list = shownCores();
        const core = idx >= 0 && idx < list.length ? list[idx] : undefined;
        if (core && coreTools(core).length > 1) {
          event.preventDefault();
          openMenu(core, groupEl, target);
          return;
        }
      }
    }
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    const items = [...bar.querySelectorAll<HTMLElement>("button:not(:disabled)")];
    const at = items.indexOf(document.activeElement as HTMLElement);
    if (at < 0) return;
    let next: number;
    if (step) next = (at + step + items.length) % items.length;
    else if (event.key === "Home") next = 0;
    else if (event.key === "End") next = items.length - 1;
    else return;
    event.preventDefault();
    items[next]?.focus();
  }

  return (
    <div
      ref={bar}
      class="verktoyhode"
      role="toolbar"
      aria-label={t("toolcolumn.label")}
      aria-orientation="horizontal"
      onKeyDown={onToolbarKeyDown}
      onFocusIn={(event) => {
        const key = (event.target as HTMLElement).dataset.key;
        if (key) setRover(key);
      }}
    >
      <For each={shownCores()}>
        {(core, index) => {
          const allIds = () => coreTools(core);
          const variants = () => allIds().length > 1;
          const name = () => t(core.label);
          const pressed = () => (allIds() as string[]).includes(tool());
          const chosen = () => variantOf(core);
          const mainKey = () => `core:${index()}`;
          const arrowKey = () => `arrow:${index()}`;
          const title = () =>
            t(variants() ? "toolcolumn.tipVariants" : "toolcolumn.tip", {
              name: name(),
              key: index() + 1,
            });
          return (
            <div
              class={["verktoy-gruppe", { "er-valgt": pressed(), "har-varianter": variants() }]}
              data-group-index={index()}
            >
              <button
                type="button"
                class="verktoyknapp"
                data-key={mainKey()}
                tabindex={stop(mainKey())}
                aria-pressed={ariaBool(pressed())}
                aria-keyshortcuts={String(index() + 1)}
                title={title()}
                onClick={() => selectTool(chosen())}
              >
                <ToolIcon name={iconFor(chosen())} />
                <span class="navn">{name()}</span>
              </button>
              <Show when={variants()}>
                <button
                  type="button"
                  class="verktoy-pil"
                  data-key={arrowKey()}
                  tabindex={stop(arrowKey())}
                  aria-label={t("toolcolumn.variants", { name: name() })}
                  title={t("toolcolumn.variants", { name: name() })}
                  aria-haspopup="menu"
                  aria-expanded={ariaBool(menu()?.core === core)}
                  onClick={(event) => {
                    const group = event.currentTarget.parentElement ?? event.currentTarget;
                    if (menu()?.core === core) setMenu(undefined);
                    else openMenu(core, group, event.currentTarget);
                  }}
                >
                  <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
                    <path d="m6 9 6 6 6-6" />
                  </svg>
                </button>
              </Show>
            </div>
          );
        }}
      </For>
      <span class="verktoyhode-rom" />
      <button
        ref={allButton}
        type="button"
        class={["tekstknapp kant alle-verktoy-knapp", { "er-valgt": activeOutside() }]}
        data-key="all"
        tabindex={stop("all")}
        aria-haspopup="dialog"
        aria-expanded={ariaBool(allToolsOpen())}
        aria-pressed={ariaBool(allToolsOpen() || activeOutside())}
        aria-keyshortcuts="Alt+V"
        title={t("toolcolumn.tip", { name: t("tools.all"), key: "Alt+V" })}
        onClick={() => setAllToolsOpen(!allToolsOpen())}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z" />
        </svg>
        <span>{t("tools.all")}</span>
      </button>
      <Show when={props.trailing}>
        <div ref={trailingBox} class="verktoyhode-hale">
          {props.trailing}
        </div>
      </Show>
      <Show when={menu()}>
        {(open) => (
          <ContextMenu
            x={open().x}
            y={open().y}
            label={t(open().core.label)}
            returnFocus={open().returnFocus}
            onClose={() => setMenu(undefined)}
            sections={menuSections(open().core)}
          />
        )}
      </Show>
    </div>
  );
}

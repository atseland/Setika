// Verktøylinjen hører til hele arbeidsflaten. Tastene 1–6 følger alltid
// de opprinnelige geometrigruppene, også når flere grupper deler meny.
import type { JSX } from "@solidjs/web";
import { createEffect, createSignal, createMemo, flush, For, onSettled, Show } from "solid-js";
import { ariaBool } from "../../shared/aria";
import { loadTools } from "../../toolbox/customTools";
import {
  allToolsOpen,
  coreOfApp,
  coreTools,
  displayTitle,
  groupsOf,
  iconFor,
  selectTool,
  setAllToolsOpen,
  variantOf,
  type CoreTool,
} from "../../toolbox/geometryTools";
import { language, t, type Key } from "../../i18n";
import { app, tool } from "../../state/layout";
import { mathGroups, operationOf, pendingOperation, operationId } from "../../toolbox/workTools";
import ContextMenu from "../common/ContextMenu";
import { ToolIcon } from "../common/Icon";

interface Group {
  label: Key;
  icon: string;
  sections: { title?: Key; tools: string[] }[];
  core?: CoreTool;
  /** En gruppe som bare er én handling: knappen gjør den, uten meny. */
  single?: string;
  shortcut?: number;
}
function family(group: Group) {
  if (group.icon === "move" || group.icon === "graph") return group.icon;
  return ["algebra", "solve", "analysis", "integral"].includes(group.icon) ? "algebra" : "geometry";
}

function groups(space: boolean, compact: boolean, split: boolean): Group[] {
  const cores = coreOfApp(space ? "threeD" : "cas");
  const geo = (i: number): Group => {
    const core = cores[i];
    return {
      label: core.label,
      icon: core.tools[0] ?? "line",
      sections: core.sections ?? [{ tools: core.tools }],
      core,
      shortcut: i + 1,
    };
  };
  const math = mathGroups(space);
  const out: Group[] = [geo(0)];
  const solo = (id: string, label: Key, icon: string): Group => ({
    label,
    icon,
    sections: [{ tools: [id] }],
    single: id,
  });
  const [derivative, integral, ...rest] = math[2].tools;
  // Med god plass får Derivert og Integral egne knapper (de vanligste analysekommandoene i oppgavene,
  // E84 (1)); resten av analysen står i Algebra-menyen under egen overskrift. Ellers samles de i Analyse.
  out.push(
    {
      label: "work.algebra",
      icon: "algebra",
      sections: split
        ? [{ tools: math[0].tools }, { title: "work.analysis", tools: rest }]
        : [{ tools: math[0].tools }],
    },
    solo(math[1].tools[0], "cas.mode.solve", "solve"),
  );
  if (compact)
    out.push({ label: "work.analysis", icon: "analysis", sections: [{ tools: math[2].tools }] });
  else
    out.push(
      solo(derivative, "analyze.derivative", "analysis"),
      solo(integral, "cas.mode.integral", "integral"),
    );
  if (!space)
    out.push({ label: "work.graph", icon: "graph", sections: [{ tools: math[3].tools }] });
  const categories = groupsOf(space ? "threeD" : "cas");
  if (compact)
    out.push({
      label: "work.construct",
      icon: "tools",
      sections: categories.filter(
        (g) =>
          ![
            "group.basic",
            "group.measure",
            "group.other",
            "group.transform",
            "group.triangle",
            "group.locus",
            "group.arcs",
          ].includes(g.title),
      ),
    });
  else if (space) out.push(geo(1), geo(2), geo(3), geo(4));
  else
    out.push(geo(1), geo(2), {
      label: "work.shape",
      icon: "polygon",
      sections: categories.filter((g) =>
        ["group.shapes", "group.circles", "group.conics"].includes(g.title),
      ),
    });
  if (space)
    out.push({
      label: "toolcolumn.measure",
      icon: "distance",
      sections: [{ tools: ["distance", "volume"] }],
    });
  else out.push(geo(5));
  return out;
}

export default function ToolColumn(props: { trailing?: JSX.Element }) {
  let bar!: HTMLDivElement;
  void loadTools();
  /**
   * 3: Derivert og Integral har egne knapper; 2: bred linje med Analyse ▾; 1: kompakt;
   * 0: kompakt med ikonet over teksten.
   */
  const [level, setLevel] = createSignal(3);
  const compact = () => level() <= 1;
  const split = () => level() === 3;
  const [menu, setMenu] = createSignal<{
    group: Group;
    x: number;
    y: number;
    opener: HTMLElement;
  }>();
  const [rover, setRover] = createSignal<string | undefined>(undefined, { ownedWrite: true });
  const shown = createMemo(() => groups(app() === "threeD", compact(), split()));
  const active = () => {
    const job = pendingOperation();
    return job ? operationId(job.op) : tool();
  };
  const pressed = (g: Group) => g.sections.some((s) => s.tools.includes(active()));
  const activeKey = () => {
    const index = shown().findIndex(pressed);
    return index < 0 ? "all" : "core:" + index;
  };
  const stop = (key: string) => ((rover() ?? activeKey()) === key ? 0 : -1);
  // Formen velges ved å måle (E84 (1)): den rikeste som står på én rad. Bredden linja trenger,
  // avhenger av språket, arbeidsområdet og halen («Grader»), så faste grenser holder ikke.
  function wraps() {
    const boxes = [
      ...bar.querySelectorAll<HTMLElement>(
        ":scope > .verktoy-gruppe, :scope > .alle-verktoy-knapp, :scope > .verktoyhode-hale",
      ),
    ]
      .filter((e) => e.offsetWidth > 0)
      .map((e) => e.getBoundingClientRect());
    const bottom = Math.min(...boxes.map((b) => b.bottom));
    return boxes.some((b) => b.top >= bottom - 1);
  }
  function choose() {
    const before = level();
    let next = 3;
    for (; next > 0; next--) {
      setLevel(next);
      flush();
      if (!wraps()) break;
    }
    if (next === 0) {
      setLevel(0);
      flush();
      // Bryter linja uansett, gir vanlig kompakt form de laveste radene.
      if (wraps()) {
        next = 1;
        setLevel(1);
        flush();
      }
    }
    if (next !== before) {
      setRover(undefined);
      setMenu(undefined);
    }
  }
  let frame = 0;
  const later = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(choose);
  };
  createEffect(
    () => [app(), language()] as const,
    () => later(),
  );
  onSettled(() => {
    const observer = new ResizeObserver(later);
    observer.observe(bar);
    const tail = bar.querySelector(".verktoyhode-hale");
    if (tail) observer.observe(tail);
    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
    };
  });
  function open(group: Group, opener: HTMLElement) {
    const box = (opener.parentElement ?? opener).getBoundingClientRect();
    setMenu({ group, x: box.left, y: box.bottom + 4, opener });
  }
  function keys(event: KeyboardEvent) {
    const target = event.target as HTMLElement;
    if (target.closest('[role="menu"]')) return;
    const el = target.closest<HTMLElement>("[data-group-index]");
    if (event.key === "ArrowDown" && el) {
      const g = shown().at(Number(el.dataset.groupIndex));
      if (g && !g.single && (!g.core || coreTools(g.core).length > 1)) {
        event.preventDefault();
        open(g, target);
        return;
      }
    }
    const buttons = [...bar.querySelectorAll<HTMLElement>("button:not(:disabled)")].filter(
      (b) => b.offsetWidth,
    );
    const at = buttons.indexOf(target);
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (at < 0) return;
    const next = step
      ? (at + step + buttons.length) % buttons.length
      : event.key === "Home"
        ? 0
        : event.key === "End"
          ? buttons.length - 1
          : -1;
    if (next >= 0) {
      event.preventDefault();
      buttons[next]?.focus();
    }
  }
  return (
    <div
      class={["verktoyhode felles", { kompakt: compact(), stablet: level() === 0 }]}
      ref={bar}
      role="toolbar"
      aria-label={t("work.label")}
      onKeyDown={keys}
      onFocusIn={(e) => {
        const k = (e.target as HTMLElement).dataset.key;
        if (k) setRover(k);
      }}
    >
      <For each={shown()}>
        {(g, i) => {
          const variants = () => !!g.core && coreTools(g.core).length > 1;
          const label = () => t(g.label);
          const main = () => "core:" + i();
          const arrow = () => "arrow:" + i();
          const choice = () => (g.core ? variantOf(g.core) : g.icon);
          /** Det et klikk velger; uten det åpner knappen menyen. */
          const picked = () => (g.core ? choice() : g.single);
          return (
            <div
              class={[
                "verktoy-gruppe",
                {
                  "er-valgt": pressed(g),
                  "har-varianter": variants(),
                  menygruppe: !g.core && !g.single,
                },
              ]}
              data-family={family(g)}
              data-group-index={i()}
            >
              <button
                type="button"
                class="verktoyknapp"
                tabindex={stop(main())}
                data-key={main()}
                aria-pressed={ariaBool(pressed(g))}
                aria-haspopup={picked() ? undefined : "menu"}
                aria-expanded={picked() ? undefined : ariaBool(menu()?.group === g)}
                aria-keyshortcuts={g.shortcut ? String(g.shortcut) : undefined}
                title={
                  g.shortcut
                    ? t(variants() ? "toolcolumn.tipVariants" : "toolcolumn.tip", {
                        name: displayTitle(choice()),
                        key: g.shortcut,
                      })
                    : label()
                }
                onClick={(e) => {
                  const id = picked();
                  if (id) selectTool(id);
                  else open(g, e.currentTarget);
                }}
              >
                <ToolIcon name={choice()} />
                <span class="navn">{label()}</span>
              </button>
              <Show when={variants()}>
                <button
                  type="button"
                  class="verktoy-pil"
                  data-key={arrow()}
                  tabindex={stop(arrow())}
                  aria-haspopup="menu"
                  aria-label={t("toolcolumn.variants", { name: label() })}
                  aria-expanded={ariaBool(menu()?.group === g)}
                  onClick={(e) => open(g, e.currentTarget)}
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
        type="button"
        class={["tekstknapp kant alle-verktoy-knapp", { "er-valgt": activeKey() === "all" }]}
        data-key="all"
        tabindex={stop("all")}
        aria-haspopup="dialog"
        aria-expanded={ariaBool(allToolsOpen())}
        aria-pressed={ariaBool(allToolsOpen() || activeKey() === "all")}
        aria-keyshortcuts="Alt+V"
        title={t("toolcolumn.tip", { name: t("tools.all"), key: "Alt+V" })}
        onClick={() => setAllToolsOpen(!allToolsOpen())}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z" />
        </svg>
        <span>{t("tools.all")}</span>
      </button>
      <div class="verktoyhode-hale">{props.trailing}</div>
      <Show when={menu()}>
        {(m) => (
          <ContextMenu
            x={m().x}
            y={m().y}
            label={t(m().group.label)}
            toolFamily={family(m().group)}
            returnFocus={m().opener}
            onClose={() => setMenu(undefined)}
            sections={m().group.sections.map((s) => ({
              heading: s.title ? t(s.title) : undefined,
              items: s.tools.map((id) => ({
                label: displayTitle(id),
                toolIcon: iconFor(id),
                checked: operationOf(id) ? undefined : tool() === id,
                run: () => selectTool(id),
              })),
            }))}
          />
        )}
      </Show>
    </div>
  );
}

// «Alle verktøy»: søk (med skoleord/aliaser), «Sist brukt» og navngitte grupper.
// Åpnes fra «Alle verktøy»-knappen i verktøyhodet (2D og 3D).
import {
  createEffect,
  createMemo,
  createSignal,
  createUniqueId,
  For,
  onCleanup,
  onSettled,
  Show,
} from "solid-js";
import { setDialog } from "../../state/commands";
import { CUSTOM_TOOLS_ENABLED } from "../../state/flags";
import { loadTools, PREFIX, usableTools } from "../../toolbox/customTools";
import {
  groupsOf,
  displayTitle,
  iconFor,
  recent,
  selectTool,
  setAllToolsOpen,
  toolMatches,
} from "../../toolbox/geometryTools";
import { language, t } from "../../i18n";
import { helpApi, type HelpItem } from "../../backend/helpApi";
import { newest } from "../../backend/queue";
import { showCommand } from "../../cas/help";
import { fail } from "../../state";
import { mathGroups, operationId } from "../../toolbox/workTools";
import { app } from "../../state/layout";
import { ToolIcon } from "../common/Icon";

/** Så mange kommandotreff vises; resten finnes i kommandohjelpen. */
const COMMANDS = 8;

interface Group {
  title: string;
  tools: string[];
}

export default function AllTools() {
  let dialog!: HTMLDivElement;
  let search!: HTMLInputElement;
  const titleId = createUniqueId();
  const searchId = createUniqueId();
  const [query, setQuery] = createSignal("");
  const before = document.activeElement;
  const allowCustom = () => app() === "cas";

  void loadTools();
  onSettled(() => search.focus());
  onCleanup(() => {
    setAllToolsOpen(false);
    // Fokus tilbake dit det var (knappen i verktøyhodet).
    if (before instanceof HTMLElement && before.isConnected && before !== document.body)
      before.focus();
  });

  const groups = createMemo<Group[]>(() => {
    const q = query().trim().toLocaleLowerCase();
    const own = usableTools().map((x) => PREFIX + x.name);
    const all: Group[] = [
      { title: t("tools.recent"), tools: q ? [] : recent() },
      ...mathGroups(app() === "threeD").map((g) => ({ title: t(g.title), tools: g.tools })),
      ...groupsOf().map((g) => ({
        title: t(g.title),
        tools:
          g.title === "group.basic"
            ? [
                ...g.tools,
                operationId("protocol"),
                ...(app() === "cas" ? [operationId("regression")] : []),
              ]
            : (g.tools as string[]),
      })),
      { title: t("tools.custom"), tools: allowCustom() ? own : [] },
    ];
    return all
      .map((g) => ({
        ...g,
        tools: g.tools.filter((id) => toolMatches(id, q)),
      }))
      .filter((g) => g.tools.length > 0);
  });

  // Kommandoene fra hjelpen (E84 (2)): samme søk finner `Sum`, `Følge` og de andre kommandoene, og et
  // treff åpner hjelpen for kommandoen med eksempler som kan settes inn.
  const [commands, setCommands] = createSignal<HelpItem[]>([]);
  const lookup = newest();
  createEffect(
    () => [query().trim(), language()] as const,
    ([text, lang]) => {
      const current = lookup();
      if (!text) return void setCommands([]);
      helpApi
        .list(text, null, lang)
        .then((found) => {
          if (current()) setCommands(found.slice(0, COMMANDS));
        })
        .catch(fail);
    },
  );

  /** Kommandoer som ikke heter det samme som et verktøy i lista (verktøyet gjør jobben). */
  const shownCommands = createMemo(() => {
    const tools = new Set(groups().flatMap((g) => g.tools.map(displayTitle)));
    return commands().filter((c) => !tools.has(c.name));
  });

  const close = () => setAllToolsOpen(false);
  const names = () => [...dialog.querySelectorAll<HTMLElement>(".verktoyrad > .tekstknapp")];

  // Esc lukker det åpne vinduet først, også når fokus står på lerretet; ellers ville den avbrutt
  // verktøyet bak. En åpen meny tar Esc selv.
  function escape(event: KeyboardEvent) {
    if (
      event.key !== "Escape" ||
      event.isComposing ||
      document.querySelector('[role="menu"], dialog[open]')
    )
      return;
    event.preventDefault();
    event.stopPropagation();
    close();
  }
  onSettled(() => {
    window.addEventListener("keydown", escape, true);
    return () => window.removeEventListener("keydown", escape, true);
  });

  /** Pil opp og ned går mellom verktøyene; fra søkefeltet ned til det første. */
  function arrows(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step) return;
    const rows = names();
    const at = rows.indexOf(document.activeElement as HTMLElement);
    const next = at < 0 ? (step > 0 ? 0 : rows.length - 1) : at + step;
    if (next < 0) search.focus();
    else rows[Math.min(next, rows.length - 1)]?.focus();
    event.preventDefault();
  }

  return (
    <div ref={dialog} class="dialog alle-verktoy fra-hode" role="dialog" aria-labelledby={titleId}>
      <div class="dialoghode">
        <div>
          <h2 id={titleId}>{t("tools.all")}</h2>
        </div>
        <button
          type="button"
          class="ikonknapp"
          aria-label={t("common.close")}
          title={t("common.close")}
          onClick={close}
        >
          <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 6l12 12M18 6 6 18" />
          </svg>
        </button>
      </div>
      <div class="alle-verktoy-sok felt-gruppe">
        <label class="etikett" for={searchId}>
          {t("tools.find")}
        </label>
        <span class="soke">
          <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="11" cy="11" r="6" />
            <path d="m20 20-4.2-4.2" />
          </svg>
          <input
            ref={search}
            id={searchId}
            type="search"
            class="felt tekst"
            placeholder={t("tools.findPlaceholder")}
            value={query()}
            autocomplete="off"
            spellcheck="false"
            onInput={(e) => setQuery(e.currentTarget.value)}
            onKeyDown={arrows}
          />
        </span>
      </div>
      <div class="alle-verktoy-liste scroll" onKeyDown={arrows}>
        <Show
          when={groups().length > 0 || shownCommands().length > 0}
          fallback={<p class="hint">{t("tools.noMatch")}</p>}
        >
          <For each={groups()}>
            {(group) => (
              <section>
                <h3 class="gruppetittel">{group.title}</h3>
                <ul>
                  <For each={group.tools}>
                    {(id) => (
                      <li class="verktoyrad">
                        <ToolIcon name={iconFor(id)} />
                        <button
                          type="button"
                          class="tekstknapp"
                          onClick={() => {
                            selectTool(id);
                            close();
                          }}
                        >
                          {displayTitle(id)}
                        </button>
                      </li>
                    )}
                  </For>
                </ul>
              </section>
            )}
          </For>
          <Show when={shownCommands().length > 0}>
            <section>
              <h3 class="gruppetittel">{t("tools.commands")}</h3>
              <ul>
                <For each={shownCommands()}>
                  {(item) => (
                    <li class="verktoyrad kommandorad">
                      <button
                        type="button"
                        class="tekstknapp"
                        onClick={() => {
                          close();
                          showCommand(item.id);
                        }}
                      >
                        {item.name}
                      </button>
                      <span class="hint">{item.description}</span>
                    </li>
                  )}
                </For>
              </ul>
            </section>
          </Show>
        </Show>
        <Show when={CUSTOM_TOOLS_ENABLED && allowCustom() && !query()}>
          <div class="alle-verktoy-egne">
            <For
              each={
                [
                  ["toolCreate", "tools.menu.create"],
                  ["toolManage", "tools.menu.manage"],
                ] as const
              }
            >
              {([dialogName, label]) => (
                <button
                  type="button"
                  class="tekstknapp kant"
                  onClick={() => {
                    close();
                    setDialog(dialogName);
                  }}
                >
                  {t(label)}
                </button>
              )}
            </For>
          </div>
        </Show>
      </div>
    </div>
  );
}

// Fanene øverst i venstre panel: Fordelinger eller Hypotesetest. Hver del tegner sitt eget panel,
// så fanene står i begge og tar fokuset med seg når delen byttes.
import { For } from "solid-js";
import { t } from "../../i18n";
import { section, setSection } from "../../probability/probability";
import { ariaBool } from "../../shared/aria";

const SECTIONS = ["distributions", "tests"] as const;

export default function ProbabilitySwitch() {
  function onKey(event: KeyboardEvent) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    pick(section() === "distributions" ? "tests" : "distributions");
  }
  function pick(id: (typeof SECTIONS)[number]) {
    setSection(id);
    // Delen byttes ut, og med den fanen som hadde fokus.
    queueMicrotask(() =>
      document.querySelector<HTMLElement>('.probability-switch [aria-selected="true"]')?.focus(),
    );
  }
  return (
    <div
      class="probability-switch"
      role="tablist"
      aria-label={t("probability.sections")}
      onKeyDown={onKey}
    >
      <For each={SECTIONS}>
        {(id) => (
          <button
            type="button"
            role="tab"
            class="fane"
            aria-selected={ariaBool(section() === id)}
            tabindex={section() === id ? 0 : -1}
            onClick={() => pick(id)}
          >
            {t(`probability.section.${id}`)}
          </button>
        )}
      </For>
    </div>
  );
}

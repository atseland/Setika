// Sannsynlighetspanelet: deloppgavebaren over hele flaten (D346), og under den fordelinger eller
// hypotesetester. All utregning skjer i Rust. Hver del har kontrollene i venstre panel og det som
// utledes, i grafikkfeltet til høyre (D340).
import { createEffect, Match, Show, Switch } from "solid-js";
import { t } from "../../i18n";
import { commitPanel, load, panel, section, settings } from "../../probability/probability";
import {
  add,
  currentTab,
  relabel,
  remove,
  restore,
  select,
  tabLetters,
} from "../../probability/tabs";
import { revision } from "../../state";
import { inform } from "../../state/toast";
import "../../styles/probability.css";
import SubtaskBar from "../common/SubtaskBar";
import ProbabilityDistribution from "./ProbabilityDistribution";
import ProbabilityTests from "./ProbabilityTests";

export default function ProbabilityPanel() {
  // Dokumentet kan ha endret seg: angring, åpning, gjenoppretting.
  createEffect(revision, () => void load());

  /** «Slett deloppgaven»: fanen går, bilder som er satt inn, står. «Angre» henter den tilbake. */
  function removeTab() {
    const p = panel();
    if (!p) return;
    const { panel: next, removed } = remove(p);
    // Valgene den nye fanen får, så «Angre» ser om eleven har tatt den i bruk.
    void commitPanel(next).then(() => {
      const left = panel();
      if (removed.fresh && left) removed.left = JSON.stringify(currentTab(left).settings);
    });
    const letter = removed.tab.letter;
    inform(() => t("probability.subtaskDeleted", { letter }), "info", {
      action: {
        label: () => t("probability.undo"),
        run: () => {
          const now = panel();
          const back = now && restore(now, removed);
          if (back) void commitPanel(back);
        },
      },
    });
  }

  return (
    <div class="probability">
      <Show when={panel()}>
        {(p) => (
          <SubtaskBar
            tabs={tabLetters(p())}
            selected={p().selected}
            onMake={(letter) => void commitPanel(relabel(p(), letter))}
            onAdd={(letter) => void commitPanel(add(p(), letter))}
            onSelect={(letter) => void commitPanel(select(p(), letter))}
            onRelabel={(letter) => void commitPanel(relabel(p(), letter))}
            remove={{ label: t("probability.removeSubtask"), onPick: removeTab }}
          />
        )}
      </Show>
      <Show when={settings()}>
        <Switch>
          <Match when={section() === "distributions"}>
            <ProbabilityDistribution />
          </Match>
          <Match when={section() === "tests"}>
            <ProbabilityTests />
          </Match>
        </Switch>
      </Show>
    </div>
  );
}

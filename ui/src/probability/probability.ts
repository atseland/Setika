// Sannsynlighetspanelet: typene fra crates/setika-api/src/probability.rs og hypothesis.rs, og
// panelets tilstand. Fanene (én per deloppgave, D346) eies av dokumentet i Rust; her ligger en kopi.
import { errorText } from "../i18n";
import { createSignal } from "solid-js";
import { onNewDocument, onPendingEdits } from "../state/documentScope";
import { fail, refresh } from "../state";
import { call } from "../backend/transport";
import type { Distribution } from "../generated/contract";
export type { Distribution };
import { DISTRIBUTIONS } from "../generated/contract";
import type {
  Mode,
  BoundKey,
  TestKind,
  TestSettings,
  Settings,
  FieldError,
  Parameter,
  Bound,
  Bar,
  Sample,
  Chart,
  Outcome,
  Computed,
  TestOutcome,
  TestReply,
  TestSide,
  Tick,
  Mark,
  Panel,
  Tab,
  NullDistribution,
} from "../generated/dto";
export type {
  Mark,
  Panel,
  Tab,
  NullDistribution,
  Mode,
  BoundKey,
  TestKind,
  TestSettings,
  Settings,
  FieldError,
  Parameter,
  Bound,
  Bar,
  Sample,
  Chart,
  Outcome,
  Computed,
  TestOutcome,
  TestReply,
  TestSide,
  Tick,
};
import { MODES, TEST_SIDES, TESTS } from "../generated/dto";
import { serial } from "../backend/queue";
import { currentTab, withSettings } from "./tabs";
export { MODES, TEST_SIDES, TESTS };
export { DISTRIBUTIONS };

export const fieldErrorText = (error: FieldError) => errorText(error);

export const probabilityApi = {
  panel: () => call("probability_settings"),
  save: (panel: Panel) => call("probability_save", { panel }),
  compute: (settings: Settings, target: string | null = null) =>
    call("probability_compute", { settings, target }),
  nudge: (settings: Settings, bound: BoundKey, up: boolean) =>
    call("probability_nudge", { settings, bound, up }),
  test: (test: TestSettings) => call("probability_test", { test }),
};

// Tilstand.

export const [panel, setPanel] = createSignal<Panel>();
/** Valgene i fanen som vises. */
export const settings = (): Settings | undefined => {
  const p = panel();
  return p ? currentTab(p).settings : undefined;
};
/** Hvilken del og visning som er åpen; lagres ikke i dokumentet. */
export const [section, setSection] = createSignal<"distributions" | "tests">("distributions");
export const [view, setView] = createSignal<"chart" | "table">("chart");

/** Nøklene i fast rekkefølge, så like innstillinger gir lik tekst. */
const canonical = (value: unknown): string =>
  JSON.stringify(value, (_, v) =>
    v && typeof v === "object" && !Array.isArray(v)
      ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : 1)))
      : v,
  );

/** Endringer som er vist, men ikke lagret ennå (en glider som dras). */
let previewing = false;
let saving = 0;
const saves = serial();

/** Hent fanene fra dokumentet, f.eks. etter angring eller åpning. */
export async function load() {
  if (saving > 0 || previewing) return;
  try {
    const stored = await probabilityApi.panel();
    // oxlint-disable-next-line typescript/no-unnecessary-condition -- `previewing` kan være satt under `await`
    if (saving > 0 || previewing) return;
    if (canonical(stored) !== canonical(panel())) setPanel(stored);
  } catch (reason) {
    fail(reason);
  }
}

/** Vis endringen i fanen som vises, uten å lagre den ennå. */
export function preview(next: Settings) {
  const p = panel();
  if (!p) return;
  previewing = true;
  setPanel(withSettings(p, next));
}

/** Vis og lagre endringen i fanen som vises. */
export function commit(next: Settings) {
  const p = panel();
  if (p) void commitPanel(withSettings(p, next));
}

/** Vis og lagre fanene. Lagringene sendes i rekkefølge. En fane uten valg (den som står igjen
 * når den eneste deloppgaven er slettet) får standardvalgene fra Rust, så den hentes på nytt. */
export function commitPanel(next: Panel): Promise<void> {
  previewing = false;
  // oxlint-disable-next-line typescript/no-unnecessary-condition -- fanen kan mangle valg, se over
  const fresh = next.tabs.some((tab) => !tab.settings);
  setPanel(next);
  saving += 1;
  return saves(async () => {
    try {
      const changed = await probabilityApi.save(next);
      saving -= 1;
      if (changed) await refresh();
      if (fresh) await load();
    } catch (reason) {
      saving -= 1;
      fail(reason);
      await load();
    }
  });
}

/** Lagre det som vises, hvis en glider ble sluppet uten å melde fra om en endring. */
export function settle() {
  const shown = settings();
  if (previewing && shown) commit(shown);
}

export function setParameter(s: Settings, key: string, text: string): Settings {
  const own = { ...s.params[s.distribution], [key]: text };
  return { ...s, params: { ...s.params, [s.distribution]: own } };
}

onPendingEdits(saves.settled);
onNewDocument(() => {
  previewing = false;
  setPanel(undefined);
});

// Fanene i sannsynlighetspanelet (D346): én tilstand per deloppgave. Rene funksjoner på panelets
// tilstand; Rust sjekker fanene når de lagres (`Panel::check`) og eier dokumentet.
import type { Panel, Settings, Tab } from "../generated/dto";

/** En slettet fane og plassen den hadde, så «Angre» kan legge den tilbake. */
export interface Removed {
  index: number;
  tab: Tab;
  /** Fanen som ble vist etterpå, når den slettede var den eneste. */
  fresh: boolean;
}

/** Fanen som vises. */
export const currentTab = (p: Panel): Tab =>
  p.tabs.find((tab) => tab.letter === p.selected) ?? p.tabs[0];

/** Bokstavene fanene har, i rekkefølge (`""` for fanen uten deloppgave). */
export const tabLetters = (p: Panel): string[] => p.tabs.map((tab) => tab.letter);

/** Panelet med nye innstillinger i fanen som vises. */
export function withSettings(p: Panel, settings: Settings): Panel {
  const at = currentTab(p);
  return { ...p, tabs: p.tabs.map((tab) => (tab === at ? { ...tab, settings } : tab)) };
}

/** Fanen som vises, får bokstaven `letter` («Gjør til deloppgave», eller ny bokstav fra ▾). `""`
 * er «Ingen deloppgave», som bare finnes når fanen er den eneste. */
export function relabel(p: Panel, letter: string): Panel {
  if (letter === "" && p.tabs.length > 1) return p;
  if (p.tabs.some((tab) => tab.letter === letter)) return p;
  const at = currentTab(p);
  return {
    selected: letter,
    tabs: p.tabs.map((tab) => (tab === at ? { ...tab, letter } : tab)),
  };
}

/** En ny fane med bokstaven `letter` («+»), etter de andre, og den vises. Den begynner med det
 * fanen som vises har, så neste deloppgave i samme oppgave kan bygge på den (agentens forslag). */
export function add(p: Panel, letter: string): Panel {
  if (letter === "" || p.tabs.some((tab) => tab.letter === letter)) return p;
  const settings = structuredClone(currentTab(p).settings);
  return { selected: letter, tabs: [...p.tabs, { letter, settings }] };
}

/** Vis fanen med bokstaven `letter`. */
export const select = (p: Panel, letter: string): Panel =>
  p.tabs.some((tab) => tab.letter === letter) ? { ...p, selected: letter } : p;

/**
 * «Slett deloppgaven»: fanen som vises, tas ut, og naboen vises (den til venstre, ellers den til
 * høyre). Var den den eneste, står det igjen en fane uten deloppgave med panelets standardvalg; de
 * fylles inn av Rust ved lagring (`fresh`).
 */
export function remove(p: Panel): { panel: Panel; removed: Removed } {
  const index = Math.max(
    0,
    p.tabs.findIndex((tab) => tab.letter === p.selected),
  );
  const tab = p.tabs[index];
  const rest = p.tabs.filter((_, i) => i !== index);
  if (rest.length === 0) {
    const panel = { selected: "", tabs: [{ letter: "" } as Tab] };
    return { panel, removed: { index, tab, fresh: true } };
  }
  const shown = rest[Math.max(0, index - 1)];
  return { panel: { selected: shown.letter, tabs: rest }, removed: { index, tab, fresh: false } };
}

/** «Angre» etter sletting: fanen kommer tilbake på plassen den hadde og vises. Har en annen fane
 * fått bokstaven i mellomtiden, gjør angringen ingenting (`undefined`). */
export function restore(p: Panel, removed: Removed): Panel | undefined {
  const { tab } = removed;
  if (p.tabs.some((other) => other.letter === tab.letter)) return undefined;
  // Fanen uten deloppgave som slettingen etterlot, går ut igjen.
  const lone = p.tabs.length === 1 && p.tabs[0].letter === "";
  const tabs = lone ? [] : [...p.tabs];
  if (!lone && tab.letter === "") return undefined;
  tabs.splice(Math.min(removed.index, tabs.length), 0, tab);
  return { selected: tab.letter, tabs };
}

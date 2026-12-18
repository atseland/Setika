// Verktøyhodet (2D og 3D) og «Alle verktøy»: hvilke verktøy som står hvor, og hva som huskes.
// Selve verktøyene ligger i Rust; her er bare oppstillingen og valget som huskes (se state/choices.ts).
import {
  mathGroups,
  operationId,
  modes,
  operationOf,
  operationTitle,
  operationIcon,
  setPendingOperation,
} from "./workTools";
import { graphicsShown, toggleGraphics } from "../state/layout";
import { createSignal } from "solid-js";
import { chosenVariants, recentTools, setChosenVariants, setRecentTools } from "../state/choices";
import { PREFIX, toolTitle, usableTools } from "./customTools";
import type { ToolId } from "../generated/contract";
import { iconOr } from "../components/common/Icon";
import { onSurfaceChange } from "../state/documentScope";
import { t, type Key } from "../i18n";
import { app, PRESETS, setTool, type AppId, type ToolGroup } from "../state/layout";

/** En seksjon inne i en variantmeny (f.eks. Linjer + Konstruksjoner under «Linje»). */
export interface CoreSection {
  title: Key;
  tools: ToolId[];
}

/** En verktøygruppe i verktøyhodet. Det første verktøyet er standardvarianten. */
export interface CoreTool {
  label: Key;
  /** Flate varianter, eller tom når `sections` brukes. */
  tools: ToolId[];
  /** Grupperte varianter med skillelinje og overskrift i menyen. */
  sections?: CoreSection[];
}

/** Alle verktøy-id-er i en gruppe, i rekkefølge. */
export const coreTools = (core: CoreTool): ToolId[] =>
  core.sections ? core.sections.flatMap((s) => s.tools) : core.tools;

/**
 * 2D-gruppene i verktøyhodet, med hurtigtast 1–6 i denne rekkefølgen (D344): Flytt, så
 * geometrigruppene, og Mål sist. `toolbarGroups` samler gruppene mellom Flytt og Mål i «Konstruer»
 * når linja er smal.
 */
export const CORE_2D: readonly CoreTool[] = [
  { label: "tool.move", tools: ["move"] },
  { label: "tool.point", tools: ["point", "intersect", "midpoint", "pointOnObject"] },
  {
    label: "tool.line",
    tools: [],
    sections: [
      { title: "group.lines", tools: ["segment", "line", "ray", "segmentFixed"] },
      {
        title: "group.constructions",
        tools: ["perpendicular", "parallel", "perpBisector", "angleBisector", "tangents"],
      },
    ],
  },
  { label: "tool.vector", tools: ["vector", "unitVector", "projection", "pointVector"] },
  {
    label: "work.shape",
    tools: [],
    sections: [
      { title: "group.shapes", tools: ["polygon", "regularPolygon"] },
      { title: "group.circles", tools: ["circle", "circleRadius", "circle3", "compass"] },
      { title: "group.conics", tools: ["ellipse", "hyperbola", "parabola", "conic5"] },
    ],
  },
  { label: "toolcolumn.measure", tools: ["angle", "distance", "area", "slope"] },
];

/** 3D-gruppene i verktøyhodet, med hurtigtast 1–7 i denne rekkefølgen; Mål sist, som i 2D. */
export const CORE_3D: readonly CoreTool[] = [
  { label: "tool.move", tools: ["move"] },
  { label: "tool.point", tools: ["point", "intersect"] },
  { label: "tool.line", tools: ["line"] },
  { label: "tool.vector", tools: ["crossProduct", "pointVector"] },
  { label: "toolcolumn.plane", tools: ["plane"] },
  { label: "toolcolumn.solid", tools: ["sphere", "prism", "pyramid"] },
  { label: "toolcolumn.measure", tools: ["distance", "volume"] },
];

/** Delappene med verktøyhode øverst i grafikkortet (2D og 3D). */
export const HEADER_APPS: readonly AppId[] = ["cas", "threeD"];
export const hasToolHeader = (on: AppId = app()) => HEADER_APPS.includes(on);

/** Verktøygruppene i hodet for delappen `on`. */
export const coreOfApp = (on: AppId = app()): readonly CoreTool[] =>
  on === "cas" ? CORE_2D : on === "threeD" ? CORE_3D : [];

/** Verktøygruppene en delapp har (`PRESETS` i state/layout.ts), til «Alle verktøy» og sist brukt. */
export const groupsOf = (on: AppId = app()): readonly ToolGroup[] => PRESETS[on].tools;

const MAX_RECENT = 8;

/** «Alle verktøy» er åpent (verktøyhodet i 2D og 3D åpner det samme vinduet).
 * `ownedWrite`: vinduet setter den tilbake i sin egen opprydding (ellers en dev-feil i Solid 2). */
export const [allToolsOpen, setAllToolsOpen] = createSignal(false, { ownedWrite: true });
// Verktøylistene er ulike i 2D og 3D, så vinduet lukkes når flaten byttes.
onSurfaceChange(() => setAllToolsOpen(false));

/** Ikonet til et verktøy; et av brukerens egne har det ikonet brukeren valgte. */
export function displayTitle(id: string) {
  const op = operationOf(id);
  return op ? operationTitle(op) : toolTitle(id);
}
export function iconFor(id: string): string {
  const op = operationOf(id);
  if (op) return operationIcon(op);
  if (!id.startsWith(PREFIX)) return id;
  const own = usableTools().find((x) => x.name === id.slice(PREFIX.length));
  return iconOr(own?.icon ?? "", "tools");
}

/** Verktøyet gruppeknappen starter: varianten som sist ble valgt, ellers standardvarianten. */
export const variantOf = (core: CoreTool): ToolId => {
  const all = coreTools(core);
  return lastChosen(all) ?? all[0];
};

/**
 * Det av `tools` som sist ble valgt. Søket går bakfra i historikken, fordi samme verktøy kan høre
 * til ulike grupper i 2D og 3D (Linje), så lista kan ha flere fra samme gruppe.
 */
export function lastChosen<T extends string>(tools: readonly T[]): T | undefined {
  return [...chosenVariants()]
    .reverse()
    .find((id): id is T => (tools as readonly string[]).includes(id));
}

/** Gruppen verktøyet `id` hører til i gjeldende (eller angitt) delapp. */
export const coreOf = (id: string, on: AppId = app()): CoreTool | undefined =>
  coreOfApp(on).find((c) => (coreTools(c) as string[]).includes(id));

/** Alle verktøy en delapp har; de brukeren har laget kommer sist (i 2D). */
export function toolsOf(on: AppId = app()): string[] {
  const own = groupsOf(on).flatMap((group) => group.tools) as string[];
  if (hasToolHeader(on))
    own.push(...mathGroups(on === "threeD").flatMap((g) => g.tools), operationId("protocol"));
  // Regresjon står i halen av linja i 2D, ikke i en gruppe, men er et verktøy i delappen (D344).
  if (on === "cas") own.push(operationId("regression"));
  return on === "cas" ? [...own, ...usableTools().map((tool) => PREFIX + tool.name)] : own;
}

/** Verktøy som er en handling i et panel (som «Bytt» i CAS), ikke en modus i grafikken. */
const toolActions = new Map<string, () => void>();

/**
 * Når verktøyet `id` velges, kjøres `run` i stedet, og «Flytt» blir valgt. Gir tilbake det som
 * fjerner handlingen; uten den blir `id` valgt som et vanlig verktøy.
 */
export function onToolAction(id: string, run: () => void): () => void {
  toolActions.set(id, run);
  return () => {
    if (toolActions.get(id) === run) toolActions.delete(id);
  };
}

/**
 * Velg et verktøy fra verktøyhodet, hurtigtasten eller «Alle verktøy»; det huskes som sist brukt.
 * `remember: false` lar gruppeknappene være: panelknappene i halen (Verditabell, Regresjon, Steg
 * for steg) skal ikke gjøre Graf-knappen til en panelknapp, men et valg i Graf-menyen skal.
 */
export function selectTool(id: string, runAction?: () => void, { remember = true } = {}) {
  const action = runAction ?? toolActions.get(id);
  setPendingOperation(undefined);
  if (!action && operationOf(id)) return;
  if (!action && id !== "move" && app() === "cas" && !graphicsShown()) toggleGraphics();
  setTool(action ? "move" : id);
  action?.();
  if (id === "move") return;
  // Valget huskes for gruppeknappene: én variant per geometrigruppe, og det nyeste sist, så en
  // gruppe i linja som spenner over flere (Figur, Konstruer, Algebra) viser det siste.
  const core = coreOf(id);
  const same: string[] = core ? coreTools(core) : [id];
  if (remember) setChosenVariants([...chosenVariants().filter((v) => !same.includes(v)), id]);
  setRecentTools([id, ...recentTools().filter((r) => r !== id)].slice(0, MAX_RECENT));
}

/** Sist brukte verktøy som finnes i delappen, det nyeste først. */
export const recent = (): string[] => recentTools().filter((id) => toolsOf().includes(id));

/** Ekstra søkeord (skoleord/aliaser) fra språkfilen, på formen `id:ord1 ord2|id2:ord`. */
function aliasesOf(id: string): string {
  const raw = t("tools.aliases");
  for (const part of raw.split("|")) {
    const sep = part.lastIndexOf(":");
    if (sep > 0 && part.slice(0, sep) === id) return part.slice(sep + 1);
  }
  return "";
}

/** Om verktøyet `id` treffer søketeksten `query` (navn eller vanlige skoleord). */
export function toolMatches(id: string, query: string): boolean {
  if (!query) return true;
  if (
    displayTitle(id).toLocaleLowerCase().includes(query) ||
    modes.some(
      (m) =>
        operationId(m) === id &&
        t(`cas.mode.${m}` as Key)
          .toLocaleLowerCase()
          .includes(query),
    )
  )
    return true;
  return aliasesOf(id).toLocaleLowerCase().includes(query);
}

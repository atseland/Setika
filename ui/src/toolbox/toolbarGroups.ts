// Gruppene i verktøylinja for hele arbeidsflaten, på hvert nivå linja kan stå i (`ToolColumn`).
import type { Key } from "../i18n";
import { chosenVariants } from "../state/choices";
import { coreOfApp, groupsOf, variantOf, type CoreTool } from "./geometryTools";
import { mathGroups, operationId } from "./workTools";

/** Fargefamilien til gruppen: ikonfarge, skillestreker og fargen i menyen. */
export type Family = "move" | "algebra" | "graph" | "geometry";

export interface Group {
  label: Key;
  family: Family;
  sections: { title?: Key; tools: string[] }[];
  /** Verktøyet knappen velger før et annet verktøy i gruppen er valgt; ellers det første. */
  fallback?: string;
  core?: CoreTool;
  /** En gruppe som bare er én handling: knappen gjør den, uten meny. */
  single?: string;
  shortcut?: number;
}

/** Alle verktøyene i gruppen, i rekkefølge. */
export const groupTools = (group: Group) => group.sections.flatMap((s) => s.tools);

/**
 * Verktøyet gruppeknappen velger: det som sist ble valgt i gruppen (fra linja, menyen, «Alle
 * verktøy» eller en CAS-rad), ellers `fallback` eller det første. En gruppe kan spenne over flere
 * geometrigrupper (Figur, Konstruer), så det nyeste valget vinner.
 */
export function groupChoice(group: Group): string {
  if (group.single) return group.single;
  if (group.core) return variantOf(group.core);
  const tools = groupTools(group);
  return (
    [...chosenVariants()].reverse().find((id) => tools.includes(id)) ?? group.fallback ?? tools[0]
  );
}

/** Det høyeste nivået: bred linje med geometrigruppene. */
export const WIDEST = 2;

/**
 * Gruppene i verktøylinja på nivå `level` (velges ved måling i `ToolColumn`): 2 er bred med
 * geometrigruppene, 1 og 0 er kompakte (Konstruer i stedet for geometrigruppene; 0 har ikonet over
 * teksten). Alle nivåer har alle verktøyene i linja.
 */
export function groups(space: boolean, level: number): Group[] {
  const compact = level <= 1;
  const cores = coreOfApp(space ? "threeD" : "cas");
  const geo = (i: number): Group => {
    const core = cores[i];
    return {
      label: core.label,
      family: i === 0 ? "move" : "geometry",
      sections: core.sections ?? [{ tools: core.tools }],
      core,
      shortcut: i + 1,
    };
  };
  const [algebra, solve, calculus, graph] = mathGroups(space);

  // Eksakt og Numerisk har egne knapper på CAS-radene (T11), så linja har dem ikke.
  const onRows = new Set([operationId("exact"), operationId("numeric")]);
  const out: Group[] = [
    geo(0),
    {
      label: "work.algebra",
      family: "algebra",
      sections: [{ tools: algebra.tools.filter((id) => !onRows.has(id)) }],
      fallback: operationId("simplify"),
    },
    {
      label: "cas.mode.solve",
      family: "algebra",
      sections: [{ tools: solve.tools }],
      single: solve.tools[0],
    },
    {
      label: "work.calculus",
      family: "algebra",
      sections: [{ tools: calculus.tools }],
      fallback: operationId("derivative"),
    },
  ];
  if (!space)
    out.push({ label: "work.graph", family: "graph", sections: [{ tools: graph.tools }] });
  const categories = groupsOf(space ? "threeD" : "cas");
  if (compact)
    out.push({
      label: "work.construct",
      family: "geometry",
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
      family: "geometry",
      sections: categories.filter((g) =>
        ["group.shapes", "group.circles", "group.conics"].includes(g.title),
      ),
    });
  if (space)
    out.push({
      label: "toolcolumn.measure",
      family: "geometry",
      sections: [{ tools: ["distance", "volume"] }],
    });
  else out.push(geo(5));
  return out;
}

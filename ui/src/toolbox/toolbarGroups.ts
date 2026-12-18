// Gruppene i verktøylinja for hele arbeidsflaten, i begge formene linja kan ha (`ToolColumn`, D344).
import type { Key } from "../i18n";
import { coreOfApp, coreTools, lastChosen, variantOf, type CoreTool } from "./geometryTools";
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
 * verktøy» eller en CAS-rad), ellers `fallback` eller det første. «Konstruer» spenner over flere
 * geometrigrupper, så det nyeste valget vinner.
 */
export function groupChoice(group: Group): string {
  if (group.single) return group.single;
  if (group.core) return variantOf(group.core);
  const tools = groupTools(group);
  return lastChosen(tools) ?? group.fallback ?? tools[0];
}

/** Full form: hver geometrigruppe for seg, ikonet over navnet. 0 er kompakt form. */
export const WIDEST = 1;

/**
 * Gruppene i verktøylinja (D344): Flytt | geometrigruppene og Mål | Graf (i planet) | Løs,
 * Algebra, Kalkulus. I kompakt form (`level` 0, valgt ved måling i `ToolColumn`) samles
 * geometrigruppene mellom Flytt og Mål i «Konstruer», med hver gruppe som en seksjon i menyen.
 */
export function groups(space: boolean, level: number): Group[] {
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
  const last = cores.length - 1;
  const building = cores.slice(1, last);
  const [algebra, solve, calculus, graph] = mathGroups(space);
  const out: Group[] = [geo(0)];
  if (level >= WIDEST) out.push(...building.map((_, i) => geo(i + 1)));
  else
    out.push({
      label: "work.construct",
      family: "geometry",
      sections: building.map((core) => ({ title: core.label, tools: coreTools(core) })),
    });
  out.push(geo(last));
  if (!space)
    out.push({ label: "work.graph", family: "graph", sections: [{ tools: graph.tools }] });
  out.push(
    {
      label: "cas.mode.solve",
      family: "algebra",
      sections: [{ tools: solve.tools }],
      single: solve.tools[0],
    },
    { label: "work.algebra", family: "algebra", sections: [{ tools: algebra.tools }] },
    {
      label: "work.calculus",
      family: "algebra",
      sections: [{ tools: calculus.tools }],
      fallback: operationId("derivative"),
    },
  );
  return out;
}

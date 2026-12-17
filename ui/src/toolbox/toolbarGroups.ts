// Gruppene i verktøylinja for hele arbeidsflaten, på hvert nivå linja kan stå i (`ToolColumn`).
import type { Key } from "../i18n";
import { coreOfApp, groupsOf, type CoreTool } from "./geometryTools";
import { mathGroups } from "./workTools";

export interface Group {
  label: Key;
  icon: string;
  sections: { title?: Key; tools: string[] }[];
  core?: CoreTool;
  /** En gruppe som bare er én handling: knappen gjør den, uten meny. */
  single?: string;
  shortcut?: number;
}
/**
 * Gruppene i verktøylinja på nivå `level` (velges ved måling i `ToolColumn`): 3 gir Derivert og
 * Integral egne knapper og «Grense …» i Algebra-menyen, 2 samler analysen i Analyse ▾, 1 og 0 er
 * kompakte (Konstruer ▾ i stedet for geometrigruppene). Alle nivåer har alle verktøyene.
 */
export function groups(space: boolean, level: number): Group[] {
  const compact = level <= 1;
  const split = level === 3;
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
  if (split)
    out.push(
      solo(derivative, "analyze.derivative", "analysis"),
      solo(integral, "cas.mode.integral", "integral"),
    );
  else out.push({ label: "work.analysis", icon: "analysis", sections: [{ tools: math[2].tools }] });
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

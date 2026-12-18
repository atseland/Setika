// Gruppene i verktøylinja i begge former (B3, T14, T22, D344): ingen verktøy forsvinner når linja
// bytter form, og gruppeknappen velger det som sist ble valgt i gruppen.
import { describe, expect, it, vi } from "vitest";

// Uten nettleser: motoren og dokumenttilstanden trengs ikke for å bygge gruppene.
vi.mock("../src/backend/api", () => ({ api: {} }));
vi.mock("../src/backend/queue", () => ({ newest: () => () => {}, serial: () => () => {} }));
vi.mock("../src/backend/customToolsApi", () => ({ customToolsApi: {} }));
vi.mock("../src/state/index", () => ({}));
const { groupChoice, groups, WIDEST } = await import("../src/toolbox/toolbarGroups");
const { mathGroups, operationId } = await import("../src/toolbox/workTools");
const { setChosenVariants } = await import("../src/state/choices");

const levels = [0, WIDEST];
const tools = (space: boolean, level: number) =>
  groups(space, level).flatMap((g) => g.sections.flatMap((s) => s.tools));
const group = (space: boolean, level: number, label: string) => {
  const found = groups(space, level).find((g) => g.label === label);
  if (!found) throw new Error(`${label} mangler på nivå ${level}`);
  return found;
};
const ops = (...names: Parameters<typeof operationId>[0][]) => names.map(operationId);

describe("verktøylinjas grupper", () => {
  for (const space of [false, true]) {
    const where = space ? "3D" : "2D";

    it(`${where}: Flytt først og Løs, Algebra, Kalkulus sist; Kalkulus har Grense, Derivert og Integral`, () => {
      for (const level of levels) {
        const labels = groups(space, level).map((g) => g.label);
        expect(labels[0]).toBe("tool.move");
        expect(labels.slice(-3), `nivå ${level}`).toEqual([
          "cas.mode.solve",
          "work.algebra",
          "work.calculus",
        ]);
        expect(group(space, level, "work.calculus").sections).toEqual([
          { tools: ops("limit", "derivative", "integral") },
        ]);
        expect(labels).not.toContain("work.analysis");
      }
    });

    it(`${where}: Algebra-menyen har ikke Eksakt, Numerisk, Behold eller analyse (T11, T13, T14)`, () => {
      for (const level of levels)
        expect(group(space, level, "work.algebra").sections).toEqual([
          { tools: ops("simplify", "factor", "expand", "substitute") },
        ]);
    });

    it(`${where}: bare Løs er en knapp uten meny`, () => {
      for (const level of levels) {
        const singles = groups(space, level).filter((g) => g.single);
        expect(singles.map((g) => g.label)).toEqual(["cas.mode.solve"]);
      }
    });

    it(`${where}: hvert nivå har alle verktøyene fra regnegruppene utenom Eksakt og Numerisk`, () => {
      const all = mathGroups(space)
        .flatMap((g) => g.tools)
        .filter((id) => !ops("exact", "numeric").includes(id));
      for (const level of levels) expect(tools(space, level)).toEqual(expect.arrayContaining(all));
    });

    it(`${where}: full form har geometrigruppene, kompakt form Konstruer; Mål står for seg i begge`, () => {
      const full = groups(space, WIDEST).map((g) => g.label);
      const compact = groups(space, 0).map((g) => g.label);
      expect(full).not.toContain("work.construct");
      expect(compact.slice(0, 3)).toEqual(["tool.move", "work.construct", "toolcolumn.measure"]);
      // Konstruer har gruppene mellom Flytt og Mål som seksjoner med gruppenavnet som overskrift.
      const construct = group(space, 0, "work.construct").sections.map((s) => s.title);
      expect(construct).toEqual(full.slice(1, construct.length + 1));
      expect(full[construct.length + 1]).toBe("toolcolumn.measure");
    });
  }

  it("gruppeknappen velger Forenkle og Derivert først, så det som sist ble valgt i gruppen", () => {
    setChosenVariants([]);
    const algebra = group(false, WIDEST, "work.algebra");
    const calculus = group(false, WIDEST, "work.calculus");
    const shape = group(false, WIDEST, "work.shape");
    expect(groupChoice(algebra)).toBe(operationId("simplify"));
    expect(groupChoice(calculus)).toBe(operationId("derivative"));
    expect(groupChoice(shape)).toBe("polygon");
    // Figur spenner over Mangekant og Sirkel: det nyeste valget vinner.
    setChosenVariants(["circle", "regularPolygon", operationId("factor")]);
    expect(groupChoice(shape)).toBe("regularPolygon");
    expect(groupChoice(algebra)).toBe(operationId("factor"));
    expect(groupChoice(calculus)).toBe(operationId("derivative"));
    setChosenVariants(["regularPolygon", "circle"]);
    expect(groupChoice(shape)).toBe("circle");
    setChosenVariants([]);
  });

  it("2D har D344-rekkefølgen, og Graf har Tangent og Vendepunkt, men ikke Regresjon", () => {
    expect(groups(false, WIDEST).map((g) => g.label)).toEqual([
      "tool.move",
      "tool.point",
      "tool.line",
      "tool.vector",
      "work.shape",
      "toolcolumn.measure",
      "work.graph",
      "cas.mode.solve",
      "work.algebra",
      "work.calculus",
    ]);
    expect(group(false, WIDEST, "work.graph").sections).toEqual([
      {
        tools: [
          ...ops("roots", "extrema", "inflection", "intersections"),
          "graphTangent",
          operationId("table"),
        ],
      },
    ]);
    expect(groups(true, WIDEST).map((g) => g.label)).not.toContain("work.graph");
  });

  // F2: Linjestykke i 2D, så Linje i 3D (der Linje-gruppen bare har Linje, så valget fjerner ikke
  // Linjestykke fra historikken). Tilbake i 2D er Linje det siste valget.
  it("kjernegruppene velger også det som sist ble valgt, ikke en fast rekkefølge", () => {
    const line = group(false, WIDEST, "tool.line");
    setChosenVariants(["segment", "line"]);
    expect(groupChoice(line)).toBe("line");
    setChosenVariants(["line", "segment"]);
    expect(groupChoice(line)).toBe("segment");
    setChosenVariants([]);
  });
});

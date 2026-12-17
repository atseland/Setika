// Gruppene i verktøylinja på hvert nivå (B3): ingen verktøy forsvinner når linja bytter form.
import { describe, expect, it, vi } from "vitest";

// Uten nettleser: motoren og dokumenttilstanden trengs ikke for å bygge gruppene.
vi.mock("../src/backend/api", () => ({ api: {} }));
vi.mock("../src/backend/queue", () => ({ newest: () => () => {}, serial: () => () => {} }));
vi.mock("../src/backend/customToolsApi", () => ({ customToolsApi: {} }));
vi.mock("../src/state/index", () => ({}));
const { groups } = await import("../src/toolbox/toolbarGroups");
const { mathGroups } = await import("../src/toolbox/workTools");

const tools = (space: boolean, level: number) =>
  groups(space, level).flatMap((g) => g.sections.flatMap((s) => s.tools));

describe("verktøylinjas grupper", () => {
  for (const space of [false, true]) {
    const analysis = mathGroups(space)[2].tools;
    const where = space ? "3D" : "2D";

    it(`${where}: hvert nivå har alle analyseverktøyene, Grense med`, () => {
      for (const level of [0, 1, 2, 3])
        expect(tools(space, level)).toEqual(expect.arrayContaining(analysis));
    });

    it(`${where}: bare nivå 3 har Derivert og Integral som egne knapper`, () => {
      for (const level of [0, 1, 2, 3]) {
        const singles = groups(space, level).flatMap((g) => (g.single ? [g.single] : []));
        expect(singles.includes(analysis[0]), `nivå ${level}`).toBe(level === 3);
        const menu = groups(space, level).find((g) => g.label === "work.analysis");
        expect(menu?.sections[0].tools ?? [], `nivå ${level}`).toEqual(level === 3 ? [] : analysis);
      }
    });

    it(`${where}: nivå 2 og 3 har geometrigruppene, 0 og 1 Konstruer`, () => {
      for (const level of [0, 1, 2, 3]) {
        const labels = groups(space, level).map((g) => g.label);
        expect(labels.includes("work.construct"), `nivå ${level}`).toBe(level <= 1);
        expect(groups(space, level).filter((g) => g.core).length > 2, `nivå ${level}`).toBe(
          level >= 2,
        );
      }
    });
  }
});

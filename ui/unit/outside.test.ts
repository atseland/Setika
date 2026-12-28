// Hvilke objekter grafikken følger med på (`state/outside.ts`, #53).
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CasRow, ObjectDto } from "../src/backend/api";

// Node får Solids serverbygg, som ikke følger signalene; testen trenger det reaktive.
vi.mock("solid-js", () => import("../node_modules/solid-js/dist/solid.js"));

const row = (object: number | undefined, input: string, owns?: number[]) =>
  ({ object, input, owns }) as unknown as CasRow;
const objects = [
  { id: 1, kind: "function" },
  { id: 2, kind: "function" },
  { id: 3, kind: "point" },
  { id: 4, kind: "point" },
] as unknown as ObjectDto[];

describe("followRows", () => {
  let outside: typeof import("../src/state/outside");
  let flush: () => void;
  const follow = (where: string, ...rows: CasRow[]) => outside.followRows(where, rows, objects);
  const watched = () => (flush(), outside.watched());

  beforeEach(async () => {
    vi.resetModules();
    ({ flush } = await import("solid-js"));
    outside = await import("../src/state/outside");
    follow("a");
  });

  it("følger nye og omskrevne objekter, ikke det som sto der fra før", () => {
    follow("fil", row(1, "f"));
    expect(watched()).toEqual([]);
    follow("fil", row(1, "f"), row(2, "g"));
    expect(watched()).toEqual([2]);
    follow("fil", row(1, "f + 1"), row(2, "g"));
    expect(watched()).toEqual([2, 1]);
  });

  it("slutter når objektet er sett eller lukket, til inntastingen endres", () => {
    follow("a", row(1, "f"), row(2, "g"));
    outside.sawInView([1]);
    outside.dismiss([2]);
    follow("a", row(1, "f"), row(2, "g"));
    expect(watched()).toEqual([]);
    follow("a", row(1, "f"), row(2, "g + 1"));
    expect(watched()).toEqual([2]);
  });

  it("regner ikke et objekt som er slettet og angret, som nytt", () => {
    follow("a", row(1, "f"));
    outside.dismiss([1]);
    follow("a");
    follow("a", row(1, "f"));
    expect(watched()).toEqual([]);
  });

  it("regner ikke rader som endres mens noe dras, som omskrevet", () => {
    follow("a", row(3, "A = (0, 1)"));
    outside.sawInView([3]);
    outside.followRows("a", [row(3, "A = (0, 2)")], objects, true);
    follow("a", row(3, "A = (0, 2)"));
    expect(watched()).toEqual([]);
  });

  it("følger en ny rad også mens noe animeres, men ikke nye tall og punkter i gamle rader", () => {
    const during = (...rows: CasRow[]) => outside.followRows("a", rows, objects, true);
    follow("a", row(3, "A = (0, 1)", [3]), row(undefined, "Nullpunkt(f)"));
    outside.sawInView([3]);
    during(row(3, "A = (0, 2)", [3, 4]), row(undefined, "Nullpunkt(f)"));
    during(row(3, "A = (0, 3)", [3, 4]), row(2, "Nullpunkt(f)"));
    expect(watched()).toEqual([]);
    during(row(3, "A = (0, 4)", [3, 4]), row(2, "Nullpunkt(f)"), row(1, "g"));
    expect(watched()).toEqual([1]);
    during(row(3, "A = (0, 5)", [3, 4]), row(2, "Nullpunkt(f)"), row(1, "g"));
    follow("a", row(3, "A = (0, 5)", [3, 4]), row(2, "Nullpunkt(f)"), row(1, "g"));
    expect(watched()).toEqual([1]);
  });

  it("tømmes når radene kommer fra et annet sted", () => {
    follow("a", row(1, "f"));
    follow("b", row(2, "g"));
    expect(watched()).toEqual([]);
  });

  it("tar med alle punktene raden gir, men ikke det av annet slag", () => {
    follow("a", row(3, "A, B", [3, 4, 1]), row(undefined, "1 + 1"));
    expect(watched()).toEqual([3, 4]);
  });
});

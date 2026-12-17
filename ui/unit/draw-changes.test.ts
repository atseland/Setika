// Tegnelisten som endringer i grensesnittet (src/graphics/drawChanges.ts `nextDraw`). Motorens
// side og differensialtesten står i crates/setika-api/src/render/draw_since.
import { describe, expect, it } from "vitest";
import type { DrawItem, GraphicsFrame } from "../src/generated/dto";
import { nextDraw } from "../src/graphics/drawChanges";

const point = (object: number, x: number) =>
  ({ type: "point", pos: [x, 0], object }) as unknown as DrawItem;
const frame = (
  stamp: string,
  items: DrawItem[],
  more: Partial<GraphicsFrame> = {},
): GraphicsFrame => ({ items, stamp, base: null, parts: null, pointerDecimals: 2, ...more });

const shown = frame("a", [point(1, 0), point(2, 0), point(3, 0)]);

describe("nextDraw", () => {
  it("setter lista sammen av det som vises og det som er endret", () => {
    const moved = point(2, 1);
    const reply = frame("b", [moved], {
      base: "a",
      parts: [
        { kind: "keep", start: 0, len: 1 },
        { kind: "new", len: 1 },
        { kind: "keep", start: 2, len: 1 },
      ],
    });
    const next = nextDraw(shown, reply);
    expect(next.kind).toBe("show");
    if (next.kind !== "show") return;
    expect(next.frame.items).toEqual([point(1, 0), moved, point(3, 0)]);
    expect(next.frame.stamp).toBe("b");
    expect(next.frame.parts).toBeNull();
  });

  it("henter hele lista når endringene gjelder en annen liste enn den som vises", () => {
    // En nyere tegning tok en eldres plass i køen: svaret bygger på en liste som aldri ble vist.
    const reply = frame("c", [point(2, 2)], {
      base: "b",
      parts: [
        { kind: "keep", start: 0, len: 1 },
        { kind: "new", len: 1 },
        { kind: "keep", start: 2, len: 1 },
      ],
    });
    expect(nextDraw(shown, reply)).toEqual({ kind: "whole" });
    expect(nextDraw(undefined, reply)).toEqual({ kind: "whole" });
  });

  it("henter hele lista når bitene ikke passer", () => {
    const outside = frame("b", [], { base: "a", parts: [{ kind: "keep", start: 2, len: 2 }] });
    const missing = frame("b", [], { base: "a", parts: [{ kind: "new", len: 1 }] });
    const left = frame("b", [point(4, 0)], { base: "a", parts: [] });
    for (const reply of [outside, missing, left]) expect(nextDraw(shown, reply).kind).toBe("whole");
  });

  it("viser hele lista som den er, og et svar den alt viser, gir ingenting nytt", () => {
    const whole = frame("d", [point(5, 0)]);
    expect(nextDraw(shown, whole)).toEqual({ kind: "show", frame: whole });
    const again = frame("a", [], { base: "z", parts: [] });
    expect(nextDraw(shown, again)).toEqual({ kind: "same" });
  });
});

// Zoom mot pekeren i 3D (E57, src/space/camera.ts `zoomToward`).
import { describe, expect, it } from "vitest";
import { HOME, screenAxes, zoomToward } from "../src/space/camera";

/** Stedet i midtplanet som står `offset` piksler fra midten av lerretet. */
function under(o: typeof HOME, offset: [number, number], unitsPerPx: number) {
  const { right, up } = screenAxes(o);
  return o.center.map((c, i) => c + (right[i] * offset[0] - up[i] * offset[1]) * unitsPerPx);
}

describe("zoomToward", () => {
  it("holder stedet under pekeren i ro", () => {
    const units = 0.02;
    const offset: [number, number] = [120, -80];
    const before = under(HOME, offset, units);
    const after = zoomToward(HOME, 2, offset, units);
    expect(after.half).toBeCloseTo(HOME.half / 2);
    // Enhetene per piksel følger `half`.
    const moved = under(after, offset, (units * after.half) / HOME.half);
    moved.forEach((v, i) => expect(v).toBeCloseTo(before[i], 12));
  });

  it("zoomer om midten uten peker", () => {
    const after = zoomToward(HOME, 2, undefined, 0.02);
    expect(after.center).toEqual(HOME.center);
    expect(after.half).toBeCloseTo(HOME.half / 2);
  });
});

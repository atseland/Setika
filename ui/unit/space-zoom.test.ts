// Zoom mot pekeren i 3D (E57, src/space/camera.ts `zoomToward`).
import { describe, expect, it, vi } from "vitest";
import { HOME, screenAxes, zoomToward } from "../src/space/camera";

vi.mock("../src/shared/a11y", () => ({ reducedMotion: () => false }));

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

describe("zoomAt", () => {
  it("holder stedet i ro også ved to hjulhendelser før neste bilde (G4)", async () => {
    const { flush } = await import("solid-js");
    const { zoomAt } = await import("../src/space/motion");
    const { orbit, restoreOrbit } = await import("../src/space/orbit");
    const { unitsPerPx } = await import("../src/space/camera");
    const size = { width: 800, height: 600 };
    restoreOrbit(HOME);
    flush();
    // Visningen er ikke tegnet på nytt mellom hendelsene: skalaen er den fra forrige bilde.
    const drawn = unitsPerPx(HOME, size.width, size.height);
    const view = { viewSize: () => size, unitsPerPx: () => drawn };
    const at: [number, number] = [520, 200];
    const offset: [number, number] = [at[0] - size.width / 2, at[1] - size.height / 2];
    const before = under(HOME, offset, drawn);
    zoomAt(view as never, 1.25, at);
    zoomAt(view as never, 1.25, at);
    flush();
    const after = orbit();
    expect(after.half).toBeCloseTo(HOME.half / 1.25 ** 2);
    const moved = under(after, offset, unitsPerPx(after, size.width, size.height));
    moved.forEach((v, i) => expect(v).toBeCloseTo(before[i], 9));
  });
});

describe("pan", () => {
  it("bygger på zoomen før den er tegnet, og flytter med skalaen etter den (E91)", async () => {
    const { flush } = await import("solid-js");
    const { pan, zoomAt } = await import("../src/space/motion");
    const { orbit, restoreOrbit } = await import("../src/space/orbit");
    const { unitsPerPx } = await import("../src/space/camera");
    const size = { width: 800, height: 600 };
    restoreOrbit(HOME);
    flush();
    // Visningen er ikke tegnet mellom hendelsene (klyp gir zoom og panorering samtidig).
    const drawn = unitsPerPx(HOME, size.width, size.height);
    const view = { viewSize: () => size, unitsPerPx: () => drawn };
    zoomAt(view as never, 2, [size.width / 2, size.height / 2]);
    pan(view as never, 100, 0);
    pan(view as never, 100, 0);
    flush();
    const after = orbit();
    expect(after.half).toBeCloseTo(HOME.half / 2);
    // To flytt på 100 piksler med skalaen etter zoomen: midten flytter 200 piksler i den skalaen.
    const units = unitsPerPx(after, size.width, size.height);
    const { right } = screenAxes(HOME);
    after.center.forEach((c, i) =>
      expect(c).toBeCloseTo(HOME.center[i] - right[i] * 200 * units, 9),
    );
  });
});

// Den loddrette aksen i diagrammene (src/sheet/chartAxis.ts, #78, #93).
import { describe, expect, it } from "vitest";
import { niceAxis, textWidth } from "../src/sheet/chartAxis";

describe("niceAxis (#78)", () => {
  it("velger runde steg i stedet for fire like deler av største verdi", () => {
    expect(niceAxis(0, 7).ticks).toEqual([0, 2, 4, 6, 8]);
    expect(niceAxis(0, 9.4).ticks).toEqual([0, 2, 4, 6, 8, 10]);
    expect(niceAxis(0, 15.3).ticks).toEqual([0, 5, 10, 15, 20]);
    expect(niceAxis(0, 9).ticks).toEqual([0, 2, 4, 6, 8, 10]);
    expect(niceAxis(0, 8).ticks).toEqual([0, 2, 4, 6, 8]);
  });
  it("rommer negative verdier og har 0 med", () => {
    const axis = niceAxis(-26.63, 3.07);
    expect(axis.low).toBeLessThanOrEqual(-26.63);
    expect(axis.high).toBeGreaterThanOrEqual(3.07);
    expect(axis.ticks).toContain(0);
    expect(niceAxis(-5, 0).ticks).toEqual([-5, -4, -3, -2, -1, 0]);
  });
  it("gir tall uten flyttallsrusk og fire til seks steg", () => {
    for (const high of [0.3, 0.07, 1.1, 3456789, 0.00042, 123.4]) {
      const { ticks, high: top } = niceAxis(0, high);
      expect(top).toBeGreaterThanOrEqual(high);
      expect(ticks.length - 1).toBeGreaterThanOrEqual(3);
      expect(ticks.length - 1).toBeLessThanOrEqual(6);
      for (const tick of ticks) expect(String(tick).length).toBeLessThan(10);
    }
    expect(niceAxis(0, 0.3).ticks).toEqual([0, 0.05, 0.1, 0.15, 0.2, 0.25, 0.3]);
  });
  it("tåler svært små og svært store tall (review av S3)", () => {
    const tiny = niceAxis(0, 1e-101);
    expect(tiny.high).toBeGreaterThanOrEqual(1e-101);
    expect(tiny.ticks.every((t) => Number.isFinite(t))).toBe(true);
    expect(tiny.ticks[1]).toBeGreaterThan(0);
    const huge = niceAxis(0, 1.6e308);
    expect(huge.ticks.every((t) => Number.isFinite(t))).toBe(true);
    expect(huge.high).toBeGreaterThanOrEqual(1.6e308);
  });
  it("har en akse også når alle verdiene er 0", () => {
    expect(niceAxis(0, 0)).toEqual({ low: 0, high: 1, ticks: [0, 0.2, 0.4, 0.6, 0.8, 1] });
  });
});

describe("textWidth (#93)", () => {
  it("vokser med tegnene og skriftstørrelsen", () => {
    expect(textWidth("-19.205", 22.4)).toBeGreaterThan(textWidth("19.205", 22.4));
    expect(textWidth("3500000", 22.4)).toBeGreaterThan(68);
  });
  it("er minst like bred som sifrene i Atkinson Hyperlegible Next og OpenDyslexic", () => {
    // Bredeste siffer: «0» med 0.648 em og 0.715 em (målt med fonttools).
    expect(textWidth("8000000000", 1)).toBeGreaterThanOrEqual(10 * 0.715);
  });
});

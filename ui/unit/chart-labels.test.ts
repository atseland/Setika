// Plasseringen av tallene i diagrammene (src/sheet/chartLabels.ts, «Vis verdier»).
import { describe, expect, it } from "vitest";
import { barLabel, pointLabels, stackLabels, unbroken, type Label } from "../src/sheet/chartLabels";

const some = (label: Label | null): Label => {
  if (!label) throw new Error("mangler tall");
  return label;
};
const overlap = (a: Label, b: Label) =>
  Math.abs(a.cx - b.cx) < (a.width + b.width) / 2 &&
  Math.abs(a.cy - b.cy) < (a.height + b.height) / 2;

describe("barLabel", () => {
  const bar = { x: 100, width: 60, from: 275, to: 100, text: "1200" };
  it("står vannrett inni søylen når det er plass", () => {
    const label = some(barLabel(bar));
    expect(label.rotate).toBe(false);
    expect(label.cy - label.height / 2).toBeGreaterThan(bar.to);
    expect(label.width).toBeLessThanOrEqual(bar.width);
  });
  it("står over en lav søyle og under en kort negativ", () => {
    const up = some(barLabel({ ...bar, to: 270 }));
    expect(up.cy + up.height / 2).toBeLessThan(270);
    const down = some(barLabel({ ...bar, to: 280 }));
    expect(down.cy - down.height / 2).toBeGreaterThan(280);
  });
  it("legger ikke et kort tall på siden i en lav søyle", () => {
    const label = some(barLabel({ ...bar, to: 262, text: "5" }));
    expect(label.rotate).toBe(false);
    expect(label.cy + label.height / 2).toBeLessThan(262);
  });
  it("står stående i en smal søyle og utelates i en som er smalere enn skriften", () => {
    const narrow = some(barLabel({ ...bar, width: 14, text: "123456" }));
    expect(narrow.rotate).toBe(true);
    expect(narrow.width).toBeLessThanOrEqual(14);
    expect(barLabel({ ...bar, width: 5 })).toBeNull();
  });
});

describe("stackLabels", () => {
  it("setter tynne segmenter ved siden av søylen uten at tallene dekker hverandre", () => {
    const segment = (from: number, to: number, text: string) => ({
      x: 100,
      width: 65,
      from,
      to,
      text,
    });
    const segments = [
      segment(275, 120, "90"),
      segment(120, 117, "1"),
      segment(117, 114, "2"),
      segment(114, 111, "3"),
    ];
    const labels = stackLabels(segments, 108, 54).map(some);
    expect(labels[0].cx).toBe(132.5);
    for (const side of labels.slice(1)) expect(side.cx - side.width / 2).toBeGreaterThan(165);
    for (const [i, a] of labels.entries())
      for (const b of labels.slice(i + 1)) expect(overlap(a, b)).toBe(false);
  });
  it("utelater tall ved siden av som ville gått over toppen", () => {
    const zero = { x: 100, width: 65, from: 84, to: 84, text: "0" };
    const segments = [{ ...zero, from: 275, text: "100" }, zero, zero, zero, zero];
    const labels = stackLabels(segments, 108, 54);
    for (const label of labels.filter((l) => l !== null))
      expect(label.cy - label.height / 2).toBeGreaterThanOrEqual(54);
    expect(labels[0]).not.toBeNull();
    expect(labels).toContain(null);
  });
});

describe("pointLabels", () => {
  it("holder tallene klar av hverandre og av punktene", () => {
    const points = [
      { y: 200, text: "10" },
      { y: 196, text: "10.5" },
      { y: 190, text: "11" },
    ];
    const labels = pointLabels(points, 300, 100, 40).map(some);
    for (const [i, a] of labels.entries()) {
      for (const b of labels.slice(i + 1)) expect(overlap(a, b)).toBe(false);
      for (const p of points)
        expect(a.cy + a.height / 2 <= p.y - 4 || a.cy - a.height / 2 >= p.y + 4).toBe(true);
    }
  });
  it("utelater tall som ville gått over toppen", () => {
    expect(pointLabels([{ y: 45, text: "1" }], 300, 100, 40)).toEqual([null]);
  });
});

describe("unbroken", () => {
  const places = (values: (number | null)[]) =>
    unbroken(values).map((part) => part.map(({ i, v }) => [i, v]));
  it("deler linjen ved et hull, også i endene", () => {
    expect(places([3, null, 5, 0])).toEqual([
      [[0, 3]],
      [
        [2, 5],
        [3, 0],
      ],
    ]);
    expect(places([null, 1, 2, null])).toEqual([
      [
        [1, 1],
        [2, 2],
      ],
    ]);
    expect(places([1, 2])).toEqual([
      [
        [0, 1],
        [1, 2],
      ],
    ]);
    expect(places([null, null])).toEqual([]);
  });
});

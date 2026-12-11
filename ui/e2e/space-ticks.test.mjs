import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { placeTicks, TICK_OFFSET } from "../src/space/ticks.ts";

// Ortografisk projeksjon: x mot høyre og nedover, y mot høyre og oppover, z opp (px per enhet 30).
const project = ([x, y, z]) => ({
  x: 400 + 30 * (0.9 * x + 0.8 * y),
  y: 300 + 30 * (0.4 * x - 0.3 * y - z),
  visible: true,
});
const ORIGIN = [0, 0, 0];
const tick = (axis, t) => {
  const pos = [0, 0, 0];
  pos[axis] = t;
  return { text: String(t), pos };
};

describe("tall på aksene i 3D", () => {
  it("står en fast avstand fra sitt eget merke, vinkelrett på aksen", () => {
    const ticks = [tick(0, 4), tick(1, 4), tick(2, 4)];
    const placed = placeTicks(ticks, ORIGIN, project);
    ticks.forEach((t, i) => {
      assert.ok(placed[i], `tallet ${i} er med`);
      const at = project(t.pos);
      const out = project(t.pos.map((c, a) => (a === i ? c + 1 : c)));
      const d = { x: placed[i].x - at.x, y: placed[i].y - at.y };
      assert.ok(Math.abs(Math.hypot(d.x, d.y) - TICK_OFFSET) < 1e-6);
      const dir = { x: out.x - at.x, y: out.y - at.y };
      assert.ok(Math.abs(d.x * dir.x + d.y * dir.y) < 1e-6, "vinkelrett på aksen");
    });
  });

  it("utelater tall ved origo og tall som overlapper", () => {
    const placed = placeTicks([tick(0, 0.5), tick(0, 4), tick(1, 0.5)], ORIGIN, project);
    assert.equal(placed[0], undefined);
    assert.ok(placed[1]);
    assert.equal(placed[2], undefined);
    // To tall i samme punkt: på samme akse beholdes det første.
    const same = placeTicks([tick(1, 4), tick(1, -4)], ORIGIN, (p) => ({
      x: 400,
      y: p.every((c) => c === 0) ? 300 : 100,
      visible: true,
    }));
    assert.equal(same.filter(Boolean).length, 1);
    assert.ok(same[0]);
  });

  it("utelater tall nær en annen akse, og beholder tall som er tydelig på sin egen", () => {
    // x-aksen går mot høyre, y-aksen rett opp, z-aksen rett ned; tallet på x ligger langt fra de andre.
    const flat = ([x, y, z]) => ({ x: 400 + 30 * x, y: 300 - 30 * y + 30 * z, visible: true });
    const placed = placeTicks([tick(0, 4), tick(1, 4), tick(2, 4)], ORIGIN, flat);
    assert.ok(placed[0] && placed[1] && placed[2], "alle er entydige");
    // y-aksen skråstilt nesten oppå x-aksen: tallene på y ligger ved x-aksen og utelates.
    const close = ([x, y, z]) => ({
      x: 400 + 30 * (x + y),
      y: 300 + 30 * (0.1 * y + z),
      visible: true,
    });
    const near = placeTicks([tick(0, 4), tick(1, 4)], ORIGIN, close);
    assert.deepEqual(near, [undefined, undefined], "ingen tall er entydige");
  });

  it("standardkameraet: z −2 ved x-aksens 4 utelates, og hver akse har minst to tall", () => {
    // Målt i appen (azimut −0.45, elevasjon π/7): origo (361, 283), px per enhet langs x, y og z.
    const view = ([x, y, z]) => ({
      x: 361 + 15.5 * x + 27.5 * y,
      y: 283 + 13.8 * x - 5.8 * y - 30.5 * z,
      visible: true,
    });
    const ticks = [0, 1, 2].flatMap((a) => [-4, -2, 2, 4].map((t) => tick(a, t)));
    const placed = placeTicks(ticks, ORIGIN, view);
    const shown = (a) => ticks.filter((t, i) => placed[i] && t.pos[a] !== 0).map((t) => t.text);
    assert.equal(placed[ticks.findIndex((t) => t.pos[2] === -2)], undefined, "z −2");
    for (const a of [0, 1, 2]) assert.ok(shown(a).length >= 2, `akse ${a}: ${shown(a).join(" ")}`);
  });

  it("gir samme svar hver gang", () => {
    const ticks = [-4, -2, 2, 4].flatMap((t) => [tick(0, t), tick(1, t), tick(2, t)]);
    assert.deepEqual(placeTicks(ticks, ORIGIN, project), placeTicks(ticks, ORIGIN, project));
  });
});

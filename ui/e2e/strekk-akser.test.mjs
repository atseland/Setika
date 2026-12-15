// Akser som strekkes hver for seg og «1:1» (B25): dra i en akse, Shift eller Alt med hjulet, og
// knappen som gir samme målestokk igjen uten å flytte midten.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Strekk aksene", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  const state = () => t.rpc("view_state");
  const equal = () => t.page.getByRole("button", { name: "Samme målestokk på aksene (1:1)" });
  const span = (v, lo, hi) => v[hi] - v[lo];
  const mid = (v, lo, hi) => (v[lo] + v[hi]) / 2;

  /** Utsnittet og innstillingene når de er lagret etter det som skjedde sist. */
  async function settled(ratioIs) {
    let seen;
    await t.until(async () => {
      seen = await state();
      return seen.graphics && ratioIs(seen.settings.graphics);
    }, "lagret utsnitt og målestokk");
    return seen;
  }

  it("strekker x-aksen når den dras, og lagrer målestokken med utsnittet", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    const first = await settled((g) => g.lockRatio);
    assert.equal(await equal().getAttribute("aria-disabled"), "true");
    // Tallet 5 på x-aksen dras til 10: x-aksen blir to ganger så lang per enhet.
    await t.drag([5, 0], [10, 0], { every: true });
    const stretched = await settled((g) => !g.lockRatio);
    assert.ok(
      Math.abs(stretched.settings.graphics.ratio - 0.5) < 0.05,
      JSON.stringify(stretched.settings.graphics),
    );
    const [before, after] = [first.graphics, stretched.graphics];
    // x-området er halvert rundt origo, y-området er det samme.
    assert.ok(
      Math.abs(span(after, "xmin", "xmax") / span(before, "xmin", "xmax") - 0.5) < 0.05,
      JSON.stringify(after),
    );
    assert.ok(Math.abs(span(after, "ymin", "ymax") - span(before, "ymin", "ymax")) < 1e-6);
    assert.equal(await equal().getAttribute("aria-disabled"), "false");
  });

  it("strekker y-aksen med Alt og hjulet, og x-aksen med Shift", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    const first = await settled((g) => g.lockRatio);
    const at = await t.screen(0, 0);
    await t.page.mouse.move(...at);
    await t.page.keyboard.down("Alt");
    await t.page.mouse.wheel(0, -300);
    await t.page.keyboard.up("Alt");
    const tall = await settled((g) => !g.lockRatio && g.ratio > 1);
    assert.ok(span(tall.graphics, "ymin", "ymax") < span(first.graphics, "ymin", "ymax") * 0.9);
    assert.ok(
      Math.abs(span(tall.graphics, "xmin", "xmax") - span(first.graphics, "xmin", "xmax")) < 1e-6,
    );
    await t.page.keyboard.down("Shift");
    await t.page.mouse.wheel(0, 600);
    await t.page.keyboard.up("Shift");
    await t.until(async () => {
      const v = (await state()).graphics;
      return v && span(v, "xmin", "xmax") > span(first.graphics, "xmin", "xmax") * 1.1;
    }, "x-aksen strukket ut med Shift");
  });

  it("«1:1» gir samme målestokk uten å flytte midten av utsnittet", async () => {
    await t.type("A = (3, 2)");
    await t.idle();
    await settled((g) => g.lockRatio);
    // Panorer litt, så midten ikke ligger i origo (origo står nå to enheter til høyre og én opp),
    // og strekk y-aksen der den er.
    await t.drag([-5, -5], [-3, -4], { every: true });
    await t.drag([2, 5], [2, 3], { every: true });
    const stretched = await settled((g) => !g.lockRatio);
    await equal().click();
    await settled((g) => g.lockRatio);
    // Utsnittet lagres litt etter innstillingen: vent til høyde per bredde følger lerretet.
    const box = await t.canvas().boundingBox();
    let back;
    await t.until(async () => {
      back = await state();
      return (
        back.graphics &&
        Math.abs(
          span(back.graphics, "ymin", "ymax") / span(back.graphics, "xmin", "xmax") -
            box.height / box.width,
        ) < 1e-3
      );
    }, "utsnittet følger lerretet etter «1:1»");
    assert.equal(back.settings.graphics.ratio, 1);
    const [a, b] = [stretched.graphics, back.graphics];
    assert.ok(
      Math.abs(mid(a, "xmin", "xmax") - mid(b, "xmin", "xmax")) < 1e-6,
      `${JSON.stringify(a)} ${JSON.stringify(b)}`,
    );
    assert.ok(
      Math.abs(mid(a, "ymin", "ymax") - mid(b, "ymin", "ymax")) < 1e-6,
      `${JSON.stringify(a)} ${JSON.stringify(b)}`,
    );
    assert.equal(await equal().getAttribute("aria-disabled"), "true");
  });

  it("dras et objekt på aksen, flyttes objektet og aksene beholder målestokken", async () => {
    await t.type("A = (4, 0)");
    await t.idle();
    await t.drag([4, 0], [4, 1]);
    const named = (await t.objects()).find((o) => o.name === "A");
    assert.ok(named, "punktet finnes");
    assert.equal((await state()).settings.graphics.lockRatio, true);
  });

  const showAll = () => t.page.getByRole("button", { name: "Vis alt", exact: true }).first();

  it("«Vis alt» velger ulik målestokk for en stripe, og «1:1» gir den tilbake, men ikke for en sirkel", async () => {
    await t.type("f(x) = x^2 - 4, 0 <= x <= 30");
    await t.idle();
    await t.press(showAll());
    const auto = await settled((g) => !g.lockRatio && g.ratio < 0.25);
    // Grafen fyller utsnittet: hele funksjonen (opp mot 896) er med.
    assert.ok(auto.graphics.xmax > 30 && auto.graphics.ymax > 896, JSON.stringify(auto.graphics));
    assert.equal(await equal().getAttribute("aria-disabled"), "false");
    await equal().click();
    await settled((g) => g.lockRatio);
    // En sirkel i tillegg: «Vis alt» holder 1:1.
    await t.type("c = Circle((15, 0), 15)");
    await t.idle();
    await t.press(showAll());
    await t.idle();
    const round = await settled((g) => g.lockRatio);
    assert.equal(round.settings.graphics.ratio, 1);
  });
});

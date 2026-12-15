// «Vis alt» og zoom i grafikkvinduet (B22 A4): knappen legger utsnittet rundt alle objektene med
// samme regel som figuren i besvarelsen, og hjulet zoomer rundt pekeren.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Vis alt og zoom", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  const view = async () => (await t.rpc("view_state")).graphics;
  const holds = (v, x, y) => v && v.xmin < x && x < v.xmax && v.ymin < y && y < v.ymax;
  const showAll = () => t.page.getByRole("button", { name: "Vis alt", exact: true }).first();

  it("rammer inn punkter og en funksjon med toppunkt langt fra origo", async () => {
    await t.type("A = (-30, 4)");
    await t.type("f(x) = (x - 50)^2 + 7");
    await t.idle();
    await t.press(showAll());
    await t.until(async () => {
      const v = await view();
      return holds(v, -30, 4) && holds(v, 50, 7);
    }, "utsnittet rundt punktet og toppunktet");
    const v = await view();
    // Rammen er rundt objektene, ikke et rent standardutsnitt.
    assert.ok(v.xmax - v.xmin < 400, `bredden ${v.xmax - v.xmin}`);
  });

  it("sier at låsen x:y styrer y-området når Vinduoppsett ikke får plass (E47 U6)", async () => {
    await t.casOpen();
    // Utsnittet er flatere enn vinduet, så med låsen på blir y-området større enn det som ble bedt om.
    await t.casEnter(1, "Vinduoppsett(-5, 5, -1, 1)");
    await t.idle();
    const v = await view();
    assert.ok(v.ymax - v.ymin > 2.5, `y-området ble ${v.ymin} til ${v.ymax}`);
    const note = t.page.locator(".toast", { hasText: "1:1" });
    await note.waitFor();
    assert.match(await note.innerText(), /y/);
    // Knappen i meldingen fører til grafikkfanen, der låsen slås av.
    await note.getByRole("button", { name: "Innstillinger", exact: true }).click();
    const box = t.dialog("Innstillinger");
    await box.waitFor();
    assert.equal(
      await box.getByRole("tab", { name: "Grafikk" }).getAttribute("aria-selected"),
      "true",
    );
    await box.getByRole("checkbox", { name: "Lås forholdet x:y til 1:1" }).uncheck();
    await box.getByRole("button", { name: "Bruk", exact: true }).click();
    await t.closed(box);
    await t.casEnter(1, "Vinduoppsett(-5, 5, -1, 1)");
    await t.idle();
    const exact = await view();
    assert.ok(Math.abs(exact.ymin + 1) < 1e-6 && Math.abs(exact.ymax - 1) < 1e-6);
  });

  it("zoomer rundt pekeren med hjulet", async () => {
    await t.type("A = (1, 1)");
    await t.idle();
    const area = await t.canvas().boundingBox();
    const at = [area.x + area.width * 0.8, area.y + area.height * 0.3];
    const world = (v) => [
      v.xmin + ((at[0] - area.x) / area.width) * (v.xmax - v.xmin),
      v.ymax - ((at[1] - area.y) / area.height) * (v.ymax - v.ymin),
    ];
    await t.page.mouse.move(...at);
    const before = await view();
    await t.page.mouse.wheel(0, -300);
    await t.until(async () => {
      const v = await view();
      return v && v.xmax - v.xmin < (before.xmax - before.xmin) * 0.9;
    }, "zoomet inn med hjulet");
    const after = await view();
    const [x0, y0] = world(before);
    const [x1, y1] = world(after);
    const slack = (before.xmax - before.xmin) * 1e-3;
    assert.ok(
      Math.abs(x0 - x1) < slack && Math.abs(y0 - y1) < slack,
      `(${x0}, ${y0}) mot (${x1}, ${y1})`,
    );
  });
});

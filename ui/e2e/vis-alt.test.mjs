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
  const near_ = (v, want) => v && bounds(v).every((x, i) => Math.abs(x - want[i]) < 1e-3);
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

  const asNumber = (text) =>
    Number(
      text
        .replace(/[\s\u00a0\u202f]/g, "")
        .replace("\u2212", "-")
        .replace(",", "."),
    );
  /** Grensene beskjeden om låsen oppgir: [xmin, xmax, ymin, ymax]. */
  const noted = async () => {
    const note = t.page.locator(".toast", { hasText: "1:1" });
    await note.waitFor();
    const found = (await note.innerText()).match(
      /x fra (\S+) til (\S+) og y fra (\S+) til (\S+)\./,
    );
    assert.ok(found, await note.innerText());
    return found.slice(1).map(asNumber);
  };
  const bounds = (v) => [v.xmin, v.xmax, v.ymin, v.ymax];
  const near = (a, b, what) =>
    a.forEach((x, i) =>
      assert.ok(Math.abs(x - b[i]) <= 1e-3 * Math.max(1, Math.abs(b[i])), `${what}: ${a} mot ${b}`),
    );
  const command = async (text) => {
    await t.casOpen();
    await t.casEnter((await t.casRows()).length + 1, text);
    await t.idle();
  };
  const dialog = () => t.dialog("Innstillinger");
  /** Slå låsen x:y av eller på gjennom Innstillinger → Grafikk. */
  async function lock(on) {
    await t.menu("Innstillinger …");
    const box = dialog();
    await box.getByRole("tab", { name: "Grafikk" }).click();
    const check = box.getByRole("checkbox", { name: "Lås forholdet x:y til 1:1" });
    if (on) await check.check();
    else await check.uncheck();
    await box.getByRole("button", { name: "Bruk", exact: true }).click();
    await t.closed(box);
  }

  it("sier hva utsnittet ble når låsen x:y styrer Vinduoppsett, og holder områdene uten låsen (E47 U6)", async () => {
    // Utsnittet er flatere enn vinduet, så med låsen på blir y-området større enn det som ble bedt om.
    await command("Vinduoppsett(-5, 5, -1, 1)");
    const v = await view();
    assert.ok(v.ymax - v.ymin > 2.5, `y-området ble ${v.ymin} til ${v.ymax}`);
    near(await noted(), bounds(v), "tallene i beskjeden");
    // Knappen i meldingen fører til grafikkfanen, der låsen slås av.
    await t.page
      .locator(".toast")
      .getByRole("button", { name: "Innstillinger", exact: true })
      .click();
    const box = dialog();
    await box.waitFor();
    assert.equal(
      await box.getByRole("tab", { name: "Grafikk" }).getAttribute("aria-selected"),
      "true",
    );
    await box.getByRole("checkbox", { name: "Lås forholdet x:y til 1:1" }).uncheck();
    await box.getByRole("button", { name: "Bruk", exact: true }).click();
    await t.closed(box);
    await command("Vinduoppsett(-5, 5, -1, 1)");
    near(bounds(await view()), [-5, 5, -1, 1], "begge områdene uten låsen");
  });

  it("bruker 1:1 i Vinduoppsett også etter at «Vis alt» strakk aksene (E47 U6)", async () => {
    await t.type("f(x) = x^2 - 4, 0 <= x <= 30");
    await t.idle();
    const box = await t.canvas().boundingBox();
    await t.press(showAll());
    await t.until(async () => (await view()).ymax > 896, "grafen fyller utsnittet");
    await command("Vinduoppsett(-5, 5, -1, 1)");
    const v = await view();
    assert.ok(
      Math.abs((v.ymax - v.ymin) / (v.xmax - v.xmin) - box.height / box.width) < 1e-3,
      `aksene har lik målestokk: ${JSON.stringify(v)} i ${JSON.stringify(box)}`,
    );
    near(await noted(), bounds(v), "tallene i beskjeden");
  });

  it("låser ikke aksene igjen når tallene gir 1:1 (E47 U6)", async () => {
    await lock(false);
    const box = await t.canvas().boundingBox();
    const half = (5 * box.height) / box.width;
    await command(`Vinduoppsett(-5, 5, ${-half}, ${half})`);
    await t.until(async () => (await t.rpc("view_state")).settings.graphics.ratio === 1, "lagret");
    assert.equal((await t.rpc("view_state")).settings.graphics.lockRatio, false);
    await command("Vinduoppsett(-5, 5, -1, 1)");
    near(bounds(await view()), [-5, 5, -1, 1], "y-området holdes");
  });

  it("Angre og Gjør om av Vinduoppsett følger riktig steg (E47 U6)", async () => {
    await lock(false);
    for (const text of [
      "Vinduoppsett(-5, 5, -1, 1)",
      "Vinduoppsett(-5, 5, -2, 2)",
      "Vinduoppsett(95, 105, -1, 1)",
    ]) {
      await command(text);
      await t.until(async () => {
        const v = await view();
        return v && Math.abs(v.ymax - v.ymin - (text.includes("-2, 2") ? 4 : 2)) < 1e-3;
      }, text);
    }
    const history = (name) => t.page.getByRole("button", { name, exact: true });
    await t.press(history("Angre"));
    await t.until(async () => near_(await view(), [-5, 5, -2, 2]), "andre utsnitt");
    await t.press(history("Angre"));
    await t.until(async () => near_(await view(), [-5, 5, -1, 1]), "første utsnitt");
    await t.press(history("Gjør om"));
    await t.until(async () => near_(await view(), [-5, 5, -2, 2]), "andre utsnitt igjen");
    await t.press(history("Gjør om"));
    await t.until(async () => near_(await view(), [95, 105, -1, 1]), "tredje utsnitt igjen");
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

import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { changedPixels, decodePng } from "../e2e-app/png.mjs";
import { coordinates, GL, start } from "./harness.mjs";

let t;

describe("3D", () => {
  before(async () => (t = await start({ args: GL })), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(async () => {
    await t.reset();
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
    // 3D har CAS-loggen ved siden av rommet; testene skriver i den.
    await t.show("CAS");
  });
  afterEach(async () => {
    await t.idle();
    assert.deepEqual(t.errors, [], "feil i konsollen");
  });

  it("lar eleven redigere og angre et 3D-aksenavn", async () => {
    const z = t.page.locator("input.space-axis[aria-label=z]");
    await z.fill("Høyde");
    await z.press("Enter");
    await t.until(
      async () => (await t.rpc("view_state", {})).settings.spaceAxes[2] === "Høyde",
      "lagret navn",
    );
    await canvas().focus();
    await t.page.keyboard.press("Control+z");
    await t.until(async () => (await z.inputValue()) === "z", "angret navn");
  });

  /** Velg et verktøy (3D: via «Verktøy»-vinduet i kortet). */
  const pick = async (name) => {
    await t.tool(name);
  };
  const space = () => t.page.locator(".space");
  const canvas = () => t.page.locator(".space canvas");
  const attribute = async (name) => Number(await space().getAttribute(`data-${name}`));

  const BOX = { min: [-5, -5, -5], max: [5, 5, 5] };
  const scene = (quality = "fine") => t.rpc("scene3", { view: BOX, quality });
  const floats = (text) => [
    ...new Float32Array(new Uint8Array(Buffer.from(text, "base64")).buffer),
  ];
  const vertices = (mesh) => {
    const all = floats(mesh.positions);
    return Array.from({ length: all.length / 3 }, (_, i) => all.slice(3 * i, 3 * i + 3));
  };
  const meshOf = async (name, quality) => {
    const { id } = await t.named(name);
    return (await scene(quality)).items.find((i) => i.type === "mesh" && i.object === id);
  };
  const only = async (kind) => {
    const found = (await t.objects()).filter((o) => o.kind === kind);
    assert.equal(found.length, 1, kind);
    return found[0];
  };

  /** Vent til visningen har tegnet scenen i full oppløsning med så mange nett. */
  const drawn = (meshes) =>
    t.until(
      async () =>
        (await space().getAttribute("data-quality")) === "fine" &&
        (await attribute("meshes")) === meshes,
      `${meshes} nett i visningen`,
    );

  const view = async (name) => {
    await t.idle();
    await t.page
      .locator(".verktoyhode")
      .getByRole("button", { name: "Kamera", exact: true })
      .click();
    const menu = t.page.getByRole("menu", { name: "Kameravinkler", exact: true });
    await menu.getByRole("menuitemradio", { name, exact: true }).click();
    await menu.waitFor({ state: "detached" });
    await t.idle();
  };

  /**
   * Klikk i visningen. Treffsøket går mot den tegnede scenen, så forrige klikk må være tegnet.
   */
  async function tap(at) {
    await t.idle();
    await t.page.mouse.click(...at);
    await t.idle();
  }

  /** Skjermpunktet til `(x, y, 0)` sett ovenfra med utgangsboksen. */
  async function ground(x, y) {
    await t.idle();
    const area = await canvas().boundingBox();
    const aspect = area.width / area.height;
    const far = (5 * 6.6) / Math.min(1, aspect);
    const scale = area.height / 2 / (far * Math.tan(Math.PI / 12));
    return [area.x + area.width / 2 + x * scale, area.y + area.height / 2 - y * scale];
  }

  /** Skjermpunktet der visningen tegner et punkt. */
  async function marker(name) {
    await t.idle();
    const { id } = await t.named(name);
    const mark = t.page.locator(`.space-point[data-object="${id}"]`);
    await mark.waitFor();
    const [x, y] = await mark.evaluate((el) =>
      el.style.transform.match(/-?[\d.]+(?=px)/g).map(Number),
    );
    const area = await canvas().boundingBox();
    return [area.x + x, area.y + y];
  }

  async function drag(from, to, modifier) {
    await t.idle();
    await t.page.mouse.move(...from);
    await t.page.mouse.down();
    if (modifier) await t.page.keyboard.down(modifier);
    await t.page.mouse.move(...to, { steps: 8 });
    await t.page.mouse.up();
    if (modifier) await t.page.keyboard.up(modifier);
    await t.idle();
  }

  const at = async (name) => coordinates(await t.named(name));

  it("tegner z = x^2 + y^2 som et trekantnett", async () => {
    await t.type("z = x^2 + y^2");
    const surface = await only("surface");
    const mesh = await meshOf(surface.name);
    // Klipping, koordinater og grov oppløsning er dekket i space_rows.rs.
    // Her sjekkes transporten av nettet og at det faktisk tegnes.
    const count = floats(mesh.positions).length;
    assert.ok(count > 0 && count % 3 === 0);
    assert.ok(floats(mesh.normals).length === count && mesh.indices && mesh.edges);
    await drawn(1);
  });

  it("lager en kule fra en kommando", async () => {
    await t.type("M = (1, 0, 0)");
    await t.type("k = Kule(M, 2)");
    assert.equal((await t.named("k")).kind, "sphere");
    assert.equal((await t.named("k")).decimalValue.text, "(x - 1)^2 + y^2 + z^2 = 4");
    await drawn(1);
  });

  it("tegner en linje skrevet på parameterform", async () => {
    await t.type("l: (1, -2, 3) + t*[2, 0, 1]");
    const { id, kind } = await t.named("l");
    assert.equal(kind, "line3");
    await t.until(
      async () => (await scene()).items.some((i) => i.object === id),
      "linjen tegnes i scenen",
    );
    // Linjen virker som en linje i avstand og skjæring.
    await t.type("d = Avstand((0, 0, 0), l)");
    assert.equal((await t.named("d")).decimalValue.text, "3");
  });

  it("lager et plan gjennom tre punkter med kommandoen og med verktøyet", async () => {
    await t.type("A = (1, 0, 0)");
    await t.type("B = (0, 2, 0)");
    await t.type("C = (0, 0, 3)");
    await t.type("p = Plan(A, B, C)");
    assert.equal((await t.named("p")).decimalValue.text, "6x + 3y + 2z = 6");
    await drawn(1);

    await t.rpc("new_document");
    await t.reload();
    await t.app("3D");
    await view("Ovenfra");
    await pick("Plan gjennom 3 punkter");
    await t.page.getByRole("status").getByText("Velg tre punkter.").waitFor();
    for (const at of [
      [-3, -2],
      [3, -2],
      [0, 3],
    ]) {
      await tap(await ground(...at));
    }
    await t.until(async () => (await t.objects()).length === 4, "planet");
    assert.deepEqual(
      (await t.objects()).map((o) => o.kind),
      ["point3", "point3", "point3", "plane"],
    );
    const [x, y, z] = await at("B");
    assert.ok(Math.abs(x - 3) < 0.1 && Math.abs(y + 2) < 0.1 && z === 0, `(${x}, ${y}, ${z})`);
    await drawn(1);
    // Verktøyet gir én CAS-rad som eleven ser, slik verktøyene i planet gjør; punktene hører til den.
    const plane = (await t.objects()).find((o) => o.kind === "plane");
    const rows = await t.casRows();
    assert.deepEqual(
      rows.map((r) => [r.defines, r.shown, !!r.error]),
      [[plane.name, true, false]],
      JSON.stringify(rows.map((r) => r.input)),
    );
    assert.match(rows[0].input, /Plan\(A, B, C\)/);
    await t.page.locator("#panel-cas .cas-row").first().waitFor();
  });

  it("lar en glider styre en flate", async () => {
    await t.typeWithSliders("z = a x^2");
    const surface = await only("surface");
    const top = async () => Math.max(...vertices(await meshOf(surface.name)).map((p) => p[2]));
    const low = async () => Math.min(...vertices(await meshOf(surface.name)).map((p) => p[2]));
    assert.ok((await top()) > 4.9);
    await drawn(1);
    const before = await attribute("revision");
    await t.page.getByRole("slider", { name: "Glider a" }).fill("-1");
    await t.until(async () => (await t.rowSlider("a"))?.slider.value === -1, "glideren");
    assert.ok((await top()) <= 1e-6 && (await low()) < -4.9);
    await t.until(async () => (await attribute("revision")) > before, "ny scene i visningen");
    await drawn(1);
  });

  const camera = async () => (await t.rpc("view_state")).camera;
  /** Bytt til 2D og tilbake, så 3D-visningen bygges på nytt. */
  const reopen = async () => {
    await t.app("2D");
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
  };

  it("rammer inn punktene og linja første gang 3D åpnes (E47 U6)", async () => {
    await t.type("A = (30, 40, 50)");
    await t.type("B = (34, 44, 54)");
    await t.type("l = Linje(A, B)");
    await t.idle();
    await reopen();
    await t.until(async () => {
      const { center, half } = await camera();
      return [32, 42, 52].every((c, i) => Math.abs(center[i] - c) < 1e-6) && half >= 2;
    }, "utsnittet rundt punktene og linja");
    assert.ok((await camera()).half < 10, "utsnittet er rundt objektene, ikke langt unna");
  });

  it("lagrer bare et kamera eleven har flyttet, og et valgt standardkamera står (E47 U6)", async () => {
    await t.type("A = (30, 40, 50)");
    await t.idle();
    // Urørt: ingenting lagres, så objektene rammes inn når 3D åpnes.
    assert.equal(await camera(), null);
    await t.press(t.page.getByRole("button", { name: "Startvisning", exact: true }));
    await t.until(
      async () => Math.abs(((await camera())?.half ?? 0) - 5) < 1e-6,
      "startvisningen lagret",
    );
    await t.reload();
    await t.app("3D");
    await t.page.locator(".space[data-quality]").waitFor();
    await t.idle();
    assert.deepEqual((await camera()).center, [0, 0, 0]);
    assert.equal(await attribute("half"), 5);
  });

  it("lar et utsnitt eleven har valgt stå når 3D åpnes igjen (E47 U6)", async () => {
    await t.type("A = (30, 40, 50)");
    await t.idle();
    await canvas().focus();
    await t.page.keyboard.press("+");
    const chosen = await attribute("half");
    await t.idle();
    await reopen();
    await t.idle();
    assert.equal(await attribute("half"), chosen);
    assert.deepEqual((await camera()).center, [0, 0, 0]);
  });

  it("«Vis alt» i 3D legger kameraet rundt objektene (E47 U6)", async () => {
    await t.type("A = (-60, 10, 5)");
    await t.type("B = (-56, 14, 9)");
    await t.idle();
    await t.press(t.page.getByRole("button", { name: "Vis alt", exact: true }));
    await t.until(async () => {
      const { center } = await camera();
      return [-58, 12, 7].every((c, i) => Math.abs(center[i] - c) < 1e-6);
    }, "kameraet rundt punktene");
  });

  it("styres med knapper og tastatur", async () => {
    const [azimuth, elevation, half] = [
      await attribute("azimuth"),
      await attribute("elevation"),
      await attribute("half"),
    ];
    await canvas().focus();
    await t.page.keyboard.press("ArrowLeft");
    await t.page.keyboard.press("ArrowUp");
    await t.page.keyboard.press("+");
    assert.ok((await attribute("azimuth")) < azimuth);
    assert.ok((await attribute("elevation")) > elevation);
    assert.ok((await attribute("half")) < half);
    await view("Forfra");
    assert.equal(await attribute("elevation"), 0);
    await t.press(t.page.getByRole("button", { name: "Startvisning", exact: true }));
    assert.deepEqual(
      [await attribute("azimuth"), await attribute("elevation"), await attribute("half")],
      [azimuth, elevation, half],
    );
    // Dra bakgrunnen roterer; hjulet zoomer.
    const area = await canvas().boundingBox();
    const middle = [area.x + area.width / 2, area.y + area.height / 2];
    await drag(middle, [middle[0] + 100, middle[1]]);
    assert.ok((await attribute("azimuth")) < azimuth - 0.5);
    await t.page.mouse.wheel(0, -300);
    await t.until(async () => (await attribute("half")) < half, "zoom med hjulet");
    // Så lenge visningen roterer, blir grensesnittet aldri ledig: oppsummeringen utsettes for hvert
    // bilde. Rotasjonen startes, følges og stoppes derfor uten å vente på det.
    const spin = t.page.getByRole("button", { name: "Roter", exact: true });
    await t.idle();
    const spinning = await attribute("azimuth");
    await spin.click();
    await t.page.waitForFunction(
      (from) => Number(document.querySelector(".space").dataset.azimuth) > from + 0.1,
      spinning,
    );
    await spin.click();
    await t.press(t.page.getByRole("button", { name: "Startvisning", exact: true }));
  });

  it("drar punkter i xy-planet, i høyden med Skift, og med tastaturet", async () => {
    await t.type("P = (1, 1, 0)");
    await t.type("g = Linje(P, (0, 0, 1))");
    await view("Ovenfra");
    await drag(await marker("P"), await ground(-2, -1));
    await t.until(async () => (await at("P"))[0] < -1.5, "punktet flyttes");
    let [x, y, z] = await at("P");
    assert.ok(Math.abs(x + 2) < 0.1 && Math.abs(y + 1) < 0.1 && z === 0, `(${x}, ${y}, ${z})`);

    await view("Forfra");
    const from = await marker("P");
    await drag(from, [from[0], from[1] - 80], "Shift");
    await t.until(async () => (await at("P"))[2] > 1, "punktet løftes");
    const lifted = await at("P");
    assert.deepEqual(lifted.slice(0, 2), [x, y]);

    // Hele draingen angres i ett steg.
    await t.rpc("undo");
    assert.deepEqual(await at("P"), [x, y, 0]);
    await t.reload();
    await t.app("3D");
    await t.page.locator(".space-point[data-draggable]").waitFor();
    await t.idle();
    await canvas().focus();
    await t.page.keyboard.press("n");
    await t.page.keyboard.press("Shift+ArrowRight");
    await t.until(async () => (await at("P"))[0] > x, "tastaturflytting");
    await t.page.keyboard.press("PageUp");
    await t.until(async () => (await at("P"))[2] > 0, "tastaturløft");
  });

  it("bygger en pyramide med verktøyet og måler volumet", async () => {
    await view("Ovenfra");
    await pick("Pyramide");
    for (const at of [
      [-2, -2],
      [2, -2],
      [2, 2],
      [-2, 2],
      [-2, -2],
    ]) {
      await tap(await ground(...at));
    }
    const dialog = t.page.getByRole("dialog");
    await dialog.getByRole("textbox", { name: "Høyde" }).fill("3");
    await dialog.getByRole("button", { name: "Bruk" }).click();
    await t.until(async () => (await t.objects()).some((o) => o.kind === "solid"), "pyramiden");
    await drawn(1);
    await pick("Volum");
    await tap(await ground(0.5, 0.5));
    const number = await t.until(
      async () => (await t.objects()).find((o) => o.kind === "number"),
      "volumet",
    );
    assert.ok(Math.abs(Number(number.decimalValue.text) - 16) < 0.5, number.decimalValue.text);
    // Én rad for pyramiden og én for volumet.
    const solid = (await t.objects()).find((o) => o.kind === "solid");
    assert.deepEqual(
      (await t.casRows()).map((r) => r.defines),
      [solid.name, number.name],
    );
  });

  it("finner skjæringer, og lagrer og åpner 3D-objekter", async () => {
    for (const text of [
      "O = (0, 0, 0)",
      "g = Linje(O, (1, 1, 1))",
      "p = Plan((3, 0, 0), (0, 3, 0), (0, 0, 3))",
      "S = Skjæring(g, p)",
      "k = Kule(O, 3)",
      "c = Skjæring(p, k)",
      "f(x, y) = sin(x) cos(y)",
      "r(t) = (2cos(t), 2sin(t), t/4)",
    ]) {
      await t.type(text);
    }
    assert.equal((await t.named("S")).decimalValue.text, "(1, 1, 1)");
    assert.equal((await t.named("c")).kind, "circle3");
    const shape = async () => (await scene()).items.map((i) => [i.type, i.object]);
    const saved = [(await t.objects()).map((o) => [o.name, o.kind, o.text]), await shape()];
    await t.rpc("test_set_dialog_path", { name: "rom.setika" });
    assert.equal((await t.rpc("save")).done, true);
    await t.rpc("new_document");
    assert.equal((await t.objects()).length, 0);
    assert.equal((await t.rpc("open")).done, true);
    // Et åpnet dokument starter på planet i motoren; grensesnittet velger flaten fra den lagrede fanen.
    await t.setSurface("space");
    assert.deepEqual(
      [(await t.objects()).map((o) => [o.name, o.kind, o.text]), await shape()],
      saved,
    );
  });

  it("virker med egenskapsdialogen og utskriften", async () => {
    await t.type("M = (1, 0, 0)");
    await t.type("k = Kule(M, 2)");
    const { id } = await t.named("k");
    // Egenskapene åpnes fra CAS-raden som eier kula, i dialogen som i planet.
    const row = (await t.casRows()).findIndex((r) => r.defines === "k") + 1;
    assert.ok(row > 0, "raden til k");
    const box = await t.casProperties(row);
    await t.page.keyboard.press("Escape");
    await box.waitFor({ state: "detached" });
    await t.page.getByRole("button", { name: "Arkiv" }).click();
    await t.page.getByRole("menuitem", { name: "Skriv ut …", exact: true }).click();
    const print = t.page.getByRole("dialog", { name: "Utskrift" });
    await print.waitFor();
    await t.page.keyboard.press("Escape");
    await print.waitFor({ state: "detached" });
    // Et skjult objekt forsvinner fra scenen.
    assert.ok((await scene()).items.some((i) => i.object === id));
    await t.rpc("update_object", { ids: [id], patch: { visible: false } });
    assert.ok(!(await scene()).items.some((i) => i.object === id));
  });

  it("tegner utskriftsbildet av 3D i det lyse temaet uansett tema", async () => {
    await t.type("A = (1, 2, 3)");
    await t.type("z = sin(x) + cos(y)");
    await drawn(1);
    const printed = async (colorScheme) => {
      await t.emulateMedia({ colorScheme });
      await t.menu("Skriv ut …");
      const picture = t.page.locator(".print-view img").first();
      await picture.waitFor();
      const found = await picture.getAttribute("src");
      await t.press(t.page.locator(".print-actions").getByRole("button", { name: "Lukk" }));
      await t.page.locator(".print-view").waitFor({ state: "detached" });
      return found;
    };
    const light = await printed("light");
    assert.match(light, /^data:image\/png/);
    assert.equal(await printed("dark"), light);
    // Temaet står som før: systemets, siste valgt til mørkt.
    assert.equal(await t.page.evaluate(() => document.documentElement.dataset.theme), "dark");
  });

  /** Lerretet alene: uten fokusring, peker og det som ligger over det. */
  async function canvasPicture() {
    await t.page.mouse.move(0, 0);
    const cover = (opacity) =>
      t.page.evaluate((value) => {
        document.activeElement?.blur();
        for (const el of document.querySelector(".space").children)
          if (el.tagName !== "CANVAS") el.style.opacity = value;
      }, opacity);
    await cover("0");
    await t.idle();
    const picture = decodePng(await t.page.screenshot({ clip: await canvas().boundingBox() }));
    await cover("");
    return picture;
  }

  const eye = (row) =>
    t.page
      .locator(".cas-row")
      .nth(row - 1)
      .locator(".cas-eye");

  /** WebGL tegner objektet på rad `row`: lerretet er et annet når det er skjult enn når det vises. */
  async function assertPainted(row) {
    await eye(row).click();
    const hidden = await canvasPicture();
    await eye(row).click();
    const visible = await canvasPicture();
    const all = { x: 0, y: 0, w: visible.width, h: visible.height };
    const changed = changedPixels(hidden, visible, all);
    assert.ok(changed > 40, `rad ${row} tegnes ikke i lerretet: ${changed} piksler endret`);
  }

  it("tegner en vektorfunksjon, og tangentpilen følger punktet som dras langs kurven", async () => {
    await t.type("r(t) = [cos(t), sin(t), t], 0 <= t <= 6");
    await t.type("A := Punkt(r)");
    await t.type("v := Tangentvektor(r, A)");
    const id = async (name) => (await t.named(name)).id;
    const lines = async (name) => {
      const object = await id(name);
      return (await scene()).items
        .filter((i) => i.type === "polyline" && i.object === object)
        .map((i) => floats(i.points));
    };
    // Kurven har mange punkter, alle på skrueflaten: x = cos z, y = sin z.
    const curve = (await lines("r")).flat();
    assert.ok(curve.length >= 300, `kurven har bare ${curve.length / 3} punkter`);
    for (let i = 0; i < curve.length; i += 3) {
      const [x, y, z] = curve.slice(i, i + 3);
      assert.ok(Math.hypot(x - Math.cos(z), y - Math.sin(z)) < 1e-3, `(${x}, ${y}, ${z})`);
    }
    // Boksen klipper ved z = 5.
    const heights = curve.filter((_, i) => i % 3 === 2);
    const [low, high] = [Math.min(...heights), Math.max(...heights)];
    assert.ok(low < 0.1 && high > 4.9, `kurven går bare fra z = ${low} til ${high}`);
    /** Pilen går fra A, som ligger på kurven, til A pluss den deriverte. */
    const arrowFollows = async () => {
      const [x, y, z] = await at("A");
      const [fx, fy, fz, tx, ty, tz] = (await lines("v"))[0].slice(0, 6);
      const near = (a, b) => Math.abs(a - b) < 1e-3;
      assert.ok(near(x, Math.cos(z)) && near(y, Math.sin(z)), `A (${x}, ${y}, ${z}) utenfor r`);
      assert.ok(near(fx, x) && near(fy, y) && near(fz, z), `pilen starter i (${fx}, ${fy}, ${fz})`);
      assert.ok(
        near(tx - fx, -Math.sin(z)) && near(ty - fy, Math.cos(z)) && near(tz - fz, 1),
        `pilen går (${tx - fx}, ${ty - fy}, ${tz - fz})`,
      );
      return z;
    };
    const before = await arrowFollows();
    await assertPainted(1);
    await assertPainted(3);

    // Skift + dra flytter loddrett, og punktet legger seg nærmest på kurven.
    const [x, y] = await marker("A");
    await drag([x, y], [x, y - 60], "Shift");
    await t.until(async () => (await at("A"))[2] > before + 0.3, "A flyttet oppover kurven");
    const dragged = await arrowFollows();

    // Det samme fra objektlisten med tastaturet. Draget har valgt punktet, så listen åpnes på det.
    await canvas().focus();
    await t.page.keyboard.press("Enter");
    const item = `[data-a11y-object="${await id("A")}"][aria-pressed="true"]:focus`;
    await t.page.locator(item).waitFor();
    await t.page.keyboard.press("PageUp");
    await t.until(async () => (await at("A"))[2] > dragged + 0.05, "A flyttet med tastaturet");
    await arrowFollows();
    await assertPainted(3);
  });

  it("gir en punktfunksjon tangentpil i rommet, og pilen følger et dratt punkt", async () => {
    await t.type("P(t) = (t, t^2, 1)");
    await t.type("u := Tangentvektor(P, 1)");
    await t.type("B := Punkt(P)");
    await t.type("w := Tangentvektor(P, B)");
    // Større boks enn BOX, så en pil fra et dratt punkt ikke klippes.
    const wide = { view: { min: [-20, -20, -20], max: [20, 20, 20] }, quality: "fine" };
    const arrow = async (name) => {
      const { id } = await t.named(name);
      const { items } = await t.rpc("scene3", wide);
      const item = items.find((i) => i.type === "polyline" && i.object === id);
      return floats(item.points).slice(0, 6);
    };
    assert.deepEqual(await arrow("u"), [1, 1, 1, 2, 3, 1]);
    const near = (a, b) => Math.abs(a - b) < 1e-3;

    // Kurven P er en parabel i planet z = 1, med utstrekning til begge sider.
    const P = (await t.named("P")).id;
    const curve = (await t.rpc("scene3", wide)).items
      .filter((i) => i.type === "polyline" && i.object === P)
      .flatMap((i) => floats(i.points));
    const xs = curve.filter((_, i) => i % 3 === 0);
    assert.ok(Math.min(...xs) < -2 && Math.max(...xs) > 2, `P går bare over x i ${xs.length} tall`);
    for (let i = 0; i < curve.length; i += 3) {
      const [x, y, z] = curve.slice(i, i + 3);
      // Endene klippes mot boksen mellom to utregnede punkter, derfor slingringsmonnet.
      assert.ok(Math.abs(y - x * x) < 0.01 && near(z, 1), `(${x}, ${y}, ${z}) utenfor P`);
    }
    /** `w` går fra B, som ligger på kurven, til B pluss den deriverte. */
    const arrowFollows = async () => {
      const [bx, by, bz] = await at("B");
      const [fx, fy, fz, tx, ty, tz] = await arrow("w");
      assert.ok(near(by, bx * bx) && near(bz, 1), `B (${bx}, ${by}, ${bz}) utenfor P`);
      assert.ok(
        near(fx, bx) && near(fy, by) && near(fz, bz),
        `pilen starter i (${fx}, ${fy}, ${fz})`,
      );
      assert.ok(
        near(tx - fx, 1) && near(ty - fy, 2 * bx) && near(tz, 1),
        `pilen ender i ${tx}, ${ty}`,
      );
    };
    await arrowFollows();
    await assertPainted(1);
    // `u` ligger oppå `w` så lenge B står i t = 1, så den skjules mens `w` sjekkes.
    await eye(2).click();
    await assertPainted(4);
    const start = (await at("B"))[0];

    // Fra objektlisten uten noe valgt: åpne listen, ta tak i punktet og trykk pil.
    const { id } = await t.named("B");
    await canvas().focus();
    await t.page.keyboard.press("Enter");
    await t.page.locator(".a11y-list [data-a11y-object]:focus").waitFor();
    const item = t.page.locator(`[data-a11y-object="${id}"]`);
    await item.focus();
    await t.page.keyboard.press("Enter");
    await t.page.locator(`[data-a11y-object="${id}"][aria-pressed="true"]:focus`).waitFor();
    await t.page.keyboard.press("ArrowRight");
    await t.until(async () => (await at("B"))[0] > start + 0.02, "B flyttet med tastaturet");
    const before = (await at("B"))[0];

    const [x, y] = await marker("B");
    await drag([x, y], [x + 50, y]);
    await t.until(async () => Math.abs((await at("B"))[0] - before) > 0.1, "B flyttet");
    await arrowFollows();
    await assertPainted(4);
    // Pilen med fast parameter står.
    await eye(2).click();
    await t.idle();
    assert.deepEqual(await arrow("u"), [1, 1, 1, 2, 3, 1]);
  });

  it("viser plane objekter i xy-planet og tegner noe synlig", async () => {
    // Rommet er egen flate: et punkt skrives med tre koordinater.
    await t.type("A = (1, 2, 0)");
    await t.type("f(x) = x^2 / 4");
    await t.type("z = sin(x) + cos(y)");
    const items = (await scene()).items;
    const point = items.find((i) => i.type === "point");
    assert.deepEqual(point.pos, [1, 2, 0]);
    const curve = items.find((i) => i.type === "polyline" && i.object === (point.object ?? 0) + 1);
    for (let i = 2, xs = floats(curve.points); i < xs.length; i += 3) assert.equal(xs[i], 0);
    await drawn(1);
    // Bare lerretet: tekstene over det skal ikke telle med.
    await t.page.addStyleTag({ content: ".space-overlay, .space .corner { display: none }" });
    const area = await canvas().boundingBox();
    const clip = {
      x: area.x + area.width / 4,
      y: area.y + area.height / 4,
      width: area.width / 2,
      height: area.height / 2,
    };
    const image = (await t.page.screenshot({ clip })).toString("base64");
    const colors = await t.page.evaluate(async (data) => {
      const picture = new Image();
      picture.src = `data:image/png;base64,${data}`;
      await picture.decode();
      const surface = document.createElement("canvas");
      [surface.width, surface.height] = [picture.width, picture.height];
      const ctx = surface.getContext("2d");
      ctx.drawImage(picture, 0, 0);
      const pixels = new Uint32Array(
        ctx.getImageData(0, 0, surface.width, surface.height).data.buffer,
      );
      return new Set(pixels).size;
    }, image);
    assert.ok(colors > 200, `bare ${colors} farger`);
  });
});

// Nullpunkter fra forslagsknappen og fra kommandoen: de gir det samme, også utenfor utsnittet,
// og et numerisk søk sier fra om at det er avgrenset.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Søk på grafer", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  const suggest = async (name, button) => {
    await t.analyse(name, button);
    await t.idle();
  };
  const points = async () => (await t.objects()).filter((o) => o.kind === "point");
  /**
   * Grafikken står ved siden av CAS-loggen og er smalere enn den var ved siden av Utforsk; to
   * steg ut gir igjen et utsnitt med minst fem nullpunkter av sin(x).
   */
  const wider = async () => {
    for (let i = 0; i < 2; i++) {
      await t.page.getByRole("button", { name: "Zoom ut" }).first().click();
      await t.idle();
    }
  };

  it("finner alle nullpunktene til et polynom, også utenfor utsnittet", async () => {
    await t.type("f(x) = (x - 20)(x - 30)");
    await suggest("f", "Nullpunkter");
    await t.until(async () => (await points()).length === 2, "begge nullpunktene");
    const found = await points();
    assert.deepEqual(
      found.map((p) => p.decimalValue.text),
      ["(20, 0)", "(30, 0)"],
    );
    assert.deepEqual(
      found.map((p) => p.text),
      ["A = Nullpunkt(f, 1)", "B = Nullpunkt(f, 2)"],
    );
    assert.equal(await t.page.getByText(/numerisk søk/i).count(), 0);

    await suggest("f", "Nullpunkter");
    await t.page.getByText("Punktene finnes fra før.").waitFor();
    assert.equal((await points()).length, 2);
  });

  it("gir minst fem punkter fra en generell løsning, uten merknad om numerisk søk", async () => {
    await t.type("g(x) = sin(x)");
    await wider();
    await suggest("g", "Nullpunkter");
    await t.until(async () => (await points()).length >= 5, "nullpunktene i utsnittet");
    assert.equal(await t.page.getByText(/numerisk søk/i).count(), 0);
  });

  it("sier fra når søket er numerisk og avgrenset", async () => {
    await t.type("g(x) = sin(x) + x/1000");
    await wider();
    await suggest("g", "Nullpunkter");
    // Uten domene er det synlige utsnittet søkeområdet.
    await t.page.getByText(/Søkte numerisk fra x = -?[\d.]+ til x = [\d.]+/).waitFor();
    const count = (await points()).length;
    assert.ok(count >= 5 && count <= 13, `${count} nullpunkter`);
  });

  it("viser merknaden om numerisk søk ved punktene etterpå", async () => {
    await t.type("g(x) = sin(x) + x/1000");
    await wider();
    await suggest("g", "Nullpunkter");
    await t.page
      .getByText(/Funnet ved numerisk søk fra x = -?[\d.]+ til x = [\d.]+/)
      .first()
      .waitFor({ timeout: 5_000 });
  });

  it("følger utsnittet når grafen uten domene zoomes", async () => {
    await t.type("g(x) = sin(x)");
    await wider();
    // I CAS løses `Nullpunkt` i raden; øyet viser punktene i grafikken.
    await t.casShow(await t.casType("Nullpunkt(g)"));
    const first = async () => (await points())[0].decimalValue.text;
    const before = await first();
    assert.ok((await points()).length >= 5);
    await t.page.getByRole("button", { name: "Zoom ut" }).first().click();
    // Punktene har faste numre; det første følger den venstre kanten av utsnittet.
    await t.until(async () => (await first()) !== before, "nullpunktet flyttet seg med utsnittet");
  });

  it("tegner en delt forskrift bit for bit med ringer i endene", async () => {
    await t.type("f(x) := x^2 - 1, x < -1; 1 - x^2, -1 <= x < 1; x^2 - 1, x >= 1");
    await t.type("g(x) := 0, x < 1; 3, x >= 1");
    // Geometrien prøves i cas_input_parity.rs. Her sjekkes at begge
    // stykkevise inntastingene fra mattefeltet faktisk vises.
    const rows = await t.casRows();
    assert.deepEqual(
      rows.map((r) => [r.defines, r.shown]),
      [
        ["f", true],
        ["g", true],
      ],
    );
    assert.ok((await t.drawList()).some((i) => i.type === "marker" && i.shape === "ring"));
    if (process.env.SHOTS) await t.page.screenshot({ path: process.env.SHOTS });
  });
});

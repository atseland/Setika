// Differensiallikninger og matriser: LøsODE i CAS, retningsfelt, numeriske løsningskurver og
// matriseobjekter i algebrafeltet.
import assert from "node:assert/strict";
import { after, afterEach, before, beforeEach, describe, it } from "node:test";
import { start } from "./harness.mjs";

let t;

describe("Differensiallikninger og matriser", () => {
  before(async () => (t = await start()), { timeout: 600_000 });
  after(() => t?.stop());
  beforeEach(() => t.reset());
  afterEach(() => assert.deepEqual(t.errors, [], "feil i konsollen"));

  // E40 (9): slik `crates/setika-cas/LIMITATIONS.md` beskriver det. En generell løsning definert
  // som funksjon står med konstanten, uten glider og uten graf, og raden sier hvorfor.
  it("tegner en løsning uten konstanter, men ikke en generell løsning", async () => {
    const general = await t.casType("g(x) := LøsODE(y' = 2y)");
    assert.equal(await t.casAnswer(general), "g(x) = C_1*e^(2*x)");
    await t.casLine(general).getByText("Fant ingen verdier for funksjonen").waitFor();
    assert.equal((await t.casRows())[general - 1].rowSliders?.length ?? 0, 0);
    assert.equal(await t.casLine(general).locator(".cas-make-sliders").count(), 0);
    assert.deepEqual(await t.drawn("g"), []);
    const particular = await t.casType("f(x) := LøsODE(y' = 2y, y(0) = 3)");
    assert.equal(await t.casAnswer(particular), "f(x) = 3*e^(2*x)");
    assert.ok((await t.drawn("f")).length > 0, "løsningen med startverdi tegnes");
  });

  it("bruker en matrise som objekt", async () => {
    await t.type("A = [[1, 2], [3, 4]]");
    assert.equal((await t.named("A")).kind, "matrix");
    await t.type("d = Determinant(A)");
    assert.equal((await t.named("d")).decimalValue.text, "-2");
    await t.type("B = A^(-1)");
    assert.equal((await t.named("B")).decimalValue.text, "[[-2, 1], [1.5, -0.5]]");
    const row = await t.casRowFor("A = [[1, 2], [3, 4]]");
    await row.locator("math").first().waitFor();
    assert.match(await row.locator("math").first().textContent(), /1/);
  });
});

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
